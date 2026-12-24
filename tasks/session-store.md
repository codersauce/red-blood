model: astra
effort: high
kind: translate-unproven
write: red/session/store.blood
write: red/session/workspace_session.blood
write: red/session/old_sessions.blood
write: red/session/store_tests.blood
write: red/session/workspace_session_tests.blood
write: red/session/old_sessions_tests.blood
check: blood check && blood lint red/session && blood test red/session

# Claim, choose, save and clean up sessions

Replace every `todo.port` in `store.blood`, `workspace_session.blood` and `old_sessions.blood`. This task includes **improvement 28** from `IMPROVEMENTS.md`, as far as the comments name it, and nothing else in there. Losing a session means losing work, so Ada reviews it.

- **One editor per session.** The lock is taken at the start, and held until the editor ends. Nobody deletes or opens a session whose lock is taken.
- **`--resume` picks** the session that the Rust picks. New is that edits in the journal count as unsaved work.
- **Cleaning up** keeps the newest 20 sessions, every one that's open, has unsaved work, has no lock file, or can't be read. It takes the lock first and then looks for unsaved work once more. When in doubt, the folder stays.
- **Workspace sessions** behave as in Rust, also when another editor has the folder.

Write the tests with real files in a temporary folder. Translate those about stores, claims, resuming, workspaces and old sessions from `session.rs` and `session/`. Add one for each reason why a folder stays, and one where a session gets unsaved work between the first look and the lock. For a lock that somebody else holds, open the file a second time.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
