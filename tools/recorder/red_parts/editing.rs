//! Writes down what red's windows, line hunks and motions answer, for `red/editing/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/editing.rs`, where it can ask private code.
use std::collections::HashMap;
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::buffer::Buffer;
use crate::editing::{self as edits, MotionResolver};
use crate::tab_stops::TabStops;
use crate::undo::*;
use crate::window::*;
use crate::window_types::Direction;

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("windows.jsonl"), lines((0..60).map(windows)))?;
    std::fs::write(folder.join("follow_edits.jsonl"), lines((0..400).map(|seed| follow_edits(seed, 0))))?;
    std::fs::write(folder.join("long_edits.jsonl"), lines((0..40).map(|seed| follow_edits(seed, 257 + seed as usize * 5))))?;
    std::fs::write(folder.join("hunks.jsonl"), lines((0..400).map(hunks)))?;
    std::fs::write(folder.join("motions.jsonl"), lines(MOTION_TEXTS.iter().map(|text| motions(text))))?;
    Ok(())
}

pub(super) const DIRECTIONS: [Direction; 4] = [Direction::Up, Direction::Down, Direction::Left, Direction::Right];

/// Random splits, moves, resizes and closes, with the whole layout after every step. Window ids are left out:
/// they come from a counter for the whole process, so `places` gives each window's first index instead.
fn windows(seed: u64) -> Value {
    let mut random = Random(seed + 1);
    let size = [(80, 24), (120, 40), (30, 10), (9, 5), (200, 60)][seed as usize % 5];
    let mut manager = WindowManager::new(0, size);
    let mut seen = Vec::new();
    let mut steps = Vec::new();
    for step in 0..40 {
        let direction = DIRECTIONS[random.below(4)];
        let amount = random.below(6);
        let count = manager.window_count();
        let (name, input, answer) = match random.below(22) {
            0..=3 if count < 9 => ("split_horizontal", json!(step), json!(manager.split_horizontal(step).is_some())),
            4..=7 if count < 9 => ("split_vertical", json!(step), json!(manager.split_vertical(step).is_some())),
            8 => ("close_window", json!(null), json!(manager.close_window().is_some())),
            9 => ("move_window_to_edge", json!(direction), json!(manager.move_window_to_edge(direction).is_some())),
            10 => ("resize_window", json!([direction, amount]), json!(manager.resize_window(direction, amount).is_some())),
            11 => ("resize_window_by_cells", json!([direction, amount]), json!(manager.resize_window_by_cells(direction, amount))),
            12 => ("balance_windows", json!(null), json!(manager.balance_windows().is_some())),
            13 => ("maximize_window", json!(null), json!(manager.maximize_window().is_some())),
            14 if random.below(4) == 0 => ("only_window", json!(null), json!(manager.only_window().is_some())),
            15 => {
                let (x, y) = (random.below(5), random.below(3));
                let size = (random.below(size.0) + 1, random.below(size.1) + 1);
                manager.resize_with_origin(Point::new(x, y), size);
                ("resize_with_origin", json!([x, y, size.0, size.1]), json!(null))
            }
            16 | 20 | 21 => {
                // Mostly a cell with a divider, so there's something to drag.
                let cells: Vec<_> = (0..size.0).flat_map(|x| (0..size.1).map(move |y| (x, y)))
                    .filter(|(x, y)| manager.divider_at_position(*x, *y).is_some()).collect();
                let (x, y) = if cells.is_empty() || random.below(5) == 0 { (random.below(size.0), random.below(size.1)) } else { cells[random.below(cells.len())] };
                let to = (random.below(size.0), random.below(size.1));
                let divider = manager.divider_at_position(x, y);
                let moved = divider.map(|divider| {
                    let delta = divider.coordinate_delta(Point::new(x, y), Point::new(to.0, to.1));
                    let before = manager.divider_span(&divider).map(|span| place(span.moved_by(delta)));
                    json!([divider.is_vertical(), delta, before, manager.resize_divider(&divider, to.0, to.1)])
                });
                ("drag_divider", json!([x, y, to.0, to.1]), json!(moved))
            }
            17 => {
                let index = random.below(count + 1);
                let choice = random.below(3);
                let id = manager.window_at_index(index).map(|window| window.id);
                let (name, presentation) = match (choice, id) {
                    (0, Some(id)) => (json!(index), WindowPresentation::Zoomed(id)),
                    (1, _) => (json!("hidden"), WindowPresentation::Hidden),
                    _ => (json!("all"), WindowPresentation::All),
                };
                manager.set_presentation(presentation);
                ("set_presentation", name, json!(null))
            }
            _ => {
                let index = random.below(count + 1);
                manager.set_active(index);
                ("set_active", json!(index), json!(null))
            }
        };
        if let Some(window) = manager.active_window_mut() {
            window.vtop = step;
            window.cx = random.below(9);
            window.wrap = step % 3 != 0;
            window.scroll_lines = (step % 5 == 0).then_some(4);
        }
        let points: Vec<_> = (0..8).map(|_| (random.below(size.0 + 6), random.below(size.1 + 4))).collect();
        steps.push(json!({
            "do": name,
            "with": input,
            "answer": answer,
            "active": manager.active_window_id(),
            "dividers": manager.presents_dividers(),
            "windows": manager.windows().iter().map(|window| {
                let first = seen.iter().position(|id| *id == window.id).unwrap_or_else(|| { seen.push(window.id); seen.len() - 1 });
                json!([first, window.buffer_index, place(window.position), window.size, window.active, manager.is_presented(window.id)])
            }).collect::<Vec<_>>(),
            "towards": DIRECTIONS.map(|direction| [manager.find_window_in_direction(direction), manager.find_window_across_edge(direction)]),
            "points": points.iter().map(|(x, y)| {
                let divider = manager.divider_at_position(*x, *y).and_then(|divider| manager.divider_span(&divider).map(|span| [divider.is_vertical(), span.contains(*x, *y), span.contains(*x + 1, *y)]));
                json!([x, y, manager.window_at_position(*x, *y).map(|(index, _)| index), divider])
            }).collect::<Vec<_>>(),
            "saved": serde_json::to_string(&manager.snapshot()).unwrap(),
        }));
    }
    let snapshot = manager.snapshot();
    let map: HashMap<usize, usize> = (0..40).map(|index| (index, 100 - index)).collect();
    let restored = WindowManager::from_snapshot(&snapshot, (77, 33), &map).unwrap();
    let missing = WindowManager::from_snapshot(&snapshot, (77, 33), &HashMap::new()).is_none();
    let layout: Vec<_> = restored.windows().iter().map(|window| json!([window.buffer_index, place(window.position), window.size, window.active, window.vtop])).collect();
    json!({"size": size, "steps": steps, "restored": layout, "refused": missing})
}

fn place(point: Point) -> [usize; 2] {
    [point.x, point.y]
}

const PIECES: [&str; 14] = ["", "a", "bc ", "\n", "\n\n", "\r\n", "é", "世", "👨‍👩‍👧", "word\nline\n", "  ", "x\n\ny", "\t", "one two three four five six\n"];

fn text(random: &mut Random, pieces: usize) -> String {
    (0..random.below(pieces)).map(|_| PIECES[random.below(PIECES.len())]).collect()
}

/// Windows on one text while it changes, each with a random cursor and scroll position. With `long`, at least that
/// many edits happen at once, or a single one that pastes 300 KB over a part of the text.
fn follow_edits(seed: u64, long: usize) -> Value {
    let mut random = Random(seed + 1);
    let start = text(&mut random, if long == 0 { 30 } else { 200 });
    let mut buffer = Buffer::new(None, start.clone());
    let mut manager = WindowManager::new(0, (40, 12));
    for _ in 0..random.below(4) {
        manager.split_horizontal(0);
    }
    manager.set_active(random.below(manager.window_count()));
    let rows = buffer.len().max(1);
    let mut before = Vec::new();
    for window in manager.windows_mut() {
        window.vtop = random.below(rows);
        window.cy = random.below(rows - window.vtop);
        window.cx = random.below(6);
        window.skipcol = if random.below(4) == 0 { random.below(12) } else { 0 };
        window.cursor_goal = match random.below(3) {
            0 => CursorGoal::LineEnd,
            1 => CursorGoal::ScreenCol { screen_col: 3, display_col: 7 },
            _ => CursorGoal::DisplayCol(random.below(8)),
        };
        before.push(scroll_state(window));
    }
    let active = manager.active_window_id();
    let scope = ["siblings", "all", "inserting"][random.below(3)];
    let follow = match scope {
        "siblings" => FollowEdits::Siblings,
        name => FollowEdits::All { inserting: name == "inserting" },
    };
    let height = 1 + random.below(8);
    let mut views = manager.track_views(&buffer, follow, || TabStops::new(4, &[]), |_| height);
    let tracked = views.is_some();
    buffer.undo_history.begin_transaction("edit", CursorSnapshot::new(0, 0, 0));
    let mut edits = Vec::new();
    let paste = long > 0 && seed % 4 == 3;
    for _ in 0..if paste { 1 } else { 1 + long + random.below(3) } {
        let from = random.below(buffer.char_len() + 1);
        let to = (from + random.below(12)).min(buffer.char_len());
        let range = TextRange::new(buffer.char_idx_to_position(from), buffer.char_idx_to_position(to));
        let new = if paste { "pasted é\n".repeat(30_000) } else { text(&mut random, if long == 0 { 5 } else { 3 }) };
        buffer.replace_observing(range, &new, |edit, before, after| {
            if let Some(views) = &mut views {
                views.observe(edit, before, after);
            }
        });
        edits.push(json!([[range.start.line, range.start.character, range.end.line, range.end.character], if paste { json!(["pasted é\n", 30_000]) } else { json!(new) }]));
    }
    if let Some(views) = views {
        manager.adjust_views(&buffer, views);
    }
    let after: Vec<_> = manager.windows().into_iter().map(scroll_state).collect();
    json!({
        "text": start, "windows": before, "active": active, "scope": scope, "height": height, "tracked": tracked,
        "edits": edits, "result": if paste { json!(buffer.char_len()) } else { json!(buffer.contents()) }, "after": after,
    })
}

fn scroll_state(window: &Window) -> Value {
    json!([window.vtop, window.cy, window.cx, window.skipcol, format!("{:?}", window.cursor_goal)])
}

/// Two versions of a text, and what every function of `line_hunks` makes of them.
fn hunks(seed: u64) -> Value {
    let mut random = Random(seed + 1);
    let limit = if seed % 10 == 0 { 200 } else { 25 };
    let before = text(&mut random, limit);
    let after = if seed % 4 == 0 {
        text(&mut random, limit)
    } else {
        // Mostly the same text, with a few changes.
        let mut chars: Vec<char> = before.chars().collect();
        for _ in 0..random.below(5) {
            let from = random.below(chars.len() + 1);
            let to = (from + random.below(9)).min(chars.len());
            chars.splice(from..to, text(&mut random, 4).chars());
        }
        chars.into_iter().collect()
    };
    let diff = edits::line_diff(&before, &after);
    let hunks = edits::hunks_from_diff(&diff);
    let pairs = |range: &std::ops::Range<usize>| [range.start, range.end];
    let span = |edit: AppliedTextEdit| [edit.start_char, edit.end_char, edit.new_char_len];
    let unified = |context, limit| json!(edits::unified_diff(&diff, context, limit));
    json!({
        "before": before,
        "after": after,
        "hunks": hunks.iter().map(|hunk| json!([pairs(&hunk.old_lines), pairs(&hunk.new_lines), pairs(&hunk.old_chars), hunk.new_text])).collect::<Vec<_>>(),
        "map_line": (0..before.lines().count() + 3).map(|line| edits::map_line(line, &hunks)).collect::<Vec<_>>(),
        "changed_span": edits::changed_span(&before, &after).map(span),
        "anchor_edits": edits::anchor_edits(7, &before, &after).into_iter().map(span).collect::<Vec<_>>(),
        "unified": [unified(3, 1000), unified(0, 1000), unified(1, 5), unified(2, 0)],
    })
}

const MOTION_TEXTS: [&str; 8] = [
    "",
    "one two three\nfour five\n\nsix seven\n",
    "fn main() {\n    let x = foo(bar[1], \"a b\");\n}\n",
    "one\r\ntwo two\r\n\r\nthree\r\n",
    "éa\u{301}ne zwölf\n世界 👨‍👩‍👧 x\ty\n  世 🇧🇷 किa",
    "First one.  Second!  \"Third?\"\nStill third. Fourth\n\n\n  Fifth one.\n.\n",
    "   \n\n\n  a\n   ",
    "a_b-c.d foo::bar 'q'\n",
];

/// Every motion from every position of every text, also from the end of a line.
fn motions(text: &str) -> Value {
    let buffer = Buffer::new(None, text.to_string());
    let place = |at: TextPosition| [at.line, at.character];
    let mut answers = Vec::new();
    for line in 0..buffer.len() {
        for character in 0..=buffer.line_char_len_without_ending(line) {
            let cursor = TextPosition { line, character };
            let ask = MotionResolver::new(&buffer, cursor);
            for count in [1, 2, 5] {
                // Next start, previous start, next end and previous end, first for words, then for WORDs.
                let words: Vec<_> = [false, true].into_iter().flat_map(|big| {
                    [(false, false), (true, false), (false, true), (true, true)]
                        .map(|(backward, end)| ask.word_target(count, backward, end, big).map(place))
                }).collect();
                let ranges: Vec<_> = [(false, false), (true, false), (false, true), (true, true)].into_iter()
                    .map(|(change, big)| ask.word_range(count, change, big).map(|range| [place(range.start), place(range.end)])).collect();
                let others = [false, true].map(|backward| json!([
                    ask.paragraph_target(count, backward).map(place),
                    ask.sentence_target(count, backward).map(place),
                    CHARACTERS.map(|wanted| ask.character_match(wanted, count, backward).map(place)),
                ]));
                answers.push(json!([place(cursor), count, words, ranges, others]));
            }
        }
    }
    json!({"text": text, "answers": answers})
}

const CHARACTERS: [char; 5] = ['o', ' ', 'e', '世', '\t'];
