//! Asks red's private code and writes the answers down. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/mod.rs`.
mod agents;
pub mod colors;
mod config;
mod detach;
mod dialogs;
mod editing;
mod everyday;
mod explore;
mod guide;
mod guide_voice;
mod ipc;
pub(crate) mod lsp;
mod main_attach;
mod markdown;
mod onboarding;
mod palette;
pub(crate) mod plugins;
pub mod providers;
mod rendered;
pub mod samples;
pub mod structure;
mod syntax;
mod text;
mod ui;
mod walks;
mod welcome;

use std::path::Path;

/// Writes the fixtures below the port's root. RED_ONLY=lsp only asks about language servers, RED_ONLY=tools about
/// installing them, RED_ONLY=dialogs about pickers and panels, RED_ONLY=palette about commands and shortcuts, RED_ONLY=completion about snippets and words,
/// RED_ONLY=cache about reported problems that red keeps for its next start,
/// RED_ONLY=plugins about plugins, RED_ONLY=rendered about Markdown, code and diffs in panels,
/// RED_ONLY=agents about the agent layer and what the editor makes of it, RED_ONLY=requests about its inline requests alone,
/// RED_ONLY=agent-servers about language servers for agents, RED_ONLY=providers about Codex and Claude Code,
/// RED_ONLY=pictures about pictures and formulas in Markdown, RED_ONLY=ipc about detached sessions, and
/// RED_ONLY=onboarding about lessons and release notes, RED_ONLY=everyday about comments, reflow, selections and project paths,
/// RED_ONLY=flare about the parts of Flare, and RED_ONLY=flare-voice about its talks with Claude Code and Codex.
pub fn run(root: &Path) -> anyhow::Result<()> {
    // Some questions end red, which is an answer too.
    if std::env::var_os("RED_SHOW_PANICS").is_none() {
        std::panic::set_hook(Box::new(|_| ()));
    }
    let done = std::panic::catch_unwind(|| parts(root));
    let _ = std::panic::take_hook();
    done.unwrap_or_else(|_| anyhow::bail!("a recorder ended early"))
}

/// The languages take longest, so they get asked at the same time as the rest.
fn parts(root: &Path) -> anyhow::Result<()> {
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "lsp") {
        lsp::run(root)?;
        return lsp::tools(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "tools") {
        return lsp::tools(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "plugins") {
        plugins::run(&root.join("red/plugin/fixtures"))?;
        return plugins::files(&root.join("red/plugin/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "rendered") {
        return rendered::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "dialogs") {
        return dialogs::run(&root.join("red/ui/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "completion") {
        return crate::editor::recorder::completion::run(&root.join("red/editor/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "cache") {
        return crate::editor::recorder::diagnostic_cache::run(&root.join("red/editor/fixtures/diagnostic_cache.jsonl"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "everyday") {
        return everyday::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "flare") {
        guide::run(root)?;
        return crate::editor::recorder::flare::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "flare-voice") {
        return guide_voice::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "onboarding") {
        return onboarding::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "agents") {
        agents::run(root)?;
        return crate::editor::recorder::agents::run(&root.join("red/editor/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "requests") {
        return crate::editor::recorder::agents::run_requests(&root.join("red/editor/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "agent-servers") {
        return crate::editor::recorder::agents::run_servers(&root.join("red/editor/fixtures"));
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "providers") {
        return providers::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "pictures") {
        return crate::editor::recorder::graphics::questions(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "ipc") {
        ipc::run(root)?;
        return detach::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "lsp") {
        return lsp::run(root);
    }
    if std::env::var("RED_ONLY").is_ok_and(|part| part == "palette") {
        return palette::run(root);
    }
    std::thread::scope(|scope| {
        let languages = scope.spawn(|| languages(&root.join("red/syntax/fixtures")));
        crate::theme::recorder::run(&root.join("red/theme/fixtures"))?;
        text::run(&root.join("red/text/fixtures"))?;
        editing::run(&root.join("red/editing/fixtures"))?;
        ui::run(&root.join("red/ui/fixtures"))?;
        dialogs::run(&root.join("red/ui/fixtures"))?;
        crate::editor::recorder::completion::run(&root.join("red/editor/fixtures"))?;
        crate::editor::recorder::diagnostic_cache::run(&root.join("red/editor/fixtures/diagnostic_cache.jsonl"))?;
        rendered::run(root)?;
        everyday::run(root)?;
        guide::run(root)?;
        guide_voice::run(root)?;
        crate::editor::recorder::flare::run(root)?;
        agents::run(root)?;
        crate::editor::recorder::agents::run(&root.join("red/editor/fixtures"))?;
        providers::run(root)?;
        palette::run(root)?;
        onboarding::run(root)?;
        crate::editor::recorder::graphics::questions(root)?;
        ipc::run(root)?;
        detach::run(root)?;
        syntax::run(&root.join("red/syntax/fixtures"))?;
        config::run(&root.join("red/config/fixtures"))?;
        lsp::run(root)?;
        plugins::run(&root.join("red/plugin/fixtures"))?;
        languages.join().unwrap_or_else(|_| anyhow::bail!("the recorder of the languages ended early"))
    })?;
    plugins::files(&root.join("red/plugin/fixtures"))?;
    lsp::tools(root)
}

fn languages(folder: &Path) -> anyhow::Result<()> {
    let began = std::time::Instant::now();
    let told = |part: &str| eprintln!("{part}: {:.1} s", began.elapsed().as_secs_f32());
    markdown::run(folder)?;
    told("markdown");
    colors::run(folder)?;
    told("colors");
    structure::run(folder)?;
    told("objects and indentation");
    explore::run(folder)?;
    told("explore");
    walks::run(folder)?;
    told("walks");
    crate::editor::recorder::viewport::run(folder)?;
    told("viewports");
    Ok(())
}

pub fn lines(values: impl IntoIterator<Item = serde_json::Value>) -> String {
    values.into_iter().map(|value| format!("{value}\n")).collect()
}

pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % limit
    }
}
