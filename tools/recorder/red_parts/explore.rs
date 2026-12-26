//! Writes down what red's code exploring answers, for `red/syntax/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/explore.rs`, where it can ask private code.
use std::path::Path;

use serde_json::{json, Value};

use super::colors::at_once;
use super::samples::{hash, random_edit, read, REAL, SAMPLES};
use super::{lines, Random};
use crate::explore::*;
use crate::highlighter::LanguageRegistry;

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let registry = LanguageRegistry::bundled();
    let mut files: Vec<(&str, &str)> = SAMPLES.to_vec();
    files.push(REAL[6]);
    let rows = at_once(files, |(file, language)| {
        let text = read(folder, file)?;
        let mut row = json!({"file": file, "language": language, "analysis": analysis(&analyze(&registry, language, &text))});
        let mut random = Random(text.len() as u64);
        let mut text = text;
        let edits: Vec<_> = (0..12).map(|_| {
            let edit = random_edit(&mut random, &text, 0, text.len());
            text.replace_range(edit.start..edit.end, edit.text);
            let answer = analysis(&analyze(&registry, language, &text));
            json!([edit.start, edit.end, edit.text, hash(&answer.to_string())])
        }).collect();
        row["edits"] = json!(edits);
        Ok(row)
    })?;
    std::fs::write(folder.join("explore.jsonl"), lines(rows))?;
    let sessions = at_once((0..12).collect(), |seed| session(folder, &registry, seed))?;
    std::fs::write(folder.join("explore_sessions.jsonl"), lines(sessions)).map_err(Into::into)
}

fn analyze(registry: &LanguageRegistry, language: &str, source: &str) -> Analysis {
    let language = Some(language.to_string());
    let answer = spawn_buffer_parse(
        "file".to_string(),
        1,
        language,
        source.to_string(),
        registry.clone(),
        #[cfg(test)]
        None,
    );
    answer.recv().expect("an answer").analysis
}

fn span(span: Span) -> Value {
    json!([span.start_byte, span.end_byte, span.start_line, span.start_col, span.end_line, span.end_col])
}

/// The syntax nodes are many, so only their number and hash are written.
fn analysis(found: &Analysis) -> Value {
    let calls = |function: Option<usize>| {
        let calls = function.map_or(&found.calls, |index| &found.functions[index].calls);
        calls.iter().map(|call| json!([call.name, call.path, span(call.call), span(call.callee), call.is_macro, call.syscall])).collect::<Vec<_>>()
    };
    let syntax: Vec<_> = found.syntax.iter().map(|node| json!([node.kind, span(node.span)])).collect();
    json!({
        "language": found.language, "note": found.note, "line_starts": found.line_starts.len(),
        "names": found.names.iter().map(|name| json!([name.name, span(name.span), name.parent_kind, name.role.label()])).collect::<Vec<_>>(),
        "definitions": found.definitions.iter().map(|def| {
            json!([def.name, def.kind, span(def.name_span), span(def.body), def.signature, def.return_type])
        }).collect::<Vec<_>>(),
        "functions": found.functions.iter().enumerate().map(|(index, function)| {
            json!([function.name, span(function.span), span(function.signature), function.return_type, calls(Some(index))])
        }).collect::<Vec<_>>(),
        "calls": calls(None),
        "bindings": found.bindings.iter().map(|binding| json!([binding.name, binding.type_name, span(binding.span)])).collect::<Vec<_>>(),
        "syntax": [json!(syntax.len()), json!(hash(&json!(syntax).to_string()))],
    })
}

fn jump(jump: &Jump) -> Value {
    json!([jump.label, jump.file, jump.line, jump.column])
}

fn jumped(answer: Result<Jump, String>) -> Value {
    answer.map_or_else(|error| json!(error), |to| jump(&to))
}

fn view(view: &View) -> Value {
    json!({
        "language": view.language, "note": view.note, "function": view.in_function, "file": view.in_file, "key": view.file_key,
        "name": [json!(view.cursor_name), json!(view.cursor_role), json!(view.cursor_syntax), json!(view.in_function_count)],
        "definition": view.definition.as_ref().map(|def| json!([def.label, def.kind, def.file, def.line, def.column, def.signature, def.refs])),
        "references": view.references.iter().map(|to| json!([to.label, to.file, to.line, to.column, to.detail, to.current])).collect::<Vec<_>>(),
        "following": view.following, "follow_spans": view.follow_spans.iter().map(|at| span(*at)).collect::<Vec<_>>(),
        "trail": view.trail.iter().map(jump).collect::<Vec<_>>(), "trail_at": view.trail_at,
        "skeleton": view.skeleton, "pr_mode": view.pr_mode,
        "index": [&view.pr_summary, &view.index_summary, &view.index_note],
        "badges": view.badges,
        "dim": view.dim.as_ref().map(|dim| json!([
            span(dim.zone), dim.keep.iter().map(|at| span(*at)).collect::<Vec<_>>(), dim.holes.iter().map(|at| span(*at)).collect::<Vec<_>>(),
        ])),
        "line_starts": view.line_starts.len(),
        "outline": view.outline.as_ref().map(|found| found.iter().map(|to| json!([to.title, to.line])).collect::<Vec<_>>()),
        "outline_active": view.outline_active,
    })
}

/// Files that share names, so that definitions and references cross from one to the other.
const PROJECT: [(&str, &str, &str); 4] = [
    ("src/shapes.rs", "rust", "pub struct Point { x: f64 }\npub fn area(point: &Point) -> f64 { point.x }\npub fn show(point: &Point) { print(area(point)); }\n"),
    ("src/use.rs", "rust", "use shapes::Point;\nfn run(size: Point) -> Point {\n    let total: Point = grow(area(&size));\n    show(&total);\n    if total.x > 1.0 {\n        return run(total);\n    }\n    unsafe { libc::write(1, area(&total), 2) };\n    total\n}\nfn grow(by: f64) -> Point { Point { x: by } }\n"),
    ("lib/area.py", "python", "def area(point):\n    return point.x\n\nclass Point:\n    def show(self):\n        return area(self)\n"),
    ("notes.md", "markdown", "# One\n\ntext\n\n## Two\n\n```rust\nfn area() {}\n```\n"),
];

/// Random questions and actions. Each step has the action, its answer, and what the reader would see.
fn session(folder: &Path, registry: &LanguageRegistry, seed: usize) -> anyhow::Result<Value> {
    let mut random = Random(seed as u64 + 301);
    let rust = read(folder, "samples/rust.rs")?;
    let mut files: Vec<(&str, &str, String)> = PROJECT.iter().map(|(key, language, text)| (*key, *language, text.to_string())).collect();
    files.push(("src/sample.rs", "rust", rust));
    let mut session = Session::default();
    session.enabled = true;
    let mut steps = Vec::new();
    let mut open = random.below(files.len());
    let (mut revision, mut line, mut column) = (0, 0, 0);
    for step in 0..60 {
        let choice = if step == 0 { 0 } else { random.below(14) };
        let (action, answer) = match choice {
            0 => {
                open = random.below(files.len());
                revision += 1;
                let (key, language, source) = &files[open];
                session.sync(SyncInput { key, revision, language: Some(language), source, registry });
                (json!(["sync", key, revision]), Value::Null)
            }
            1 => {
                let (key, language, source) = &files[random.below(files.len())];
                session.ingest_source(key, source, language, registry);
                (json!(["ingest", key]), Value::Null)
            }
            2 => {
                let edit = random_edit(&mut random, &files[open].2, 0, files[open].2.len());
                files[open].2.replace_range(edit.start..edit.end, edit.text);
                revision += 1;
                let (key, language, source) = &files[open];
                session.sync(SyncInput { key, revision, language: Some(language), source, registry });
                (json!(["edit", key, revision, edit.start, edit.end, edit.text]), Value::Null)
            }
            3 => (json!(["follow"]), json!(session.toggle_follow(line, column).unwrap_or_else(|error| error))),
            4 => {
                session.skeleton = !session.skeleton;
                (json!(["skeleton", session.skeleton]), Value::Null)
            }
            5 | 6 => (json!(["reference", choice == 5]), jumped(session.step_reference(line, column, choice == 5))),
            7 => (json!(["definition"]), jumped(session.definition_jump(line, column))),
            8 => (json!(["type"]), jumped(session.type_jump(line, column))),
            9 => {
                let place = |name: &str, line| Jump { label: name.to_string(), file: "src/use.rs".to_string(), line, column: 1 };
                let (from, to) = (place("from", line), place("to", random.below(4)));
                let action = json!(["jump", jump(&from), jump(&to)]);
                session.record_jump(from, to);
                (action, Value::Null)
            }
            10 => (json!(["back"]), json!(session.back().as_ref().map(jump))),
            11 => (json!(["forward"]), json!(session.forward().as_ref().map(jump))),
            _ => {
                let lines: Vec<_> = files[open].2.split('\n').collect();
                line = random.below(lines.len());
                column = random.below(lines[line].chars().count() + 1);
                (json!(["move", line, column]), Value::Null)
            }
        };
        steps.push(json!({"action": action, "answer": answer, "view": view(&session.view(line, column))}));
    }
    Ok(json!({"files": PROJECT.map(|(key, language, text)| [key, language, text]), "sample": "samples/rust.rs", "steps": steps}))
}
