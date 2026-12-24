//! Writes down how red colors the visible rows while someone scrolls and types, for `red/syntax/fixtures`. Part of
//! `tools/recorder`, not of red. `setup` puts it at `src/editor/recorder/viewport.rs`.
use std::path::Path;

use serde_json::{json, Value};

use super::super::*;
use crate::recorder::colors::at_once;
use crate::recorder::samples::{distinct_theme, hash, random_edit, read, REAL, SAMPLES};
use crate::recorder::structure::position;
use crate::recorder::{lines, Random};
use crate::theme::recorder::style;

const STEPS: usize = 80;
const HEIGHT: usize = 20;

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let files: Vec<_> = SAMPLES.iter().chain(&REAL).enumerate().collect();
    let rows = at_once(files, |(seed, (file, language))| scroll_and_type(folder, seed, file, language))?;
    std::fs::write(folder.join("viewports.jsonl"), lines(rows)).map_err(Into::into)
}

fn editor(theme: &Theme, language: &str, text: &str) -> anyhow::Result<Editor> {
    let config = Config::default();
    let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
    let mut buffer = Buffer::new(None, text.to_string());
    buffer.set_syntax_selection(SyntaxSelection::Language(language.to_string()));
    let mut editor = Editor::with_size(lsp, 80, HEIGHT + 2, config, theme.clone(), vec![buffer])?;
    editor.test_disable_terminal_output();
    Ok(editor)
}

fn written(spans: &[HighlightSpan]) -> Vec<String> {
    spans.iter().map(|span| format!("{} {} {} {} {}", span.start, span.end, span.order, span.priority, style(&span.style))).collect()
}

/// `parsed` is the first line that red's highlighter read, and the number of lines. `spans` are written at every tenth
/// step, and their hash always. `fresh` is the hash from a highlighter that has only seen that part, if it differs.
fn scroll_and_type(folder: &Path, seed: usize, file: &str, language: &str) -> anyhow::Result<Value> {
    let theme = distinct_theme(folder)?;
    let mut text = read(folder, file)?;
    // The samples fit on two screens, so the second copy gives them somewhere to scroll to.
    let copies = if file.starts_with("samples") { 3 } else { 1 };
    text = text.repeat(copies);
    let mut random = Random(seed as u64 + 401);
    let mut editor = editor(&theme, language, &text)?;
    let mut top = 0;
    let mut steps = Vec::new();
    for step in 0..STEPS {
        let count = editor.buffer_manager[0].len();
        let mut row = json!({});
        match random.below(8) {
            0 => top = random.below(count),
            1 | 2 => top = (top + 1 + random.below(5)).min(count - 1),
            3 => top = top.saturating_sub(1 + random.below(5)),
            _ => {
                let starts: Vec<_> = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
                let from = starts[top.min(starts.len() - 1)];
                let to = starts.get(top + HEIGHT).copied().unwrap_or(text.len());
                let edit = random_edit(&mut random, &text, from, to);
                let range = TextRange { start: position(&text, edit.start), end: position(&text, edit.end) };
                editor.buffer_manager[0].replace_range_raw(range, edit.text);
                text.replace_range(edit.start..edit.end, edit.text);
                anyhow::ensure!(editor.buffer_manager[0].contents() == text, "the buffer went its own way");
                row["edit"] = json!([edit.start, edit.end, edit.text]);
                top = top.min(editor.buffer_manager[0].len() - 1);
            }
        }
        let spans = written(&editor.viewport_highlight_spans(0, top, HEIGHT)?);
        row["top"] = json!(top);
        row["hash"] = json!(hash(&spans.join("\n")));
        if let Some(entry) = editor.highlight_cache.get(&0) {
            let (start, count) = (entry.start_line, entry.line_offsets.len() - 1);
            row["parsed"] = json!([start, count]);
            let fresh = fresh_spans(&editor, &theme, language, top)?;
            if fresh != spans {
                row["fresh"] = json!(hash(&fresh.join("\n")));
            }
        }
        if step % 10 == 0 {
            row["spans"] = json!(spans);
        }
        steps.push(row);
    }
    Ok(json!({"file": file, "copies": copies, "language": language, "height": HEIGHT, "steps": steps}))
}

/// The same lines as in the cache, parsed by a new highlighter, and cut like `viewport_highlight_spans` does.
fn fresh_spans(editor: &Editor, theme: &Theme, language: &str, top: usize) -> anyhow::Result<Vec<String>> {
    let entry = &editor.highlight_cache[&0];
    let buffer = &editor.buffer_manager[0];
    let (text, offsets) = buffer.line_range_contents_with_offsets(entry.start_line, entry.start_line + entry.line_offsets.len() - 1);
    let end = (top + HEIGHT).min(buffer.len());
    let at = |line: usize| offsets[(line - entry.start_line).min(offsets.len() - 1)];
    let (start_byte, end_byte) = (at(top), at(end));
    let registry = Arc::clone(&crate::recorder::colors::REGISTRY);
    let mut spans = style_info_to_highlight_spans(Highlighter::with_registry(theme, registry)?.highlight(language, &text)?);
    spans.retain(|span| span.end > start_byte && span.start < end_byte);
    for span in &mut spans {
        span.start = span.start.saturating_sub(start_byte);
        span.end -= start_byte;
    }
    Ok(written(&spans))
}
