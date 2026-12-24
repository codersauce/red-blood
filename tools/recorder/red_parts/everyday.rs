//! Asks red's comments, reflow, multiple selections and project paths, for `red/editing/fixtures` and `red/system/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/everyday.rs`, where it can ask private code.
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::buffer::Buffer;
use crate::comment::CommentSyntax;
use crate::editing::{plain_line, reflow_text, CharRange, ReflowLine, SelectionSet};
use crate::tab_stops::TabStops;
use crate::undo::TextPosition;
use crate::workspace_paths::{discover_workspace_paths, TreePathCache, WorkspacePathOptions};

pub fn run(root: &Path) -> anyhow::Result<()> {
    let editing = root.join("red/editing/fixtures");
    std::fs::create_dir_all(&editing)?;
    std::fs::write(editing.join("comments.jsonl"), lines((0..600).map(comments)))?;
    std::fs::write(editing.join("reflow.jsonl"), lines((0..800).map(reflow)))?;
    std::fs::write(editing.join("selections.jsonl"), lines((0..800).map(selections)))?;
    let system = root.join("red/system/fixtures");
    std::fs::create_dir_all(&system)?;
    std::fs::write(system.join("workspace_paths.jsonl"), lines((0..60).map(paths).collect::<anyhow::Result<Vec<_>>>()?))?;
    Ok(())
}

const TEMPLATES: [&str; 14] = [
    "// %s", "//%s", "# %s", "/* %s */", "/*%s*/", "<!-- %s -->", "-- %s", "\" %s", "; %s", "%s", "", " %s ", "/** %s **/", "a%s%s",
];
const PIECES: [&str; 30] = [
    " ", "  ", "\t", "    ", "word", "a", "//", "///", "//!", "/*", "*/", "#", "<!--", "-->", "--", "\"", ";", "世界", "naïve", "👨‍👩‍👧", "e\u{301}",
    "supercalifragilistic", "foo-bar", "x.y", "\u{a0}", "!", "**", "a\u{ad}b", "one two three", "\u{2003}",
];

fn line(random: &mut Random) -> String {
    let mut line = [""; 1].concat();
    line.push_str(["", "", "  ", "\t", "    ", " \t"][random.below(6)]);
    line.push_str(["", "// ", "//", "# ", "/* ", "<!-- ", "/// "][random.below(7)]);
    for _ in 0..random.below(9) {
        line.push_str(PIECES[random.below(PIECES.len())]);
        if random.below(2) == 0 {
            line.push(' ');
        }
    }
    line.push_str(["", "", "", " */", "*/", " -->", "  "][random.below(7)]);
    line
}

fn reflow_line(line: ReflowLine) -> Value {
    match line {
        ReflowLine::Paragraph { prefix, body, suffix } => json!([prefix, body, suffix]),
        ReflowLine::Literal(line) => json!(line),
    }
}

fn comments(seed: u64) -> Value {
    let random = &mut Random(seed * 7919 + 1);
    let template = TEMPLATES[random.below(TEMPLATES.len())];
    let given: Vec<String> = (0..1 + random.below(5)).map(|_| line(random)).collect();
    let Some(syntax) = CommentSyntax::parse(template) else {
        return json!({"template": template, "lines": given, "syntax": null});
    };
    let each: Vec<Value> = given
        .iter()
        .map(|line| {
            json!([
                syntax.is_commented(line), syntax.continuation_prefix(line), syntax.is_unclosed_wrapping_start(line),
                syntax.reflow_line(line).map(reflow_line), reflow_line(plain_line(line)),
            ])
        })
        .collect();
    let once = syntax.toggle_lines(&given);
    let twice = syntax.toggle_lines(&once);
    json!({"template": template, "lines": given, "each": each, "once": once, "twice": twice})
}

/// The template decides what counts as a comment, as in the editor. Without one, every line is plain.
fn reflow(seed: u64) -> Value {
    let random = &mut Random(seed * 104_729 + 3);
    let template = TEMPLATES[random.below(TEMPLATES.len())];
    let syntax = CommentSyntax::parse(template);
    let ending = ["\n", "\n", "\n", "\r\n"][random.below(4)];
    let mut text = String::new();
    let repeated = line(random);
    for at in 0..random.below(8) {
        if at > 0 {
            text.push_str(if random.below(12) == 0 { "\n" } else { ending });
        }
        text.push_str(&if random.below(3) == 0 { repeated.clone() } else { line(random) });
    }
    if random.below(2) == 0 {
        text.push_str(ending);
    }
    let width = [0, 1, 5, 12, 20, 40, 72, 80][random.below(8)];
    let (tab, stops): (usize, &[usize]) = [(4, &[][..]), (8, &[]), (2, &[]), (4, &[3, 9, 10])][random.below(4)];
    let answer = reflow_text(&text, width, TabStops::new(tab, stops), |line| {
        syntax.as_ref().and_then(|syntax| syntax.reflow_line(line)).unwrap_or_else(|| plain_line(line))
    });
    json!({"template": template, "text": text, "width": width, "tab": tab, "stops": stops, "answer": answer})
}

const TEXT: [&str; 26] = [
    "foo", "foo", "Foo", "FOO", "foobar", "foo_bar", "bar", " ", " ", " ", "\n", "\n", "\r\n", "(", ")", "..", "ß", "SS", "世界", "世", "naïve", "e\u{301}",
    "e", "👨‍👩‍👧", "👨", "\u{301}",
];

fn selections(seed: u64) -> Value {
    let random = &mut Random(seed * 15_485_863 + 5);
    let text: String = (0..random.below(40)).map(|_| TEXT[random.below(TEXT.len())]).collect();
    let buffer = Buffer::new(None, text.clone());
    let count = buffer.contents().chars().count();
    let (ignore, smart) = (random.below(2) == 0, random.below(2) == 0);
    let position = TextPosition::new(random.below(6), random.below(12));
    let (start, end) = (random.below(count + 2), random.below(count + 3));
    let under = SelectionSet::range_at_cursor(&buffer, position).map(|range| [range.start, range.end]);
    let (how, set) = match random.below(3) {
        0 => ("literal", SelectionSet::from_literal_range(&buffer, CharRange::new(start, end), ignore, smart)),
        _ => ("cursor", SelectionSet::from_cursor(&buffer, position, ignore, smart)),
    };
    let start = json!({
        "text": text, "cursor": [position.line, position.character], "ignorecase": ignore, "smartcase": smart, "how": how,
        "range": [start, end], "under": under,
    });
    let Some(mut set) = set else {
        return json!({"start": start, "steps": null});
    };
    let mut steps = vec![json!(["start", state(&set, &buffer)])];
    for _ in 0..10 {
        let name = match random.below(7) {
            0 | 1 => {
                set.select_next();
                json!("next")
            }
            2 => {
                set.select_previous();
                json!("previous")
            }
            3 => {
                set.skip_active();
                json!("skip")
            }
            4 => {
                if !set.remove_active() {
                    steps.push(json!(["remove", null]));
                    break;
                }
                json!("remove")
            }
            5 => {
                let at = random.below(count + 1);
                let range = CharRange::new(at, (at + random.below(4)).min(count));
                set.add_or_activate(range);
                json!(["add", range.start, range.end])
            }
            _ => {
                let mut ranges = set.selected_ranges();
                ranges.push(CharRange::new(count, count));
                let active = random.below(ranges.len() + 1);
                let given: Vec<[usize; 2]> = ranges.iter().map(|range| [range.start, range.end]).collect();
                set.replace_ranges(ranges, active);
                json!(["replace", given, active])
            }
        };
        steps.push(json!([name, state(&set, &buffer)]));
    }
    json!({"start": start, "steps": steps})
}

fn state(set: &SelectionSet, buffer: &Buffer) -> Value {
    let ranges: Vec<[usize; 2]> = set.ranges().map(|range| [range.start, range.end]).collect();
    let texts: Vec<[usize; 4]> = set
        .text_ranges(buffer)
        .iter()
        .map(|range| [range.start.line, range.start.character, range.end.line, range.end.character])
        .collect();
    let active = set.active_range();
    json!([ranges, [active.start, active.end], set.active_selection(), texts])
}

const FOLDERS: [&str; 8] = ["", "src/", "src/ui/", "docs/", ".hidden/", "target/", "a b/", "世界/"];
const NAMES: [&str; 16] = [
    "main.rs", "Main.rs.bak", "editor.rs", "README.md", "readme", "picker_matching.rs", ".env", "naïve.txt", "notes.log", "mod.rs", "lib.rs", "build",
    "Cargo.toml", "x", "ui.rs", "src",
];
const QUERIES: [&str; 14] = ["", " ", "rs", "main", "main.rs", "ui rs", "src", "README", "e", "zzz", "Ed", "mod.rs src", "世", "nAive"];

/// A small project on the disk. The answers only have relative paths.
fn paths(seed: u64) -> anyhow::Result<Value> {
    let random = &mut Random(seed * 32_452_843 + 7);
    let folder = tempfile::tempdir()?;
    let mut files = std::collections::BTreeMap::new();
    for _ in 0..3 + random.below(20) {
        let name = format!("{}{}", FOLDERS[random.below(FOLDERS.len())], NAMES[random.below(NAMES.len())]);
        files.insert(name, "");
    }
    if random.below(2) == 0 {
        files.insert(".gitignore".to_string(), "target/\n*.log\n");
        std::fs::create_dir(folder.path().join(".git"))?;
    }
    if random.below(3) == 0 {
        files.insert(".ignore".to_string(), "docs\n!notes.log\n");
    }
    let mut written = Vec::new();
    for (name, text) in files {
        let path = folder.path().join(&name);
        // A folder can have the name of a file.
        let made = path.parent().is_none_or(|parent| std::fs::create_dir_all(parent).is_ok()) && !path.is_dir();
        if made && std::fs::write(&path, text).is_ok() {
            written.push(json!([name, text]));
        }
    }
    let mut lists = Vec::new();
    for bits in 0..8 {
        let options = WorkspacePathOptions { hidden: bits & 1 > 0, ignored: bits & 2 > 0, directories: bits & 4 > 0, max_entries: None };
        let (entries, truncated) = discover_workspace_paths(folder.path(), options)?;
        lists.push(json!([options.hidden, options.ignored, options.directories, entries, truncated]));
    }
    let mut cache = TreePathCache::default();
    let tree = cache.for_root(folder.path());
    let searches: Vec<Value> = QUERIES
        .iter()
        .flat_map(|query| [false, true].map(|only| (query, only)))
        .map(|(query, only)| json!(tree.search(query, only)))
        .collect();
    Ok(json!({"git": folder.path().join(".git").is_dir(), "files": written, "lists": lists, "searches": searches}))
}
