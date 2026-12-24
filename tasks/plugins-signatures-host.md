model: ada
effort: xhigh
kind: signatures
write: red/plugin/calls/
write: red/plugin/host/
write: red/plugin/lua/
write: red/plugin/runtime/
write: red/plugin/registry/
write: red/plugin/panel/
write: red/plugin/workspace/
write: red/plugin/tree/
write: red/plugin/decoration.blood
write: red/plugin/gutter.blood
write: red/plugin/overlay.blood
write: red/plugin/window_bar.blood
write: red/plugin/document.blood
check: blood check && blood lint red/plugin

# Write the types and signatures of red's plugin host in Blood

Declare what Lua plugins ask of red, how those calls are read, and who owns what a plugin registers. Other workers fill in the bodies independently, file by file. The Rust is in `rust/red/src/plugin`. Read `PORTING.md`, the section "Plugins" in `IMPROVEMENTS.md`, and `pkg/lua/README.md` first.

**Included improvements:** 20 (each host call is described once), 21 (one record per plugin), and the part of 23 that decides how snapshots are stored. No others.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own docs.

**What to write**

- Every type with its fields, variants and doc comments, and every function that more than one file uses, with its final signature.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/plugin/runtime.rs:4353 resolve_command")`. Bodies of up to three lines can be ported right away. Trivial derives, constants and the rows of the call table are finished code, not signatures.
- Leave out Husk and everything that only serves it, `red plugin test`, and JSON-RPC plugins. Registry types have to leave room for JSON-RPC plugins, which come next: see `rust/red/src/plugin/registry.rs`.
- `red/plugin/package/`, `catalog.blood` and `registry/validate.blood` are finished. Don't change them.

**Files**

- `host/request`: `PluginRequest` with all its cases and their names from `host.rs`. `host/snapshots`: what the editor stores for plugins.
- `calls/table`: one row per call of `host_api.json`, with its Lua name, kind, what it owns and what closes it, its permission, whether plugin tests may use it, and its result. `calls/read` and more files by topic: reading the arguments. `calls/decode`: values like `serde_json::from_value` reads them, with its error texts.
- `runtime/` and `lua/`: the host of a running Lua plugin, its turns, callbacks, helpers and resources, from `lua/mod.rs`, `lua/command.rs`, `lua/resources.rs`, `lua/value.rs` and `runtime.rs`.
- `registry/record`: everything red knows about one plugin.
- The types that requests carry, without the managers that keep and draw them: `panel/config` and `panel/blocks` from `panel.rs`, `workspace/model` from `workspace.rs`, `tree/model` from `tree.rs`, `decoration`, `gutter`, `overlay`, `window_bar`, `document`.

**Reuse what exists.** `PickerItem`, `PickerHandle`, `ComposerHandle`, their callbacks, `PluginLocation` and `OpenLocationTarget` are in `red/config/action/`. `ThemeStyleSpec` and `Style` are in `red/theme`, `UiAction` in `red/ui/action_bar`, `ConfirmationOptions` in `red/ui/confirmation`, `TextRange` in `red/text/undo`, `WindowManagerSnapshot` in `red/editing/window`, `Query` in `red/search`, `PanelSide` in `red/onboarding/preferences`, `PluginPermissions` in `red/config/schema`. If one can't be used as it is, say so in your reply instead of declaring a second one.

**Decisions that matter most**

- **One description per call.** Adding a call should mean one row, one case and one place that reads it. Rust converts some values from Lua to Husk's type, to JSON and to a Rust type. Read `lua.Data` directly, but keep every difference that a plugin can see: which numbers and strings count as numbers, what a missing argument does compared to `nil`, defaults, and error texts. `red/plugin/fixtures/calls.jsonl` has Rust red's answer for every call with missing, empty, wrong and extra arguments. Each line is a call, and each case is `[ARGUMENTS, REQUESTS]` or `[ARGUMENTS, {"error": TEXT}]`.
- **Agent calls** are read like all others. What they do comes in a later phase, so their types can stay as small as the request needs.
- **One record per plugin.** It owns commands, listeners, timers, pending requests, dialogs and resources. Listeners of all plugins still run in the order they were added, and a reloaded plugin goes last. A new version is built on the side without copying the other plugins' records, and a failed reload leaves nothing behind. The old version's teardown takes effect before anything the new one asked for.
- **Requests** go into a queue that the editor empties. While a plugin loads, its requests wait on the side.
- **Time, files and programs** come through services, so that tests can control them. The program service is in `red/system/children`.
- **A Lua state is linear** and stays on one thread. Show in a small test program that your record can own one, and that replacing and removing records closes it.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, what you tried and rejected, and anything in the Rust that you couldn't express or that looks like a bug.
