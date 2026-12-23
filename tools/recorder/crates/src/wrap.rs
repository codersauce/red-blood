use crate::{list, quote, Random};
use textwrap::{wrap, Options, WordSplitter, WrapAlgorithm};

const PIECES: &[&str] = &[
    "a", "word", "words", "some-hyphenated-word", "a-b", "--flag", "foo/bar/baz.rs", "supercalifragilistic", " ", " ",
    " ", " ", " ", "  ", "\t", "\n", "\r\n", "\n\n", "é", "世界", "你好。", "👩‍👧", "\u{a0}", "\u{ad}", "\u{200b}", "\u{1b}[31mred\u{1b}[0m",
    "(see", "that)", "\"quoted\"", "1,000.50", "end.", "e\u{301}",
];
const INDENTS: &[&str] = &["", "", "  ", "│ ", "      "];

/// The two ways red wraps text: `comment` is `wrap_inline_comment` in src/editor/display_layout.rs,
/// `status` is in src/editor/plugin_status.rs.
pub fn record() {
    let mut random = Random(5);
    for number in 0..3000 {
        let count = 1 + random.below(30);
        let text = random.text(PIECES, count);
        let width = [1 + random.below(12), 1 + random.below(60)][number % 2];
        let indent = random.pick(INDENTS);
        let comment = Options::new(width)
            .wrap_algorithm(WrapAlgorithm::FirstFit)
            .word_splitter(WordSplitter::NoHyphenation);
        let status = Options::new(width).subsequent_indent(indent);
        println!(
            r#"{{"text":{},"width":{width},"indent":{},"comment":{},"status":{}}}"#,
            quote(&text),
            quote(indent),
            list(wrap(&text, comment).iter().map(|line| quote(line))),
            list(wrap(&text, status).iter().map(|line| quote(line))),
        );
    }
}
