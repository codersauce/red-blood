model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# The keyboard shortcuts and the hints for keys

Fill in the bodies of `red/editor/keyboard_shortcuts.blood` and `red/editor/input/keymap_hints.blood` from `rust/red/src/editor.rs`, and connect them. The widgets are finished in `red/ui/`.

Line numbers are in `rust/red/src/editor.rs`, unless another file is named:

- `handle_keyboard_shortcuts_event` runs at 14391, before all other keys and the mouse. F1 and Alt-/ stay overridable. `:help`, `:keys` and `:h TOPIC` are at 15810. The help gets drawn last, `editor/rendering.rs:1526`, and hides the cursor at `editor/rendering.rs:4772`.
- Hints start at 12599, tick at 9950 and get cleared at 14449 to 14487. They are drawn at `editor/rendering.rs:4001` to 4018. `markdown_outline_binding` comes after the configured bindings, at 17049.

Another job connects the pickers at the same time and changes how events reach `current_dialog`. Your two surfaces are apart from that field, as in the Rust.

The recordings are those named `shortcuts_*` and `hints_*` in `red/fixtures/dialogs.jsonl`, 23 and 20 of them, and in `lib.jsonl` those whose name has `help` or `shortcut`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
