//! Writes down the lines that red draws for Markdown, code and diffs in panels, and the links it finds in text, for
//! `red/ui/fixtures`. Part of `tools/recorder`, not of red.
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};

use super::colors::REGISTRY;
use super::samples::{distinct_theme, random_edit, read, REAL, SAMPLES};
use super::{lines, Random};
use crate::highlighter::{Highlighter, StyleInfo};
use crate::theme::{recorder::bundled_theme, recorder::style, Style, Theme};
use crate::ui::markdown::{
    render_code_lines, render_code_lines_with_highlighter, render_diff_lines_with_highlighter,
    render_hover_markdown_lines_with_highlighter, render_markdown_lines_with_highlighter, wrap_plain_text, wrap_spans,
    RenderedTextLine, RenderedTextSpan, TextPanelSpanSelection, TextPanelSpanStyle,
};
use crate::ui::text_link::{linkify_source_locations, markdown_link_target, parse_source_location, TextPanelLink, TextPanelLinkTarget};

/// Blocks that random documents are made of. A reader or a language server could send any of them.
const BLOCKS: [&str; 34] = [
    "# Title with `code` and **more**\n", "Setext\nheading\n===\n", "### \n", "A **strong** and *emphasized* ~~removed~~ `value` with a [link](https://example.com).\n",
    "Open `README.md:8`, src/editor.rs:42:7 and [the *guide*](docs/GUIDE.md#L3-L9 \"title\").\n",
    "Hard  \nbreak\\\nand soft\nbreak <br> <b>html</b> &amp; &#x1F600;\n", "> quoted words that go on for more than one line\n> > deeper **quote**\n>\n> - with a list\n",
    "```rust\nfn main() {\n\tlet x = \"é\"; // 世界\n}\n```\n", "```\nplain code that is too long for a narrow panel   with   spaces\n\n```\n", "~~~unknown lang\nopen until the end\n",
    "    indented code\n\n    after a gap\n", "```diff\n-old\n+new\n```\n", "- one\n- two\n  - nested one\n    1. deep\n- [x] done\n- [ ] open\n",
    "1. first paragraph\n\n   second paragraph\n\n2. next item\n\n   ```sh\n   go version\n   ```\n", "9. nine\n10. ten wraps around because it has many words\n11. eleven\n",
    "* loose\n\n* items\n\n  > quoted in an item\n", "| Argument | Meaning |\n|---|---|\n| `[FILES...]` | Zero or more files to open/edit. |\n| `--detach[=<SESSION>]` | Start a detachable session. |\n",
    "| a | b | c |\n|:--|:-:|--:|\n| left | mid | right |\n| 世界 | 👨‍👩‍👧‍👦 e\u{301} | |\n| only one |\n", "| one |\n|---|\n", "| [link](a/b.rs:3) | **x** | y | z | long header words here |\n|-|-|-|-|-|\n| 1 | 2 | 3 | 4 | averyveryverylongwordwithoutanyspace |\n",
    "---\n", "***\n\n___\n", "<div>\nblock html\n</div>\n", "[reference][r] and ![image](x.png \"alt\") and <https://auto.link>\n\n[r]: /tmp/a.txt:4\n",
    "A footnote[^1].\n\n[^1]: The note.\n", "👨‍👩‍👧‍👦 e\u{301} cafe\u{301} 世界世界世界 \u{200b}zero\u{a0}width\n", "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz\n", "Tab\tand   many    spaces \n",
    "\\*escaped\\* a_b_c __init__ $x^2$ $$y$$\n", "See red://annotation/6f1c1c9e-2f4b-4d7a-9f55-0d5a2f0f9b11 [note](red://annotation/6f1c1c9e-2f4b-4d7a-9f55-0d5a2f0f9b11)\n", "\r\nwindows\r\nlines\r\n", "- \n-\n+ x\n", "\n\n\n", "text right after\n",
];

/// Parts of what might be a link in a text.
const LINK_PIECES: [&str; 62] = [
    "src/main.rs", "README.md", "a", "b.rs", "/", "\\", "/abs/path", "./x", "../y", "~/z", "C:\\src\\f.rs", "\\\\host\\s", ":", ":", ":12", ":12:7", ":0", "-", "–", "-20", "–14:8", "#L12", "#L12C4", "-L20", "-L14C8", "C", "L",
    "https://example.com", "HTTP://x.y", "ftp://h", "mailto:a@b.c", "@", "red://annotation/", "6f1c1c9e-2f4b-4d7a-9f55-0d5a2f0f9b11", "6F1C1C9E-2F4B-4D7A-9F55-0D5A2F0F9B11", "6f1c1c9e2f4b4d7a9f550d5a2f0f9b11",
    " ", " ", " ", "\t", "\n", "\u{a0}", "(", ")", "[", "](", "]", "<", ">", "'", "\"", "`", ".", ",", ";", "!", "?", "and/or", "Read/Write", "é世", "18446744073709551616", "{",
];

const WIDTHS: [usize; 14] = [1, 2, 3, 4, 5, 7, 10, 14, 20, 27, 40, 60, 80, 120];

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/ui/fixtures");
    std::fs::write(folder.join("links.jsonl"), lines(links()))?;
    let syntax = root.join("red/syntax/fixtures");
    let theme = distinct_theme(&syntax)?;
    let mut rows = plain_texts();
    rows.extend(wrapped_spans());
    rows.extend(markdown(&syntax, &theme)?);
    rows.extend(code(&syntax, &theme)?);
    rows.extend(diffs(&syntax, &theme)?);
    std::fs::write(folder.join("rendered.jsonl"), lines(rows)).map_err(Into::into)
}

fn links() -> Vec<Value> {
    let mut random = Random(71);
    let mut texts = vec![String::new(), " ".to_string()];
    texts.extend(LINK_PIECES.map(str::to_string));
    texts.extend((0..4000).map(|_| (0..1 + random.below(7)).map(|_| LINK_PIECES[random.below(LINK_PIECES.len())]).collect()));
    texts.iter().map(|text| {
        let parts: Vec<_> = linkify_source_locations(text).into_iter().map(|(part, link)| json!([part, link.as_ref().map(target)])).collect();
        json!({"text": text, "parts": parts, "destination": markdown_link_target(text).as_ref().map(target), "location": parse_source_location(text)})
    }).collect()
}

fn target(target: &TextPanelLinkTarget) -> Value {
    match target {
        TextPanelLinkTarget::Annotation { id } => json!({"annotation": id.to_string()}),
        TextPanelLinkTarget::File { path, location } => json!({"file": path, "at": location.as_ref().map(|at| (at.line, at.column))}),
        TextPanelLinkTarget::ExternalUrl(url) => json!({"url": url}),
        TextPanelLinkTarget::PanelAction { panel_id, block_id } => json!({"panel": panel_id, "block": block_id}),
    }
}

/// A span is its text, its style, what copying does with it, its colors and its link. The last ones are left out if missing.
fn span(span: &RenderedTextSpan) -> Value {
    let selection = match &span.selection {
        TextPanelSpanSelection::Content => json!("content"),
        TextPanelSpanSelection::Chrome => json!("chrome"),
        TextPanelSpanSelection::CopySeparator(text) => json!({"copies": text}),
    };
    let mut row = json!({"text": span.text, "style": format!("{:?}", span.style), "selection": selection});
    if let Some(colors) = &span.syntax_style {
        row["colors"] = json!(style(colors));
    }
    if let Some(link) = &span.link {
        row["link"] = json!([link.id, target(&link.target)]);
    }
    row
}

fn line(line: &RenderedTextLine) -> Value {
    json!([format!("{:?}", line.break_after), format!("{:?}", line.selection), line.spans.iter().map(span).collect::<Vec<_>>()])
}

fn all(rendered: &[RenderedTextLine]) -> Vec<Value> {
    rendered.iter().map(line).collect()
}

fn document(random: &mut Random) -> String {
    let mut text = String::new();
    for _ in 0..1 + random.below(5) {
        text.push_str(BLOCKS[random.below(BLOCKS.len())]);
        if random.below(3) > 0 {
            text.push('\n');
        }
    }
    text
}

fn plain_texts() -> Vec<Value> {
    let mut random = Random(72);
    let styles = [TextPanelSpanStyle::User, TextPanelSpanStyle::Error, TextPanelSpanStyle::Text];
    (0..150).map(|index| {
        let text = if index == 0 { String::new() } else { document(&mut random) };
        let width = if index == 1 { 0 } else { WIDTHS[random.below(WIDTHS.len())] };
        let chosen = styles[index % 3];
        json!({"plain": text, "width": width, "style": format!("{chosen:?}"), "lines": all(&wrap_plain_text(&text, width, chosen))})
    }).collect()
}

/// `wrap_spans` with prefixes, as lists and quotes use it.
fn wrapped_spans() -> Vec<Value> {
    let mut random = Random(73);
    let texts = ["", " ", "word", "two words", "  lead", "trail  ", "世界", "👨‍👩‍👧‍👦", "e\u{301}", "averylongwordthatneedstobreak", "a\tb", "\u{a0}", "x"];
    let styles = [TextPanelSpanStyle::Agent, TextPanelSpanStyle::Strong, TextPanelSpanStyle::Link, TextPanelSpanStyle::InlineCode];
    let some = |random: &mut Random, most: usize| -> Vec<RenderedTextSpan> {
        (0..random.below(most + 1)).map(|_| RenderedTextSpan {
            text: texts[random.below(texts.len())].to_string(),
            style: styles[random.below(styles.len())],
            syntax_style: None,
            link: (random.below(5) == 0).then(|| TextPanelLink { id: random.below(2) as u64, target: TextPanelLinkTarget::ExternalUrl("u".into()) }),
            selection: match random.below(6) {
                0 => TextPanelSpanSelection::Chrome,
                1 => TextPanelSpanSelection::CopySeparator("\t".into()),
                _ => TextPanelSpanSelection::Content,
            },
        }).collect()
    };
    (0..600).map(|_| {
        let (spans, first, next) = (some(&mut random, 6), some(&mut random, 2), some(&mut random, 2));
        let width = random.below(16);
        let shown = |spans: &[RenderedTextSpan]| spans.iter().map(span).collect::<Vec<_>>();
        json!({"wrap": shown(&spans), "first": shown(&first), "next": shown(&next), "width": width, "lines": all(&wrap_spans(&spans, width, &first, &next))})
    }).collect()
}

/// `frame` tells a panel, which draws a frame around code, from a hover. `colored` says whether there's a highlighter.
fn markdown(syntax: &Path, theme: &Theme) -> anyhow::Result<Vec<Value>> {
    let mut random = Random(74);
    let mut texts: Vec<String> = vec![String::new()];
    texts.extend(BLOCKS.map(str::to_string));
    let whole = texts.len() + 1;
    texts.push(read(syntax, "samples/markdown.md")?);
    texts.push(read(syntax, "real/guide.md")?);
    texts.extend((0..400).map(|_| document(&mut random)));
    for _ in 0..200 {
        let mut text = document(&mut random);
        for _ in 0..3 {
            let edit = random_edit(&mut random, &text, 0, text.len());
            text.replace_range(edit.start..edit.end, edit.text);
        }
        texts.push(text);
    }
    let mut rows = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        let widths = if index <= whole { vec![0, 8, 24, 50, 100] } else { vec![WIDTHS[random.below(WIDTHS.len())]] };
        for width in widths {
            let (frame, colored) = (random.below(3) > 0, random.below(2) == 0);
            let mut highlighter = Highlighter::with_registry(theme, Arc::clone(&REGISTRY))?;
            let highlighter = colored.then_some(&mut highlighter);
            let rendered = if frame {
                render_markdown_lines_with_highlighter(text, width, highlighter)
            } else {
                render_hover_markdown_lines_with_highlighter(text, width, highlighter)
            };
            rows.push(json!({"markdown": text, "width": width, "frame": frame, "colored": colored, "lines": all(&rendered)}));
        }
    }
    Ok(rows)
}

fn code(syntax: &Path, theme: &Theme) -> anyhow::Result<Vec<Value>> {
    let mut rows = Vec::new();
    for (index, (file, _)) in SAMPLES.iter().chain(&REAL[..2]).enumerate() {
        let source = read(syntax, file)?;
        let width = [0, 9, 33, 80][index % 4];
        let mut highlighter = Highlighter::with_registry(theme, Arc::clone(&REGISTRY))?;
        let rendered = render_code_lines_with_highlighter(file, &source, width, Some(&mut highlighter));
        rows.push(json!({"code": file, "width": width, "lines": all(&rendered)}));
    }
    // Ranges that overlap, end inside a character, or leave the text.
    let mut random = Random(75);
    for _ in 0..300 {
        let source = document(&mut random);
        let width = WIDTHS[random.below(WIDTHS.len())];
        let styles: Vec<_> = (0..random.below(9)).map(|index| {
            let start = random.below(source.len() + 2);
            let end = start + random.below(24);
            StyleInfo { start, end, style: Style { bold: index % 2 == 0, italic: index % 3 == 0, underline: index % 5 == 0, ..Style::default() } }
        }).collect();
        let told: Vec<_> = styles.iter().map(|info| json!([info.start, info.end, style(&info.style)])).collect();
        rows.push(json!({"source": source, "styles": told, "width": width, "lines": all(&render_code_lines(&source, width, &styles))}));
    }
    Ok(rows)
}

fn diffs(syntax: &Path, distinct: &Theme) -> anyhow::Result<Vec<Value>> {
    let mut random = Random(76);
    let mocha = bundled_theme("mocha.json")?;
    let plain = Theme::default();
    let files = ["samples/rust.rs", "samples/python.py", "samples/conf.conf", "samples/markdown.md", "samples/lua.lua"];
    let mut rows = Vec::new();
    for index in 0..150 {
        let file = files[random.below(files.len())];
        let source = read(syntax, file)?;
        let before: String = source.split_inclusive('\n').skip(random.below(6)).take(random.below(30)).collect();
        let before = if random.below(4) == 0 { before.trim_end().to_string() } else { before };
        let mut after = before.clone();
        for _ in 0..random.below(5) {
            let edit = random_edit(&mut random, &after, 0, after.len());
            after.replace_range(edit.start..edit.end, edit.text);
        }
        let (name, theme) = [("distinct", distinct), ("mocha.json", &mocha), ("default", &plain)][index % 3];
        let width = if index == 0 { 0 } else { WIDTHS[3 + random.below(WIDTHS.len() - 3)] };
        let colored = random.below(3) > 0;
        let mut highlighter = Highlighter::with_registry(theme, Arc::clone(&REGISTRY))?;
        let rendered = render_diff_lines_with_highlighter(file, &before, &after, "after agent", width, theme, colored.then_some(&mut highlighter));
        rows.push(json!({"diff": file, "before": before, "after": after, "width": width, "theme": name, "colored": colored, "lines": all(&rendered)}));
    }
    Ok(rows)
}
