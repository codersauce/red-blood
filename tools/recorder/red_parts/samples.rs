//! The files that syntax gets recorded with, and random edits of them. Part of `tools/recorder`, not of red.
use std::path::Path;

use super::Random;
use crate::theme::Theme;

/// A file below `red/syntax/fixtures`, and its language. Blood would compile a file that ends with `.blood`.
pub const SAMPLES: [(&str, &str); 22] = [
    ("samples/bash.sh", "bash"), ("samples/blood.txt", "blood"), ("samples/conf.conf", "conf"), ("samples/diff.diff", "diff"),
    ("samples/dosini.ini", "dosini"), ("samples/fish.fish", "fish"), ("samples/gitcommit.txt", "gitcommit"),
    ("samples/gitconfig.gitconfig", "gitconfig"), ("samples/html.html", "html"), ("samples/javascript.js", "javascript"),
    ("samples/json.json", "json"), ("samples/jsonc.jsonc", "jsonc"), ("samples/jsx.jsx", "jsx"), ("samples/lua.lua", "lua"),
    ("samples/markdown.md", "markdown"), ("samples/powershell.ps1", "powershell"), ("samples/python.py", "python"),
    ("samples/rust.rs", "rust"), ("samples/toml.toml", "toml"), ("samples/tsx.tsx", "tsx"), ("samples/typescript.ts", "typescript"),
    ("samples/yaml.yaml", "yaml"),
];

/// Parts of files from red and from this project.
pub const REAL: [(&str, &str); 8] = [
    ("real/bench.py", "python"), ("real/ci.yaml", "yaml"), ("real/dashboard.lua", "lua"), ("real/guide.md", "markdown"),
    ("real/install.ps1", "powershell"), ("real/install.sh", "bash"), ("real/main.rs", "rust"),
    ("real/blood.txt", "blood"),
];

/// Pieces that open, close or cut what a grammar looks for.
const PIECES: [&str; 40] = [
    "a", "x1", "_", "7", "0.5", " ", "  ", "\n", "\n\n", "\n    ", "\t", "é", "世界", "\"", "'", "`", "```\n", "```rust\n", "/*", "*/",
    "//", "#", "# ", "--", "(", ")", "[", "]", "{", "}", "<", ">", "</", "=", ":", ",", ";", "\\", "end", "if ",
];

/// Replace the bytes from `start` to `end` by `text`.
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub text: &'static str,
}

pub fn read(folder: &Path, file: &str) -> anyhow::Result<String> {
    Ok(std::fs::read_to_string(folder.join(file))?)
}

/// Each scope that a query names has a color of its own here, except for some that ask for red's fallback.
pub fn distinct_theme(folder: &Path) -> anyhow::Result<Theme> {
    crate::theme::recorder::parse(&read(folder, "distinct.json")?)
}

pub fn random_edit(random: &mut Random, text: &str, from: usize, to: usize) -> Edit {
    let boundary = |mut at: usize| {
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    };
    let start = boundary(from + random.below(to - from + 1));
    let removed = [0, 0, 0, 1, 1, 2, 5, 14][random.below(8)];
    let end = boundary((start + removed).min(text.len())).max(start);
    let text = if removed > 0 && random.below(3) > 0 { "" } else { PIECES[random.below(PIECES.len())] };
    Edit { start, end, text }
}

/// FNV-1a with 64 bits, for answers that would make a recording too big.
pub fn hash(text: &str) -> String {
    let start = 0xcbf29ce484222325_u64;
    format!("{:016x}", text.bytes().fold(start, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)))
}
