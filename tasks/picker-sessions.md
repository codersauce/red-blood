model: ada
effort: high
kind: translate
write: red/ui/picker/
write: red/ui/list.blood
write: red/ui/list_tests.blood
write: red/ui/list_filter.blood
write: red/ui/row.blood
write: red/ui/rich_text.blood
write: red/ui/sessions_tests.blood
write: red/ui/selection.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching --timeout 120

# Play the recorded picker sessions, and fix what differs

Five workers wrote the parts of the picker in `red/ui/picker/` at the same time, from `rust/red/src/ui/picker.rs` and `ui/picker/`. Nobody has played it as a whole yet. Do that now.

The recordings are the 170 lines of `red/ui/fixtures/pickers.jsonl`, made by `tools/recorder/red_parts/dialogs.rs`. Play them in `red/ui/picker/sessions_tests.blood` with `play_session` from `red/ui/sessions_tests.blood`. A picker's own steps are `update`, and its previews of files get prepared the way the recorder does it. If the 170 take longer than a minute, split them into several tests with `parts`, but play all of them.

Then find the cause of every difference and fix it in the picker, in the file where it belongs. Improvements **12** and **13** from `IMPROVEMENTS.md` are in the design. Nothing else from there. Leave `red/ui/picker/themes/` alone, another job writes it.

Also port the unit tests from `picker.rs` that waited for the other parts. Their names are missing in `red/ui/picker/*_tests.blood` and `red/ui/file_picker/*_tests.blood`. Leave out those that need a language server, Helix mode or the editor, and list them in your reply.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
