//! Builds the editor each recording starts with, sends it the same inputs, and records again into `RED_RECORD`.
//! The theme can also be one for VS Code, which red turns into its own.
//! `tools/recorder/record-red` compares both files. Part of `tools/recorder`, not of red.
#[path = "../tests/common/mock_lsp.rs"]
#[allow(dead_code)]
mod mock_lsp;

use red::buffer::Buffer;
use red::config::Config;
use red::editor::recorder::{plugins, Recording};
use red::editor::Editor;
use red::theme::Theme;

/// Rust red's biggest functions need a lot of stack in debug builds.
const STACK: usize = 64 << 20;

fn main() {
    let mut failed = false;
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).expect("a recording");
        // The recorder names its file after the thread.
        let name = std::path::Path::new(&path).file_stem().unwrap().to_string_lossy().into_owned();
        let thread = std::thread::Builder::new().name(name).stack_size(STACK);
        let done = thread.spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(replay(&text))
        });
        if !matches!(done.unwrap().join(), Ok(Ok(()))) {
            eprintln!("failed: {path}");
            failed = true;
        }
    }
    std::process::exit(failed.into());
}

async fn replay(text: &str) -> anyhow::Result<()> {
    let folder = tempfile::tempdir()?;
    let program = std::env::current_exe()?;
    let text = text
        .replace("{program}", &program.to_string_lossy())
        .replace("{folder}", &folder.path().to_string_lossy());
    let recording: Recording = serde_json::from_str(&text)?;
    let start = &recording.start;
    for (name, text) in &start.files {
        let path = folder.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, text)?;
    }
    let buffers = start.buffers.iter().map(|(file, text)| Buffer::new(file.clone(), text.clone())).collect();
    let mut config = start.config.clone().map(serde_json::from_value).transpose()?.unwrap_or_else(Config::default);
    if let Some(servers) = start.config.as_ref().and_then(|config| config["lsp"]["servers"].as_object()) {
        // Reading a config adds the built-in servers again, also those that the test left out.
        config.lsp.servers.retain(|name, _| servers.contains_key(name));
    }
    let theme = match &start.theme {
        Some(theme) if theme.get("tokenColors").is_some() => red::theme::recorder::parse(&theme.to_string())?,
        Some(theme) => serde_json::from_value(theme.clone())?,
        None => Theme::default(),
    };
    let (width, height) = (start.size.0.into(), start.size.1.into());
    let mut editor = Editor::test_with_size(Box::new(mock_lsp::MockLsp), width, height, config, theme, buffers)?;
    editor.test_disable_terminal_output();
    editor.replay_set(&start.state)?;
    if plugins::wanted(&recording) {
        return plugins::play(editor, &recording, folder.path()).await;
    }
    for step in &recording.steps {
        let _ = editor.replay_input(step.input.clone()).await; // The recorder notes errors.
    }
    Ok(())
}
