//! Records locked JSONL fixtures from Read-only Rust felix-core into pkg/felix_core/fixtures/.
mod parts;
mod reference;

use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../pkg/felix_core/fixtures")
        });
    fs::create_dir_all(&out_dir).unwrap();
    println!("Recording felix-core fixtures to {}", out_dir.display());
    let (ref_cases, ref_events) = reference::record_reference_suites(&out_dir);
    let w = parts::record_cell_width(&out_dir);
    let b = parts::record_boundary(&out_dir);
    let di = parts::record_detect_indent(&out_dir);
    let inc = parts::record_increment(&out_dir);
    let com = parts::record_comments(&out_dir);
    let sh = parts::record_shell(&out_dir);
    let ty = parts::record_typed(&out_dir);
    let un = parts::record_units(&out_dir);
    println!(
        "Done: {ref_cases} reference cases ({ref_events} events) + {} unit/part records",
        w + b + di + inc + com + sh + ty + un
    );
}
