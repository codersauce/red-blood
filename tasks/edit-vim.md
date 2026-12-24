model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/file_vim/apply.blood
write: red/editor/file_vim/number.blood
write: red/editor/file_vim/commands.blood
write: red/editor/file_vim/edit_tests.blood
write: red/editor/input/enter_mode.blood
check: blood check && blood lint red/editor

# Carry out vimlet's edits

Replace every `todo.port` in `file_vim/apply.blood`, `file_vim/number.blood`, `file_vim/commands.blood` and `input/enter_mode.blood`. `enter_mode.blood` also has to call `enter_insert` and `leave_insert` where its comment says so. This task includes **improvements 1, 7 and 9** from `IMPROVEMENTS.md`, and nothing else in there.

- vimlet decides what an edit does, and red carries it out. After an edit, vimlet gets exactly the changes that were made, also when an indentation hook changed more than it asked for. An operation that failed or was refused is never confirmed.
- Insert mode is one undo step. Moving with an arrow key ends it, as in the Rust.
- **Older actions run through vimlet (improvement 9).** Where both differ, do what vimlet does for now. The known differences: `x` and `dw` also fill the `-` register, `J` after an empty line adds no space, deleting the last line also deletes the line break before it, a count of zero is one, and indenting moves the cursor to the first nonblank. The recordings show which ones a test of red's depends on. List each of those with its recording, because the user decides about them.
- Blood has no `i128`, which `number.rs:190` needs for big numbers. Write a small helper for exactly what's needed, and test it at the limits of both number types.

Write `file_vim/edit_tests.blood` with what red's recordings can't show: a stale revision, a read-only buffer, an outcome that's refused in the middle of insert mode, and numbers near the limits, with their expected values from the Rust.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
