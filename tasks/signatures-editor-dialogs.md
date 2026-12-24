model: ada
effort: high
kind: signatures
write: red/editor/actions/pickers.blood
write: red/editor/actions/messages.blood
write: red/editor/keyboard_shortcuts.blood
write: red/editor/theme_browser.blood
write: red/editor/workspace_search.blood
write: red/editor/config_problems.blood
write: red/editor/prompt/picker_history.blood
write: red/editor/prompt/completion.blood
write: red/editor/input/keymap_hints.blood
write: red/editor/notifications/persistent.blood
write: red/editor/notifications/browser.blood
write: red/editor/state/
write: red/editor/package.blood
check: blood check && blood lint red/editor

# Declare what connects the pickers, panels and dialogs to the editor

`red/ui` and `red/commands` have the finished widgets: file picker, live and grouped pickers, theme picker, message panel, status line layout, sessions panel, shortcut help, command palette, and completion on the command line. The editor can't open any of them yet. Write the types and signatures that connect them, so that other workers can fill in the bodies file by file.

The Rust is `rust/red/src/editor/keyboard_shortcuts.rs`, `editor/theme_browser.rs`, `editor/workspace_search.rs`, `editor/notifications.rs` from 519, and in `rust/red/src/editor.rs`: the arms for these actions between 21270 and 21945, `open_config_diagnostics` 3502, `complete_command_line` 16845, `picker_history` to `record_picker_history` 16892 to 16960, `markdown_outline_binding` to `clear_keymap_hints` 17054 to 17110. The tables in `PLAN.md` decide the files. This task includes improvements **7**, **12** and **13** from `IMPROVEMENTS.md`, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- State that these parts keep goes into `red/editor/state/`, next to what belongs with it. New fields have defaults, so nothing that exists today has to change.
- **Don't connect anything.** Other workers change `actions/`, `events/`, `input/` and `rendering/` right now. Say in your reply exactly which arm, key or drawing step has to call what, with file and line in the Rust.

**What to look at closely**

- `red/editor/state/services.blood`, `red/editor/events/` and `red.ui.Dialog` decide how a dialog gets its events, its clock and its results today. A picker's background threads need an owner in the editor, who wakes the main loop, polls them and stops them on close. Look at how `red/ui/picker/` and `red/ui/file_picker/` expect to be polled and released.
- **Order counts.** A picker reports a selection, the editor closes it and then acts, and a preview can still arrive afterwards. Write down who drops late results.
- Previews in the file picker need a file reader and syntax colors before drawing. `red/syntax/` and `red/editor/languages/` have the colors.
- Diagnostics pickers, code actions, `:syntax`, the status line manager's plugin segments, plugin pickers and inline requests belong to later phases or to other sessions. Name them as arms that stay closed with `red.config.disabled` or `unported_action`.
- `red/fixtures/` has recordings in which a picker, the palette or the messages open: `editing.jsonl`, `lib.jsonl`, `search_history.jsonl`, `notifications.jsonl` and `completion.jsonl`. The functions have to be reachable by the actions and events in there.
- `red/preferences_writer.blood` shows how the editor saves settings on another thread. The theme picker and the status line layout save through it.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and recordings of each, what has to be connected afterwards, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
