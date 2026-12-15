//! Seam A: splitting a WIM into `.swm` parts through the core's public API.

mod common;

use std::io::Cursor;

use common::*;
use fluoro_core::wim::{split_wim, WimError};

/// Runs the split collecting each part's bytes.
fn split_collect(wim: &[u8], limit: u64) -> Result<Vec<Vec<u8>>, WimError> {
    use std::cell::RefCell;
    use std::io::Write;
    use std::rc::Rc;

    type Buffer = Rc<RefCell<Vec<u8>>>;
    struct Shared(Buffer);
    impl Write for Shared {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let buffers: Rc<RefCell<Vec<Buffer>>> = Rc::default();
    let mut source = Cursor::new(wim.to_vec());
    let created = buffers.clone();
    split_wim(
        &mut source,
        limit,
        &mut |_, _, _| {
            let buffer = Rc::new(RefCell::new(Vec::new()));
            created.borrow_mut().push(buffer.clone());
            Ok(Shared(buffer))
        },
        &mut |_, _| {},
        &|| false,
    )?;
    let parts = buffers
        .borrow()
        .iter()
        .map(|b| b.borrow().clone())
        .collect();
    Ok(parts)
}

fn sample() -> (Vec<u8>, Vec<Vec<u8>>) {
    let blobs: Vec<Vec<u8>> = (0..6).map(|i| noise(10_000 + i * 1000, i as u8)).collect();
    (build_wim(&noise(500, 99), &blobs), blobs)
}

#[test]
fn every_part_is_under_the_limit_and_together_they_hold_every_resource() {
    let (wim, blobs) = sample();
    let limit = 30_000;

    let parts = split_collect(&wim, limit).unwrap();

    assert!(parts.len() > 1, "{} parts", parts.len());
    assert!(parts.iter().all(|p| (p.len() as u64) <= limit));
    let parsed: Vec<WimPart> = parts.iter().map(|p| parse_wim_part(p)).collect();
    let mut seen: Vec<(u8, Vec<u8>)> = parsed
        .iter()
        .flat_map(|p| p.blobs.iter().filter(|b| b.0 & 0x02 == 0))
        .map(|b| (b.1, b.2.clone()))
        .collect();
    seen.sort();
    let mut expected: Vec<(u8, Vec<u8>)> = blobs
        .iter()
        .enumerate()
        .map(|(i, b)| (i as u8 + 1, b.clone()))
        .collect();
    expected.sort();
    assert_eq!(seen, expected, "each file content appears once, unaltered");
}

#[test]
fn parts_are_numbered_and_share_the_wim_identity() {
    let (wim, _) = sample();

    let parts = split_collect(&wim, 30_000).unwrap();

    let parsed: Vec<WimPart> = parts.iter().map(|p| parse_wim_part(p)).collect();
    for (i, p) in parsed.iter().enumerate() {
        assert_eq!(p.part_number as usize, i + 1);
        assert_eq!(p.total_parts as usize, parsed.len());
        assert_eq!(p.guid, [7u8; 16]);
        assert_eq!(p.image_count, 1);
        assert_eq!(p.flags & 0x8, 0x8, "spanned flag");
        assert!(p.entry_parts.iter().all(|&n| n == p.part_number));
        assert_eq!(p.xml, parsed[0].xml);
    }
}

#[test]
fn the_metadata_resource_and_boot_index_stay_in_the_first_part() {
    let (wim, _) = sample();
    let metadata = noise(500, 99);

    let parts = split_collect(&wim, 30_000).unwrap();

    let first = parse_wim_part(&parts[0]);
    assert_eq!(first.boot_metadata.1, metadata);
    assert!(first
        .blobs
        .iter()
        .any(|b| b.0 & 0x02 != 0 && b.2 == metadata));
    for later in &parts[1..] {
        let p = parse_wim_part(later);
        assert!(p.blobs.iter().all(|b| b.0 & 0x02 == 0));
        assert_eq!(p.boot_metadata.1, Vec::<u8>::new());
    }
}

#[test]
fn a_resource_larger_than_a_part_is_refused() {
    let wim = build_wim(&noise(100, 1), &[noise(50_000, 2)]);

    assert!(matches!(
        split_collect(&wim, 20_000),
        Err(WimError::BlobTooLarge)
    ));
}

#[test]
fn something_that_is_not_a_wim_is_refused() {
    assert!(matches!(
        split_collect(&noise(4096, 3), 1 << 20),
        Err(WimError::NotAWim)
    ));
}

#[test]
fn a_wim_that_is_already_split_is_refused() {
    let (wim, _) = sample();
    let parts = split_collect(&wim, 30_000).unwrap();

    assert!(matches!(
        split_collect(&parts[0], 30_000),
        Err(WimError::Unsupported(_))
    ));
}

#[test]
fn cancelling_stops_the_split() {
    let (wim, _) = sample();
    let mut source = Cursor::new(wim);

    let result = split_wim(
        &mut source,
        30_000,
        &mut |_, _, _| Ok(Vec::<u8>::new()),
        &mut |_, _| {},
        &|| true,
    );

    assert!(matches!(result, Err(WimError::Cancelled)));
}

#[test]
fn progress_reports_the_copied_bytes_up_to_the_total() {
    let (wim, blobs) = sample();
    let mut source = Cursor::new(wim);
    let mut last = (0, 0);

    split_wim(
        &mut source,
        30_000,
        &mut |_, _, _| Ok(Vec::<u8>::new()),
        &mut |done, total| last = (done, total),
        &|| false,
    )
    .unwrap();

    let expected: u64 = blobs.iter().map(|b| b.len() as u64).sum::<u64>() + 500;
    assert_eq!(last, (expected, expected));
}
