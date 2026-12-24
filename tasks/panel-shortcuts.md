on: panel-sessions, text-area
model: astra
effort: high
kind: translate
write: red/ui/keyboard_shortcuts/model.blood
write: red/ui/keyboard_shortcuts/panel.blood
write: red/ui/keyboard_shortcuts/panel_tests.blood
write: red/ui/shortcut_catalog.blood
write: red/ui/shortcut_catalog_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The list of keyboard shortcuts

Fill in the bodies of `model.blood` and `panel.blood` in `red/ui/keyboard_shortcuts/`, and of `red/ui/shortcut_catalog.blood`, from `rust/red/src/ui/{keyboard_shortcuts,shortcut_catalog}.rs`. The search text is a `red.editing.LineField` with `SHORTCUTS_FIELD` (improvement **13**). Nothing else from `IMPROVEMENTS.md`.

The recordings are the 60 lines of `red/ui/fixtures/shortcuts.jsonl` and all lines of `shortcut_catalog.jsonl`. `tools/recorder/red_parts/dialogs.rs` (`shortcuts`) and `palette.rs` (`catalog`) made them. The list isn't a `Dialog`, so take from `red/ui/sessions_tests.blood` what fits: reading events and comparing the screen.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs work next to yours at the same time. If one can't work, change as little as possible and say so in your reply.
- **The tests play every line of the recordings named above and compare every value in them.** Count what you compared and assert the count. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- Also port the unit tests of the Rust file by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
