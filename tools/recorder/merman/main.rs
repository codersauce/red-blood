//! Records dugong 0.13.1 layouts and merman 0.13.1 ASCII renders to JSONL fixtures.

mod dugong_rec;
mod merman_rec;
mod upstream_rec;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("dugong") => dugong_rec::record(),
        Some("merman") => merman_rec::record(),
        Some("record-jsonl") => upstream_rec::record_jsonl(),
        Some("bench") => upstream_rec::bench(),
        other => panic!("expected `dugong`, `merman`, `record-jsonl`, or `bench`, got {other:?}"),
    }
}
