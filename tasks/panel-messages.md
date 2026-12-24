on: panel-sessions
model: astra
effort: high
kind: translate
write: red/ui/messages.blood
write: red/ui/messages_tests.blood
write: red/ui/statusline_layout/panel.blood
write: red/ui/statusline_layout/events.blood
write: red/ui/statusline_layout/panel_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The message history and the status line's layout

Fill in the bodies of `red/ui/messages.blood`, `red/ui/statusline_layout/panel.blood` and `events.blood` from `rust/red/src/ui/{messages,statusline_layout}.rs`. Improvement **12** from `IMPROVEMENTS.md` is in the signatures. Nothing else from there.

The recordings are the 30 lines of kind `messages` and the 30 of kind `statusline` in `red/ui/fixtures/panels.jsonl`. Play them with `red/ui/sessions_tests.blood`.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs work next to yours at the same time. If one can't work, change as little as possible and say so in your reply.
- **The tests play every line of the recordings named above and compare every value in them.** Count what you compared and assert the count. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- Also port the unit tests of the Rust file by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
