model: astra
effort: high
kind: translation
write: red/language/language_tools/
write: red/language/package.blood
check: blood check && blood lint red/language && blood test red/language/language_tests.blood red/language/language_tools/tools_tests.blood red/language/language_tools/finding_tests.blood red/syntax/recordings_tests.blood && blood test red/language/language_tools/sessions_tests.blood -k "what red finds"

# Language tools: what red finds, without changing anything

Red can look for language servers and formatters, tell their versions, and offer to install them. This task is everything that only looks. The Rust is `rust/red/src/language_tools/`: `recipe.rs`, `discovery.rs`, `profiles.rs`, `profiles/report.rs`, `profiles/routing.rs`, `mod.rs`, the first 270 lines of `store.rs`, and from `profiles/selection.rs` the planning and reviewing (`can_enable_directly`, `plan`, `step`, `profile_review`). The Blood files in `red/language/language_tools/` have the same names, with signatures that hold the design.

**Fill in every body that still calls `todo.port`, except these,** which a second job does: in `store/install.blood` all but `tool_directory`, `artifact_key` and `snapshot`; in `store/store.blood` `modify_store`, `reviewed_bytes` and `lock_store`; in `profiles/selection.blood` `change_profile`, `stage_profile` and `finish_stages`; in `discovery.blood` `use_candidate`. `config.blood` is yours.

**The recordings decide.** `sessions_tests.blood` plays sessions with real folders, where all programs are small scripts, and compares every report, offer, review, route and hint. `tools_tests.blood` has recipes, versions and hashes. `rust/red/` has the recorder too, in `tools/recorder/red_lsp/language_tools.rs`. You can't change the tests. If one seems wrong, say so in your reply.

Good to know:

- `==` on `std.json.Value` also compares the order of object keys. The hashes in `tool_key`, `artifact_key`, `binding` and the key of an update check end up in the user's `language-tools.json`, which Rust red reads too. So the JSON text has to be the same as serde's, byte for byte. `tool_hashes.json` has the texts. The snapshot stays in memory, so any hash will do that changes when Rust's does.
- Texts such as "Ignoring red-tools.toml: …" show only the outermost message of an anyhow error (`{e}`), while a refusal shows the whole chain (`{e:#}`, joined with ": "). `ToolError.message` is what its caller in Rust shows. Some recordings hold serde's own words, such as "missing field `primary` in `profiles.alt`". Build those from small helpers, not from a table of all recorded texts.
- `storage_message` turns an error of `private_storage` into what `{e:#}` tells.
- `red.plugin` has the packages, `red.lsp.rustup` the Rust toolchains, `red.lsp` the workspace folders, `red.syntax.formatter` the project's formatter, `red.system.utils` the search for programs. Use them.
- Nothing here may start a program or use the network.
- If a function needs more services than its signature says, add them. `red/language` is the only user.

Write tests in a new file `red/language/language_tools/finding_tests.blood`, with names that start with "language tools: finding", for what the recordings leave out: Rust's own tests from `language_tools/tests.rs` that only look, and `manager_config`, `server_config` and `copilot_config` with every field set.

**Rules**

- `red/lsp/` and `red/language/` have the signatures with doc comments, which hold the design. Read improvements 3 and 17 in `IMPROVEMENTS.md` first, then `PORTING.md`. Rust red decides everything else, also the words of messages.
- Don't change signatures that other files use. If one doesn't fit, say so in your reply. Private helpers are up to you.
- Port the Rust's unit tests of what you fill in, by name, into the test file. Leave out those that need code of others, and list them in your reply.
- Files stay under 500 lines, functions at about 60. Don't touch other files.
- In your reply: what differs from the Rust and why, what you couldn't test, and likely bugs in the Rust with file, line and shortest input. Leave bugs as they are.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
