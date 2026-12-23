//! Each line has a text and the extensions that are on, the blocks after the first pass, the events, the definitions
//! of references, and the broken links that the callback was asked about.

use crate::parse::{Allocations, Item, ItemBody, ListFlags};
use crate::tree::{Tree, TreeIndex};
use crate::{Alignment, BrokenLink, CodeBlockKind, CowStr, Event, Options, Parser, Tag};
use serde_json::{json, Value as Json};

/// The sets that red uses, by file, and the last one with everything.
const SETS: [(&str, Options); 6] = [
    ("", Options::empty()), // markdown_mermaid.rs, markdown_images.rs
    ("math", Options::ENABLE_MATH), // markdown_math.rs
    ("tables", Options::ENABLE_TABLES), // markdown_tables.rs
    ("tables strikethrough", Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH)), // markdown_links.rs, markdown_outline.rs
    // ui/markdown.rs
    ("tables strikethrough tasks", Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH).union(Options::ENABLE_TASKLISTS)),
    // markdown_conceal.rs, and tasks
    ("tables strikethrough tasks alerts math", Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH)
        .union(Options::ENABLE_TASKLISTS).union(Options::ENABLE_GFM).union(Options::ENABLE_MATH)),
];

const PIECES: &[&str] = &[
    "\n", "\n", "\n", "\n\n", "\n\n", " ", " ", "  ", "    ", "\t", "\r\n", "  \n", "\\\n", "a", "b", "word", "two words", "é", "世界", "👩", "1", "\u{a0}",
    "*", "**", "***", "_", "__", "~", "~~", "`", "``", "```", "~~~", "```rust\n", "$", "$$", "{", "}", "\\", "\\*", "\\|",
    "#", "# ", "## ", "###### ", "=", "===\n", "-", "---\n", "***\n", "- ", "* ", "+ ", "1. ", "2) ", "123456789. ", "- [ ] ", "- [x] ", ">", "> ", "> > ",
    "[", "]", "(", ")", "[a]", "[b][a]", "[a][]", "[c]", "![", "](", "](x)", "](<x y> \"t\")", "[a]: ", "[a]: /url 'title'\n", "[b]:\n<x>\n", ":",
    "|", "| a | b |\n", "|---|:-:|\n", "| - |\n", "<", ">", "<b>", "</b>", "<br/>", "<div>\n", "</div>\n", "<!-- ", " -->", "<?", "?>", "<![CDATA[", "]]>", "<a href=\"x\">",
    "<http://a.b>", "<me@a.b>", "http://a.b", "&amp;", "&#65;", "&#x1F600;", "&bogus;", "&", "!", "\"", "'", "> [!NOTE]\n", "[!TIP]\n", "\0", "\u{c}",
];

pub fn record() {
    let mut number = 0;
    let mut show = |text: &str, name: &str, options: Options| {
        number += 1;
        assert!(number < 100_000);
        println!("{}", answer(text, name, options));
    };
    let (all, all_options) = SETS[5];
    for (i, text) in suite().iter().enumerate() {
        show(text, all, all_options);
        let (name, options) = SETS[i % 5];
        show(text, name, options);
    }
    let mut state = 11u64;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) % most as u64) as usize
    };
    for i in 0..3000 {
        let count = 1 + below([6, 15, 40][i % 3]);
        let text: String = (0..count).map(|_| PIECES[below(PIECES.len())]).collect();
        let (name, options) = SETS[if i % 2 == 0 { 5 } else { below(6) }];
        show(&text, name, options);
    }
}

/// The texts of the library's own tests: every `let original = r##"…"##;`.
pub fn suite() -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir("third_party/pulldown-cmark/suite").unwrap().map(|entry| entry.unwrap().path()).collect();
    files.sort();
    let mut texts = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(file).unwrap();
        for rest in source.split("let original = r##\"").skip(1) {
            texts.push(rest.split("\"##;").next().unwrap().to_string());
        }
    }
    texts
}

fn answer(text: &str, name: &str, options: Options) -> Json {
    let (mut tree, allocations) = crate::firstpass::run_first_pass(text, options);
    tree.reset();
    let mut blocks = Vec::new();
    list(&tree, &allocations, tree.cur(), 0, &mut blocks);

    let mut broken = Vec::new();
    // The first letter decides, so that some get a destination.
    let mut callback = |link: BrokenLink| {
        broken.push(json!([link.span.start, link.span.end, format!("{:?}", link.link_type), link.reference.to_string()]));
        link.reference.starts_with('c').then(|| (CowStr::from("found"), CowStr::from("a title")))
    };
    let parser = Parser::new_with_broken_link_callback(text, options, Some(&mut callback));
    let mut definitions: Vec<Json> = parser.reference_definitions().iter()
        .map(|(name, link)| json!([link.span.start, link.span.end, name, link.dest.to_string(), link.title.as_ref().map(|title| title.to_string())]))
        .collect();
    definitions.sort_by_key(|link| (link[0].as_u64(), link[1].as_u64()));
    let events: Vec<Json> = parser.into_offset_iter().map(|(event, range)| show(event, range.start, range.end)).collect();
    json!({"text": text, "extensions": name, "blocks": blocks, "events": events, "definitions": definitions, "broken": broken})
}

/// `[depth, start, end, name, details…]` for each node, parents first.
fn list(tree: &Tree<Item>, allocations: &Allocations, mut next: Option<TreeIndex>, depth: usize, lines: &mut Vec<Json>) {
    while let Some(index) = next {
        let node = &tree[index];
        let mut line = vec![json!(depth), json!(node.item.start), json!(node.item.end)];
        line.extend(show_body(&node.item.body, allocations));
        lines.push(Json::Array(line));
        list(tree, allocations, node.child, depth + 1, lines);
        next = node.next;
    }
}

fn show_body(body: &ItemBody, allocations: &Allocations) -> Vec<Json> {
    use ItemBody::*;
    let name = format!("{body:?}").split(['(', ' ']).next().unwrap().to_string();
    let mut shown = vec![json!(name)];
    shown.extend(match body {
        MaybeEmphasis(count, can_open, can_close) => vec![json!(count), json!(can_open), json!(can_close)],
        MaybeMath(can_open, can_close, braces) => vec![json!(can_open), json!(can_close), json!(braces)],
        MaybeCode(count, after_backslash) => vec![json!(count), json!(after_backslash)],
        MaybeLinkClose(could_be_reference) => vec![json!(could_be_reference)],
        TaskListMarker(checked) => vec![json!(checked)],
        SynthesizeText(text) | FencedCodeBlock(text) => vec![json!(allocations[*text].to_string())],
        SynthesizeChar(c) => vec![json!(c.to_string())],
        Text { backslash_escaped } => vec![json!(backslash_escaped)],
        HardBreak(is_backslash) => vec![json!(is_backslash)],
        Heading(level, _) => vec![json!(*level as usize)],
        BlockQuote(kind) => vec![json!(kind.map(|kind| format!("{kind:?}")))],
        List(flags, character, start) => {
            let flags = flags.get();
            vec![json!(flags.contains(ListFlags::IS_TIGHT)), json!(flags.contains(ListFlags::LAST_LINE_EMPTY)), json!((*character as char).to_string()), json!(start)]
        }
        ListItem(indent) => vec![json!(indent)],
        Table(alignment) => vec![json!(show_alignment(&allocations[*alignment]))],
        _ => vec![],
    });
    shown
}

fn show_alignment(columns: &[Alignment]) -> String {
    columns.iter().map(|column| match column {
        Alignment::None => '-',
        Alignment::Left => 'l',
        Alignment::Center => 'c',
        Alignment::Right => 'r',
    }).collect()
}

/// `[start, end, "+Name" or "-Name" or "Name", details…]`
fn show(event: Event, start: usize, end: usize) -> Json {
    let mut line = vec![json!(start), json!(end)];
    match event {
        Event::Start(tag) => {
            line.push(json!(format!("+{}", first_word(&tag))));
            line.extend(match tag {
                Tag::Heading { level, .. } => vec![json!(level as usize)],
                Tag::BlockQuote(kind) => vec![json!(kind.map(|kind| format!("{kind:?}")))],
                Tag::CodeBlock(CodeBlockKind::Fenced(info)) => vec![json!(info.to_string())],
                Tag::List(first) => vec![json!(first)],
                Tag::Table(columns) => vec![json!(show_alignment(&columns))],
                Tag::Link { link_type, dest_url, title, id } | Tag::Image { link_type, dest_url, title, id } => {
                    vec![json!(format!("{link_type:?}")), json!(dest_url.to_string()), json!(title.to_string()), json!(id.to_string())]
                }
                _ => vec![],
            });
        }
        Event::End(tag) => line.push(json!(format!("-{}", first_word(&tag)))),
        Event::Text(text) => line.extend([json!("Text"), json!(text.to_string())]),
        Event::Code(text) => line.extend([json!("Code"), json!(text.to_string())]),
        Event::InlineMath(text) => line.extend([json!("InlineMath"), json!(text.to_string())]),
        Event::DisplayMath(text) => line.extend([json!("DisplayMath"), json!(text.to_string())]),
        Event::Html(text) => line.extend([json!("Html"), json!(text.to_string())]),
        Event::InlineHtml(text) => line.extend([json!("InlineHtml"), json!(text.to_string())]),
        Event::TaskListMarker(checked) => line.extend([json!("TaskListMarker"), json!(checked)]),
        other => line.push(json!(first_word(&other))),
    }
    Json::Array(line)
}

fn first_word(value: &impl std::fmt::Debug) -> String {
    format!("{value:?}").split(['(', ' ']).next().unwrap().to_string()
}
