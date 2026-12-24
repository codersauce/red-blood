on: command-palette
model: astra
effort: high
kind: translate
write: red/commands/command_completion.blood
write: red/commands/command_completion_tests.blood
write: red/commands/completion_recordings_tests.blood
check: blood check && blood lint red/commands red/ui && blood test red/commands --all-reaching

# Completion on the command line

Fill in the body of `red/commands/command_completion.blood` from `rust/red/src/command_completion.rs`. Improvement **11** from `IMPROVEMENTS.md`: names and short forms come from `red/commands/colon.blood`. Nothing else from there.

The recording is `red/commands/fixtures/completion.jsonl`, 500 sessions, made by `tools/recorder/red_parts/palette.rs` (`completion`). Each has plugin commands, a line, and steps: `next` and `previous` press Tab and Shift-Tab, `type` sets the line and ends the round. The files to complete are in `red/commands/fixtures/files`. The languages of `:syntax` are the four words in the recorder.

`completion_names` in `command_palette/entries.blood` belongs to another job and isn't there when yours starts. This job runs after it.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs work next to yours at the same time. If one can't work, change as little as possible and say so in your reply.
- **The tests play every line of the recordings named above and compare every value in them.** Count what you compared and assert the count. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- Also port the unit tests of the Rust file by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
