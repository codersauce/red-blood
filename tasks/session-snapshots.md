model: astra
effort: high
kind: translate
write: red/session/snapshot.blood
write: red/session/generation.blood
write: red/session/snapshot_tests.blood
write: red/session/generation_tests.blood
check: blood check && blood lint red/session && blood test red/session

# Read and write session files

Replace every `todo.port` in `snapshot.blood` and `generation.blood`. Both versions of red have to read each other's files: a user can go back to Rust red at any time. This task includes the two functions of **improvement 28** in `snapshot.blood`, and nothing else from `IMPROVEMENTS.md`.

- **Nothing gets lost.** Fields that red doesn't know come back exactly as they were, also numbers that a float can't hold. So do an explicit `null` and an absent field, where the Rust tells them apart.
- **Damaged files get refused,** never repaired: a broken undo tree, a version from the future, a file over the limit.
- **Building a file from cached parts** gives exactly the bytes that encoding it at once gives.

`fixtures/snapshots.jsonl` holds 13 files that Rust red wrote (`fixtures/README.md`). Write `snapshot_tests.blood`:

- Decode and encode each of them. The result has to be equal as JSON, with the order of the fields as in the Rust.
- Do the same with fields removed that have a default, with unknown fields added, and with the extension `red-blood.journal`.
- Cut each file off at 200 places, and change single bytes at 200 places. Nothing may trap. A cut file is always refused.

Write `generation_tests.blood` with the Rust tests of `session.rs` and `session/generation.rs` that are about which of the two files gets chosen, as far as they only need these two files and `open_file`.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust. "Crash safety" in `PLAN.md` explains why.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. List the tests that you couldn't write for that reason, with their Rust names.
- Expected values come from the recordings, or from the Rust tests that you translate. Never write one that you only took from your own code.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
