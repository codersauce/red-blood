model: astra
effort: high
kind: translate-unproven
write: red/editor/session/workspace_session.blood
write: red/startup.blood
write: red/editor/session/workspace_session_tests.blood
check: blood check && blood lint red/editor red/startup.blood red/session_writer.blood && blood test red/editor -k session

# Start and quit with a folder's saved session

Replace every `todo.port` in `red/editor/session/workspace_session.blood` and `red/startup.blood`. This task includes no improvement from `IMPROVEMENTS.md` other than what the comments name.

- **Starting:** `red` opens the folder's saved session, `red FILE` only the file, and `red --resume` the last session that has unsaved work or was open. "Startup" in the comments has the order. A claim that fails stops the start, and every claim gets released when something later fails.
- **Quitting** saves the folder's view first. If that fails, red stays open and says why.
- An unnamed document of a folder keeps its text, and doesn't stop `:q`, as in the Rust.
- The older form of saved sessions, written by a plugin, still gets read.

The bodies of `red/session/store.blood` and `red/session/workspace_session.blood` are being written now, and `restore.blood` as well, so you can't run a whole start yet. Test what stands alone: `workspace_snapshot`, `legacy_workspace_snapshot`, which documents stop quitting, and the paths. Translate the tests of `editor/workspace_session.rs` that only need your files. Test names start with "session", so that the check finds them.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. `tools/play-recordings` has to stay at 274 passed. `red.config.disabled(.Sessions)` stays as it is, so nothing that runs today reaches your code yet. Reply with what a reviewer should look at first.
