model: ada
effort: high
kind: translate
write: red/editing/window/follow_edits.blood
check: blood check && blood lint red/editing && blood test red/editing

# Keep every window's view in place while the text changes

Replace every `todo.port` in `red/editing/window/follow_edits.blood` with the code of the Rust lines it names, in `rust/red/src/window.rs:1400-1700`. The signatures and tests are finished, and everything it needs is ported: `red.text.buffer`, `red.editing.anchor_edits` and the windows. `red/editing/fixtures/follow_edits.jsonl` has 400 recorded cases with 812 edits, in windows that show the same buffer.

- **Improvement 1** (`IMPROVEMENTS.md`): the buffer keeps its last edits, up to 256 changes or 256 KB. A window follows them instead of comparing whole texts. The comments in the file say how to get the original bytes of a touched line back.
- **A gap in the history** has no Rust counterpart. The cursor and view then have to be valid for the new text, for every text, insert mode or not. Add your own tests to a new section of your reply if they need a file you may not write.
- **Typing in one window costs next to nothing in the others**, also in a file with a single line of 100 MB. Measure one insertion with a second window on the same buffer, and say what you found.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
