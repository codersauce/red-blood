model: ada
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Pickers, the command palette, the status line's layout, and what all dialogs share

Fill in the bodies of `red/editor/actions/pickers.blood` and `red/editor/state/pickers.blood` from `rust/red/src/editor.rs`, and connect them. The widgets are finished in `red/ui/` and `red/ui/picker/`.

Line numbers are in `rust/red/src/editor.rs`, unless another file is named:

- `Pickers` actions go to `execute_pickers`: 21285 to 21346, 21452, 21540 to 21574, and 21885 to 21950. `CloseDialog` at 21602 goes to `close_dialog`. Ctrl-P opens files. Ctrl-Shift-P, Alt-X, Space `?` and `:commands` open the palette, Space `s` the status line's layout.
- **Shared by all dialogs, and only you change it:** events at 14414 and 14499 with `picker_input`, and `dialog_key_action` once the dialog is back in place. The loop services workers at 9945, retires them on a failed resize at 5303, invalidates at 8768 and reports saves at `editor/save.rs:818`. Preview colors get prepared before drawing (`ui/picker.rs:2694`). `editor/rendering.rs` draws the dialog at 4001, keeps the areas that can be clicked, and hides the cursor at 4772.
- Finish once per action, and draw once per loop. A late reply of a closed or replaced picker must not change anything. Workers get told to stop before anything waits for them.

Leave these alone, because the next jobs fill them: `theme_browser.blood`, `state/dialog_settings.blood` apart from what saving the status line's layout needs, `actions/messages.blood`, `notifications/`, `keyboard_shortcuts.blood`, `input/keymap_hints.blood`, `prompt/`, `workspace_search.blood`. They call what you connect. Opening one of them keeps failing the way it does now.

The recordings are those named `palette_*` and `layout_*` in `red/fixtures/dialogs.jsonl`, 20 and 16 of them, and in `lib.jsonl` and `editing.jsonl` those whose name has `picker`, `palette` or `statusline_layout`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does. Some palette recordings choose a command of a later area. List those in your reply.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
