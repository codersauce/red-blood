model: astra
effort: high
kind: translate-unproven
write: red/editor/session/snapshot.blood
write: red/editor/session/revisions.blood
write: red/editor/state/sessions.blood
write: red/session_writer.blood
write: red/editor/session/snapshot_tests.blood
check: blood check && blood lint red/editor red/startup.blood red/session_writer.blood && blood test red/editor -k session

# Take a snapshot of the editor and write it in the background

Replace every `todo.port` in `red/editor/session/snapshot.blood`, `revisions.blood`, `red/editor/state/sessions.blood` and `red/session_writer.blood`. This task includes **improvement 28** from `IMPROVEMENTS.md`, and nothing else in there. It's code that keeps a user's work, so Ada reviews it.

- **The editor's thread only freezes** what changed. The worker does the rest: finishing the open undo step in its copy, comparing with the disk, encoding and writing.
- **Nothing changed means nothing gets copied or written,** except at the end and for the first snapshot. The clock or a spinner is no change.
- **Only a snapshot that's safely on disk counts as saved.** After a failure, the next one is complete again, and a warning stays until one works.
- **Requests and replies keep their order.** A forced snapshot waits for the one before it.

`red/editor/session/restore.blood`, `journal.blood` and `replay_journal.blood` are being filled in by others, and so is `red/session/store.blood`. Test what you can without them: which parts change with which action, the frozen data for windows, jumps, marks, registers and selections, two windows on one buffer, hidden buffers, and that an unchanged editor freezes nothing. Translate the tests about session snapshots from `editor.rs` and `editor/session_manager.rs` that only need your files.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. `tools/play-recordings` has to stay at 274 passed. `red.config.disabled(.Sessions)` stays as it is, so nothing that runs today reaches your code yet. Reply with what a reviewer should look at first.
