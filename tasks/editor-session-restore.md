model: astra
effort: high
kind: translate-unproven
write: red/editor/session/restore.blood
write: red/editor/session/restore_tests.blood
check: blood check && blood lint red/editor red/startup.blood red/session_writer.blood && blood test red/editor -k session

# Bring a saved session back into the editor

Replace every `todo.port` in `red/editor/session/restore.blood`. This task includes no improvement from `IMPROVEMENTS.md`.

- Buffers, windows, jumps, marks, registers and selections come back in the order of the Rust, with its limits when a file is gone or shorter.
- Values that belong to later phases, such as those of agents, panels and plugins, stay in the session unchanged.
- A warning about a file that changed on disk names the file, and stays until the user saves or closes it.

Write `restore_tests.blood`: translate the tests about restoring sessions from `editor.rs` and `editor/session_manager.rs`, as far as they only need your file. `red/session/fixtures/snapshots.jsonl` has 13 sessions that Rust red wrote, and its README says what they hold. Restore each of them and compare buffers, windows, cursors, marks, jumps and registers with the snapshot. Add a missing file, a shorter one, a window whose buffer is gone, and a duplicate path. Test names start with "session", so that the check finds them.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. `tools/play-recordings` has to stay at 274 passed. `red.config.disabled(.Sessions)` stays as it is, so nothing that runs today reaches your code yet. Reply with what a reviewer should look at first.
