model: ada
effort: high
kind: improve
write: red/plugin/registry/lifecycle.blood
write: red/plugin/registry/record.blood
write: red/plugin/registry/status.blood
write: red/plugin/registry/startup.blood
write: red/plugin/registry/activate.blood
write: red/plugin/registry/reload.blood
write: red/plugin/registry/quarantine.blood
write: red/plugin/registry/commands.blood
write: red/plugin/registry/events.blood
check: blood check && blood lint red/plugin && blood test red/plugin/registry

# Load, reload and stop red's plugins

Write every body in `red/plugin/registry/` that still calls `todo.port`. The Rust is `rust/red/src/plugin/registry.rs`. `lifecycle.blood` has all signatures and gets too long with bodies, so split it into the files above, as `PLAN.md` does. JSON-RPC plugins come later. Where Rust handles one, leave room and fail loudly with `todo.port`, but only there, and list the places in your reply.

**Improvements 20 and 21** in `IMPROVEMENTS.md` are included: each call is described once, and everything red knows about a plugin is in one record. Rust keeps it in shared maps that get copied for each reload. Here a new version is built on the side, and the other plugins' records are never touched. The doc comments in the files say what has to hold.

- One plugin that fails never stops another one or the editor. Its dependents stop with it, and the user gets told once, with the same words as in Rust.
- Rust compiles plugins on several threads at startup. Here they load one after the other, because a Lua state stays on its thread. Nobody has measured yet what that costs. Startup may take at most 25% longer than Rust red, so measure all 12 bundled plugins without the agent in a release build, and give the number in your reply. The order of everything a plugin or the user can see stays.
- `walks_tests.blood` replays 120 random sessions with four plugins.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
