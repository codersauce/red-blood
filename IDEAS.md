# Ideas from the port

Simpler designs that came up while porting, for the port, red or vimlet. **None of them is approved.** Nothing here gets built until the user says so. An approved idea moves to `IMPROVEMENTS.md` and `PLAN.md`, with a number and a check of its own.

Bugs go in `BUGS.md`. Line numbers are those of the commits pinned in `PLAN.md`.

## Sentence motions read only the text around the cursor

- **Where:** vimlet and the port
- **Today:** `(`, `)`, `is` and `as` split the whole text into sentences on every key, even to move by one (`sentence_units` in vimlet's `src/motion/objects.rs:280`, called at 360 and 386).
- **Simpler:** start at the last blank line before the cursor, where the splitting begins anew anyway, and stop once enough sentences are found.
- **Saves:** time. `)` near the top of red's own `editor.rs` (2 MB) takes 24 ms, and `}` 0.001 ms.
- **Could break:** going back over blank lines and large counts. The recordings of both motions cover them.
- **Effort:** small, one private function. No signature changes.

## One test program instead of 16

- **Where:** red. The port doesn't have this problem.
- **Today:** 16 files in red's `tests/` contain `mod common`. Each becomes a program of its own, with its own copy of the 28 tests in `tests/common/editor_harness.rs`.
- **Simpler:** one `tests/main.rs` with the 16 files as modules.
- **Saves:** linking 15 programs, and running the same 28 tests 15 more times.
- **Could break:** tests that change something for the whole process, such as an environment variable, would share it. The CI commands that name a test file (`--test editing`) need a filter instead.
- **Effort:** small.
