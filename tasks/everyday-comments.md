model: astra
effort: high
kind: translate
write: red/editing/comment.blood
write: red/editing/reflow.blood
write: red/editing/comment_tests.blood
write: red/editing/reflow_tests.blood
write: red/editing/package.blood
check: blood check && blood lint red/editing && blood test red/editing

# Comments and reflow

Port `rust/red/src/comment.rs` to `red/editing/comment.blood` and `rust/red/src/editing/reflow.rs` to `red/editing/reflow.blood`. They recognize, add and remove comment markers, and rewrap paragraphs. `pkg/wrap` is the port of textwrap that red uses. Widths and tab stops are in `red.text`. This task includes no improvement.

The recordings are `red/editing/fixtures/comments.jsonl` (600 lines) and `reflow.jsonl` (800). In `comments.jsonl`, `each` has five answers per line, `once` is `toggle_lines` of the lines and `twice` is `toggle_lines` of `once`. In `reflow.jsonl`, the template's `reflow_line` classifies each line, and `plain_line` where that gives nothing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **The test plays every line of the recording and compares every value in it.** Count what you compared and assert the count, as `red/ui/recordings_tests.blood` does. Never skip a line or loosen a comparison. If a recording seems wrong, say so in your reply. `tools/recorder/red_parts/everyday.rs` shows how it was made.
- Also port the unit tests of the Rust file by name, where the recording does not cover them.
- The API is `pub` only where the rest of red calls it. Look at the callers in the Rust first.
- Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
