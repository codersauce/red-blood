//! One matcher answers a whole search, as in red: every search makes a new one and asks it about each row.

use crate::{list, quote, Random};
use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};

const ROWS: &[&str] = &[
    "src/editor.rs", "src/editor/rendering.rs", "src/editor/display_layout.rs", "src/ui/file_picker/search.rs",
    "src/ui/FilePicker.tsx", "docs/HTTPServer.md", "crates/red-filetype/src/lib.rs", "Cargo.toml", "Cargo.lock",
    "README.md", "tests/vim_text_objects.rs", "GoToDefinition", "Go to definition", "fooBarBaz", "foo_bar_baz",
    "foo-bar.baz(qux)", "aaaaaaaaaa", "aAaAaAaAaA", "", "a", "é", "Größe/straße.txt", "世界/你好.md", "x\0y",
    "error: cannot find value `foo` in this scope", "warning[E0382]: borrow of moved value", "~/.config/red/config.toml",
];
const PIECES: &[&str] = &[
    "a", "b", "c", "A", "B", "C", "ab", "abc", "Abc", "foo", "Foo", "bar", "Bar", "1", "2", "_", "-", ".", "/", " ",
    "(", ")", "é", "世", "src", "red", "rs",
];
// A matcher reuses its memory without clearing all of it. That changes some scores, but only with doubled letters.
const LETTERS: &[&str] = &["o", "o", "O", "f", "/", "_", "x"];
const PATTERNS: &[&str] = &[
    "", "a", "A", "e", "ed", "src", "rs", "editor", "Editor", "edrs", "foo", "fooBar", "foobar", "fbb", "FBB", "gtd",
    "aaa", "aaaa", "aA", "/", "_", ".md", "世", "é", "É", "http", "red lib", "zzz", "straße", "config.toml", "search.rs",
];

pub fn record() {
    let mut random = Random(11);
    for pattern in PATTERNS {
        search(pattern, ROWS.iter().map(|row| row.to_string()).collect(), false);
    }
    for number in 0..500 {
        let pieces = if number < 350 { PIECES } else { LETTERS };
        let (parts, count) = (1 + random.below(4), 5 + random.below(25));
        let pattern = random.text(pieces, parts);
        let rows = (0..count).map(|_| {
            let parts = 1 + random.below(12);
            random.text(pieces, parts)
        });
        search(&pattern, rows.collect(), false);
    }
    // Completions ignore case, even if the pattern has capitals.
    for pattern in PATTERNS {
        search(pattern, ROWS.iter().map(|row| row.to_string()).collect(), true);
    }
    for _ in 0..200 {
        let (parts, count) = (1 + random.below(4), 5 + random.below(25));
        let pattern = random.text(PIECES, parts);
        let rows = (0..count).map(|_| {
            let parts = 1 + random.below(12);
            random.text(PIECES, parts)
        });
        search(&pattern, rows.collect(), true);
    }
}

/// The score alone and the score with positions come from different code in the library, and can differ.
fn search(pattern: &str, rows: Vec<String>, ignore_case: bool) {
    let matcher = || if ignore_case { SkimMatcherV2::default().ignore_case() } else { SkimMatcherV2::default() };
    let (scoring, finding) = (matcher(), matcher());
    let scores = rows.iter().map(|row| match scoring.fuzzy_match(row, pattern) {
        Some(score) => score.to_string(),
        None => "null".into(),
    });
    let found = rows.iter().map(|row| match finding.fuzzy_indices(row, pattern) {
        Some((score, positions)) => format!(
            r#"{{"score":{score},"positions":{}}}"#,
            list(positions.iter().map(|position| position.to_string()))
        ),
        None => "null".into(),
    });
    println!(
        r#"{{"pattern":{},"rows":{},"scores":{},"found":{}{}}}"#,
        quote(pattern),
        list(rows.iter().map(|row| quote(row))),
        list(scores),
        list(found),
        if ignore_case { r#","ignore_case":true"# } else { "" },
    );
}

/// How many rows get another score or other positions from a matcher that hasn't seen the rows before them.
pub fn show_history() {
    let (mut random, mut rows, mut scores, mut positions) = (Random(11), 0, 0, 0);
    let mut example: Option<(String, String, Option<i64>, Option<i64>)> = None;
    for _ in 0..2000 {
        let parts = 1 + random.below(4);
        let pattern = random.text(LETTERS, parts);
        let used = SkimMatcherV2::default();
        for _ in 0..20 {
            let row = random.text(LETTERS, 8);
            let (old, new) = (used.fuzzy_match(&row, &pattern), SkimMatcherV2::default().fuzzy_match(&row, &pattern));
            rows += 1;
            scores += (old != new) as usize;
            if old != new && example.as_ref().is_none_or(|(row_before, ..)| row.len() < row_before.len()) {
                example = Some((row.clone(), pattern.clone(), old, new));
            }
            positions += (SkimMatcherV2::default().fuzzy_indices(&row, &pattern).map(|found| found.0) != new) as usize;
        }
    }
    println!("{rows} rows: {scores} scores depend on earlier rows, {positions} differ from the score with positions");
    println!("shortest: {example:?}");
}

/// Nanoseconds per row, the best of seven runs. `bench_*` in pkg/skim measures the same.
pub fn show_speed() {
    let paths: Vec<String> = (0..1000).map(|n| format!("src/module_{}/{}", n % 37, ROWS[n % ROWS.len()])).collect();
    for pattern in ["ed", "editor", "zzz", "src rend"] {
        let matcher = SkimMatcherV2::default();
        let run = |ask: &dyn Fn(&str) -> bool| {
            let time = || {
                let began = std::time::Instant::now();
                std::hint::black_box((0..20).flat_map(|_| &paths).filter(|path| ask(path)).count());
                began.elapsed().as_nanos() / 20_000
            };
            (0..7).map(|_| time()).min().unwrap()
        };
        let score = run(&|path| matcher.fuzzy_match(path, pattern).is_some());
        let find = run(&|path| matcher.fuzzy_indices(path, pattern).is_some());
        println!("{pattern:?}: score {score} ns, find {find} ns");
    }
}
