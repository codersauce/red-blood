//! Writes down what red's text layer answers, for `red/text/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/text.rs`, where it can ask private code.
//! Every function is asked about every position of every text, also a bit past the end.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::buffer::Buffer;
use crate::tab_stops::TabStops;
use crate::text_layout::{LayoutOptions, TextLayout};
use crate::undo::*;
use crate::{indent, text_position as position, unicode_utils as units};

/// Single lines, some with an ending.
const LINES: [&str; 24] = [
    "", "a", "\n", "\r\n", "\r", "abc\n", "abc\r\n", "abc\r", "abc\r\r\n", "  two words  ", "\tone\ttwo", "a\tb\r\n",
    "éa\u{301}ne zwölf", "世界 wide 世", "👨‍👩‍👧 x 🇧🇷🇦🇷 किa", "x\u{ad}y\u{200b}z", "foo_bar-baz.qux(1, \"a\")", "\u{1b}[31m",
    "a\u{b}b\u{c}c\u{85}d\u{2028}e", "ÄÖ ß ſ ﬁ", "e\u{301}\u{301}\u{301}", "\u{301}a", "a b\u{a0}c\u{3000}d", "\0\u{7f}",
];

/// Whole documents.
const TEXTS: [&str; 16] = [
    "",
    "\n",
    "\n\n",
    "one",
    "one two three\nfour five\n\nsix seven\n",
    "fn main() {\n    let x = foo(bar[1], \"a b\");\n\tprintln!(\"{x}\");\n}\n",
    "one\r\ntwo two\r\n\r\nthree\r\n",
    "a\rb\r\rc\nd\r",
    "éa\u{301}ne zwölf\n世界 👨‍👩‍👧 x\u{ad}y\ttab\n  世 🇧🇷🇦🇷 किa\n",
    "a\u{b}b\u{c}c\u{85}d\u{2028}e\nf\n",
    "   \n\t\n  a.  b!)  \"c?\"\nd. \n   \n\ne",
    "a_b-c.d foo::bar 'q' (a (b) c) {d} [e] <f>\n  ...  x\n12 ab12 --",
    "\r\n\r\n",
    "needle needle\nneedle\r\n Needle needleneedle",
    "x\n\n\n\ny\n   \nz",
    "aaaa\naa",
];

const PATTERNS: [&str; 14] = [
    "needle", "(?i)needle", "a", "aa", "^", "$", "\\s+", "\\w+", "\\n", "e\\n", "\\r", "o|w", "(?m)^\\s*$", "世|é",
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("units.jsonl"), lines(LINES.iter().map(|line| unit_answers(line))))?;
    std::fs::write(folder.join("tab_stops.jsonl"), lines(tab_answers()))?;
    std::fs::write(folder.join("layouts.jsonl"), lines(layouts()))?;
    std::fs::write(folder.join("buffers.jsonl"), lines(TEXTS.iter().map(|text| buffer_answers(text))))?;
    std::fs::write(folder.join("edits.jsonl"), lines(TEXTS.iter().map(|text| edit_answers(text))))?;
    std::fs::write(folder.join("histories.jsonl"), lines((0..40).map(history)))?;
    Ok(())
}

/// A question that ends red gets the answer "panics".
fn every<T: serde::Serialize>(range: impl IntoIterator<Item = usize>, ask: impl Fn(usize) -> T) -> Value {
    let ask = |at| match catch_unwind(AssertUnwindSafe(|| ask(at))) {
        Ok(answer) => json!(answer),
        Err(_) => json!("panics"),
    };
    json!(range.into_iter().map(ask).collect::<Vec<_>>())
}

fn unit_answers(line: &str) -> Value {
    let bytes = || (0..=line.len()).filter(|byte| line.is_char_boundary(*byte));
    let chars = 0..=line.chars().count() + 1;
    let columns = 0..=units::display_width_with_tabs(line, 8) + 2;
    let graphemes = 0..=units::grapheme_len(line) + 1;
    let utf16 = 0..=line.encode_utf16().count() + 1;
    let uneven = TabStops::new(4, &[3, 5]);
    let rope = ropey::Rope::from_str(line);
    json!({
        "text": line,
        "display_width": units::display_width(line),
        "with_tabs": [units::display_width_with_tabs(line, 4), units::display_width_with_tabs(line, &uneven)],
        "from_column": every(0..9, |column| units::display_width_with_tabs_from_column(line, 4, column)),
        "printable_ascii": units::is_printable_ascii(line),
        "without_ending": units::trim_line_ending(line),
        "chars_before_ending": units::chars_before_line_ending(rope.slice(..)),
        "newlines": units::normalize_newlines(line),
        "first_prompt_line": units::first_prompt_line(line),
        "previous_word_start": units::previous_word_start(line),
        "graphemes": units::grapheme_len(line),
        "byte_to_column": every(bytes(), |at| units::byte_to_column(line, at)),
        "column_to_byte": every(columns.clone(), |at| units::column_to_byte(line, at)),
        "char_to_byte": every(chars.clone(), |at| units::char_to_byte(line, at)),
        "byte_to_char": every(bytes(), |at| units::byte_to_char(line, at)),
        "grapheme_to_byte": every(graphemes.clone(), |at| units::grapheme_to_byte(line, at)),
        "byte_to_grapheme": every(bytes(), |at| units::byte_to_grapheme(line, at)),
        "grapheme_to_char": every(graphemes.clone(), |at| units::grapheme_to_char(line, at)),
        "grapheme_char_range": every(graphemes.clone(), |at| units::grapheme_char_range(line, at)),
        "char_to_grapheme": every(chars.clone(), |at| units::char_to_grapheme(line, at)),
        "nth_grapheme": every(graphemes.clone(), |at| units::nth_grapheme(line, at)),
        "next_boundary": every(bytes(), |at| units::next_grapheme_boundary(line, at)),
        "previous_boundary": every(bytes(), |at| units::prev_grapheme_boundary(line, at)),
        "char_to_column": every(chars.clone(), |at| units::char_to_column(line, at)),
        "column_to_char": every(columns.clone(), |at| units::column_to_char(line, at)),
        "grapheme_to_column": every(graphemes.clone(), |at| units::grapheme_to_column(line, at)),
        "grapheme_to_column_with_tabs": every(graphemes, |at| units::grapheme_to_column_with_tabs(line, at, &uneven)),
        "column_to_grapheme": every(columns.clone(), |at| units::column_to_grapheme(line, at)),
        "column_to_grapheme_with_tabs": every(columns.clone(), |at| units::column_to_grapheme_with_tabs(line, at, &uneven)),
        "char_prefix": every(chars.clone(), |at| units::char_prefix(line, at)),
        "char_suffix": every(chars.clone(), |at| units::char_suffix(line, at)),
        "char_slice": every(chars, |at| units::char_slice(line, at, at + 2)),
        "truncated": every(columns.clone(), |width| units::truncate_display_width(line, width)),
        "truncated_from_end": every(columns.clone(), |width| units::truncate_display_width_from_end(line, width)),
        "marked_left": every(columns.clone(), |width| units::truncate_display_width_with_marker(line, width, "…", units::TruncationSide::Left)),
        "marked_right": every(columns.clone(), |width| units::truncate_display_width_with_marker(line, width, "...", units::TruncationSide::Right)),
        "fitted": every(columns, |width| units::fit_display_width(line, width)),
        "utf16_boundary": every(utf16, |at| position::utf16_boundary(line, at).map_err(|error| format!("{error:?}"))),
        "line_starts": position::line_starts(line).collect::<Vec<_>>(),
        "indentation_columns": indent::indentation_columns(line.chars(), &uneven),
    })
}

fn tab_answers() -> Vec<Value> {
    let stops: [(usize, &[usize]); 7] = [(4, &[]), (8, &[]), (1, &[]), (0, &[]), (4, &[3, 5]), (4, &[2, 0, 7]), (4, &[8])];
    stops
        .iter()
        .map(|(width, variable)| {
            let stops = TabStops::new(*width, variable);
            json!({
                "width": width,
                "variable": variable,
                "stops": stops.variable_stops(),
                "interval_width": every(0..20, |column| stops.interval_width(column)),
                "advance": every(0..20, |column| stops.advance(column)),
                "next": every(0..20, |column| stops.next(column)),
                "at_or_before": every(0..20, |column| stops.at_or_before(column)),
                "shifted": every(0..20, |column| [-2, -1, 0, 1, 3].map(|levels| stops.shift_indent(column, levels))),
            })
        })
        .collect()
}

fn layouts() -> Vec<Value> {
    let mut answers = Vec::new();
    for text in TEXTS.iter().chain(&LINES) {
        for width in [0, 1, 2, 5, 9, 40] {
            for (mode, options) in [("grapheme", LayoutOptions::grapheme(width)), ("word", LayoutOptions::word(width))] {
                let layout = TextLayout::new(text, options);
                answers.push(json!({
                    "text": text,
                    "width": width,
                    "mode": mode,
                    "rows": layout.rows().iter().map(|row| format!("{row:?}")).collect::<Vec<_>>(),
                    "positions": layout.positions().iter().map(|at| [at.row, at.column]).collect::<Vec<_>>(),
                    "nearest": every(0..=layout.rows().len(), |row| [0, 1, 3, 100].map(|column| layout.nearest_offset_on_row(row, column))),
                }));
            }
        }
    }
    answers
}

fn open(text: &str) -> Buffer {
    Buffer::new(None, text.to_string())
}

/// Everything that only reads.
fn buffer_answers(text: &str) -> Value {
    let buffer = open(text);
    let rows = 0..=buffer.len() + 1;
    let row = |line: usize| {
        let columns = 0..=buffer.get(line).map_or(0, |line| line.chars().count()) + 1;
        let at = |ask: &dyn Fn((usize, usize)) -> Value| every(columns.clone(), |column| ask((column, line)));
        json!({
            "text": catch_unwind(AssertUnwindSafe(|| buffer.get(line))).ok(),
            "length": buffer.line_char_len_without_ending(line),
            "width": buffer.line_display_width(line),
            "chars_at_columns": every(columns.clone(), |column| buffer.column_to_char_index(column, line)),
            "columns_at_chars": every(columns.clone(), |column| buffer.char_index_to_column(column, line)),
            "byte_columns": every(columns.clone(), |column| buffer.byte_column(line, column)),
            "in_word": at(&|at| json!(buffer.is_in_word(at))),
            "word_start": at(&|at| json!(buffer.find_word_start(at))),
            "word_end": at(&|at| json!(buffer.find_word_end(at))),
            "next_word": at(&|at| json!(buffer.find_next_word(at))),
            "previous_word": at(&|at| json!(buffer.find_prev_word(at))),
            "find_next": at(&|at| json!(buffer.find_next("e", at))),
            "find_previous": at(&|at| json!(buffer.find_prev("e", at))),
            "char_index": at(&|(x, y)| json!(buffer.position_to_char_idx(TextPosition::new(y, x)))),
            "byte_index": at(&|(x, y)| json!(buffer.position_to_byte_idx(TextPosition::new(y, x)))),
            "utf16": at(&|(x, y)| json!(buffer.position_to_utf16(TextPosition::new(y, x)))),
            "ranges": every(line..buffer.len() + 2, |end| (buffer.line_range_contents(line, end), buffer.line_range_byte_len(line, end))),
            "prefixes": every(0..4, |max| buffer.line_prefix_contents(line, max)),
            "viewport": every(0..4, |height| buffer.viewport(line, height)),
        })
    };
    let place = |at: TextPosition| [at.line, at.character];
    json!({
        "text": text,
        "lines": buffer.len(),
        "bytes": buffer.byte_len(),
        "chars": buffer.char_len(),
        "ascii": buffer.is_ascii(),
        "empty": buffer.is_empty(),
        "blank": buffer.is_blank(),
        "last_navigable_line": buffer.last_navigable_line(),
        "navigable_lines": buffer.navigable_line_count(),
        "positions_at_chars": every(0..=buffer.char_len() + 1, |at| place(buffer.char_idx_to_position(at))),
        "positions_at_bytes": every(0..=text.len() + 1, |at| buffer.byte_idx_to_position(at).map(place)),
        "rows": every(rows, row),
        "matches": PATTERNS.iter().map(|pattern| {
            let regex = regex::Regex::new(pattern).unwrap();
            json!({
                "pattern": pattern,
                "all": buffer.regex_matches(&regex).iter().map(|found| format!("{found:?}")).collect::<Vec<_>>(),
            })
        }).collect::<Vec<_>>(),
    })
}

/// Everything that changes the text, once each from a fresh buffer.
fn edit_answers(text: &str) -> Value {
    let rows = open(text).len();
    let mut answers = Vec::new();
    for line in 0..=rows {
        for column in [0, 1, 3, 50] {
            let mut change = |name: &str, change: &dyn Fn(&mut Buffer) -> Value| {
                let mut buffer = open(text);
                let answer = change(&mut buffer);
                answers.push(json!([name, line, column, answer, buffer.contents(), buffer.revision(), buffer.is_dirty()]));
            };
            // Rust red asserts that a position exists for some of these.
            if line < rows {
                change("insert_str", &|buffer| json!(buffer.insert_str(column, line, "né\nw")));
                change("insert", &|buffer| json!(buffer.insert(column, line, 'ü')));
                change("remove", &|buffer| json!(buffer.remove(column, line)));
                change("delete_word", &|buffer| json!(buffer.delete_word((column, line))));
                change("remove_range", &|buffer| json!(buffer.remove_range(column, line, 1, line + 1)));
            }
            if column == 0 {
                change("insert_line", &|buffer| json!(buffer.insert_line(line, "new".into())));
                if line < rows {
                    change("remove_line", &|buffer| json!(buffer.remove_line(line)));
                    change("replace_line", &|buffer| json!(buffer.replace_line(line, "new".into())));
                    change("set", &|buffer| json!(buffer.set(line, "new".into())));
                }
            }
        }
    }
    json!({"text": text, "edits": answers})
}

/// A random run of edits, undos, redos, branches and saves. Ids and times are left out.
fn history(seed: u64) -> Value {
    const PIECES: [&str; 12] = ["", "a", "bc ", "\n", "\r\n", "\r", "é", "世", "👨‍👩‍👧", "word\nline\n", "  ", "x\n\ny"];
    let mut random = Random(seed + 1);
    let start = (0..random.below(6)).map(|_| PIECES[random.below(12)]).collect::<String>();
    let mut buffer = open(&start);
    if seed % 5 == 4 {
        buffer.undo_history.set_max_nodes(4);
    }
    let mut steps = Vec::new();
    for _ in 0..30 {
        let choice = random.below(12);
        let step = match choice {
            0..=5 => {
                let cursor = CursorSnapshot::new(random.below(5), random.below(3), random.below(2));
                buffer.undo_history.begin_transaction(format!("edit {choice}"), cursor);
                let mut edits = Vec::new();
                for _ in 0..1 + random.below(3) {
                    let from = random.below(buffer.char_len() + 1);
                    let to = (from + random.below(4)).min(buffer.char_len());
                    let range = TextRange::new(buffer.char_idx_to_position(from), buffer.char_idx_to_position(to));
                    let text = PIECES[random.below(12)];
                    let applied = buffer.apply_transactional_replacement(range, text);
                    edits.push(json!([[range.start.line, range.start.character, range.end.line, range.end.character], text, applied.map(applied_edit)]));
                }
                let after = CursorSnapshot::new(random.below(5), random.below(3), 0);
                let joins = random.below(4) == 0;
                let previous = buffer.undo_history.latest_transaction().map(|last| last.id.clone()).filter(|_| joins);
                let committed = buffer.undo_history.commit_with_previous_user_edit(after, previous.as_deref());
                buffer.refresh_dirty();
                json!({"edit": format!("edit {choice}"), "before": cursor, "after": after, "joins": joins, "edits": edits, "committed": committed})
            }
            6 | 7 => json!({"undo": replay(&mut buffer, HistoryDirection::Undo)}),
            8 => json!({"redo": replay(&mut buffer, HistoryDirection::Redo)}),
            9 => json!({"next_branch": buffer.undo_history.select_next_branch()}),
            10 => json!({"previous_branch": buffer.undo_history.select_previous_branch()}),
            _ => {
                buffer.mark_saved();
                json!({"save": true})
            }
        };
        let history = &buffer.undo_history;
        let reverts = history.latest_transaction().map(|last| {
            history.prepare_revert(&last.id, &buffer).map_err(|error| error.to_string()).map(|edits| {
                edits.iter().map(|edit| json!([edit.start_char, edit.end_char, edit.replacement])).collect::<Vec<_>>()
            })
        });
        steps.push(json!({
            "step": step,
            "text": buffer.contents(),
            "dirty": buffer.is_dirty(),
            "node": history.current_index(),
            "nodes": history.node_count(),
            "revision": buffer.revision(),
            "revert": reverts,
        }));
    }
    let tree: Vec<Value> = buffer.undo_history.undo_tree().iter().map(|entry| {
        let mut entry = serde_json::to_value(entry).unwrap();
        let entry = entry.as_object_mut().unwrap();
        entry.remove("transaction_id");
        entry.remove("timestamp_ms");
        json!(entry)
    }).collect();
    // The form that sessions and history files keep. Both versions read it.
    let mut saved = serde_json::to_string(&buffer.undo_history).unwrap();
    for (index, (id, time)) in buffer.undo_history.undo_tree().iter().map(|entry| (entry.transaction_id.clone(), entry.timestamp_ms)).enumerate() {
        saved = saved.replacen(&id, &format!("id-{index}"), 1).replacen(&format!("\"timestamp_ms\":{time}"), &format!("\"timestamp_ms\":{}", 1000 + index), 1);
    }
    // A hash map, so red writes its entries in any order.
    let from = saved.find("\"branch_selection\":{").unwrap() + 20;
    let to = from + saved[from..].find('}').unwrap();
    let mut chosen: Vec<&str> = saved[from..to].split(',').collect();
    chosen.sort();
    let saved = format!("{}{}{}", &saved[..from], chosen.join(","), &saved[to..]);
    json!({"start": start, "limit": buffer.undo_history.max_nodes(), "steps": steps, "tree": tree, "saved": saved})
}

fn applied_edit(edit: AppliedTextEdit) -> [usize; 3] {
    [edit.start_char, edit.end_char, edit.new_char_len]
}

fn replay(buffer: &mut Buffer, direction: HistoryDirection) -> Value {
    json!(buffer.replay(direction).map(|done| json!([done.cursor, done.edits.into_iter().map(applied_edit).collect::<Vec<_>>()])))
}
