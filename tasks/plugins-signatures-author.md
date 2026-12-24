model: ada
effort: high
kind: signatures
write: red/assets/
write: red/plugin/author/
write: red/plugin/lua/check.blood
check: blood check && blood lint red/assets red/plugin && pkg/embed/make-embed --check -o red/assets/files.c bundled

# Declare red's tools for plugin authors

`red plugin new`, `check`, `test`, `try`, `api`, `example`, `sdk` and `skill` help people and agents to write Lua plugins. The Rust is `rust/red/src/plugin/author/`, `src/plugin/lua/check.rs`, `src/assets/lua_catalog.rs` and `src/plugin_contract/host_api.rs`. Declare the types and functions for them. Bodies call `todo.port("src/FILE.rs:LINE name")`, except for those of one or two lines. Later jobs write the bodies: one for the catalog, one for `check`, one for the rest.

| Rust | Blood |
|---|---|
| `assets/lua_catalog.rs`, `plugin_contract/host_api.rs` | `red/assets/lua_catalog.blood`, and more files next to it if it gets long |
| `plugin/lua/check.rs` | `red/plugin/lua/check.blood` |
| `plugin/author/{mod,cli,skills,templates,worker}.rs` | `red/plugin/author/{author,cli,skills,templates,worker}.blood` |

**Embedded files.** Copy these byte for byte into `red/assets/bundled/author/`, then run `pkg/embed/make-embed -o red/assets/files.c bundled`: `src/plugin/host_api.json`, `src/plugin/lua/types.lua`, everything in `src/plugin/lua/templates/`, and the three guides in `.agents/skills/red-plugin-{author,port,use}/SKILL.md`. Add accessors for them to `red/assets/`. The lists of themes and plugins must not change.

**Improvement 20** in `IMPROVEMENTS.md` is included, and no other one. Each host call is described once, in `red/plugin/calls/table.blood`. `red.plugin` depends on `red.assets` and not the other way around, so think about which of the facts that the catalog shows (Lua name, kind, permission) come from that table, which only exist in `host_api.json` (description, signature, version), and where the code that joins them lives. If it fits better in `red/plugin/author/`, put it there and say why. A test has to show that both list the same 149 calls.

**What holds:**

- `red/plugin/fixtures/author.jsonl` has 2,017 commands of Rust red with their output, exit status and the files they write. All of it has to come out the same later, including the order of keys in JSON, which `serde_json` sorts unless a struct is written directly.
- The commands `test` and `try`, and running a test scenario, need the detached editor, which isn't there yet. Declare what they call as a value or bundle that the program passes in, as Rust does with `RunFixture`. Everything else has to work without it.
- `check`, `test` and `try` run in a second process of the same program: `red plugin __worker FILE`, with an empty environment except for the listed variables, 15 seconds, and 4 MiB for the job and for the result. Use the program service in `red/system/children` (its README explains it). Nothing of the draft may run in the first process.
- `check` parses Lua with the grammar in `pkg/grammars`, through what `red/syntax` offers. Don't add a dependency.
- Folders are created under a temporary name and renamed when they're complete. A file that the user changed is never overwritten or deleted. Declare the services so that tests can use `MemFs` where that's possible.
- The parser of the command line is `red/cli/plugins.blood`. Another session owns it, so don't change it. Declare `AuthorCommand` and a function that adds the subcommands to a `cli.Spec`, in the same way as there, and one that reads them from the matches. List in your reply what has to be hooked up.

List in your reply what's hard to decide, and likely bugs in the Rust with the file, the line and the shortest input. Follow `PORTING.md`. All files in `red/plugin/lua/` and `red/plugin/author/` share the namespace that their neighbors use, so give private helpers names that can't collide.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
