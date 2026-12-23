//! Prints, for many Markdown texts, the tree after the first pass and the events at the end.
#![allow(dead_code, unexpected_cfgs, unused_imports)]

#[path = "../../../third_party/pulldown-cmark/entities.rs"]
mod entities;
#[path = "../../../third_party/pulldown-cmark/firstpass.rs"]
mod firstpass;
#[path = "../../../third_party/pulldown-cmark/linklabel.rs"]
mod linklabel;
#[path = "../../../third_party/pulldown-cmark/parse.rs"]
mod parse;
#[path = "../../../third_party/pulldown-cmark/puncttable.rs"]
mod puncttable;
#[path = "../../../third_party/pulldown-cmark/scanners.rs"]
mod scanners;
#[path = "../../../third_party/pulldown-cmark/strings.rs"]
mod strings;
#[path = "../../../third_party/pulldown-cmark/tree.rs"]
mod tree;
#[path = "../../../third_party/pulldown-cmark/utils.rs"]
mod utils;
mod record;
#[path = "scanners.rs"]
mod small;
mod speed;

include!(concat!(env!("OUT_DIR"), "/root.rs"));

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("record") => record::record(),
        Some("scanners") => small::record(),
        Some("tables") => small::tables(),
        Some("speed") => speed::show(),
        other => panic!("record, scanners, tables or speed, not {other:?}"),
    }
}
