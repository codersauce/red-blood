//! How long pulldown-cmark needs for an ordinary text, and for texts that make a careless parser very slow.

use crate::{firstpass::run_first_pass, Options, Parser};
use std::hint::black_box;
use std::time::{Duration, Instant};

pub fn show() {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_GFM | Options::ENABLE_MATH;
    let text = crate::record::suite().join("\n\n");
    println!("{} bytes, all texts of the suite", text.len());
    println!("  first pass: {:?}", best(|| { black_box(run_first_pass(&text, options)); }));
    println!("  events: {:?}", best(|| { black_box(Parser::new_ext(&text, options).into_offset_iter().count()); }));
    println!("one piece 20,000 times");
    for piece in ["*a_ ", "a**b", "[a](<b", "[", "![[]()", "> ", "- ", "`a``", "$", "{$", "<!--", "<?", "<a ", "&", "\\", "[a]: b\n\n[a] ", "|a", "| - ", "~~~\n", "1. a\n", "*a **a ", "_a __a ", "]("] {
        let text = piece.repeat(20_000);
        println!("  {piece:?}: {:?}", best(|| { black_box(Parser::new_ext(&text, options).into_offset_iter().count()); }));
    }
}

fn best(work: impl Fn()) -> Duration {
    (0..5).map(|_| {
        let began = Instant::now();
        work();
        began.elapsed()
    }).min().unwrap()
}
