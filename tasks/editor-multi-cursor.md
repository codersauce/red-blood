model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Multiple cursors

Fill in the bodies in `red/editor/multi_cursor/` from `rust/red/src/editor/multi_cursor.rs`, and connect them. `red/editing/multi_selection.blood` has the logic without the editor. Improvements **1**, **7** and **9** from `IMPROVEMENTS.md` are in the signatures. Nothing else from there.

All line numbers are in `rust/red/src/editor.rs`, unless another file is named: call `multi_cursor_key_action` before the prefixes of Normal mode and macros (17184 to 17294), and keep Ctrl-N and Ctrl-Up/Down in the lookup of bindings. The 23 arms at 21144 go to `execute_multi_cursor_action`, without history. Typed characters, Backspace, paste and going back to Normal mode get caught at 18845, 19828, 22086 and 18305. Draw `multi_cursor_render_ranges` after search and brackets (`editor/rendering.rs:3294`), and show `multi_cursor_status_label` in the status line (`editor/rendering.rs:4270`).

The recordings are all 43 lines of `red/fixtures/multi_cursor.jsonl`. Every one of them has to pass completely, screens included.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and another session changes `file_vim/` and `actions/` too. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

Play the recordings through `red/editor/recordings/suite.blood`, the way `suite_tests.blood` does, in a test file of your own. That test goes by name or by file and fails if a name is missing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
