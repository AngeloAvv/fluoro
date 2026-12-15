//! Flash planning: a pure function from an Image and a Drive to what the engine will do.

use std::fmt;
use std::path::PathBuf;

use crate::drive::Drive;
use crate::image::{ImageInfo, ImageKind};

/// How a Flash puts an Image onto a Drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteMode {
    /// Copies the Image byte for byte.
    Raw,
    /// Partitions and formats the Drive, then copies the Image's files onto it.
    Extract,
}

/// The partition table the engine writes itself; `Raw` writes none (the Image brings its own).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionScheme {
    Mbr,
    Gpt,
}

/// What the user may change about an `Extract` Flash (the Advanced options). `Raw` ignores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashOptions {
    /// MBR boots on BIOS and UEFI; GPT on UEFI only.
    pub partition_scheme: PartitionScheme,
    /// The filesystem label to use instead of the Image's own; `None` keeps the Image's.
    pub volume_label: Option<String>,
}

impl Default for FlashOptions {
    fn default() -> Self {
        Self {
            partition_scheme: PartitionScheme::Mbr,
            volume_label: None,
        }
    }
}

/// The single partition an `Extract` Flash creates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionPlan {
    pub scheme: PartitionScheme,
    pub filesystem: Filesystem,
    /// Filesystem label: the one asked for, else the Image's.
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filesystem {
    Fat32,
}

/// What `Extract` does with the Windows install image (`sources/install.wim` or `.esd`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallImageAction {
    /// Fits FAT32: copied like any other file.
    Copy,
    /// A WIM over FAT32's file limit: split into `.swm` parts of at most `part_bytes`.
    SplitWim { part_bytes: u64 },
    /// An ESD over FAT32's file limit: converted to a WIM first, then split. The conversion
    /// works in the scratch directory and needs `scratch_bytes` of free space there.
    ConvertEsd { scratch_bytes: u64 },
}

/// The install image of a Windows installer and what `Extract` does with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallImagePlan {
    /// Path inside the Image, `/` separated (e.g. `sources/install.wim`).
    pub path: String,
    pub size_bytes: u64,
    pub action: InstallImageAction,
}

/// What a Flash will do, decided before the Drive is touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashPlan {
    pub write_mode: WriteMode,
    /// `None` for `Raw`.
    pub partitions: Option<PartitionPlan>,
    /// `None` for `Raw`, and for an `Extract` Image without an install image.
    pub install_image: Option<InstallImagePlan>,
    pub image_size_bytes: u64,
}

/// The FAT32 limits the plan works around, and where scratch files go. Tests lower the limits
/// to split small fixtures and point the scratch files at a directory they can inspect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashTuning {
    /// The biggest file FAT32 can hold.
    pub fat32_max_file_bytes: u64,
    /// The size a `.swm` part is cut at, below the file limit to leave room for its tables.
    pub wim_part_bytes: u64,
    /// Where temporary files go; `None` for the system's temporary directory.
    pub scratch_dir: Option<PathBuf>,
    /// Free space to assume in the scratch directory instead of asking the OS (for tests).
    pub scratch_free_bytes: Option<u64>,
    /// How much written data may wait unpushed in the OS before the Flash pushes it to the
    /// Drive; tests lower it to exercise the bound on small fixtures.
    pub push_every_bytes: u64,
}

impl Default for FlashTuning {
    fn default() -> Self {
        Self {
            fat32_max_file_bytes: 4_294_967_295,
            wim_part_bytes: 3_800 * 1024 * 1024,
            scratch_dir: None,
            scratch_free_bytes: None,
            push_every_bytes: super::PUSH_EVERY_BYTES,
        }
    }
}

/// Room kept free on top of a scratch estimate (file system overhead, wimlib's tables).
pub const SCRATCH_SLACK_BYTES: u64 = 64 * 1024 * 1024;

/// What converting an ESD of `esd_bytes` to a WIM is expected to need: a copy of the ESD (wimlib
/// reads a file, not the Image), and the WIM, which is about half as big again (LZX against
/// the ESD's solid LZMS).
pub fn convert_esd_scratch_bytes(esd_bytes: u64) -> u64 {
    esd_bytes
        .saturating_add(converted_wim_bytes(esd_bytes))
        .saturating_add(SCRATCH_SLACK_BYTES)
}

/// The expected size of an ESD of `esd_bytes` once it is a WIM.
fn converted_wim_bytes(esd_bytes: u64) -> u64 {
    esd_bytes.saturating_add(esd_bytes / 2)
}

/// The partition starts 1 MiB in (the usual alignment) and the filesystem needs room for its
/// tables: a Drive must hold the Image's files plus this.
pub const EXTRACT_OVERHEAD_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    /// The Drive is the one the OS runs from.
    SystemDrive,
    /// The Image does not fit on the Drive.
    DriveTooSmall,
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::SystemDrive => write!(f, "the Drive is the system disk"),
            PlanError::DriveTooSmall => write!(f, "the Image does not fit on the Drive"),
        }
    }
}

impl std::error::Error for PlanError {}

/// Decides the Write Mode and the partition plan for flashing `image` onto `drive`.
pub fn plan_flash(image: &ImageInfo, drive: &Drive) -> Result<FlashPlan, PlanError> {
    plan_flash_tuned(image, drive, &FlashTuning::default())
}

/// [`plan_flash`] with other FAT32 limits.
pub fn plan_flash_tuned(
    image: &ImageInfo,
    drive: &Drive,
    tuning: &FlashTuning,
) -> Result<FlashPlan, PlanError> {
    plan_flash_with(image, drive, tuning, &FlashOptions::default())
}

/// [`plan_flash_tuned`] with the user's Advanced options.
pub fn plan_flash_with(
    image: &ImageInfo,
    drive: &Drive,
    tuning: &FlashTuning,
    options: &FlashOptions,
) -> Result<FlashPlan, PlanError> {
    if drive.system {
        return Err(PlanError::SystemDrive);
    }
    let (write_mode, partitions, install_image) = match image.kind {
        // A compressed Image is only ever copied as it is.
        _ if image.compression.is_some() => (WriteMode::Raw, None, None),
        ImageKind::WindowsInstaller => (
            WriteMode::Extract,
            Some(PartitionPlan {
                scheme: options.partition_scheme,
                filesystem: Filesystem::Fat32,
                label: Some(fat_label(
                    options
                        .volume_label
                        .as_deref()
                        .or(image.volume_label.as_deref()),
                )),
            }),
            image
                .install_image
                .as_ref()
                .map(|install| InstallImagePlan {
                    path: install.path.clone(),
                    size_bytes: install.size_bytes,
                    action: install_image_action(&install.path, install.size_bytes, tuning),
                }),
        ),
        ImageKind::HybridLinux | ImageKind::Unknown => (WriteMode::Raw, None, None),
    };
    // A converted ESD grows on the Drive: the Image holds the ESD, the Drive the bigger WIM.
    let growth = match install_image.as_ref() {
        Some(InstallImagePlan {
            size_bytes,
            action: InstallImageAction::ConvertEsd { .. },
            ..
        }) => converted_wim_bytes(*size_bytes) - size_bytes,
        _ => 0,
    };
    let required = match write_mode {
        WriteMode::Raw => image.size_bytes,
        WriteMode::Extract => image
            .size_bytes
            .saturating_add(EXTRACT_OVERHEAD_BYTES)
            .saturating_add(growth),
    };
    if required > drive.size_bytes {
        return Err(PlanError::DriveTooSmall);
    }

    Ok(FlashPlan {
        write_mode,
        partitions,
        install_image,
        image_size_bytes: image.size_bytes,
    })
}

fn install_image_action(path: &str, size: u64, tuning: &FlashTuning) -> InstallImageAction {
    if size <= tuning.fat32_max_file_bytes {
        InstallImageAction::Copy
    } else if path.to_ascii_lowercase().ends_with(".esd") {
        InstallImageAction::ConvertEsd {
            scratch_bytes: convert_esd_scratch_bytes(size),
        }
    } else {
        InstallImageAction::SplitWim {
            part_bytes: tuning.wim_part_bytes,
        }
    }
}

/// The Image's label as a FAT volume label: at most 11 upper case characters, none that FAT
/// forbids. An Image without a label gets a plain one.
fn fat_label(label: Option<&str>) -> String {
    let cleaned: String = label
        .unwrap_or("")
        .chars()
        .map(|c| match c {
            '"' | '*' | '+' | ',' | '.' | '/' | ':' | ';' | '<' | '=' | '>' | '?' | '[' | '\\'
            | ']' | '|' => '_',
            c if c.is_ascii() && !c.is_ascii_control() => c.to_ascii_uppercase(),
            _ => '_',
        })
        .take(11)
        .collect();
    let cleaned = cleaned.trim_end().to_string();
    if cleaned.is_empty() {
        "WINDOWS".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(kind: ImageKind, size: u64) -> ImageInfo {
        ImageInfo {
            kind,
            size_bytes: size,
            compression: None,
            size_is_exact: true,
            volume_label: Some("LABEL".into()),
            install_image: None,
        }
    }

    fn drive(size: u64, system: bool) -> Drive {
        Drive {
            id: "d".into(),
            name: "d".into(),
            size_bytes: size,
            device_path: "/dev/sdb".into(),
            removable: true,
            usb: true,
            system,
        }
    }

    #[test]
    fn plans_follow_the_defaults() {
        let fat32 = Some(PartitionPlan {
            scheme: PartitionScheme::Mbr,
            filesystem: Filesystem::Fat32,
            label: Some("LABEL".into()),
        });
        let table = [
            (ImageKind::HybridLinux, WriteMode::Raw, None),
            (ImageKind::Unknown, WriteMode::Raw, None),
            (ImageKind::WindowsInstaller, WriteMode::Extract, fat32),
        ];
        for (kind, mode, partitions) in table {
            let plan = plan_flash(&image(kind, 100), &drive(1 << 30, false)).unwrap();
            assert_eq!(plan.write_mode, mode, "{kind:?}");
            assert_eq!(plan.partitions, partitions, "{kind:?}");
            assert_eq!(plan.image_size_bytes, 100);
        }
    }

    #[test]
    fn the_options_choose_the_scheme_and_the_label() {
        let windows = image(ImageKind::WindowsInstaller, 100);
        let table = [
            (PartitionScheme::Mbr, None, "LABEL"),
            (PartitionScheme::Gpt, None, "LABEL"),
            (PartitionScheme::Gpt, Some("my stick"), "MY STICK"),
            (PartitionScheme::Mbr, Some("a:b"), "A_B"),
            (PartitionScheme::Mbr, Some("  "), "WINDOWS"),
        ];
        for (scheme, label, expected) in table {
            let options = FlashOptions {
                partition_scheme: scheme,
                volume_label: label.map(str::to_string),
            };
            let plan = plan_flash_with(
                &windows,
                &drive(1 << 30, false),
                &FlashTuning::default(),
                &options,
            )
            .unwrap();
            let partitions = plan.partitions.unwrap();
            assert_eq!(partitions.scheme, scheme);
            assert_eq!(partitions.label.as_deref(), Some(expected), "{label:?}");
        }
    }

    #[test]
    fn a_raw_flash_ignores_the_options() {
        let options = FlashOptions {
            partition_scheme: PartitionScheme::Gpt,
            volume_label: Some("X".into()),
        };

        let plan = plan_flash_with(
            &image(ImageKind::HybridLinux, 100),
            &drive(1 << 30, false),
            &FlashTuning::default(),
            &options,
        )
        .unwrap();

        assert_eq!(plan.partitions, None);
    }

    #[test]
    fn the_label_becomes_a_valid_fat_label() {
        let table = [
            (Some("CCCOMA_X64FRE_EN-US_DV9"), "CCCOMA_X64F"),
            (Some("win 11"), "WIN 11"),
            (Some("a.b:c"), "A_B_C"),
            (Some("Wïn"), "W_N"),
            (Some("   "), "WINDOWS"),
            (None, "WINDOWS"),
        ];
        for (label, expected) in table {
            let mut windows = image(ImageKind::WindowsInstaller, 100);
            windows.volume_label = label.map(str::to_string);
            let plan = plan_flash(&windows, &drive(1 << 30, false)).unwrap();
            assert_eq!(
                plan.partitions.unwrap().label.as_deref(),
                Some(expected),
                "{label:?}"
            );
        }
    }

    #[test]
    fn the_install_image_is_copied_split_or_converted_by_size_and_format() {
        let gib = 1u64 << 30;
        let table = [
            ("sources/install.wim", 3 * gib, InstallImageAction::Copy),
            ("sources/install.esd", 3 * gib, InstallImageAction::Copy),
            (
                "sources/install.wim",
                5 * gib,
                InstallImageAction::SplitWim {
                    part_bytes: 3_800 * 1024 * 1024,
                },
            ),
            (
                "sources/install.esd",
                5 * gib,
                InstallImageAction::ConvertEsd {
                    scratch_bytes: 5 * gib + 5 * gib + 5 * gib / 2 + SCRATCH_SLACK_BYTES,
                },
            ),
        ];
        for (path, size, action) in table {
            let mut windows = image(ImageKind::WindowsInstaller, size + 1000);
            windows.install_image = Some(crate::image::InstallImage {
                path: path.into(),
                size_bytes: size,
            });
            let plan = plan_flash(&windows, &drive(8 * gib, false)).unwrap();
            let install = plan.install_image.unwrap();
            assert_eq!(install.path, path);
            assert_eq!(install.action, action, "{path} {size}");
        }
    }

    #[test]
    fn a_converted_esd_needs_scratch_space_for_its_copy_and_its_wim() {
        let esd = 6_000_000_000u64;

        // The copy of the ESD, the WIM (half as big again) and some slack.
        assert_eq!(
            convert_esd_scratch_bytes(esd),
            esd + esd + esd / 2 + SCRATCH_SLACK_BYTES
        );
    }

    #[test]
    fn the_drive_must_hold_the_wim_an_esd_becomes() {
        let esd = 6_000_000_000u64;
        let mut windows = image(ImageKind::WindowsInstaller, esd + 1000);
        windows.install_image = Some(crate::image::InstallImage {
            path: "sources/install.esd".into(),
            size_bytes: esd,
        });
        let fits_as_image = esd + 1000 + EXTRACT_OVERHEAD_BYTES;

        assert_eq!(
            plan_flash(&windows, &drive(fits_as_image, false)).map(|_| ()),
            Err(PlanError::DriveTooSmall)
        );
        assert!(plan_flash(&windows, &drive(fits_as_image + esd / 2, false)).is_ok());
    }

    #[test]
    fn an_extract_needs_room_for_the_filesystem_tables_too() {
        let windows = image(ImageKind::WindowsInstaller, 1000);

        assert_eq!(
            plan_flash(&windows, &drive(1000 + EXTRACT_OVERHEAD_BYTES - 1, false)).map(|_| ()),
            Err(PlanError::DriveTooSmall)
        );
        assert!(plan_flash(&windows, &drive(1000 + EXTRACT_OVERHEAD_BYTES, false)).is_ok());
    }

    #[test]
    fn refusals() {
        let table = [
            (100, 1000, true, Err(PlanError::SystemDrive)),
            (1001, 1000, false, Err(PlanError::DriveTooSmall)),
            (1000, 1000, false, Ok(())),
            // The system disk wins over every other reason.
            (1001, 1000, true, Err(PlanError::SystemDrive)),
        ];
        for (size, capacity, system, expected) in table {
            let result = plan_flash(
                &image(ImageKind::HybridLinux, size),
                &drive(capacity, system),
            )
            .map(|_| ());
            assert_eq!(result, expected, "{size}/{capacity}/{system}");
        }
    }

    #[test]
    fn a_compressed_image_is_always_raw() {
        let mut compressed = image(ImageKind::WindowsInstaller, 1_000);
        compressed.compression = Some(crate::Compression::Xz);

        let plan = plan_flash(&compressed, &drive(2_000, false)).unwrap();

        assert_eq!(plan.write_mode, WriteMode::Raw);
        assert_eq!(plan.partitions, None);
        assert_eq!(plan.install_image, None);
    }
}
