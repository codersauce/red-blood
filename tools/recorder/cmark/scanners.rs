//! What the small scanners answer, and the tables they look things up in. The two passes don't take part.

use crate::parse::HtmlScanGuard;
use crate::scanners::*;
use crate::{entities, linklabel, puncttable};
use serde_json::{json, Map, Value as Json};
use unicase::UniCase;

/// Texts begin with one of these, so that most scanners find something to do.
const STARTS: &[&str] = &[
    "", " ", "\t", " \t", "- ", "* ", "+\t", "-", "* * *", "- - ", "___", "1. ", "12)", "123456789. ", "1234567890.", "[!note]", "[!TIP]", "[!Caution] ",
    "[ ]", "[x] ", " [X]\t", ">", "> ", "#", "## ", "#######", "===", "---", "--- ", "```", "~~~~", "`` ", "|-|", ":-:|", "| --- |:-",
    "&", "&amp;", "&#", "&#x", "&#xD800;", "&#0;", "&#9999999;", "&ngE;", "&notit;", "[", "[", "[", "[a", "<", "<", "<", "<a", "<b ", "</", "<div", "<https:", "<me@", "<x y>", "(", "a(b",
    "<!--", "<!-->", "<!--->", "<![CDATA[", "<!D", "<?", "\\", "\\|", "\\\\|",
];

const PIECES: &[&str] = &[
    "a", "b", "x", "Z", "9", "é", "世", "ẞ", " ", " ", "  ", "\t", "\n", "\n", "\r\n", "\r", "\n> ", "\u{b}", "\u{c}", "\0", "\u{a0}", "-", "-", "--", "*", "_", "=", "#", "`", "~",
    "|", "|", ":", ":-", "-:", "[", "]", "]", "\\]", "\\[", "(", ")", "((", "))", "\\(", "<", ">", ">", "/", "/>", "\\", "\\\\", "\\|", "\"", "'", ".", ",", "@", "+", "!", "?",
    "&", ";", "&amp;", "&copy;", "&#65;", "&#x41;", "&fjlig;", "href", " b=c", " d=\"e\"", " f='g'", " _h:i.j", "http:", ".com", "example-", "-->", "]]>", "?>", "<!--", "<![CDATA[", "<?", "<!X", "word",
];

pub fn record() {
    let mut state = 23u64;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) % most as u64) as usize
    };
    for i in 0..2500 {
        let count = below([4, 9, 20][i % 3]);
        let mut text = STARTS[below(STARTS.len())].to_string();
        text.extend((0..count).map(|_| PIECES[below(PIECES.len())]));
        println!("{}", answer(&text));
    }
    for text in limits() {
        println!("{}", answer(&text));
    }
}

/// Texts at the edges of what the scanners count.
fn limits() -> Vec<String> {
    let mut texts = Vec::new();
    for n in [31, 32, 33, 34] {
        texts.push(format!("{}x{}", "(".repeat(n), ")".repeat(n)));
        texts.push(format!("<{}:x>", "s".repeat(n)));
    }
    for n in [62, 63, 64] {
        texts.push(format!("<a@{}>", "d".repeat(n)));
        texts.push(format!("<a@b.{}.c>", "d".repeat(n)));
    }
    for n in [498, 499, 500, 501, 997, 998, 999, 1000, 1001] {
        for piece in ["a", "é", "\\]", "a ", "世", "\\a"] {
            texts.push(format!("[{}]", piece.repeat(n)));
        }
    }
    texts
}

fn answer(text: &str) -> Json {
    let mut answers = Map::from_iter([("text".to_string(), json!(text))]);
    answers.insert("lines".to_string(), lines(text.as_bytes()));
    answers.insert("starts".to_string(), starts(text.as_bytes()));
    answers.insert("words".to_string(), words(text));
    answers.insert("links".to_string(), links(text));
    answers.insert("html".to_string(), html(text.as_bytes()));
    Json::Object(answers)
}

/// scan_blocks.blood
fn lines(bytes: &[u8]) -> Json {
    let rule = match scan_hrule(bytes) {
        Ok(end) => json!([true, end]),
        Err(end) => json!([false, end]),
    };
    let (table, columns) = scan_table_head(bytes);
    let columns: String = columns.iter().map(|column| format!("{column:?}").to_lowercase().remove(0)).collect();
    json!({
        "rule": rule, "table": [table, columns], "indent": calc_indent(bytes, 4), "quote": scan_blockquote_start(bytes),
        "heading": scan_atx_heading(bytes).map(|level| level as usize),
        "underline": scan_setext_heading(bytes).map(|(end, level)| (end, level as usize)),
        "fence": scan_code_fence(bytes), "fence_end": scan_closing_code_fence(bytes, b'~', 3), "item": scan_listitem(bytes),
    })
}

/// scan_start.blood. After each answer come the position and the spaces that are left of a tab.
fn starts(bytes: &[u8]) -> Json {
    let mut answers = Map::new();
    for indent in [0, 1, 3, 4] {
        let mut line = LineStart::new(bytes);
        let mut steps = Vec::new();
        let mut note = |answer: Json, line: &LineStart| steps.push(json!([answer, line.bytes_scanned(), line.remaining_space()]));
        let answer = line.scan_space_upto(indent);
        note(json!(answer), &line);
        // The second marker sees what the first one learned about a rule in this line.
        for _ in 0..2 {
            let answer = line.scan_list_marker_with_indent(indent);
            note(json!(answer), &line);
        }
        let answer = line.scan_blockquote_marker();
        note(json!(answer), &line);
        let answer = line.scan_blockquote_tag().map(|kind| format!("{kind:?}"));
        note(json!(answer), &line);
        let answer = line.scan_task_list_marker();
        note(json!(answer), &line);
        let answer = line.scan_space(2);
        note(json!(answer), &line);
        line.scan_all_space();
        let answer = line.is_at_eol();
        note(json!(answer), &line);
        answers.insert(indent.to_string(), Json::Array(steps));
    }
    Json::Object(answers)
}

/// scan_entities.blood
fn words(text: &str) -> Json {
    let entity = text.starts_with('&').then(|| {
        let (end, value) = scan_entity(text.as_bytes());
        json!([end, value.map(|value| value.to_string())])
    });
    json!({"entity": entity, "plain": unescape(text, false).to_string(), "in_table": unescape(text, true).to_string()})
}

/// scan_links.blood and scan_labels.blood. A label's line break either ends it, or skips a `> `.
fn links(text: &str) -> Json {
    let link = text.starts_with('<').then(|| scan_autolink(text, 1)).flatten();
    let label = |is_in_table, skips| {
        let next_line = |rest: &[u8]| if skips { Some(prefix(rest)) } else { None };
        let found = text.starts_with('[').then(|| linklabel::scan_link_label_rest(&text[1..], &next_line, is_in_table)).flatten();
        found.map(|(end, label)| json!([end, label.to_string()]))
    };
    json!({
        "destination": scan_link_dest(text, 0, 32), "shallow": scan_link_dest(text, 0, 0),
        "automatic": link.map(|(end, address, kind)| json!([end, address.to_string(), format!("{kind:?}")])),
        "label": label(false, false), "long_label": label(false, true), "table_label": label(true, true),
    })
}

/// scan_html.blood. The guards after each comment or instruction show what the next one can skip.
fn html(bytes: &[u8]) -> Json {
    let mut guard = HtmlScanGuard::default();
    let mut guarded = Vec::new();
    for (i, pair) in bytes.windows(2).enumerate() {
        let end = match pair {
            b"<!" => scan_inline_html_comment(bytes, i + 2, &mut guard),
            b"<?" => scan_inline_html_processing(bytes, i + 2, &mut guard),
            _ => continue,
        };
        guarded.push(json!([i, end, guard.cdata, guard.processing, guard.declaration, guard.comment]));
    }
    if !bytes.starts_with(b"<") {
        return json!({"guarded": guarded, "block": false, "alone": null, "tag": null, "long_tag": null});
    }
    let show = |(copy, end): (Vec<u8>, usize)| json!([end, String::from_utf8(copy).unwrap()]);
    json!({
        "guarded": guarded, "block": starts_html_block_type_6(&bytes[1..]), "alone": scan_html_type_7(bytes),
        "tag": scan_html_block_inner(bytes, None).map(show), "long_tag": scan_html_block_inner(bytes, Some(&prefix)).map(show),
    })
}

fn prefix(rest: &[u8]) -> usize {
    if rest.starts_with(b"> ") { 2 } else { 0 }
}

/// `punctuation` has the first and last of each range, `folds` what link labels are compared as.
pub fn tables() {
    let mut punctuation: Vec<[u32; 2]> = Vec::new();
    let mut folds = Vec::new();
    for c in '\0'..=char::MAX {
        let code = c as u32;
        if puncttable::is_punctuation(c) {
            match punctuation.last_mut() {
                Some([_, last]) if *last + 1 == code => *last = code,
                _ => punctuation.push([code, code]),
            }
        }
        let folded = UniCase::unicode(c.to_string()).to_folded_case();
        if folded != c.to_string() {
            folds.push(json!({"code": code, "text": folded}));
        }
    }
    let source = std::fs::read_to_string("third_party/pulldown-cmark/entities.rs").unwrap();
    let names = source.lines().filter_map(|line| line.trim().strip_prefix("(b\"")?.split('"').next());
    let named: Vec<Json> = names.map(|name| json!({"name": name, "text": entities::get_entity(name.as_bytes()).unwrap()})).collect();
    assert_eq!(named.len(), 2125);
    println!("{}", json!({"punctuation": punctuation, "folds": folds, "entities": named}));
}
