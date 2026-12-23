use crate::{list, quote, Random};
use textwrap::{wrap, Options, WordSplitter, WrapAlgorithm};

const PIECES: &[&str] = &[
    "a", "word", "words", "some-hyphenated-word", "a-b", "--flag", "foo/bar/baz.rs", "supercalifragilistic", " ", " ",
    " ", " ", " ", "  ", "\t", "\n", "\r\n", "\n\n", "é", "世界", "你好。", "👩‍👧", "\u{a0}", "\u{ad}", "\u{200b}", "\u{1b}[31mred\u{1b}[0m",
    "(see", "that)", "\"quoted\"", "1,000.50", "end.", "e\u{301}",
];
const INDENTS: &[&str] = &["", "", "  ", "│ ", "      "];

/// The four ways red wraps text:
/// - `comment`: `wrap_inline_comment` in src/editor/display_layout.rs
/// - `reflow`: `reflow_lines` in src/editing/reflow.rs
/// - `status`: `wrap_preview` in src/editor/plugin_status.rs, with `later_indent`
/// - `message`: src/ui/diagnostic_info.rs, with both indents
fn ways<'a>(width: usize, first_indent: &'a str, later_indent: &'a str) -> [(&'static str, Options<'a>); 4] {
    let comment = Options::new(width).wrap_algorithm(WrapAlgorithm::FirstFit).word_splitter(WordSplitter::NoHyphenation);
    let status = Options::new(width).subsequent_indent(later_indent);
    [
        ("comment", comment.clone()),
        ("reflow", comment.break_words(false)),
        ("status", status.clone()),
        ("message", status.initial_indent(first_indent)),
    ]
}

pub fn record() {
    let mut random = Random(5);
    for number in 0..3000 {
        let count = random.below(31);
        let text = random.text(PIECES, count);
        let width = [1 + random.below(12), 1 + random.below(60)][number % 2];
        let (first, later) = (random.pick(INDENTS), random.pick(INDENTS));
        let wrapped = ways(width, first, later).map(|(way, options)| {
            format!(r#""{way}":{}"#, list(wrap(&text, options).iter().map(|line| quote(line))))
        });
        println!(
            r#"{{"text":{},"width":{width},"first_indent":{},"later_indent":{},{}}}"#,
            quote(&text), quote(first), quote(later), wrapped.join(","),
        );
    }
}

/// The best of many runs over one message of 370 characters and one of 3,700.
pub fn show_speed() {
    let message = "cannot borrow `self.buffers` as mutable because it is also borrowed as immutable: the first borrow \
        occurs in src/editor/rendering.rs, and it might be used here, when the well-known `window` is dropped ";
    for times in [2, 20] {
        let text = message.repeat(times);
        for (way, options) in ways(60, "", "  ") {
            let time = || {
                let began = std::time::Instant::now();
                for _ in 0..200 {
                    std::hint::black_box(wrap(std::hint::black_box(&text), options.clone()));
                }
                began.elapsed().as_nanos() / 200
            };
            println!("{way}, {} bytes: {} ns", text.len(), (0..30).map(|_| time()).min().unwrap());
        }
    }
}

/// A hyphen at the end of a text hides the last place where it could break.
pub fn show_final_hyphen() {
    for text in ["foo bar", "foo bar-", "foo bar- baz"] {
        for (way, options) in ways(4, "", "").into_iter().take(2) {
            println!("{way}: {text:?} becomes {:?}", wrap(text, options));
        }
    }
}
