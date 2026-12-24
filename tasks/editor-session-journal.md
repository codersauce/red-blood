model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/session/journal.blood
write: red/editor/session/replay_journal.blood
write: red/editor/session/journal_tests.blood
write: red/editor/session/replay_journal_tests.blood
check: blood check && blood lint red/editor red/startup.blood red/session_writer.blood && blood test red/editor -k session

# Record every action, and repeat the journal after a crash

Replace every `todo.port` in `red/editor/session/journal.blood` and `replay_journal.blood`. There's no journal in Rust red. This task includes no improvement from `IMPROVEMENTS.md` other than what the comments name.

- **One action, one frame.** It holds the changes of every document that the action touched, in their order, also when the action failed halfway.
- **A journal that can't be written never stops an edit.** The frames wait in order, a warning stays, and it tries again.
- **Repeating touches nothing outside:** no file, no clipboard, no window. An undo happens once.
- **All or nothing.** A record that doesn't fit throws away the whole repetition, and the user gets the snapshot.
- The text, the saved text, the undo tree with its branches, the open undo step and the unsaved mark come back exactly.

`red/session/journal/append.blood`, `read.blood` and `set_aside.blood` are being filled in now, and the bodies of `red/editor/session/snapshot.blood` as well. The records themselves work, and so do buffers and undo trees. So test the repetition in memory: make random edits, undos, redos, branch switches, renames, saves and closes on real buffers, turn the staged changes into records, encode and decode them, and repeat them on a copy of the start. Compare text, saved text, undo tree and the open step after every action, 300 rounds with fixed seeds. Change one record in the middle and check that nothing of the repetition remains. Test names start with "session", so that the check finds them.

**Rules**

- The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the buffers that made the edits, and from the rules above.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. `tools/play-recordings` has to stay at 274 passed. `red.config.disabled(.Sessions)` stays as it is, so nothing that runs today reaches your code yet. Reply with what a reviewer should look at first.
