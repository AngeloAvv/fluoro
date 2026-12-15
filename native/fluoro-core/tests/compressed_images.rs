//! Seam A: compressed Images through the core's public API, onto a file-backed Drive.

mod common;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::{
    inspect_image, start_flash, Compression, Drive, FakeDriveEnumerator, FileDriveAccess,
    FlashEvent, FlashRequest, ImageKind, InspectError,
};

fn xz(data: &[u8]) -> Vec<u8> {
    let mut encoder = liblzma::write::XzEncoder::new(Vec::new(), 1);
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn zstd(data: &[u8]) -> Vec<u8> {
    ruzstd::encoding::compress_to_vec(data, ruzstd::encoding::CompressionLevel::Fastest)
}

fn bzip2(data: &[u8]) -> Vec<u8> {
    let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

type Encoder = fn(&[u8]) -> Vec<u8>;

const FORMATS: [(&str, Compression, Encoder); 4] = [
    ("xz", Compression::Xz, xz),
    ("gz", Compression::Gzip, gzip),
    ("zst", Compression::Zstd, zstd),
    ("bz2", Compression::Bzip2, bzip2),
];

fn drive_on(path: &Path) -> Drive {
    Drive {
        id: "stick".into(),
        name: "Stick".into(),
        size_bytes: 1 << 30,
        device_path: path.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system: false,
    }
}

fn flash(image: &Path, device: &Path) -> Vec<FlashEvent> {
    flash_on(image, device, 1 << 30)
}

fn flash_on(image: &Path, device: &Path, drive_bytes: u64) -> Vec<FlashEvent> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let handle = start_flash(
        FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify: true,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(FakeDriveEnumerator::new(vec![Drive {
            size_bytes: drive_bytes,
            ..drive_on(device)
        }])),
        Arc::new(FileDriveAccess::new()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    );
    handle.join();
    let events = events.lock().unwrap().clone();
    events
}

/// Several megabytes that do not compress to nothing, so multi-chunk copies are exercised.
fn big_hybrid() -> Vec<u8> {
    let mut bytes = linux_hybrid_iso();
    let mut seed = 0x1234_5678_u32;
    bytes.extend((0..5 * 1024 * 1024).map(|_| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    }));
    bytes
}

#[test]
fn every_format_is_inspected_as_a_raw_only_image() {
    let dir = temp_dir("compressed-inspect");
    let iso = linux_hybrid_iso();
    for (ext, format, encode) in FORMATS {
        let path = write_fixture(&dir, &format!("linux.iso.{ext}"), &encode(&iso));

        let info = inspect_image(&path).unwrap();

        assert_eq!(info.compression, Some(format), "{ext}");
        assert_eq!(info.kind, ImageKind::HybridLinux, "{ext}");
        assert!(info.install_image.is_none(), "{ext}");
    }
}

#[test]
fn a_compressed_windows_installer_is_not_treated_as_one() {
    let dir = temp_dir("compressed-windows");
    let path = write_fixture(&dir, "win.iso.xz", &xz(&windows_iso()));

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.compression, Some(Compression::Xz));
    assert_ne!(info.kind, ImageKind::WindowsInstaller);
    assert!(info.install_image.is_none());
}

#[test]
fn a_compressed_image_without_partition_table_is_unknown() {
    let dir = temp_dir("compressed-unknown");
    let path = write_fixture(&dir, "blob.img.gz", &gzip(&plain_iso()));

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::Unknown);
    assert_eq!(info.compression, Some(Compression::Gzip));
}

#[test]
fn the_uncompressed_size_is_reported_when_the_container_records_it() {
    let dir = temp_dir("compressed-size");
    let iso = linux_hybrid_iso();
    let expectations = [("xz", true), ("gz", true), ("bz2", false)];
    for (ext, exact) in expectations {
        let (_, _, encode) = FORMATS.iter().find(|f| f.0 == ext).unwrap();
        let compressed = encode(&iso);
        let path = write_fixture(&dir, &format!("a.{ext}"), &compressed);

        let info = inspect_image(&path).unwrap();

        assert_eq!(info.size_is_exact, exact, "{ext}");
        let expected = if exact { iso.len() } else { compressed.len() };
        assert_eq!(info.size_bytes, expected as u64, "{ext}");
    }
}

#[test]
fn concatenated_xz_streams_add_up() {
    let dir = temp_dir("compressed-xz-multi");
    let iso = linux_hybrid_iso();
    let mut bytes = xz(&iso);
    bytes.extend([0u8; 4]); // stream padding
    bytes.extend(xz(&[7u8; 5000]));
    let path = write_fixture(&dir, "multi.img.xz", &bytes);

    let info = inspect_image(&path).unwrap();
    assert!(info.size_is_exact);
    assert_eq!(info.size_bytes, (iso.len() + 5000) as u64);

    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    assert_eq!(flash(&path, &device).last(), Some(&FlashEvent::Succeeded));
    let mut expected = iso;
    expected.extend([7u8; 5000]);
    assert_eq!(fs::read(&device).unwrap(), expected);
}

#[test]
fn every_format_is_flashed_byte_for_byte() {
    let dir = temp_dir("compressed-flash");
    let bytes = big_hybrid();
    for (ext, _, encode) in FORMATS {
        let image = write_fixture(&dir, &format!("big.iso.{ext}"), &encode(&bytes));
        let device = dir.join(format!("drive-{ext}.img"));
        fs::write(&device, b"").unwrap();

        let events = flash(&image, &device);

        assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{ext}");
        assert!(
            events.contains(&FlashEvent::PhaseStarted(
                fluoro_core::FlashPhase::Verifying
            )),
            "{ext}: the decompressed Image is verified"
        );
        assert_eq!(fs::read(&device).unwrap(), bytes, "{ext}");
    }
}

#[test]
fn progress_counts_decompressed_bytes_when_the_size_is_known_and_file_bytes_otherwise() {
    let dir = temp_dir("compressed-progress");
    let bytes = big_hybrid();
    for (ext, _, encode) in FORMATS {
        let compressed = encode(&bytes);
        let image = write_fixture(&dir, &format!("big.iso.{ext}"), &compressed);
        let device = dir.join(format!("drive-{ext}.img"));
        fs::write(&device, b"").unwrap();
        let info = inspect_image(&image).unwrap();

        let events = flash(&image, &device);

        let progress: Vec<(u64, u64)> = events
            .iter()
            .filter_map(|e| match e {
                FlashEvent::Progress {
                    phase: fluoro_core::FlashPhase::Writing,
                    bytes_done,
                    bytes_total,
                    ..
                } if *bytes_total > 0 => Some((*bytes_done, *bytes_total)),
                _ => None,
            })
            .collect();
        let expected_total = if info.size_is_exact {
            bytes.len() as u64
        } else {
            compressed.len() as u64
        };
        assert_eq!(
            progress.last(),
            Some(&(expected_total, expected_total)),
            "{ext}"
        );
        assert!(
            progress.windows(2).all(|w| w[0].0 <= w[1].0),
            "{ext}: progress never goes back"
        );
        assert!(progress.iter().all(|(done, total)| done <= total), "{ext}");
    }
}

#[test]
fn a_truncated_compressed_image_fails_instead_of_succeeding() {
    let dir = temp_dir("compressed-truncated");
    let compressed = xz(&big_hybrid());
    let image = write_fixture(&dir, "cut.iso.xz", &compressed[..compressed.len() / 2]);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let events = flash(&image, &device);

    assert!(matches!(events.last(), Some(FlashEvent::Failed(_))));
}

#[test]
fn a_corrupt_compressed_file_is_unreadable_not_unknown() {
    let dir = temp_dir("compressed-corrupt");
    let mut bytes = vec![0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 3];
    bytes.extend([0xFF; 64]);
    let path = write_fixture(&dir, "bad.img.gz", &bytes);

    assert!(matches!(
        inspect_image(&path),
        Err(InspectError::Unreadable(_))
    ));
}

#[test]
fn a_plain_file_named_like_an_archive_is_not_decompressed() {
    let dir = temp_dir("compressed-plain");
    let iso = linux_hybrid_iso();
    let path = write_fixture(&dir, "linux.iso.xz", &iso);

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.compression, None);
    assert_eq!(info.kind, ImageKind::HybridLinux);
}

/// A zstd frame header that records its content size, as the `zstd` command line does.
fn zstd_frame_with_content_size(payload: &[u8]) -> Vec<u8> {
    let mut frame = vec![0x28, 0xB5, 0x2F, 0xFD];
    // Single segment, 4-byte content size; one raw last block.
    frame.push(0b1010_0000);
    frame.extend((payload.len() as u32).to_le_bytes());
    let header = ((payload.len() as u32) << 3) | 0b001; // last block, raw
    frame.extend(&header.to_le_bytes()[..3]);
    frame.extend(payload);
    frame
}

#[test]
fn a_zstd_frame_recording_its_size_gives_the_exact_size() {
    let dir = temp_dir("compressed-zstd-size");
    let iso = linux_hybrid_iso();
    let path = write_fixture(&dir, "linux.iso.zst", &zstd_frame_with_content_size(&iso));

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.compression, Some(Compression::Zstd));
    assert!(info.size_is_exact);
    assert_eq!(info.size_bytes, iso.len() as u64);
    assert_eq!(info.kind, ImageKind::HybridLinux);
}

#[test]
fn concatenated_zstd_and_bzip2_streams_are_flashed_whole() {
    let dir = temp_dir("compressed-multi");
    let first = linux_hybrid_iso();
    let second = vec![9u8; 3000];
    let mut expected = first.clone();
    expected.extend(&second);
    for (ext, encode) in [("zst", zstd as Encoder), ("bz2", bzip2 as Encoder)] {
        let mut bytes = encode(&first);
        bytes.extend(encode(&second));
        let image = write_fixture(&dir, &format!("multi.img.{ext}"), &bytes);
        let device = dir.join(format!("drive-{ext}.img"));
        fs::write(&device, b"").unwrap();

        let events = flash(&image, &device);

        assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{ext}");
        assert_eq!(fs::read(&device).unwrap(), expected, "{ext}");
    }
}

/// Story 34: the size of a bzip2 Image is only known once it is decompressed, so the pre-check
/// can only compare the file; a Drive that holds the file but not the Image must be told "too
/// small" while writing, before a byte goes past its end, not fail as a mysterious write error.
#[test]
fn an_unknown_size_image_that_outgrows_the_drive_ends_as_drive_too_small() {
    let dir = temp_dir("unknown-size-outgrows");
    let mut bytes = linux_hybrid_iso();
    bytes.resize(8 * 1024 * 1024, 0);
    let image = write_fixture(&dir, "big.img.bz2", &bzip2(&bytes));
    let info = inspect_image(&image).unwrap();
    assert!(!info.size_is_exact);
    assert!(info.size_bytes < 1024 * 1024, "the file is small");
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let events = flash_on(&image, &device, 4 * 1024 * 1024);

    match events.last() {
        Some(FlashEvent::Failed(error)) => {
            assert_eq!(
                error.kind,
                fluoro_core::FlashErrorKind::DriveTooSmall,
                "{error}"
            )
        }
        other => panic!("{other:?}"),
    }
    assert!(
        fs::metadata(&device).unwrap().len() <= 4 * 1024 * 1024,
        "nothing was written past the end of the Drive"
    );
}
