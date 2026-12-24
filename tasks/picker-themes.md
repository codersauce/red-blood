model: astra
effort: high
kind: translate
write: red/ui/picker/themes/
check: blood check && blood lint red/ui && blood test red/ui --all-reaching --timeout 120

# The theme browser and its settings

Fill in the bodies of `browser.blood` and `settings.blood` in `red/ui/picker/themes/` from `rust/red/src/ui/picker/themes.rs`. Improvement **12** from `IMPROVEMENTS.md` is in the signatures. Nothing else from there.

The recordings are the 30 lines of kind `themes` and the 30 of kind `theme_settings` in `red/ui/fixtures/panels.jsonl`. Play them in `red/ui/picker/themes/sessions_tests.blood` with `red/ui/sessions_tests.blood`.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
