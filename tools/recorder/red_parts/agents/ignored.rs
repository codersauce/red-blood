//! Which files an agent may not see because of ignore files, asked in folders made for it.
//!
//! The first line has the paths that every other line asks about, and folders end with "/". Then come
//! `[[[ignore file, its text], ...], the numbers of the ignored paths]`. A text with bytes that aren't UTF-8 is a list of them.
use std::path::Path;

use serde_json::{json, Value};

use super::super::Random;
use crate::workspace_access::agent_context_path_is_ignored;

const PATHS: [&str; 22] = [
    "a", "b", "ab", "a.key", "b.key", "é", "{a}", "a b", "#a", "!a", "a ", "sub/", "sub/a", "sub/b", "sub/a.key", "sub/b.key",
    "sub/deep/", "sub/deep/a", "sub/deep/ab", "sub/deep/é", "a,b", "[a",
];
const PIECES: [&str; 30] = [
    "a", "a", "b", "b", "ab", "sub", "deep", ".key", "é", "*", "*", "*", "**", "?", "/", "/", "/", "**/", "/**", "{", "{", ",", "}", "}",
    "\\", "[ab]", "[!a]", "[a", "]", " ",
];
const LINES: [&str; 46] = [
    "", "#a", "\\#a", "!a", "\\!a", "*", "!*", "/a", "a/", "sub/", "sub", "/sub/", "sub/*", "!sub/", "sub\\/", "sub/**", "**/a", "sub/**/a",
    "*.key", "{a,b}.key", "!{sub/a.key,b.key}", "{sub/,b}", "{a,b", "a}", "\\{a}", "{a}", "{}", "{,a}", "[a", "\\[a", "[b-a]", "[!a]", "[a-b].key",
    "a\\ ", "a ", "a\t", " a", "a\\", "a,b", "**", "/", "!", "//", "sub//a", "./a", "sub/{deep,x}/*",
];
const PLACES: [&str; 5] = [".gitignore", ".ignore", "sub/.gitignore", "sub/deep/.ignore", ".git/info/exclude"];

pub fn ignored() -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![json!(PATHS)];
    for line in LINES {
        rows.push(ask(&[(".gitignore", line.into())])?);
        rows.push(ask(&[(".gitignore", format!("*\n{line}\n").into())])?);
        rows.push(ask(&[(".gitignore", "*\n".into()), ("sub/.gitignore", format!("!{line}").into())])?);
    }
    for text in ["a\r\nb\r\n", "a\rb", "\u{feff}a\nb", "a\n[a\nb\n", "a\n{a\n!a\n", "a\0b\nb"] {
        rows.push(ask(&[(".gitignore", text.into())])?);
    }
    for text in [&b"a\n\xff\nb\n"[..], b"\xffa\nb\n", b"b\na\xff"] { rows.push(ask(&[(".ignore", text.into())])?); }
    let mut random = Random(77);
    for _ in 0..1500 {
        let mut files: Vec<(&str, Vec<u8>)> = Vec::new();
        for place in PLACES {
            if place != PLACES[0] && random.below(5) > 0 { continue }
            let mut text = String::new();
            for _ in 0..1 + random.below(3) {
                if random.below(4) == 0 { text.push('!') }
                if random.below(3) == 0 {
                    text.push_str(LINES[random.below(LINES.len())]);
                } else {
                    for _ in 0..1 + random.below(5) { text.push_str(PIECES[random.below(PIECES.len())]) }
                }
                text.push('\n');
            }
            files.push((place, text.into()));
        }
        rows.push(ask(&files)?);
    }
    Ok(rows)
}

fn ask(files: &[(&str, Vec<u8>)]) -> anyhow::Result<Value> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    for (name, text) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().expect("a folder"))?;
        std::fs::write(path, text)?;
    }
    // The paths themselves needn't exist.
    let ignored: Vec<usize> = (0..PATHS.len()).filter(|&at| {
        // Only here a folder has a "/" at its end. red removes it from a path before it asks.
        let path = Path::new(PATHS[at].trim_end_matches('/'));
        agent_context_path_is_ignored(&root.join(path), root, PATHS[at].ends_with('/'))
    }).collect();
    let files: Vec<Value> = files.iter().map(|(name, text)| match std::str::from_utf8(text) {
        Ok(text) => json!([name, text]),
        Err(_) => json!([name, text]),
    }).collect();
    Ok(json!([files, ignored]))
}
