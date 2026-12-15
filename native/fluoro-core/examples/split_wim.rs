//! `cargo run --example split_wim -- <in.wim> <out-dir> <max-part-bytes>`: splits a WIM, to check
//! the parts with an independent tool (`7z l out/install.swm`).

use std::fs::File;
use std::path::PathBuf;

use fluoro_core::wim::split_wim;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut source = File::open(&args[1]).expect("open the WIM");
    let out = PathBuf::from(&args[2]);
    let limit: u64 = args[3].parse().expect("part size");
    let parts = split_wim(
        &mut source,
        limit,
        &mut |n, _, _| {
            let name = if n == 1 {
                "install.swm".to_string()
            } else {
                format!("install{n}.swm")
            };
            File::create(out.join(name))
        },
        &mut |_, _| {},
        &|| false,
    )
    .expect("split");
    println!("{parts} parts");
}
