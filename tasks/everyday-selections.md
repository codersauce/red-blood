model: astra
effort: high
kind: translate
write: red/editing/multi_selection.blood
write: red/editing/multi_selection_tests.blood
write: red/editing/package.blood
check: blood check && blood lint red/editing && blood test red/editing

# The set of selections behind multiple cursors

Port `rust/red/src/editing/multi_selection.rs` to `red/editing/multi_selection.blood`: which places Ctrl-n finds, and which of them are selected. This task includes no improvement.

- The text comes from `red.text.buffer`. Don't copy the whole text more often than the Rust does.
- Finding the next place has to ignore case as Rust's `regex` crate does, also outside ASCII, where one character can match another of a different length in bytes. See how the port's search does that today, in `red/editor/search` and its packages, and use the same.
- Rust asserts that a set is never empty after a change. Keep that visible in the types or with an assertion.

The recording is `red/editing/fixtures/selections.jsonl` (800 lines). `steps` is null where no set comes out. Otherwise each step has the selected ranges, the active one, its number with the count, and the same ranges as lines and columns.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **The test plays every line of the recording and compares every value in it.** Count what you compared and assert the count, as `red/ui/recordings_tests.blood` does. Never skip a line or loosen a comparison. If a recording seems wrong, say so in your reply. `tools/recorder/red_parts/everyday.rs` shows how it was made.
- Also port the unit tests of the Rust file by name, where the recording does not cover them.
- The API is `pub` only where the rest of red calls it. Look at the callers in the Rust first.
- Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
