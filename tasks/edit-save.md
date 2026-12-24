model: astra
effort: high
kind: translate-unproven
write: red/editor/save/
write: red/editor/session/quit.blood
write: red/editor/buffer/do.blood
write: red/editor/documents/open.blood
write: red/editor/actions/files.blood
check: blood check && blood lint red/editor

# Save, save all, reload and quit

Replace every `todo.port` of step 3c in `save/write.blood`, `session/quit.blood`, `buffer/do.blood`, `documents/open.blood` and `actions/files.blood`. In `actions/files.blood`, `.Save` and the actions next to it go to `execute_disk_action`. This task includes **improvements 2, 4 and 7** from `IMPROVEMENTS.md`, and nothing else in there. It's the code that can lose a user's work, so Ada reviews it.

- **Saving waits for the disk.** `Buffer.write` compares and writes before the next command runs. A quit only follows a write that worked.
- **A failed write changes nothing in the editor.** The buffer stays modified, and the user gets the Rust's message.
- `:wa` saves hidden documents without showing them. If one fails, the others still get saved.
- Formatting on save needs a language server and comes in phase 6. Until then the plan is always the simple one, and its stubs stay.
- Reloading is an edit that can be undone, as in the Rust.

Write `save/write_tests.blood`: translate the tests about saving, `:w!`, `:wq`, `:wa`, `:e!`, Save As and quitting from `editor.rs`, `editor/save.rs` and `rust/red/tests`, as far as they concern functions ported here and don't need a language server. Leave out those that red's recordings have (`red/fixtures/*.jsonl` lists their names). Use real files in a temporary folder. Add these: a full disk or another failing write in the middle, a file that changed on disk since it was read, one that was deleted, a folder in its place, a link, a file without write permission, and `:wa` where the second of three fails.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
