model: ada
effort: xhigh
kind: translate
write: red/session/directories.blood
write: red/session/disk.blood
write: red/session/write_directory.blood
write: red/session/directories_tests.blood
write: red/session/write_directory_tests.blood
check: blood check && blood lint red/session && blood test red/session

# Open and replace session files safely

Replace every `todo.port` in `directories.blood`, `disk.blood` and `write_directory.blood`. This task includes **improvement 4** from `IMPROVEMENTS.md`, and nothing else in there.

- **No link gets followed,** in any part of a path, also when somebody replaces a folder halfway through. The macOS names `/var` and `/tmp` still work.
- **A good file always exists.** Whenever the program ends, `latest.json` or `previous.json` holds a complete session. The order of the steps is in the comments.
- **Folders and files** belong to the user alone: `0700` and `0600`. Somebody else's file never gets changed.
- **Few open files.** A very deep path keeps one folder open at a time, as in the Rust.
- Every descriptor gets closed on every path that isn't a trap.

Write the tests with real files in a temporary folder. Translate those of `session.rs` that are about links, replaced folders, access rights, deep paths, locks and files that changed on disk, except for the ones for Windows. Add one that stops `publish_snapshot` after every step that `observe` reports, once by an error and once by leaving the files as they are, and then checks which session can be loaded. If you need `decode_snapshot` or `encode_snapshot`, pass a small one of your own, because the real ones are being written now.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason, with their Rust names.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
