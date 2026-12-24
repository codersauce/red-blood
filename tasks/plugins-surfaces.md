model: astra
effort: high
kind: translation
write: red/plugin/decoration.blood
write: red/plugin/gutter.blood
write: red/plugin/overlay.blood
write: red/plugin/window_bar.blood
write: red/plugin/decoration_tests.blood
write: red/plugin/gutter_tests.blood
write: red/plugin/overlay_tests.blood
write: red/plugin/window_bar_tests.blood
write: red/plugin/surfaces_recordings_tests.blood
check: blood check && blood lint red/plugin && blood test red/plugin/decoration_tests.blood red/plugin/gutter_tests.blood red/plugin/overlay_tests.blood red/plugin/window_bar_tests.blood red/plugin/surfaces_recordings_tests.blood

# Port the decorations, gutter signs, overlays and window bars of red's plugins

The types of what plugins send are in the four Blood files. Add the managers that keep them, and what draws them, from `rust/red/src/plugin/decoration.rs`, `gutter.rs`, `overlay.rs` and `window_bar.rs`. Port every public method, with the names and the order of operations from Rust, and replace the `todo.port` calls. Leave out what only tests use and what nothing uses, and list it in your reply. Follow `PORTING.md`. Improvements: none.

- Spinners run on a clock. Pass the time in or use `std.sys.Clock` as `red/ui/spinner.blood` does, so that tests don't wait.
- Rust's maps have no order. Where the order can be seen, sort as Rust sorts, and say in a comment what breaks a tie.
- The types stay as they are, because the reader of host calls builds them.

**Tests**

- Translate every test of the four Rust files, each with its name as a sentence, its inputs and its expected values.
- `red/plugin/fixtures/models.jsonl` has random walks through all four. `tools/recorder/red_parts/plugins/models.rs` shows how they were recorded and what each field means. Do the same steps in Blood and compare each answer and each drawn screen. `red/ui/render_buffer/recordings_tests.blood` shows how recorded screens get compared. Count the steps, so that an empty file can't pass. A failure names the line, the step and the field.
- Expected values come from Rust, never worked out by hand. If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
