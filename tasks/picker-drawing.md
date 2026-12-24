model: astra
effort: high
kind: translate
write: red/ui/list.blood
write: red/ui/row.blood
write: red/ui/rich_text.blood
write: red/ui/list_tests.blood
write: red/ui/row_tests.blood
write: red/ui/rich_text_tests.blood
write: red/ui/picker/style.blood
write: red/ui/picker/layout.blood
write: red/ui/picker/prompt.blood
write: red/ui/picker/columns.blood
write: red/ui/picker/draw_items.blood
write: red/ui/picker/icons/
write: red/ui/picker/layout_tests.blood
write: red/ui/picker/drawing_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The picker: layout and drawing

Fill in the bodies of `red/ui/list.blood`, `row.blood` and `rich_text.blood`, and of `style`, `layout`, `prompt`, `columns`, `draw_items` and `icons/` in `red/ui/picker/`. The Rust is `rust/red/src/ui/picker.rs`, `ui/list.rs`, `ui/row.rs` and `ui/rich_text.rs`. Each body names its line. They decide where everything in a picker goes and draw it: the frame with title, badges and status, the search field, rows with icons, columns, tree lines, highlighted matches and the action bar. This task includes no improvement beyond the signatures.

Widths are the hard part: wide characters, combining marks, tabs, and windows of nine by four cells. Use `red.text` for every width and cut, and keep the order in which Rust red draws, because later cells overwrite earlier ones.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs fill in the files next to yours at the same time and call them. If one can't work, change as little as possible and say so in your reply.
- Functions of other files may still call `todo.port`. A test of yours can't go through them yet. The 170 sessions in `red/ui/fixtures/pickers.jsonl` get played by a later job, once all parts of the picker are there. Read how they were made in `tools/recorder/red_parts/dialogs.rs`, because every value and cell in them will be compared.
- Port the unit tests of the Rust file by name if they only need your files, into a `_tests.blood` file next to the code. List the others by name in your reply, with the file they wait for. Never skip one silently or loosen it.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
