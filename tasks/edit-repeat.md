model: astra
effort: high
kind: translate-unproven
write: red/editor/repeat/
write: red/editor/edit/blocks.blood
write: red/editor/edit/registers.blood
write: red/editor/edit/system_clipboard.blood
write: red/editor/edit/clipboard_tests.blood
write: red/editor/edit_history.blood
write: red/editor/edit_history_tests.blood
check: blood check && blood lint red/editor

# Repeat, blocks, registers, the clipboard and the edit history

Replace every `todo.port` in `repeat/`, `edit/blocks.blood`, `edit/registers.blood`, `edit/system_clipboard.blood` and `edit_history.blood`. This task includes **improvements 2 and 9** from `IMPROVEMENTS.md`, and nothing else in there.

- vimlet repeats its own changes. `repeat/` is only for changes that red made outside of it, such as a chain of actions on one key.
- A clipboard that fails never stops an edit. The register keeps its value, and the user gets the Rust's message once.
- Reverting a change checks every part before it changes anything, and leaves the active document alone.
- The payload of the edit history is the same JSON as in the Rust, with the same order and limits. It only builds the previews that it returns.

Write `edit_history_tests.blood` with the four tests of `editor/edit_history.rs`, and the tests of `editor.rs` that are about reverting a transaction. Write `edit/clipboard_tests.blood` with the Rust's tests for the clipboard's three switches (`enabled`, `sync_on_yank`, `sync_on_paste`), for a read that fails or finds nothing, and for a text that's the same as the register's.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
