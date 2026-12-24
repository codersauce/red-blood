//! Writes down red's text objects and indentation, for `red/syntax/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/structure.rs`, where it can ask private code.
use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Value};

use super::colors::at_once;
use super::samples::{hash, random_edit, read, REAL, SAMPLES};
use super::{lines, Random};
use crate::buffer::Buffer;
use crate::editing::TextObjectScope;
use crate::highlighter::LanguageRegistry;
use crate::indent::IndentDecision;
use crate::syntax_indent::{IndentReason, IndentRequest, SyntaxIndentation};
use crate::textobjects::{SyntaxObjectKind, SyntaxTextObjectService};
use crate::undo::{TextPosition, TextRange};

const KINDS: [SyntaxObjectKind; 5] = [
    SyntaxObjectKind::Call, SyntaxObjectKind::Function, SyntaxObjectKind::Class, SyntaxObjectKind::Comment, SyntaxObjectKind::Parameter,
];
const EDITS: usize = 40;

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let registry = Arc::new(LanguageRegistry::bundled());
    let samples: Vec<_> = SAMPLES.iter().enumerate().collect();
    let all: Vec<_> = SAMPLES.iter().chain(&REAL).enumerate().collect();
    let objects = at_once(samples.clone(), |(_, (file, language))| Ok(json!({
        "file": file, "language": language, "answers": object_answers(&registry, language, &read(folder, file)?),
    })))?;
    std::fs::write(folder.join("objects.jsonl"), lines(objects))?;
    let edits = at_once(all.clone(), |(seed, (file, language))| object_edits(&registry, seed, file, language, &read(folder, file)?))?;
    std::fs::write(folder.join("object_edits.jsonl"), lines(edits))?;
    let indents = at_once(all.clone(), |(_, (file, language))| Ok(json!({
        "file": file, "language": language, "answers": indent_answers(&registry, language, &read(folder, file)?),
    })))?;
    std::fs::write(folder.join("indents.jsonl"), lines(indents))?;
    let edits = at_once(all, |(seed, (file, language))| indent_edits(&registry, seed, file, language, &read(folder, file)?))?;
    std::fs::write(folder.join("indent_edits.jsonl"), lines(edits))
        .map_err(Into::into)
}

fn at(position: TextPosition) -> Value {
    json!([position.line, position.character])
}

fn span(range: TextRange) -> Value {
    json!([range.start.line, range.start.character, range.end.line, range.end.character])
}

/// The answer, null for none, or the text of an error.
fn told<T>(answer: anyhow::Result<Option<T>>, write: impl Fn(T) -> Value) -> Value {
    match answer {
        Ok(found) => found.map_or(Value::Null, write),
        Err(error) => json!(format!("{error:#}")),
    }
}

/// For each kind of object: around and inside it, the next, the one after, the last and the one before, and swaps with
/// the next and the last one.
fn object_questions(service: &mut SyntaxTextObjectService, buffer: &Buffer, language: &str, position: TextPosition) -> Value {
    let answers = KINDS.map(|kind| {
        let mut row = Vec::new();
        for scope in [TextObjectScope::Around, TextObjectScope::Inner] {
            row.push(told(service.select(buffer, language, position, kind, scope), |object| json!([span(object.range), object.linewise])));
        }
        for (backward, count) in [(false, 1), (false, 2), (true, 1), (true, 2)] {
            row.push(told(service.motion_target(buffer, language, position, kind, backward, count), at));
        }
        for backward in [false, true] {
            row.push(told(service.swap_ranges(buffer, language, position, kind, backward), |(one, two)| json!([span(one), span(two)])));
        }
        json!(row)
    });
    json!([at(position), answers])
}

/// The first and the last character of each line, and every fourth in between.
fn positions(text: &str) -> Vec<TextPosition> {
    let mut positions = Vec::new();
    for (line, content) in text.split('\n').enumerate() {
        let count = content.chars().count();
        let first = count - content.trim_start().chars().count();
        positions.extend((first..count).step_by(4).chain([0, count.saturating_sub(1)]).map(|character| TextPosition::new(line, character)));
    }
    positions.sort_by_key(|position| (position.line, position.character));
    positions.dedup();
    positions
}

fn object_answers(registry: &Arc<LanguageRegistry>, language: &str, text: &str) -> Vec<Value> {
    let mut service = SyntaxTextObjectService::new(Arc::clone(registry));
    let buffer = Buffer::new(None, text.to_string());
    positions(text).into_iter().map(|position| object_questions(&mut service, &buffer, language, position)).collect()
}

/// Every edit gets a buffer of its own, so red parses each text from scratch, as it does after an edit.
fn object_edits(registry: &Arc<LanguageRegistry>, seed: usize, file: &str, language: &str, text: &str) -> anyhow::Result<Value> {
    let mut service = SyntaxTextObjectService::new(Arc::clone(registry));
    let mut text = text.to_string();
    let mut random = Random(seed as u64 + 101);
    let mut steps = Vec::new();
    for _ in 0..EDITS {
        let edit = random_edit(&mut random, &text, 0, text.len());
        text.replace_range(edit.start..edit.end, edit.text);
        let buffer = Buffer::new(None, text.clone());
        let places = positions(&text);
        let asked: Vec<_> = (0..3).map(|_| places[random.below(places.len())]).collect();
        let answers: Vec<_> = asked.into_iter().map(|position| object_questions(&mut service, &buffer, language, position)).collect();
        steps.push(json!({"edit": [edit.start, edit.end, edit.text], "answers": answers}));
    }
    Ok(json!({"file": file, "language": language, "steps": steps}))
}

fn columns(decision: IndentDecision) -> Value {
    match decision {
        IndentDecision::Keep => Value::Null,
        IndentDecision::Columns(columns) => json!(columns),
    }
}

/// For one line: its columns on a new line and after typing, and whether it's in a comment or a text that's left alone.
fn indent_questions(service: &mut SyntaxIndentation, buffer: &Buffer, language: &str, text: &str, line: usize) -> Value {
    let (id, revision) = (buffer.id(), buffer.revision());
    let mut answers = vec![json!(line)];
    for (shift, tab, reason) in [(4, 4, IndentReason::NewLine), (4, 4, IndentReason::Typed), (2, 8, IndentReason::NewLine)] {
        answers.push(columns(service.indent(IndentRequest {
            id, revision, language, source: text, line, shift_stops: &shift.into(), tab_width: &tab.into(), reason,
        })));
    }
    answers.push(json!(service.line_is_ignored(id, revision, language, text, line)));
    json!(answers)
}

fn split_pairs(service: &mut SyntaxIndentation, buffer: &Buffer, language: &str, text: &str) -> Vec<usize> {
    text.char_indices()
        .map(|(at, _)| at)
        .filter(|at| service.split_pair(buffer.id(), buffer.revision(), language, text, *at))
        .collect()
}

fn indent_answers(registry: &Arc<LanguageRegistry>, language: &str, text: &str) -> Value {
    let mut service = SyntaxIndentation::new(Arc::clone(registry));
    let buffer = Buffer::new(None, text.to_string());
    let rows: Vec<_> = (0..text.split('\n').count() + 1).map(|line| indent_questions(&mut service, &buffer, language, text, line)).collect();
    // Asking about each character takes long, so only do it for the short files.
    let pairs = if text.len() < 4_000 { json!(split_pairs(&mut service, &buffer, language, text)) } else { Value::Null };
    json!({"lines": rows, "pairs": pairs})
}

/// `answers` come from an indenter that has never seen the text, and `kept` from the one that followed all edits, if
/// they differ. All lines get asked, and five of them are written down.
fn indent_edits(registry: &Arc<LanguageRegistry>, seed: usize, file: &str, language: &str, text: &str) -> anyhow::Result<Value> {
    let mut kept = SyntaxIndentation::new(Arc::clone(registry));
    let mut buffer = Buffer::new(None, text.to_string());
    let mut text = text.to_string();
    let mut random = Random(seed as u64 + 201);
    let mut steps = Vec::new();
    for _ in 0..EDITS {
        let edit = random_edit(&mut random, &text, 0, text.len());
        let range = TextRange { start: position(&text, edit.start), end: position(&text, edit.end) };
        buffer.replace_range_raw(range, edit.text);
        text.replace_range(edit.start..edit.end, edit.text);
        anyhow::ensure!(buffer.contents() == text, "the buffer went its own way");
        let count = text.split('\n').count();
        let mut fresh = SyntaxIndentation::new(Arc::clone(registry));
        let ask = |service: &mut SyntaxIndentation| -> Vec<Value> {
            (0..count).map(|line| indent_questions(service, &buffer, language, &text, line)).collect()
        };
        let (answers, followed) = (ask(&mut fresh), ask(&mut kept));
        let mut picked: Vec<_> = (0..5).map(|_| random.below(count)).collect();
        picked.sort();
        picked.dedup();
        let written: Vec<_> = picked.into_iter().map(|line| answers[line].clone()).collect();
        let mut step = json!({"edit": [edit.start, edit.end, edit.text], "answers": written, "hash": hash(&json!(answers).to_string())});
        if answers != followed {
            step["kept"] = json!(hash(&json!(followed).to_string()));
        }
        steps.push(step);
    }
    Ok(json!({"file": file, "language": language, "steps": steps}))
}

pub fn position(text: &str, byte: usize) -> TextPosition {
    let before = &text[..byte];
    let line_start = before.rfind('\n').map_or(0, |at| at + 1);
    TextPosition::new(before.matches('\n').count(), before[line_start..].chars().count())
}
