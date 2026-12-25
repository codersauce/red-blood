model: astra
effort: high
kind: translate
on: runtime-files-base
write: red/assets/
write: red/cli/
check: blood check --all-errors && blood lint red red/assets && blood test red/assets red/cli

# Port the commands for red's built-in files

`red --runtime-files` lists the plugins and themes that red can load, and `red --eject plugins/NAME` copies one into the user's settings. Translate what's missing for both from `rust/red/src/assets.rs` and `rust/red/src/assets/lua_bundle.rs`:

- `red/assets/runtime_files.blood` (new): `list_runtime_assets` with the names of files in a folder, `parse_asset_path` and `eject_runtime_asset`, with the same error messages, word for word. It takes the `Roots` that `red/assets/resolve.blood` already has instead of reading `$RED_RUNTIME` again.
- `red/assets/lua_bundle.blood` (new): `eject_lua`.
- `red/cli/runtime_files.blood` (new, `namespace red.cli.runtime_files`): `render`, from `render_runtime_files`. `red.assets` can't depend on the command line, so it lives here. `red/cli/style.blood` has the table and the colors. Its `table` always has a header and no indentation, so extend it for a list without a header and with two spaces in front. The callers there now must keep their output.

Already ported, so use it: `RuntimeAssetListEntry` and the other kinds in `red/assets/kinds.blood`, the lookup in `resolve.blood`, the files inside the program in `bundled.blood`, `eject` in `plugin_manifest.blood` and the transaction in `red/system/publication.blood`. Add an alias or make something public there if you need it, but don't write it twice.

Leave `red/cli.blood` and `red/utilities.blood` alone. I connect the options there afterwards.

This writes into the user's settings. A file that's already there stays as it is without `force`, also if the copy fails halfway, and with `force` the old one stays until the new one is complete, wherever the Rust promises that. If the Rust promises less somewhere, port it as it is and say so.

Port the tests of `assets.rs` and `lua_bundle.rs` for these functions by the same names in words, with folders of `std.r#test.TempDir`. Take expected values from the Rust, never by hand. The tests must not depend on the user's own settings or environment.

Follow `PORTING.md`. In your reply, list every place where you departed from the Rust, and why, and anything that looks like a bug in the Rust.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
