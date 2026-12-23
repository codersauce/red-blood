model: astra
effort: high
kind: translate
write: red/ui/render_buffer/cells.blood
write: red/ui/render_buffer/diff.blood
write: red/ui/render_buffer/text.blood
write: red/ui/geometry.blood
write: red/ui/view.blood
write: red/ui/terminal_output.blood
check: blood check && blood lint red/ui && blood test red/ui -k red.ui.render_buffer -k "popup" -k "cursor" -k "rectangle"

# Port red's screen grid

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src/ui/render_buffer.rs`, `ui/geometry.rs`, `ui/view.rs` and `terminal_output.rs`. The signatures and tests are finished. `red/ui/fixtures/grids.jsonl` has 80 random drawings of 12 steps each, with the grid and its changes after every step.

- **Drawing and comparing a grid is what red does on every key.** Once a grid is warm, writing text, filling and comparing allocate nothing, except for a character of more than the bytes a cell holds inline. Writing a full screen of 200×60 cells takes at most 100 µs in a release build, and comparing two equal ones at most 20 µs. Measure both, and say what you found.
- The width of text comes from `red.text`, which is ported. Measure a line once, not once per cell.
- The confirmations, action bars, icons and dialogs are other jobs. Their tests still fail.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task except where a comment names one. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
