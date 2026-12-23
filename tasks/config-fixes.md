model: astra
effort: high
kind: translate
write: red/config/decode.blood
write: red/config/keymap.blood
write: red/config/user_values.blood
write: red/config/config_override.blood
write: red/config/diagnostics.blood
write: red/config/schema/
write: red/config/action/
check: blood check && blood lint red/config && blood test red/config

# Fix what a review found in the config

A review compared `red/config` with the Rust (`src/config.rs`, `src/action.rs`, `src/action/keys.rs`). Fix these. No improvement is included.

1. **A detour through JSON changes values before they're checked.** `toml.encode_json` turns `nan`, `inf` and dates into text, so `SaveAs = nan` binds a key. Rust's serde rejects the floats and gives dates in its own way. The recordings in `fixtures/leftovers.jsonl` show each case. Fix it in one place, where the TOML value becomes something the decoders read, not once per setting.
2. **Lists in place of tables.** Serde fills a struct from a list in the order of its fields, as in `search = [false]`. Do it in the shared decoder, for every struct whose Rust counterpart derives `Deserialize` without anything that prevents it.
3. **What's left of a key binding after a mistake.** `Q = { SaveAs = 'Undo', b = 0 }` becomes a single action in Rust, because it checks the table again without the mistake. The port keeps a group of keys. `fixtures/binding_kinds.jsonl` has the kinds.
4. **Language servers on the inherited `PATH`.** `check_server_commands` skips a bare command unless the server has a `PATH` of its own. Rust looks at the inherited one (`src/config.rs:243`, `src/utils.rs:243`). Use `std.sys.Env`, and add a test with `std.sys.Env.Test`. If a caller outside `red/config` would need another capability, stop and say so.
5. **Quadratic memory in recovery.** `user_values.blood:86` writes and reads a whole section for each value. 256 preferences of file types allocate 12 MB. Make it linear, and measure it.
6. **Two places for one rule.** `action/action.blood` repeats what `action/facts.blood` says about motions and visual modes. Let it ask `facts`, and keep the difference for an empty `Multiple`. `schema/external.blood:6` repeats the field names of `red/filetype/config.blood`. Use one list if the derives allow it.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
