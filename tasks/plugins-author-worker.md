model: astra
effort: high
kind: translation
write: red/plugin/lua/check.blood
write: red/plugin/author/worker.blood
write: red/plugin/author/worker_child.blood
write: red/plugin/author/fixture.blood
write: red/plugin/author/worker_job_tests.blood
write: red/plugin/lua/check_tests.blood
write: red/plugin/lua/plugin.blood
write: red/plugin/package/rules.blood
write: red/plugin/package/
check: ! grep -rn "todo.port" red/plugin/lua red/plugin/author/worker.blood red/plugin/author/fixture.blood red/plugin/package && blood check && blood lint red/plugin && blood test red/plugin/lua red/plugin/package --timeout 120 && blood test red/plugin/registry --timeout 120 -k "Packaged module changes" -k "Single-file Lua install" && blood build red -o .blood/red-check

# Check and run a plugin's draft in a program of its own

Write every body that still calls `todo.port` in `red/plugin/lua/check.blood`, `red/plugin/author/worker.blood`, `red/plugin/author/fixture.blood` and `red/plugin/package/rules.blood`. The Rust is `rust/red/src/plugin/lua/check.rs`, `rust/red/src/plugin/author/worker.rs`, `rust/red/src/plugin/lua/agent.rs`, `rust/red/src/plugin/lua/fixture.rs:315`, `rust/red/src/plugin/lua/mod.rs:188` and `rust/red/src/plugin/package.rs:1570`. The declarations and their doc comments say what has to hold.

Another job writes `red/assets/lua_catalog.blood` and the commands in `red/plugin/author/` at the same time. `validate_sources` needs the catalog, so its tests on the recorded `check` commands only run after both are merged. Test `lua_check_call` with a small catalog that the test builds itself, if its type allows that, and say in your reply what could only be compiled.

No improvement is included. Things to know:

- `check` reads the plugin's sources again after compiling. `LuaPlugin` has to keep them, which it doesn't yet: `Inputs.take_sources()` has them. Do it in a way that costs an ordinary plugin nothing after it's loaded.
- `validate_script_package` for Lua compiles the entry, compares it with the manifest and checks its calls, as in Rust. It runs when a package gets installed. Husk stays refused. If its `needs` have to grow, change the callers too and list them in your reply.
- A test file has a name of its own, separate from the entry of its package, so that errors name the right one.

**Look closely at:**

- **The child must not see anything of the user.** It gets a new environment, an empty folder as its home and nothing else, and it refuses to run without `RED_PLUGIN_WORKER`. The parent never waits longer than 15 seconds and never reads more than 4 MiB.
- **Lua from a draft runs only in the child,** never in the parent.
- **The order of errors and their exact words.** `red/plugin/fixtures/author.jsonl` has 772 recorded checks to compare with.
- **What the checker reads out of the syntax tree:** calls with a string or a table as their only argument, methods with a colon, names in brackets, comments inside of calls.

Add tests for the job file, the limits, a child that ends badly, and the checker, with expected values from the Rust or from the recordings.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write in it at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
