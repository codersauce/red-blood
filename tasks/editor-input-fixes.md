model: astra
effort: high
kind: translate-unproven
write: red/editor/input/
write: red/editor/events/
write: red/editor/actions/
write: red/editor/prompt/
write: red/editor/file_vim/
write: red/editor/fixes_input_tests.blood
write: red/editor/documents/
write: red/editor/state/
write: red/commands/
write: red/text/debug_string.blood
check: blood check && blood lint red

# Fix what a review found in input, commands and documents

No improvement is included beyond 7 and 11, which are already in. Tests go to `red/editor/fixes_input_tests.blood`.

1. **A binding can quit without saving.** `Q = ["ForceSave", { Quit = true }]` quits, because `ForceSave` isn't ported yet and only leaves a message. A sequence of actions must stop at the first one that isn't ported, and show that message. The same goes for counts and nested bindings.
2. **The click that gives red the focus back can press a button in a dialog.** Rust ignores the first mouse press after `FocusGained` (`src/editor.rs:14430` and `14734`).
3. **Three keys still end the program:** Tab on the command line, `]f` and its relatives as a target for an operator, and `gc`, `if`, `af` and so on as targets. They have to say that they aren't ported yet, like `editing_not_ported` in `file_vim/apply.blood`. Look for every other `todo.port` in `red/editor` that a key, a command or a user's binding can reach, and do the same. For Tab with an empty prompt, Rust does nothing.
4. **The log is opened again for every command** in `prompt/log.blood`. Rust keeps one file open (`src/logger.rs:19`). Use the logger that the editor started with. `red/editor/run_loop.blood` has it in its trace, so say so if the editor has to get it at construction, and which files that touches.
5. **Comments that promise too much:** `events/runtime.blood:4` and `events/batches.blood:153` describe a check for Ctrl-C between repeated steps that doesn't exist. Correct them, and mark the missing part as `TODO(4)` with its Rust line `src/editor/edit_batch.rs:302`.
6. **An unreadable file** opened by a binding shows its error only at the next key, because nothing notes damage (`actions/files.blood:57`). Every error has to be visible at once.
7. **One table instead of two:** `documents/names.blood` and `prompt/debug_string.blood` contain the same 1,800 boundaries of characters that `{:?}` escapes. Move one table with its function into `red/text/debug_string.blood`, and use it in both.

**Prove each fix** with a test in the file named above. Take what has to happen from the Rust's code, and name its line in the test. After your work, `blood run red/play_recordings.blood` still has to say `274 passed`. Read only its last line, since it lists every failure.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
