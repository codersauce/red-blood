model: astra
effort: high
kind: translate
write: red/commands/command_palette/
write: red/commands/palette_tests.blood
write: red/ui/keyboard_shortcuts/command_score.blood
write: red/ui/keyboard_shortcuts/command_score_tests.blood
check: blood check && blood lint red/commands red/ui && blood test red/commands --all-reaching

# The command palette

Fill in the bodies of `entries.blood` and `shortcuts.blood` in `red/commands/command_palette/`, and of `red/ui/keyboard_shortcuts/command_score.blood`, from `rust/red/src/command_palette.rs`. Improvement **11** from `IMPROVEMENTS.md` applies: the 111 rows are the only table, and hints take their labels from it. Nothing else from there.

The recording is `red/commands/fixtures/palette.jsonl`, 16 lines, made by `tools/recorder/red_parts/palette.rs` (`palette`). Each has settings as TOML text, which `red.config` reads on top of the defaults, and plugin commands. For these it lists the entries, the picker's rows, the scores of 20 queries, the hints after each prefix, the shortcuts for each mode, and the names for completion. Compare all of it. An action is compared through its JSON form, and the target of a shortcut through Rust's debug text. If that text can't be produced exactly for some actions, compare the action itself where it's possible, and list in your reply which ones are compared how.

The score decides the order in the palette, so it has to be equal to the last digit. `pkg/skim` is the port of the matcher.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs work next to yours at the same time. If one can't work, change as little as possible and say so in your reply.
- **The tests play every line of the recordings named above and compare every value in them.** Count what you compared and assert the count. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- Also port the unit tests of the Rust file by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
