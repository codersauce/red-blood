model: ada
effort: xhigh
kind: translate-unproven
write: red/session/journal/append.blood
write: red/session/journal/read.blood
write: red/session/journal/trim.blood
write: red/session/journal/set_aside.blood
write: red/session/journal/append_tests.blood
write: red/session/journal/read_tests.blood
write: red/session/journal/trim_tests.blood
write: red/session/journal/set_aside_tests.blood
check: blood check && blood lint red/session && blood test red/session

# Append to, read, trim and set aside the crash journal

Replace every `todo.port` in `journal/append.blood`, `read.blood`, `trim.blood` and `set_aside.blood`. The format in `journal/record.blood` is done, and so is the safe opening of files in `directories.blood` and `write_directory.blood`. There's no journal in Rust red. This task includes no improvement from `IMPROVEMENTS.md` other than what the comments name.

- **A finished action is never lost to a crash of the editor.** After `append` returns, its bytes have been handed to the system.
- **Only a torn end counts as torn.** A last record that's cut off, or whose checksum is wrong and that reaches the end of the file, gets ignored. Damage anywhere before that is an error, never a shorter journal.
- **A failed append leaves no half record behind** that a later append would land after. The next try repairs the file first.
- **Trimming never removes what a good snapshot still needs,** also when the program ends halfway through it.
- **Setting aside** keeps the journal and the exact snapshot that it builds on, together, before anything new gets written. Nothing in `failed-journals/` is ever overwritten or deleted.
- Every descriptor gets closed on every path that isn't a trap. Files belong to the user alone, and no link gets followed.

Write the tests with real files in a temporary folder. For appending, trimming and setting aside, stop after each step, once by an error and once by leaving the files as they are, and then check what can be read. Cut a journal of several actions at every byte and flip each byte once: what comes back is always a prefix of whole actions, or an error.

**Rules**

- The comment above a stub says what it has to do. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason.
- Expected values come from the rules above and in `PLAN.md`, not from what your code happens to return.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
