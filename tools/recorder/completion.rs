//! Writes down how red reads snippets and finds words for completion, for `red/editor/fixtures`. Part of
//! `tools/recorder`, not of red. `setup` puts it at `src/editor/recorder/completion.rs`.
use std::path::Path;

use ropey::Rope;
use serde_json::{json, Value};

use super::super::{completion_words, snippet};
use crate::recorder::{lines, Random};

const SNIPPETS: [&str; 24] = [
    "", "plain", "$1", "$0", "$", "$$", "$x", "${", "${}", "${1", "${1:", "${1:a", "${1|", "${1|a,b", "\\", "\\$1", "f($1, $2)$0", "${1:one ${2:two} $1}",
    "${1|a,b\\,c,d|}", "${TM_FILENAME}", "${1/x/y/}", "${99999999999999999999:big}", "é${1:世界}$1😀$0", "${2:b}${1:a}${2}",
];
const PIECES: [&str; 26] = [
    "a", "b c", "é", "世", "😀", "\n", "\t", "$1", "$2", "$0", "$12", "${1}", "${2:", "${1:x", "${0:end}", "${3|", ",", "|", "|}", "}", "}", "\\", "\\}", "\\$", "$", "${name}",
];
const TEXT: [&str; 26] = [
    "alpha", "Alpha", "ALPHA", "alphabet", "al", "a", "beta_2", "Größe", "GRÖSSE", "größer", "éclair", "Éclair", "世界", "世", "KelvinKey", "\u{212a}elvin", "İstanbul", "ıslak",
    "x1", "_x", "don't", "a-b", "😀", "e\u{301}t", "ﬃ", "alpha.beta",
];
const PREFIXES: [&str; 18] = ["a", "al", "AL", "alpha", "g", "gr", "GRÖ", "é", "É", "世", "k", "K", "ke", "i", "İ", "x", "_", "zz"];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    let known = SNIPPETS.iter().map(|text| text.to_string());
    let random = (0..500).map(|seed| {
        let random = &mut Random(seed + 1);
        (0..1 + random.below(9)).map(|_| PIECES[random.below(PIECES.len())]).collect()
    });
    std::fs::write(folder.join("snippets.jsonl"), lines(known.chain(random).map(parsed)))?;
    std::fs::write(folder.join("completion_words.jsonl"), lines((0..400).map(words)))?;
    Ok(())
}

fn parsed(source: String) -> Value {
    let read = snippet::parse_snippet(&source);
    let places: Vec<_> = read.placeholders.iter().map(|place| json!([place.index, place.start, place.end])).collect();
    json!({"source": source, "text": read.text, "placeholders": places, "final_cursor": read.final_cursor})
}

/// Every tenth search has a word that is longer than the pieces of a rope.
fn words(seed: u64) -> Value {
    let random = &mut Random(seed + 1);
    let mut buffers = Vec::new();
    for _ in 0..1 + random.below(3) {
        let mut text = String::new();
        let most = [10, 60, 400][random.below(3)];
        for _ in 0..random.below(most) {
            text += TEXT[random.below(TEXT.len())];
            text += [" ", " ", "\n", "(", ", ", "", "", "", "_", "\r\n"][random.below(10)];
        }
        buffers.push(text);
    }
    if seed % 10 == 0 {
        buffers[0] += &format!("alpha{}", "x".repeat(3_000));
    }
    let prefix = PREFIXES[random.below(PREFIXES.len())];
    let limit = [0, 1, 3, 3, 50, 50, 1_000, 1_000, 1_000, 1_000][random.below(10)];
    let characters = [0, 5, 60, 300, 300, 1_000, 10_000, 1_000_000, 1_000_000, 1_000_000][random.below(10)];
    let found = completion_words::find(buffers.iter().map(|text| Rope::from_str(text)), prefix, limit, characters);
    json!({"buffers": buffers, "prefix": prefix, "limit": limit, "characters": characters, "words": found})
}
