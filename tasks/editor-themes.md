model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --skip-tag waits-for-the-user --timeout 120

# Choosing a theme

Fill in the bodies of `red/editor/theme_browser.blood` and what's still open in `red/editor/state/dialog_settings.blood` from `rust/red/src/editor/theme_browser.rs` and `editor.rs`, and connect them. The picker that it uses is finished in `red/ui/picker/`, and `red/editor/state/pickers.blood` shows how to open one.

Line numbers are in `rust/red/src/editor.rs`:

- `21933` to `21946` call `handle_theme_browser_action`, `save_theme_choice` or `apply_theme`.
- When the terminal reports light or dark, `11864` records it first and then calls `apply_reported_theme`. `2548` and `17920` clear it.
- A preview must not outlive its dialog. `16912` brings back the old theme before another dialog replaces this one.
- Saving waits for the answer of the thread that writes the settings, as in Rust red, where a failed save keeps the old theme. The editor must go on drawing meanwhile. It must not write the settings on the main thread.

The recordings are those named `themes_*` in `red/fixtures/dialogs.jsonl`, 14 of them with 387 steps, and in `lib.jsonl` and `editing.jsonl` those whose name has `theme` or `appearance`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does. Those that check what plugins hear about a theme need phase 7. List them in your reply and leave them out of your test by name.

**What's on `main` by now.** The pickers are merged. `state/picker_driver.blood` starts a thread that writes settings, and `services.layout_writer` hands it over. `state/statusline_save.blood` uses it for the status line, and its `apply` still refuses appearance settings, which is yours to add. `services.settings_writer` belongs to embedding callers. Keep one way to save instead of adding a third.

**One test fails on purpose** and isn't in your check: "phase 6 replays servers.jsonl, first third". Leave it as it is.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
