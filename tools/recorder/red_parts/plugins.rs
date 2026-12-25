//! Writes down what red's plugin host answers, for `red/plugin/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/plugins.rs`.
use std::path::Path;

mod calls;
mod companions;
mod files;
mod lifecycle;
mod models;
mod panels;
mod printed;
mod processes;
mod samples;
mod screens;
mod workspaces;

/// What Rust prints for a value, as JSON.
pub(crate) fn told<T: std::fmt::Debug>(value: &T) -> serde_json::Value {
    printed::to_json(&format!("{value:?}"))
}

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    std::fs::write(folder.join("calls.jsonl"), super::lines(runtime.block_on(calls::answers())?))?;
    std::fs::write(folder.join("companions.jsonl"), super::lines(runtime.block_on(companions::answers())?))?;
    std::fs::write(folder.join("lifecycle.jsonl"), super::lines(runtime.block_on(lifecycle::answers())?))?;
    std::fs::write(folder.join("models.jsonl"), super::lines(models::answers()?))?;
    std::fs::write(folder.join("panels.jsonl"), super::lines(panels::answers()?))?;
    std::fs::write(folder.join("processes.jsonl"), super::lines(processes::answers()?))?;
    std::fs::write(folder.join("rpc.jsonl"), super::lines(runtime.block_on(crate::editor::recorder::rpc::answers())?))?;
    std::fs::write(folder.join("workspaces.jsonl"), super::lines(workspaces::answers()?))?;
    Ok(())
}

/// File operations happen in the current folder, so they run alone.
pub fn files(folder: &Path) -> anyhow::Result<()> {
    std::fs::write(folder.join("files.jsonl"), super::lines(files::answers()?))?;
    Ok(())
}
