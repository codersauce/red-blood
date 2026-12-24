model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/edit/replace_range.blood
write: red/editor/edit/transactions.blood
write: red/editor/edit/anchors.blood
write: red/editor/edit/positions.blood
write: red/editor/edit/edit_core_tests.blood
write: red/editor/documents/changes.blood
check: blood check && blood lint red/editor

# Change text, undo it, and keep every place in step

Replace every `todo.port` in `edit/replace_range.blood`, `edit/transactions.blood`, `edit/anchors.blood`, `edit/positions.blood` and `documents/changes.blood`. Everything that edits builds on these files, and the crash journal will read the same list of changes in step 3d. This task includes **improvements 1, 2 and 7** from `IMPROVEMENTS.md`, and nothing else in there.

- **One place changes text.** Only `replace_range.blood` calls the buffer's replacement and replay functions.
- **An edit names its document.** Editing a document that isn't shown leaves the focus, the active buffer and the saved views alone, except that views of the edited document follow the text.
- **Every hold gets released,** on every path that isn't a trap. No key may leave one behind, or the list of changes grows for good.
- **Damage:** an edit draws only what it can have changed. When in doubt, draw more.

Write `edit/edit_core_tests.blood`: translate the Rust tests in `editor.rs` that are about marks, jumps and views following an edit, undo and redo with the cursor, and reverting. Leave out those that press keys, because red's recordings have them. Add a random test: edits in two windows on the same document and in a hidden one, then undo everything. After each step, check the marks against ones that a simple function computes from the edit, check that no hold is left, and check that the text matches a plain string that got the same edits.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
