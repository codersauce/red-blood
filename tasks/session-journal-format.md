model: astra
effort: high
kind: translate
write: red/session/journal/record.blood
write: red/session/journal/frames_tests.blood
check: blood check && blood lint red/session && blood test red/session

# The records of the crash journal

Replace every `todo.port` in `journal/record.blood`. The journal is new: red has none. It has to bring back every finished action after a crash, so a mistake here loses a user's work, and Ada reviews it. This task includes no improvement from `IMPROVEMENTS.md`.

- **The format** is in the comments of the file. If something isn't said there, choose the simplest, write it into the comment and name it in your reply.
- **Decoding trusts nothing.** A length that's too big, an unknown tag, invalid UTF-8 or bytes left over are errors, never traps, and never a big allocation.
- **Speed:** a record of one typed letter takes about 2 µs, without allocating anew for each one.
- `checked_checkpoint` follows its comment exactly. When in doubt it refuses.

Write `journal/frames_tests.blood`:

- Random edits on a buffer, with insertions that stay open, undo, redo and changes of branch: take `changes_since`, encode them, decode them, and repeat them on a copy of the old buffer. The text, the undo tree and the open insertion have to be the same. Test it after every single action.
- Each kind of record there and back, also with text of several bytes per letter, empty text and a text of 5 MB.
- Every cut and every changed byte of a small frame: an error or the same result, and never a trap.
- Two encoded frames written by hand, byte by byte, from the description in the comments. They make sure that the format doesn't change by accident.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason, with their Rust names.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
