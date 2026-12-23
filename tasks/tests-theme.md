model: astra
effort: high
kind: tests
write: red/theme/color_tests.blood
write: red/theme/surface_tests.blood
write: red/theme/theme_tests.blood
write: red/theme/recordings_tests.blood
write: red/theme/vscode/vscode_tests.blood
write: red/assets/assets_tests.blood
check: blood check && blood lint red/theme red/assets

# Translate the tests for red's themes and assets

The signatures of `red.theme` and `red.assets` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/color.rs`, `theme/mod.rs`, `theme/surface.rs`, `theme/vscode.rs` and `assets.rs` that concerns a function declared in Blood. Keep its name as a sentence, its inputs and its expected values. Leave out tests for what isn't declared (listing and ejecting assets, Husk), and list them in your reply.

**Add `recordings_tests.blood`,** which compares with Rust red's answers in `red/theme/fixtures`. `tools/recorder/theme.rs` shows how each file was recorded and what each field means. The tests replay the same calls in Blood:

- `bundled.jsonl`: all 134 themes. Every field of a theme that was recorded has to match.
- `colors.jsonl`: all 460 answers. Four of them say `"panics":true`, where Rust red crashes. The port reports the error `invalid digit found in string` there instead. State that in the test, and check that it's exactly these four.
- `imports.jsonl`: all 89 cases, with their error texts.
- Each test checks how many entries it has read, so that an empty file can't pass.

**Rules**

- Expected values come from the Rust tests or the recordings. Never work one out by hand. If a value depends on something that's missing, leave the test out and say so.
- Use `red/filetype/recordings_tests.blood` and `red/search/recordings_tests.blood` as models. Put shared helpers in one place. Test files should read well, too.
- If a signature makes a test impossible, don't change it. Say so in your reply.
- A comparison that fails should say which entry differs, and in what.
