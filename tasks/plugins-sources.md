model: astra
effort: high
kind: translation
write: red/plugin/source.blood
write: red/plugin/modules.blood
write: red/plugin/metadata.blood
write: red/plugin/document_symbols.blood
check: blood check && blood lint red/plugin && blood test red/plugin/source_tests.blood red/plugin/modules_tests.blood red/plugin/metadata_tests.blood red/plugin/document_symbols_tests.blood

# Find and read the Lua sources of red's plugins, and what they say about themselves

Write every body in `red/plugin/source.blood`, `modules.blood`, `metadata.blood` and `document_symbols.blood` that still calls `todo.port`. The Rust is `rust/red/src/plugin/source.rs`, `lua/source.rs`, `metadata.rs` and `document_symbols.rs`. Improvements: none.

- A plugin must not read files outside its folder with `require`. Rust uses `cap_std` for that: the folder gets opened once, and every step below it is resolved inside, links too. `red/system/workspace_access` does something similar. `ModuleFiles.Live` has to work on macOS and Linux.
- Error texts match the Rust, also those of its JSON library. `red/plugin/package/manifest_errors.blood` already has them for the other manifest.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
