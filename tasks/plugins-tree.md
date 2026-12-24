model: astra
effort: high
kind: translation
write: red/plugin/tree/
check: blood check && blood lint red/plugin && blood test red/plugin/tree

# Port the tree model of red's plugin panels

Write the bodies in `red/plugin/tree/model.blood` that still call `todo.port`, and the rest of `rust/red/src/plugin/tree.rs`: `tree/rows.blood` from line 396 (which rows there are, and one row at a time) and `tree/style.blood` from line 720 (icons, status letters, matches and colors). Keep the names and the order of operations. Improvements: none.

- `TreePanelModel.from_directory` takes the arguments of the Lua helper `tree.update_directory` as `lua.Data`. In Rust they're Husk values: read `rust/red/src/plugin/lua/value.rs` and `runtime.rs:3124` to see how a Lua table becomes one. Keep every difference that a plugin can see, such as missing against `nil`, and which numbers count as numbers.
- A tree can have 100,000 rows. Only visible rows get built, as in Rust, and no step may copy the whole tree.

**Tests** go into `tree/model_tests.blood` and `tree/style_tests.blood`. Translate every test in `tree.rs`, each with its name as a sentence, its inputs and its expected values. Expected values come from Rust, never worked out by hand. Skip those that need the panel manager, and list them in your reply: `panel.rs` isn't ported yet.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: files under 500 lines, functions of about 40.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
