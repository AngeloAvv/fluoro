//! `cargo run --example flash_to_file -- <image> <drive-file> [wim-part-bytes]`: runs a Flash onto
//! a file-backed Drive so it can be checked with independent tools (`fsck.vfat`, `mdir`, `sfdisk`).

use fluoro_core::{
    run_flash_tuned, CancelToken, Drive, FakeDriveEnumerator, FileDriveAccess, FlashEvent,
    FlashPhase, FlashRequest, FlashTuning,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let size = std::fs::metadata(&args[2])
        .expect("the Drive file exists")
        .len();
    let mut tuning = FlashTuning::default();
    if let Some(limit) = args.get(3) {
        let limit: u64 = limit.parse().expect("bytes");
        tuning.fat32_max_file_bytes = limit;
        tuning.wim_part_bytes = limit;
    }
    let drive = Drive {
        id: "file".into(),
        name: "file".into(),
        size_bytes: size,
        device_path: args[2].clone(),
        removable: true,
        usb: true,
        system: false,
    };
    let mut last_phase = None;
    run_flash_tuned(
        &FlashRequest {
            image_path: args[1].clone().into(),
            drive_id: "file".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive]),
        &FileDriveAccess::new(),
        &CancelToken::new(),
        &tuning,
        &mut |e| match e {
            FlashEvent::PhaseStarted(p) => last_phase = Some(p),
            FlashEvent::Progress {
                phase,
                bytes_done,
                bytes_total,
                ..
            } if bytes_done == bytes_total && phase != FlashPhase::Writing => {
                println!("{phase:?}: {bytes_done}/{bytes_total}");
            }
            FlashEvent::Progress { .. } => {}
            other => println!("{other:?} (after {last_phase:?})"),
        },
    );
}
