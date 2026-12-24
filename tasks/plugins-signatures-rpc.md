model: ada
effort: high
kind: signatures
write: red/plugin/rpc/
write: red/plugin/registry/rpc_activation.blood
write: red/plugin/registry/rpc_commands.blood
write: red/plugin/registry/rpc_resources.blood
write: red/plugin/registry/rpc_events.blood
write: red/plugin/registry/record.blood
check: blood check && blood lint red/plugin

# Declare how red talks to plugins that are programs of their own

Besides Lua plugins, red runs plugins that are programs and speak JSON-RPC over their pipes. The Rust is `rust/red/src/plugin/rpc.rs` and the parts of `plugin/registry.rs` with `rpc` in their names. `rust/red/docs/EXTERNAL_PLUGINS.md` describes the protocol. Declare the types and functions for them. Bodies call `todo.port("src/plugin/FILE.rs:LINE name")`, except for those of one or two lines. Later jobs write the bodies: one for `rpc/`, one or two for `registry/rpc_*`.

**Improvements 3, 5, 21 and 22** in `IMPROVEMENTS.md` are included.

- **3 and 5:** Programs run on `red.system.children`, and messages go through `red.system.json_rpc` (`peer` with its `PLUGIN` options, and `waiting`). Both are finished, and Rust's recorded answers for them are replayed. `red/lsp/client/` and `red/plugin/process/manager.blood` show how others build on them. In Rust, each connection has several async tasks that wait for each other. Here a connection is a state that takes events and the time, and gives back what to do. It runs on the editor's thread and never waits.
- **21:** What belongs to one such plugin is in its `PluginRecord`, next to what a Lua plugin has. So `record.blood` may change, but keep what the other files use.
- **22:** A request from such a plugin becomes the same typed operation that Lua's calls become where they do the same thing. `rust/red/src/editor.rs:24451` to `25275` handle the 23 methods today. Declare one table of the methods, with the reader of the parameters of each and the type of its result. Carrying them out needs the editor and comes later, so declare only what it will call. Keep the differences that `IMPROVEMENTS.md` lists.

**Think about these, and say in a doc comment what holds:**

- A plugin that doesn't answer, stops reading, sends damaged or oversized messages, exits in the middle of an activation, or gets reloaded while it still works on a command. Rust's time limits, queue limits and texts stay.
- Which answers and events reach the user or another plugin, and in which order.
- What gets closed when such a plugin stops: panels, pickers, watches on documents, its text in the status line, and open commands.

List in your reply what's hard to decide, and likely bugs in the Rust with the file, the line and the shortest input. Follow `PORTING.md`.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
