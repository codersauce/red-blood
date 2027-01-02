//! What red says to the programs of its agents, and what it makes of their answers, for `red/providers/fixtures`.
//! The programs are stand-ins that the recorder plays. No real agent runs, and no real home folder gets read.
mod claude;
mod codex;
mod facade;
mod told;
pub mod wire;

use std::path::Path;

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/providers/fixtures");
    std::fs::create_dir_all(&folder)?;
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build()?;
    let work = tempfile::Builder::new().prefix("red-providers").tempdir()?;
    let work = work.path().canonicalize()?;
    codex::folders(&work)?;
    super::agents::images::write(&work)?;
    // `RED_PROVIDER=claude`, `codex` or `facade` records only that part.
    let only = std::env::var("RED_PROVIDER").unwrap_or_default();
    let wants = |part: &str| only.is_empty() || only == part;
    // red takes Claude's settings folder from here, never from the user's home.
    std::env::set_var("CLAUDE_CONFIG_DIR", claude::settings(&work));
    if wants("codex") {
        std::fs::write(folder.join("codex_texts.json"), serde_json::to_string_pretty(&codex::texts())? + "\n")?;
        std::fs::write(folder.join("codex_sessions.jsonl"), super::lines(runtime.block_on(codex::sessions(&work))?))?;
        std::fs::write(folder.join("codex_starts.jsonl"), super::lines(runtime.block_on(codex::starts(&work))?))?;
    }
    if wants("claude") {
        std::fs::write(folder.join("claude_texts.json"), serde_json::to_string_pretty(&claude::texts())? + "\n")?;
        for (name, rules_answered) in [("claude_sessions", false), ("claude_answered_sessions", true)] {
            let sessions = runtime.block_on(claude::sessions(&work, rules_answered))?;
            std::fs::write(folder.join(format!("{name}.jsonl")), super::lines(sessions))?;
        }
        std::fs::write(folder.join("claude_starts.jsonl"), super::lines(runtime.block_on(claude::starts(&work))?))?;
        std::fs::write(folder.join("claude_history.jsonl"), super::lines(runtime.block_on(claude::history(&work))?))?;
    }
    if wants("facade") {
        std::fs::write(folder.join("provider_scenes.jsonl"), super::lines(runtime.block_on(facade::provider_scenes(&work))?))?;
        std::fs::write(folder.join("agent_checks.jsonl"), super::lines(facade::checks(&work)?))?;
    }
    runtime.shutdown_background();
    Ok(())
}
