//! Drive access through udisks2: the core never runs as root, udisks2 hands it a writable
//! file descriptor after polkit authorized the user (ADR 0002).

use std::collections::HashMap;
use std::fs::File;
use std::os::fd::OwnedFd;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::access::{AccessError, DriveAccess, DriveTarget};
use crate::drive::Drive;

const SERVICE: &str = "org.freedesktop.UDisks2";
const ROOT: &str = "/org/freedesktop/UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const FILESYSTEM: &str = "org.freedesktop.UDisks2.Filesystem";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";

type Properties = HashMap<String, OwnedValue>;
type Interfaces = HashMap<String, Properties>;
type Objects = HashMap<OwnedObjectPath, Interfaces>;
type Options<'a> = HashMap<&'a str, Value<'a>>;

/// Opens, unmounts and ejects Drives through udisks2 over the system D-Bus.
#[derive(Default)]
pub struct UdisksDriveAccess;

impl UdisksDriveAccess {
    pub fn new() -> Self {
        Self
    }
}

fn unavailable(error: impl std::fmt::Display) -> AccessError {
    AccessError::Unavailable(error.to_string())
}

/// Whether a failed call means the user (or polkit) said no.
fn is_denied(error: &zbus::Error) -> bool {
    let text = error.to_string();
    text.contains("NotAuthorized")
        || text.contains("Not authorized")
        || text.contains("AuthenticationFailed")
}

fn objects(connection: &Connection) -> Result<Objects, AccessError> {
    let manager = zbus::blocking::fdo::ObjectManagerProxy::builder(connection)
        .destination(SERVICE)
        .map_err(unavailable)?
        .path(ROOT)
        .map_err(unavailable)?
        .build()
        .map_err(unavailable)?;

    Ok(manager
        .get_managed_objects()
        .map_err(unavailable)?
        .into_iter()
        .map(|(path, interfaces)| {
            let interfaces = interfaces
                .into_iter()
                .map(|(name, props)| (name.to_string(), props))
                .collect();
            (path, interfaces)
        })
        .collect())
}

fn proxy<'a>(
    connection: &'a Connection,
    path: &'a OwnedObjectPath,
    interface: &'static str,
) -> Result<Proxy<'a>, AccessError> {
    Proxy::new(connection, SERVICE, path.as_str(), interface).map_err(unavailable)
}

/// `Device` is a NUL-terminated byte array property.
fn device_of(props: &Properties) -> Option<String> {
    let value = props.get("Device")?;
    let bytes: Vec<u8> = value.try_clone().ok()?.try_into().ok()?;
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());

    String::from_utf8(bytes[..end].to_vec()).ok()
}

fn drive_path_of(props: &Properties) -> Option<OwnedObjectPath> {
    let value = props.get("Drive")?.try_clone().ok()?;

    OwnedObjectPath::try_from(value).ok()
}

/// The whole-disk block object of `drive` and the udisks2 Drive object behind it.
fn locate(
    objects: &Objects,
    drive: &Drive,
) -> Result<(OwnedObjectPath, OwnedObjectPath), AccessError> {
    objects
        .iter()
        .find_map(|(path, interfaces)| {
            let block = interfaces.get(BLOCK)?;
            (device_of(block)? == drive.device_path).then(|| (path.clone(), drive_path_of(block)))
        })
        .and_then(|(block, drive_path)| Some((block, drive_path?)))
        .ok_or_else(|| {
            AccessError::Unavailable(format!("{} is not known to udisks2", drive.device_path))
        })
}

impl DriveAccess for UdisksDriveAccess {
    // Polkit: both actions this module triggers (`filesystem-unmount-others`, only when another
    // user mounted the filesystem, and `open-device`) are `auth_admin_keep` for an active
    // session. A stick the user's own session mounted, the usual case, is unmounted without
    // any prompt, so the user sees one prompt, in `open`; at most two, never the same twice.
    fn unmount(&self, drive: &Drive) -> Result<(), AccessError> {
        let connection = Connection::system().map_err(unavailable)?;
        let objects = objects(&connection)?;
        let (_, drive_path) = locate(&objects, drive)?;

        // Every block of the Drive (the disk and its partitions) that holds a mounted filesystem.
        for (path, interfaces) in &objects {
            let on_drive = interfaces
                .get(BLOCK)
                .and_then(drive_path_of)
                .is_some_and(|p| p == drive_path);
            let mounted = interfaces
                .get(FILESYSTEM)
                .and_then(|fs| fs.get("MountPoints"))
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| Vec::<Vec<u8>>::try_from(v).ok())
                .is_some_and(|points| !points.is_empty());
            if !(on_drive && mounted) {
                continue;
            }
            let options: Options = HashMap::new();
            proxy(&connection, path, FILESYSTEM)?
                .call_method("Unmount", &(options,))
                .map_err(|e| {
                    if is_denied(&e) {
                        AccessError::Denied
                    } else {
                        AccessError::Unmount(e.to_string())
                    }
                })?;
        }

        Ok(())
    }

    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        let connection = Connection::system().map_err(unavailable)?;
        let (block, _) = locate(&objects(&connection)?, drive)?;
        let options: Options = HashMap::new();
        // Polkit asks the user to authorize here; the call returns once they answered.
        let reply = proxy(&connection, &block, BLOCK)?
            .call_method("OpenDevice", &("rw", options))
            .map_err(|e| {
                if is_denied(&e) {
                    AccessError::Denied
                } else {
                    AccessError::Open(e.to_string())
                }
            })?;
        let fd: zbus::zvariant::OwnedFd = reply
            .body()
            .deserialize()
            .map_err(|e| AccessError::Open(e.to_string()))?;

        Ok(Box::new(File::from(OwnedFd::from(fd))))
    }

    fn eject(&self, drive: &Drive) -> Result<(), AccessError> {
        let connection = Connection::system().map_err(unavailable)?;
        let objects = objects(&connection)?;
        let (block, drive_path) = locate(&objects, drive)?;
        let eject_error = |e: zbus::Error| AccessError::Eject(e.to_string());

        // Best effort: the kernel usually rereads the table when the descriptor closes, and
        // the Drive is about to be ejected anyway.
        let options: Options = HashMap::new();
        let _ = proxy(&connection, &block, BLOCK)?.call_method("Rescan", &(options,));

        let properties = objects.get(&drive_path).and_then(|i| i.get(DRIVE));
        let flag = |name: &str| {
            properties
                .and_then(|p| p.get(name))
                .and_then(|v| bool::try_from(v.try_clone().ok()?).ok())
                .unwrap_or(false)
        };
        let drive_proxy = proxy(&connection, &drive_path, DRIVE)?;
        let options: Options = HashMap::new();
        if flag("Ejectable") {
            drive_proxy
                .call_method("Eject", &(options,))
                .map_err(eject_error)?;
        } else if flag("CanPowerOff") {
            drive_proxy
                .call_method("PowerOff", &(options,))
                .map_err(eject_error)?;
        }

        Ok(())
    }
}
