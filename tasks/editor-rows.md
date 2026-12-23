model: ada
effort: xhigh
kind: translate
write: red/editor/scroll/rows.blood
write: red/editor/display_layout/
write: red/editor/geometry/
write: red/editor/scroll/screen_lines.blood
check: blood check && blood lint red/editor && blood test red/editor -k red.editor.display_layout

# Lay out lines and walk over their rows

Replace every `todo.port` in `red/editor/scroll/rows.blood`, `scroll/screen_lines.blood`, `display_layout/` and `geometry/` with code. The Rust is in `rust/red/src/editor/display_layout.rs` and at the lines of `rust/red/src/editor.rs` that each stub names. This task includes **improvement 8** from `IMPROVEMENTS.md`, and nothing else in there.

- The comment above each stub says what the function has to do. The eleven loops listed above `walk_rows` keep every difference between them that a user can see.
- If `display_layout/layout_tests.blood` isn't there yet, write the tests you need in a scratch folder. Compare against Rust by translating the old loops as they are into a scratch test, and check that the walker gives the same rows, stops and cursor for a few hundred random texts, widths, scroll positions and heights. Include tabs, wide characters, empty lines, lines longer than the window, `\r\n`, and heights of 0 to 3. Say how many cases you ran and what you found.
- **Speed**, measured in a release build: Ctrl-D in a window with 50 rows in a file of 100 MB takes well under 1 ms. Moving to the end of one line of 100 MB takes no longer than reading it once. Report both, and how many lines a warm and a cold Ctrl-D lay out.
- A picture, table or block belongs to phase 8. Where the Rust asks for one, the row is text.

**Rules**

- Port bugs as they are, and name them in your reply. Keep the Rust's names and order.
- Use the signatures. If one is clumsy, keep it and report it. A private helper is yours to choose.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Reply with what a reviewer should look at first.
