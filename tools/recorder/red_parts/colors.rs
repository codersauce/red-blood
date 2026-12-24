//! Writes down how red colors a text, for `red/syntax/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/colors.rs`, where it can ask private code.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};
use std::thread;

use serde_json::{json, Value};

use super::samples::{distinct_theme, hash, random_edit, read, REAL, SAMPLES};
use super::{lines, Random};
use crate::highlighter::{Highlighter, LanguageRegistry, StyleInfo};
use crate::theme::{recorder::bundled_theme, recorder::style, Theme};

const EDITS: usize = 60;

pub static REGISTRY: LazyLock<Arc<LanguageRegistry>> = LazyLock::new(|| Arc::new(LanguageRegistry::bundled()));

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::write(folder.join("colors.jsonl"), lines(whole_files(folder)?))?;
    std::fs::write(folder.join("color_edits.jsonl"), lines(edited_files(folder)?))?;
    Ok(())
}

fn whole_files(folder: &Path) -> anyhow::Result<Vec<Value>> {
    let distinct = distinct_theme(folder)?;
    let mut rows = Vec::new();
    for (name, theme) in [("distinct", &distinct), ("mocha.json", &bundled_theme("mocha.json")?), ("default", &Theme::default())] {
        let mut highlighter = Highlighter::new(theme)?;
        for (file, language) in SAMPLES.iter().chain(if name == "distinct" { &REAL[..] } else { &[] }) {
            let spans = highlighter.highlight(language, &read(folder, file)?)?;
            let mut styles = BTreeMap::new();
            let spans: Vec<_> = spans.iter().map(|span| {
                let next = styles.len();
                json!([span.start, span.end, *styles.entry(style(&span.style)).or_insert(next)])
            }).collect();
            let mut names = vec![""; styles.len()];
            styles.iter().for_each(|(style, index)| names[*index] = style);
            rows.push(json!({"file": file, "language": language, "theme": name, "styles": names, "spans": spans}));
        }
    }
    Ok(rows)
}

pub fn spans_hash(spans: &[StyleInfo]) -> String {
    hash(&spans.iter().map(|span| format!("{} {} {}\n", span.start, span.end, style(&span.style))).collect::<String>())
}

/// `hash` is what a highlighter answers that has never seen the text before. `kept` is what the one says that
/// followed all edits, if it differs.
fn edited_files(folder: &Path) -> anyhow::Result<Vec<Value>> {
    let theme = distinct_theme(folder)?;
    let edit_file = |seed: usize, file: &str, language: &str| -> anyhow::Result<Value> {
        let mut text = read(folder, file)?;
        let mut random = Random(seed as u64 + 1);
        let mut kept = Highlighter::with_registry(&theme, Arc::clone(&REGISTRY))?;
        kept.highlight(language, &text)?;
        let mut steps = Vec::new();
        for _ in 0..EDITS {
            let edit = random_edit(&mut random, &text, 0, text.len());
            text.replace_range(edit.start..edit.end, edit.text);
            let fresh = Highlighter::with_registry(&theme, Arc::clone(&REGISTRY))?.highlight(language, &text)?;
            let followed = spans_hash(&kept.highlight(language, &text)?);
            let mut step = json!({"edit": [edit.start, edit.end, edit.text], "spans": fresh.len(), "hash": spans_hash(&fresh)});
            if step["hash"] != followed.as_str() {
                step["kept"] = json!(followed);
            }
            steps.push(step);
        }
        Ok(json!({"file": file, "language": language, "steps": steps}))
    };
    at_once(SAMPLES.iter().chain(&REAL).enumerate().collect(), |(seed, (file, language))| edit_file(seed, file, language))
}

/// Answers in the order of the questions, eight at a time.
pub fn at_once<T: Copy + Sync + Send>(
    questions: Vec<T>, ask: impl Fn(T) -> anyhow::Result<Value> + Sync,
) -> anyhow::Result<Vec<Value>> {
    let mut rows = Vec::new();
    for group in questions.chunks(8) {
        let answers = thread::scope(|scope| {
            let threads: Vec<_> = group.iter().map(|question| scope.spawn(|| ask(*question))).collect();
            threads.into_iter().map(|thread| thread.join().expect("a recorder's thread ended early")).collect::<Vec<_>>()
        });
        for answer in answers {
            rows.push(answer?);
        }
    }
    Ok(rows)
}
