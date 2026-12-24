//! Writes down the headings and code blocks that red finds in Markdown, for `red/syntax/fixtures`. Part of
//! `tools/recorder`, not of red.
use std::path::Path;

use serde_json::{json, Value};

use super::samples::{random_edit, read};
use super::{lines, Random};
use crate::markdown_fence::fenced_block_content;
use crate::markdown_outline::{active_heading, heading_slug, headings, visible_range};

const TEXTS: [&str; 13] = [
    "",
    "no heading\n",
    "# One\n# One\n# one-1\n# One\n## `Code` *and* **more** [link](x)\n",
    "Two\nlines\n===\n\nTwo\n---\n",
    "> # Quoted\n\n- # In a list\n\n    # Code\n\n```\n# Fenced\n```\n",
    "# Ünïcödé 世界 ß ﬁ İ! -- a_b\u{301}\r\n\r\nx\r\n# <b>html</b> &amp; \\* x\r\n",
    "#\n# \n####### seven\n#none\n# closed ##\n",
    "```\nopen until the end",
    "```\n```\n````md\n```\ninner\n```\n````\n~~~ `x`\n``` x`y\n~~~~  \n",
    "   ```rust\n  a\n    ```\n  ```\t \nafter\n    ```\nnot a fence\n    ```\n",
    "```\r\none\r\ntwo\r\n```\r\n",
    "~~~\none\r\r\ntwo\r",
    "| a | b |\n|---|---|\n| # c | d |\n\n# ~~struck~~ :smile: \"quotes\"\nText  \n# Hard  break\n",
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let mut texts: Vec<_> = TEXTS.map(str::to_string).into();
    for file in ["samples/markdown.md", "real/guide.md"] {
        let mut text = read(folder, file)?;
        texts.push(text.clone());
        let mut random = Random(texts.len() as u64);
        for _ in 0..30 {
            for _ in 0..3 {
                let edit = random_edit(&mut random, &text, 0, text.len());
                text.replace_range(edit.start..edit.end, edit.text);
            }
            if file.starts_with("samples") {
                texts.push(text.clone());
            }
        }
        texts.push(text);
    }
    let mut rows: Vec<Value> = texts.iter().map(|text| answers(text)).collect();
    let ranges = (0..6).flat_map(|len| (0..5).flat_map(move |height| (0..=len + 1).map(move |active: usize| (len, active.checked_sub(1), height))));
    rows.push(json!({"ranges": ranges.map(|(len, active, height)| {
        let range = visible_range(len, active, height);
        json!([len, active, height, range.start, range.end])
    }).collect::<Vec<_>>()}));
    let titles = ["", "A b", "a--b", "ÀÉ ß İ", "x_y.z!", "世界 👍 e\u{301}", "a\u{200d}b\u{a0}c\td", "·ª٣²"];
    rows.push(json!({"slugs": titles.map(|title| [title.to_string(), heading_slug(title)])}));
    std::fs::write(folder.join("markdown.jsonl"), lines(rows)).map_err(Into::into)
}

/// The headings, then for each line and one more: the heading above it, and the code block around it.
fn answers(text: &str) -> Value {
    let found = headings(text);
    let lines = 0..text.split('\n').count() + 1;
    json!({
        "text": text,
        "headings": found.iter().map(|h| json!([h.level, h.title, h.slug, h.offset, h.line])).collect::<Vec<_>>(),
        "active": lines.clone().map(|line| active_heading(&found, line)).collect::<Vec<_>>(),
        "blocks": blocks(lines.map(|line| fenced_block_content(text, line)).collect()),
    })
}

/// `[first line, last line, content]` for lines in a row with the same block.
fn blocks(contents: Vec<Option<String>>) -> Vec<Value> {
    let mut blocks: Vec<(usize, usize, String)> = Vec::new();
    for (line, content) in contents.into_iter().enumerate() {
        let Some(content) = content else { continue };
        match blocks.last_mut() {
            Some((_, last, same)) if *last + 1 == line && *same == content => *last = line,
            _ => blocks.push((line, line, content)),
        }
    }
    blocks.into_iter().map(|(first, last, content)| json!([first, last, content])).collect()
}
