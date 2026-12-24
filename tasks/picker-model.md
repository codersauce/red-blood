model: astra
effort: high
kind: translate
write: red/ui/picker/model.blood
write: red/ui/picker/builder.blood
write: red/ui/picker/contract.blood
write: red/ui/picker/update.blood
write: red/ui/picker/input.blood
write: red/ui/picker/events.blood
write: red/ui/picker/model_tests.blood
write: red/ui/picker/input_tests.blood
write: red/ui/pointer.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The picker: model, updates and keys

Fill in the bodies of the picker's `model`, `builder`, `contract`, `update`, `input` and `events` in `red/ui/picker/`, and of `red/ui/pointer.blood`. The Rust is `rust/red/src/ui/picker.rs`, `ui/pointer.rs` and `plugin_contract/dialogs.rs`. Each body names its line. This is how a picker gets built, what a plugin's updates change, and what each key and click does. The search text is a `red.editing.LineField` with `PICKER_FIELD`. Its bodies are being written by another job.

Improvement **13** applies where a comment names it: `handle_input` and the trait's `handle_event` share one path, and only the scoring differs. Improvement **12**: actions that need the editor go through `take_selection`. Nothing else from `IMPROVEMENTS.md`.

The order of the checks for each key matters most, and so do the history of queries, double clicks, and which row stays selected after new items arrive.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs fill in the files next to yours at the same time and call them. If one can't work, change as little as possible and say so in your reply.
- Functions of other files may still call `todo.port`. A test of yours can't go through them yet. The 170 sessions in `red/ui/fixtures/pickers.jsonl` get played by a later job, once all parts of the picker are there. Read how they were made in `tools/recorder/red_parts/dialogs.rs`, because every value and cell in them will be compared.
- Port the unit tests of the Rust file by name if they only need your files, into a `_tests.blood` file next to the code. List the others by name in your reply, with the file they wait for. Never skip one silently or loosen it.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
