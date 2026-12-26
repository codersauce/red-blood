//! What red's agent layer answers without the editor and without a real agent, for `red/agent/fixtures`.
mod history;
mod ignored;
pub mod images;
mod ledger;
mod project;
mod tools;

use std::path::Path;

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/agent/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("ledger.jsonl"), super::lines(ledger::sessions()?))?;
    std::fs::write(folder.join("definitions.jsonl"), super::lines(tools::definitions()))?;
    std::fs::write(folder.join("calls.jsonl"), super::lines(tools::calls()))?;
    std::fs::write(folder.join("terminal_calls.jsonl"), super::lines(tools::terminal_calls()))?;
    std::fs::write(folder.join("terminal_activities.jsonl"), super::lines(tools::terminal_activities()))?;
    std::fs::write(folder.join("inline_results.jsonl"), super::lines(tools::inline_results()))?;
    std::fs::write(folder.join("edits.jsonl"), super::lines(tools::edits()))?;
    std::fs::write(folder.join("activities.jsonl"), super::lines(tools::activities()))?;
    std::fs::write(folder.join("tool_errors.jsonl"), super::lines(tools::errors()))?;
    std::fs::write(folder.join("inline_histories.jsonl"), super::lines(history::histories()))?;
    std::fs::write(folder.join("change_summaries.jsonl"), super::lines(history::change_summaries()))?;
    std::fs::write(folder.join("conversations.jsonl"), super::lines(history::conversations()))?;
    std::fs::write(folder.join("typed_prompts.jsonl"), super::lines(history::typed_prompts()))?;
    let runtime = tokio::runtime::Runtime::new()?;
    std::fs::write(folder.join("pane_calls.jsonl"), super::lines(runtime.block_on(project::pane_calls())))?;
    std::fs::write(folder.join("ignored_paths.jsonl"), super::lines(ignored::ignored()?))?;
    let work = tempfile::Builder::new().prefix("red-images").tempdir()?;
    let work = work.path().canonicalize()?;
    images::write(&work)?;
    std::fs::write(folder.join("image_files.json"), serde_json::to_string_pretty(&images::files(&work))? + "\n")?;
    std::fs::write(folder.join("image_texts.jsonl"), super::lines(images::texts()))?;
    std::fs::write(folder.join("image_paths.jsonl"), super::lines(images::paths(&work)?))?;
    std::fs::write(folder.join("projects.jsonl"), super::lines(runtime.block_on(project::projects())))?;
    Ok(())
}
