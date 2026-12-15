//! Finds the whole disks the running system lives on, from `/proc/self/mountinfo`,
//! `/proc/swaps` and sysfs.
//!
//! A disk is the system's when losing it would take the running system down: it backs the root
//! filesystem, the boot partitions, the places Linux distributions keep the system and its
//! state (`/usr`, `/var`, `/etc`, `/opt`, `/srv`), the users' homes (`/home`), or active swap.
//! Any other mounted disk (a data disk under `/mnt`, a stick under `/run/media`) is not: it is
//! only an internal or external Drive, hidden or shown by the usual rules, and unmounted by the
//! Flash.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Mount points that are the system's themselves.
const SYSTEM_MOUNTS: [&str; 3] = ["/", "/home", "/efi"];
/// Mount points that are the system's, and everything mounted beneath them: a `/var/lib/docker`
/// partition holds system state just as `/var` does. (`/home` is not here: people mount their
/// sticks beneath it by hand.)
const SYSTEM_TREES: [&str; 6] = ["/boot", "/usr", "/var", "/etc", "/opt", "/srv"];

/// The kernel names (`sda`, `nvme0n1`) of the whole disks backing the system mounts and swap.
///
/// `dev_root` and `sys_root` are `/dev` and `/sys` (parameters so tests can fake them).
/// Partitions resolve to their disk; device-mapper, RAID and LUKS devices resolve to every
/// disk listed in their `slaves`.
pub fn system_disks(
    mountinfo: &str,
    swaps: &str,
    dev_root: &Path,
    sys_root: &Path,
) -> HashSet<String> {
    let mut disks = HashSet::new();

    let sources = system_mount_sources(mountinfo)
        .into_iter()
        .chain(swap_sources(swaps));
    for source in sources {
        let Some(relative) = source.strip_prefix("/dev/") else {
            continue;
        };
        let Ok(node) = fs::canonicalize(dev_root.join(relative)) else {
            continue;
        };
        let Some(name) = node.file_name() else {
            continue;
        };
        if let Ok(dir) = fs::canonicalize(sys_root.join("class/block").join(name)) {
            collect_disks(&dir, &mut disks, 0);
        }
    }

    disks
}

fn is_system_mount(mount_point: &str) -> bool {
    SYSTEM_MOUNTS.contains(&mount_point)
        || SYSTEM_TREES.iter().any(|tree| {
            mount_point == *tree
                || mount_point
                    .strip_prefix(tree)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
}

/// The devices of the active swap areas listed in `/proc/swaps`. A swap *file* sits on a
/// filesystem the mounts above already cover when it is a system one.
fn swap_sources(swaps: &str) -> Vec<String> {
    swaps
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| name.starts_with("/dev/"))
        .map(str::to_string)
        .collect()
}

/// The block device sources of the system mounts.
fn system_mount_sources(mountinfo: &str) -> Vec<String> {
    mountinfo
        .lines()
        .filter_map(|line| {
            let (head, tail) = line.split_once(" - ")?;
            let mount_point = head.split(' ').nth(4)?;
            let source = tail.split(' ').nth(1)?;

            is_system_mount(mount_point).then(|| source.to_string())
        })
        .collect()
}

fn collect_disks(dir: &Path, disks: &mut HashSet<String>, depth: u8) {
    // Stacked devices are shallow; the bound only guards against a symlink loop.
    if depth > 8 {
        return;
    }

    let disk_dir: PathBuf = if dir.join("partition").exists() {
        match dir.parent() {
            Some(parent) => parent.to_path_buf(),
            None => return,
        }
    } else {
        dir.to_path_buf()
    };

    let slaves: Vec<PathBuf> = fs::read_dir(disk_dir.join("slaves"))
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| fs::canonicalize(entry.path()).ok())
                .collect()
        })
        .unwrap_or_default();

    if slaves.is_empty() {
        if let Some(name) = disk_dir.file_name().and_then(|n| n.to_str()) {
            disks.insert(name.to_string());
        }
    }
    for slave in slaves {
        collect_disks(&slave, disks, depth + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// Builds a fake `/dev` and `/sys` where `sda` has `sda1` (`/boot/efi`) and `sda2`, and
    /// `dm-0` (the LUKS root) sits on `sda2`.
    fn fake_root() -> (tempfile_dir::Dir, PathBuf, PathBuf) {
        let base = tempfile_dir::Dir::new();
        let dev = base.path().join("dev");
        let sys = base.path().join("sys");
        let block = sys.join("devices/block");
        fs::create_dir_all(block.join("sda/sda1")).unwrap();
        fs::create_dir_all(block.join("sda/sda2")).unwrap();
        fs::create_dir_all(block.join("dm-0/slaves")).unwrap();
        fs::write(block.join("sda/sda1/partition"), "1").unwrap();
        fs::write(block.join("sda/sda2/partition"), "2").unwrap();
        symlink(block.join("sda/sda2"), block.join("dm-0/slaves/sda2")).unwrap();
        fs::create_dir_all(sys.join("class/block")).unwrap();
        for (name, target) in [
            ("sda", "sda"),
            ("sda1", "sda/sda1"),
            ("sda2", "sda/sda2"),
            ("dm-0", "dm-0"),
        ] {
            symlink(block.join(target), sys.join("class/block").join(name)).unwrap();
        }
        fs::create_dir_all(dev.join("mapper")).unwrap();
        for name in ["sda", "sda1", "sda2", "dm-0"] {
            fs::write(dev.join(name), "").unwrap();
        }
        symlink(dev.join("dm-0"), dev.join("mapper/root")).unwrap();

        (base, dev, sys)
    }

    mod tempfile_dir {
        use std::path::{Path, PathBuf};

        pub struct Dir(PathBuf);

        impl Dir {
            pub fn new() -> Self {
                static NEXT: std::sync::atomic::AtomicUsize =
                    std::sync::atomic::AtomicUsize::new(0);
                let path = std::env::temp_dir().join(format!(
                    "fluoro-sysdisk-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                ));
                std::fs::create_dir_all(&path).unwrap();
                Dir(path)
            }

            pub fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    #[test]
    fn a_partition_resolves_to_its_whole_disk() {
        let (_base, dev, sys) = fake_root();
        let mountinfo = "30 1 8:1 / /boot/efi rw - vfat /dev/sda1 rw\n";

        assert_eq!(
            system_disks(mountinfo, "", &dev, &sys),
            HashSet::from(["sda".to_string()])
        );
    }

    #[test]
    fn a_device_mapper_root_resolves_to_the_disks_under_it() {
        let (_base, dev, sys) = fake_root();
        let mountinfo = "29 1 254:0 / / rw - ext4 /dev/mapper/root rw\n";

        assert_eq!(
            system_disks(mountinfo, "", &dev, &sys),
            HashSet::from(["sda".to_string()])
        );
    }

    #[test]
    fn other_mounts_and_non_block_sources_are_ignored() {
        let (_base, dev, sys) = fake_root();
        let mountinfo = "31 1 8:2 / /mnt/data rw - ext4 /dev/sda2 rw\n\
                         32 1 0:5 / / rw - tmpfs tmpfs rw\n";

        assert!(system_disks(mountinfo, "", &dev, &sys).is_empty());
    }

    fn disks_of(mountinfo: &str, swaps: &str) -> HashSet<String> {
        let (_base, dev, sys) = fake_root();

        system_disks(mountinfo, swaps, &dev, &sys)
    }

    fn sda() -> HashSet<String> {
        HashSet::from(["sda".to_string()])
    }

    #[test]
    fn the_places_the_system_keeps_its_files_mark_their_disk() {
        for mount_point in [
            "/home",
            "/var",
            "/var/lib/docker",
            "/usr",
            "/usr/local",
            "/opt",
            "/srv",
            "/etc",
            "/boot",
            "/efi",
        ] {
            let mountinfo = format!("40 1 8:2 / {mount_point} rw - ext4 /dev/sda2 rw\n");

            assert_eq!(disks_of(&mountinfo, ""), sda(), "{mount_point}");
        }
    }

    #[test]
    fn user_mounts_do_not_mark_their_disk() {
        for mount_point in [
            "/mnt/data",
            "/media/me/STICK",
            "/run/media/me/STICK",
            "/home/me/stick",
            "/variety",
            "/usrlocal",
        ] {
            let mountinfo = format!("40 1 8:2 / {mount_point} rw - ext4 /dev/sda2 rw\n");

            assert!(disks_of(&mountinfo, "").is_empty(), "{mount_point}");
        }
    }

    #[test]
    fn active_swap_marks_its_disk_and_a_swap_file_does_not_by_itself() {
        let swaps = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n\
                     /dev/sda2                               partition\t8388604\t\t0\t\t-2\n\
                     /swapfile                               file\t\t2097148\t\t0\t\t-3\n";

        assert_eq!(disks_of("", swaps), sda());
        assert!(disks_of(
            "",
            "Filename Type Size Used Priority\n/swapfile file 1 0 -2\n"
        )
        .is_empty());
    }

    #[test]
    fn swap_on_a_device_mapper_volume_resolves_to_the_disks_under_it() {
        let swaps = "Filename Type Size Used Priority\n/dev/mapper/root partition 1 0 -2\n";

        assert_eq!(disks_of("", swaps), sda());
    }
}
