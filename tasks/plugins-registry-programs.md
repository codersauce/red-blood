model: ada
effort: high
kind: translation
write: red/plugin/registry/rpc_activation.blood
write: red/plugin/registry/rpc_handshake.blood
write: red/plugin/registry/rpc_retirement.blood
write: red/plugin/registry/rpc_commands.blood
write: red/plugin/registry/rpc_events.blood
write: red/plugin/registry/rpc_resources.blood
write: red/plugin/registry/commands.blood
write: red/plugin/registry/events.blood
write: red/plugin/registry/startup.blood
write: red/plugin/registry/reload.blood
write: red/plugin/registry/quarantine.blood
write: red/plugin/registry/activate.blood
check: ! grep -rn "todo.port" red/plugin/registry && blood check && blood lint red/plugin && blood test red/plugin/registry --timeout 120 && blood build red -o .blood/red-check

# Start, reload and stop plugins that are programs of their own

Write every body in `red/plugin/registry/rpc_*.blood` that still calls `todo.port`. The Rust is `rust/red/src/plugin/registry.rs`. The declarations and their doc comments say what has to hold, and all tests in `red/plugin/registry/` are written. They have to pass.

What it stands on is finished: `red/plugin/rpc/` is the connection, a state that takes events and the time and gives back effects. `red/system/children/` runs the programs, and its `README.md` explains mailboxes, tickets and backpressure. The part of the registry for Lua plugins is done too (`activate`, `startup`, `reload`, `quarantine`, `commands`, `events`). Those files are in the list above only for the few lines that call into yours. `rpc_activation.blood` gets too long with bodies. Split it: the handshake and what it validates go into `rpc_handshake.blood`, and retiring and polling a session into `rpc_retirement.blood`.

**Improvements 3, 5, 21 and 22** in `IMPROVEMENTS.md` are included, and no other one: programs run on the shared program service, messages go through the shared JSON-RPC core, everything red knows about a plugin is in its record, and a program's requests are the same `HostCall`s that Lua makes.

**Look closely at:**

- **Nothing waits.** Rust starts tasks and joins them. Here `poll_rpc_lifecycle` and `poll_rpc_commands` move everything forward, with the time passed in. Every path that Rust awaits needs a state here, and an entry in the deadline that a turn gives back, or it hangs until the next key.
- **Generations.** A reload starts the new program next to the old one. Until the new one is ready, the old one keeps its commands, events, panels and pickers. An answer, a request or an exit of an old program must never reach the new one.
- **Each program is released once,** also when the handshake fails, the plugin is reloaded twice in a row, or the editor ends in the middle. A `PluginProgram` is linear, so the compiler helps.
- **The end of a plugin.** Its open command, waiting events, watched documents, status text, panels and pickers go away in the order of Rust, and the user is told once with the same words.
- **One failing plugin never stops another one or the editor.** Texts and numbers come from another program.
- **Fairness.** A program that writes without pause may not keep the others from being read. The turn has a budget.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write in it at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
