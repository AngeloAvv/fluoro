//! Drive enumeration through udisks2 over the system D-Bus.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use futures_lite::StreamExt;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};

use super::system_disk::system_disks;
use crate::drive::{Drive, DriveEnumerator, DriveError, DriveWatch};

const SERVICE: &str = "org.freedesktop.UDisks2";
const ROOT: &str = "/org/freedesktop/UDisks2";
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";
const PARTITION: &str = "org.freedesktop.UDisks2.Partition";

const SETTLE: Duration = Duration::from_millis(300);

enum Event {
    Message(Option<zbus::Result<zbus::Message>>),
    Settled,
    Stop,
}

type Properties = HashMap<String, OwnedValue>;
type Interfaces = HashMap<String, Properties>;
type ManagedObjects = HashMap<OwnedObjectPath, Interfaces>;

/// Lists Drives through udisks2 and follows hotplug through its `ObjectManager` signals.
#[derive(Default)]
pub struct UdisksDriveEnumerator;

impl UdisksDriveEnumerator {
    pub fn new() -> Self {
        Self
    }
}

fn unavailable(error: impl std::fmt::Display) -> DriveError {
    DriveError::Unavailable(error.to_string())
}

impl DriveEnumerator for UdisksDriveEnumerator {
    fn list(&self) -> Result<Vec<Drive>, DriveError> {
        let connection = zbus::blocking::Connection::system().map_err(unavailable)?;
        let manager = zbus::blocking::fdo::ObjectManagerProxy::builder(&connection)
            .destination(SERVICE)
            .map_err(unavailable)?
            .path(ROOT)
            .map_err(unavailable)?
            .build()
            .map_err(unavailable)?;
        let objects: ManagedObjects = manager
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
            .collect();
        // Fail closed: without them no Drive could be told apart from the system's.
        let mountinfo = fs::read_to_string("/proc/self/mountinfo")
            .map_err(|e| unavailable(format!("cannot read the mounts: {e}")))?;
        let swaps = fs::read_to_string("/proc/swaps")
            .map_err(|e| unavailable(format!("cannot read the swap areas: {e}")))?;
        let system = system_disks(&mountinfo, &swaps, Path::new("/dev"), Path::new("/sys"));

        Ok(drives_from_objects(&objects, &system))
    }

    fn watch(&self, on_change: Box<dyn Fn() + Send + Sync>) -> Result<DriveWatch, DriveError> {
        let connection = async_io::block_on(zbus::Connection::system()).map_err(unavailable)?;
        let (stop_tx, stop_rx) = async_channel::bounded::<()>(1);
        let on_change: Arc<dyn Fn() + Send + Sync> = Arc::from(on_change);

        // Subscribe before returning so no plug event can slip between `watch` and `list`.
        let stream = async_io::block_on(async {
            let rule = zbus::MatchRule::builder()
                .msg_type(zbus::message::Type::Signal)
                .sender(SERVICE)
                .map_err(unavailable)?
                .path_namespace(ROOT)
                .map_err(unavailable)?
                .build();
            zbus::MessageStream::for_match_rule(rule, &connection, None)
                .await
                .map_err(unavailable)
        })?;

        thread::Builder::new()
            .name("fluoro-drive-watch".into())
            .spawn(move || {
                let mut stream = stream;
                let _connection = connection;
                async_io::block_on(async {
                    // One plug triggers a burst of signals while udisks probes the device:
                    // report once the bus has been quiet for `SETTLE`.
                    let mut pending = false;
                    loop {
                        let event = futures_lite::future::or(
                            futures_lite::future::or(
                                async { Event::Message(stream.next().await) },
                                async {
                                    let _ = stop_rx.recv().await;
                                    Event::Stop
                                },
                            ),
                            async {
                                if pending {
                                    async_io::Timer::after(SETTLE).await;
                                    Event::Settled
                                } else {
                                    futures_lite::future::pending().await
                                }
                            },
                        )
                        .await;
                        match event {
                            Event::Message(Some(Ok(message))) if is_relevant(&message) => {
                                pending = true
                            }
                            Event::Message(Some(_)) => {}
                            Event::Message(None) | Event::Stop => break,
                            Event::Settled => {
                                pending = false;
                                on_change();
                            }
                        }
                    }
                });
            })
            .map_err(unavailable)?;

        Ok(DriveWatch::new(StopOnDrop(stop_tx)))
    }
}

struct StopOnDrop(async_channel::Sender<()>);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        let _ = self.0.try_send(());
        self.0.close();
    }
}

/// Drive plugged or removed, or a block device whose properties (size on media insertion)
/// changed.
fn is_relevant(message: &zbus::Message) -> bool {
    let header = message.header();
    match header.member().map(|m| m.as_str()) {
        Some("InterfacesAdded") | Some("InterfacesRemoved") => true,
        Some("PropertiesChanged") => message
            .body()
            .deserialize::<(String, Properties, Vec<String>)>()
            .map(|(interface, _, _)| interface == BLOCK || interface == DRIVE)
            .unwrap_or(false),
        _ => false,
    }
}

/// Turns udisks2's managed objects into Drives: whole-disk block devices that belong to a
/// real Drive object (not partitions, loop devices, or empty card readers).
fn drives_from_objects(objects: &ManagedObjects, system: &HashSet<String>) -> Vec<Drive> {
    let mut drives: Vec<Drive> = objects
        .values()
        .filter_map(|interfaces| {
            let block = interfaces.get(BLOCK)?;
            if interfaces.contains_key(PARTITION) {
                return None;
            }
            let drive_path = path_prop(block, "Drive").filter(|p| p != "/")?;
            let drive = objects
                .iter()
                .find(|(path, _)| path.as_str() == drive_path)
                .and_then(|(_, interfaces)| interfaces.get(DRIVE))?;
            if bool_prop(drive, "Optical") {
                return None;
            }
            let size_bytes = u64_prop(block, "Size");
            if size_bytes == 0 {
                return None;
            }
            let device_path = bytes_prop(block, "Device")?;
            let kernel_name = device_path.rsplit('/').next().unwrap_or(&device_path);
            let name = [str_prop(drive, "Vendor"), str_prop(drive, "Model")]
                .iter()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" ");

            Some(Drive {
                id: non_empty(str_prop(drive, "Id")).unwrap_or_else(|| device_path.clone()),
                name: if name.is_empty() {
                    kernel_name.to_string()
                } else {
                    name
                },
                size_bytes,
                removable: bool_prop(drive, "Removable") || bool_prop(drive, "MediaRemovable"),
                usb: str_prop(drive, "ConnectionBus") == "usb",
                system: system.contains(kernel_name),
                device_path,
            })
        })
        .collect();
    drives.sort_by(|a, b| a.device_path.cmp(&b.device_path));

    drives
}

fn non_empty(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

fn str_prop(props: &Properties, key: &str) -> String {
    props
        .get(key)
        .and_then(|v| <&str>::try_from(&**v).ok())
        .unwrap_or_default()
        .to_string()
}

fn bool_prop(props: &Properties, key: &str) -> bool {
    props
        .get(key)
        .and_then(|v| bool::try_from(&**v).ok())
        .unwrap_or(false)
}

fn u64_prop(props: &Properties, key: &str) -> u64 {
    props
        .get(key)
        .and_then(|v| u64::try_from(&**v).ok())
        .unwrap_or(0)
}

fn path_prop(props: &Properties, key: &str) -> Option<String> {
    props
        .get(key)
        .and_then(|v| zbus::zvariant::ObjectPath::try_from(&**v).ok())
        .map(|p| p.as_str().to_string())
}

/// A NUL-terminated byte array property (`ay`) as a string.
fn bytes_prop(props: &Properties, key: &str) -> Option<String> {
    let value = props.get(key)?.try_clone().ok()?;
    let bytes = Vec::<u8>::try_from(value).ok()?;
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());

    String::from_utf8(bytes[..end].to_vec()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zbus::zvariant::{ObjectPath, Value};

    fn value(v: impl Into<Value<'static>>) -> OwnedValue {
        OwnedValue::try_from(v.into()).unwrap()
    }

    fn path(p: &'static str) -> OwnedObjectPath {
        ObjectPath::try_from(p).unwrap().into()
    }

    fn block(device: &str, size: u64, drive: &'static str) -> Interfaces {
        let mut device_bytes = device.as_bytes().to_vec();
        device_bytes.push(0);
        Interfaces::from([(
            BLOCK.to_string(),
            Properties::from([
                ("Device".into(), value(device_bytes)),
                ("Size".into(), value(size)),
                ("Drive".into(), value(ObjectPath::try_from(drive).unwrap())),
            ]),
        )])
    }

    fn drive(vendor: &str, model: &str, bus: &str, removable: bool) -> Interfaces {
        Interfaces::from([(
            DRIVE.to_string(),
            Properties::from([
                ("Id".into(), value(format!("{vendor}-{model}"))),
                ("Vendor".into(), value(vendor.to_string())),
                ("Model".into(), value(model.to_string())),
                ("ConnectionBus".into(), value(bus.to_string())),
                ("Removable".into(), value(removable)),
                ("Optical".into(), value(false)),
            ]),
        )])
    }

    fn objects() -> ManagedObjects {
        let mut sda1 = block(
            "/dev/sda1",
            500_000_000,
            "/org/freedesktop/UDisks2/drives/ssd",
        );
        sda1.insert(PARTITION.to_string(), Properties::new());
        ManagedObjects::from([
            (
                path("/org/freedesktop/UDisks2/drives/ssd"),
                drive("ACME", "Fast SSD ", "ata", false),
            ),
            (
                path("/org/freedesktop/UDisks2/block_devices/sda"),
                block(
                    "/dev/sda",
                    512_000_000_000,
                    "/org/freedesktop/UDisks2/drives/ssd",
                ),
            ),
            (path("/org/freedesktop/UDisks2/block_devices/sda1"), sda1),
            (
                path("/org/freedesktop/UDisks2/drives/stick"),
                drive("Kingston", "DataTraveler", "usb", true),
            ),
            (
                path("/org/freedesktop/UDisks2/block_devices/sdb"),
                block(
                    "/dev/sdb",
                    16_000_000_000,
                    "/org/freedesktop/UDisks2/drives/stick",
                ),
            ),
            (
                path("/org/freedesktop/UDisks2/drives/reader"),
                drive("Generic", "Card Reader", "usb", true),
            ),
            (
                path("/org/freedesktop/UDisks2/block_devices/sdc"),
                block("/dev/sdc", 0, "/org/freedesktop/UDisks2/drives/reader"),
            ),
            (
                path("/org/freedesktop/UDisks2/block_devices/loop0"),
                block("/dev/loop0", 1_000_000, "/"),
            ),
        ])
    }

    #[test]
    fn keeps_whole_disks_of_real_drives_and_flags_the_system_disk() {
        let system = HashSet::from(["sda".to_string()]);

        let drives = drives_from_objects(&objects(), &system);

        assert_eq!(
            drives,
            vec![
                Drive {
                    id: "ACME-Fast SSD ".into(),
                    name: "ACME Fast SSD".into(),
                    size_bytes: 512_000_000_000,
                    device_path: "/dev/sda".into(),
                    removable: false,
                    usb: false,
                    system: true,
                },
                Drive {
                    id: "Kingston-DataTraveler".into(),
                    name: "Kingston DataTraveler".into(),
                    size_bytes: 16_000_000_000,
                    device_path: "/dev/sdb".into(),
                    removable: true,
                    usb: true,
                    system: false,
                },
            ]
        );
    }

    /// Needs a running udisks2; run with `cargo test -- --ignored` on a Linux desktop.
    #[test]
    #[ignore]
    fn lists_real_drives_from_the_system_bus() {
        let drives = UdisksDriveEnumerator::new().list().unwrap();

        assert!(drives.iter().all(|d| d.size_bytes > 0));
    }
}
