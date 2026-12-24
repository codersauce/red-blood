model: astra
effort: high
kind: translate
write: red/ui/info.blood
write: red/ui/input_prompt.blood
write: red/ui/keymap_hints.blood
write: red/ui/sessions_tests.blood
write: red/ui/info_tests.blood
write: red/ui/input_prompt_tests.blood
write: red/ui/keymap_hints_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The input prompt, the text popup, the key hints, and the player for recorded sessions

Fill in the bodies of `red/ui/info.blood`, `input_prompt.blood` and `keymap_hints.blood` from `rust/red/src/ui/{info,input_prompt,keymap_hints}.rs`. Improvement **12** from `IMPROVEMENTS.md` is in the signatures. Nothing else from there.

**First write the player** in `red/ui/sessions_tests.blood`, because five more jobs use it: for messages, the status line's layout, the shortcuts, the theme dialogs and the pickers. `tools/recorder/red_parts/dialogs.rs` made the recordings, above all `session` and `Shown`. The player reads an event, sends it to any `Dialog`, and compares red's answer, the cursor, the rows and the styles that changed, `context` and `actions`. A step can also be `resize`, `theme`, `wait` (500 ms pass on the clock that you hand in) or something that only one kind of dialog knows, so callers pass a function for those. Bundled themes come from `red.assets`, as `ui_theme` in `recordings_tests.blood` shows. A failure names the file, line, step and cell. It returns how many values it compared.

The recordings are the 30 lines of kind `input` and the 30 of kind `info` in `red/ui/fixtures/panels.jsonl`, and all 60 of `key_hints.jsonl`.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs work next to yours at the same time. If one can't work, change as little as possible and say so in your reply.
- **The tests play every line of the recordings named above and compare every value in them.** Count what you compared and assert the count. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- Also port the unit tests of the Rust file by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
