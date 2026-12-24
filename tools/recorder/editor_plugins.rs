//! Plays a recording in an editor with plugins. `tools/recorder/setup` adds it to our copy of red as
//! `src/editor/recorder/plugins.rs`, where it can use the editor that red keeps for detached sessions.
//! That one runs a real plugin host, and needs no terminal.
use std::cell::Cell;
use std::path::Path;

use super::*;

thread_local! {
    /// When this thread's recording began, and how much time has passed in it.
    static CLOCK: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
}

/// The time for plugins' timers. In a recording it only goes on with `Input::Wait`.
pub fn clock() -> Instant {
    CLOCK.get().map_or_else(Instant::now, |(start, passed)| start + passed)
}

/// The time of a change to the text. A recording begins at the time of `recorder::now`.
pub fn now() -> SystemTime {
    passed().map_or_else(SystemTime::now, |passed| recorder::now() + Duration::from_millis(passed as u64))
}

/// What `time.now` answers in a recording.
pub fn passed() -> Option<i64> {
    CLOCK.get().map(|(_, passed)| passed.as_millis() as i64)
}

fn wait(milliseconds: u64) {
    let (start, passed) = CLOCK.get().unwrap_or_else(|| (Instant::now(), Duration::ZERO));
    CLOCK.set(Some((start, passed + Duration::from_millis(milliseconds))));
}

/// The other recordings have red's own plugins in their config too, but never ran them.
pub fn wanted(recording: &Recording) -> bool {
    recording.steps.first().is_some_and(|step| matches!(step.input, Input::Plugins))
}

pub async fn play(mut editor: Editor, recording: &Recording, folder: &Path) -> anyhow::Result<()> {
    wait(0);
    if editor.config.log_file.is_none() {
        // Red opens its log on the first message, as red.log in the current folder. Here a recording lists that folder.
        log!("Recording {}", folder.display());
    }
    // Plugins are told where red was started. The recordings of one process are played one after the other.
    std::env::set_current_dir(folder)?;
    editor.recorder.root = Some(folder.to_path_buf());
    editor.recorder.started = recording.start.folder.clone();
    let started = editor.record_before(|| Input::Plugins);
    let mut core = DetachedEditorCore::new(editor).await?;
    core.editor.record_after(started, None);
    for step in &recording.steps[1..] {
        let input = step.input.clone();
        let recorded = core.editor.record_before(|| input.clone());
        let result = core.play_one(input).await;
        core.editor.record_after(recorded, result.unwrap_or_else(|error| Some(format!("error: {error}"))));
    }
    core.runtime.deactivate_all().await
}

impl DetachedEditorCore {
    /// What a step's `result` says: "quit", or nothing.
    async fn play_one(&mut self, input: Input) -> anyhow::Result<Option<String>> {
        let Self { editor, render_buffer: screen, runtime, .. } = self;
        let quit = match input {
            Input::Action(action) => editor.execute(&action, screen, runtime).await?,
            Input::Event(event) => editor.process_editor_event(event, screen, runtime, EventRenderMode::Immediate).await?.quit,
            Input::Background => {
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Answers(milliseconds) => {
                wait(milliseconds);
                // Requests have numbers from 1. An open dialog's request has no end, so it can't be open here.
                let waiting = |runtime: &Runtime| (1..2000).any(|id| runtime.request_plugin(RequestId::from_raw(id)).is_some());
                let began = Instant::now();
                editor.service_background(screen, runtime).await?;
                while waiting(runtime) || editor.plugin_registry.waits_for_programs() {
                    anyhow::ensure!(began.elapsed() < Duration::from_secs(10), "a request got no answer");
                    tokio::time::sleep(Duration::from_millis(5)).await;
                    editor.service_background(screen, runtime).await?;
                }
                editor.take_deferred_quit()
            }
            Input::Wait(milliseconds) => {
                wait(milliseconds);
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Plugins | Input::Lookup(_) | Input::Set(_) | Input::Server { .. } | Input::ServerFails { .. } => anyhow::bail!("this input doesn't work with plugins"),
        };
        Ok(quit.then(|| "quit".to_string()))
    }
}
