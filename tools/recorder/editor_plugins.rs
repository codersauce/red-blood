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

/// The time for plugins' timers, and for what the editor does after a delay. In a recording with plugins or stand-in
/// language servers it only goes on with `Input::Wait`.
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

/// A recording begins. Without plugins or stand-in servers the real time counts.
pub fn begin(stands_still: bool) {
    CLOCK.set(stands_still.then(|| (Instant::now(), Duration::ZERO)));
}

pub(super) fn wait(milliseconds: u64) {
    let (start, passed) = CLOCK.get().unwrap_or_else(|| (Instant::now(), Duration::ZERO));
    CLOCK.set(Some((start, passed + Duration::from_millis(milliseconds))));
}

/// The other recordings have red's own plugins in their config too, but never ran them.
pub fn wanted(recording: &Recording) -> bool {
    recording.steps.first().is_some_and(|step| matches!(step.input, Input::Plugins))
}

pub async fn play(mut editor: Editor, recording: &Recording, folder: &Path) -> anyhow::Result<()> {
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
            Input::Wait(milliseconds) => {
                wait(milliseconds);
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Plugins | Input::Lookup(_) | Input::Set(_) | Input::Server { .. } | Input::ServerFails { .. } | Input::Write(_) => anyhow::bail!("this input doesn't work with plugins"),
        };
        Ok(quit.then(|| "quit".to_string()))
    }
}
