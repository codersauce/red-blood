//! What red says to the programs of its agents, and what it makes of their answers, for `red/providers/fixtures`.
//! The programs are stand-ins that the recorder plays. No real agent runs, and no real home folder gets read.
mod codex;
mod told;
mod wire;

use std::path::Path;

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/providers/fixtures");
    std::fs::create_dir_all(&folder)?;
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build()?;
    let work = tempfile::Builder::new().prefix("red-providers").tempdir()?;
    let work = work.path().canonicalize()?;
    std::fs::write(folder.join("codex_texts.json"), serde_json::to_string_pretty(&codex::texts())? + "\n")?;
    std::fs::write(folder.join("codex_sessions.jsonl"), super::lines(runtime.block_on(codex::sessions(&work))?))?;
    std::fs::write(folder.join("codex_starts.jsonl"), super::lines(runtime.block_on(codex::starts(&work))?))?;
    runtime.shutdown_background();
    Ok(())
}
