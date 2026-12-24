model: astra
effort: high
kind: tests
write: red/plugin/runtime/testing.blood
write: red/plugin/runtime/reload_tests.blood
write: red/plugin/runtime/dialogs_tests.blood
write: red/plugin/runtime/timers_tests.blood
write: red/plugin/runtime/snapshots_tests.blood
write: red/plugin/runtime/commands_tests.blood
write: red/plugin/runtime/results_tests.blood
write: red/plugin/runtime/helpers_tests.blood
write: red/plugin/lua/plugin_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests for the host of red's Lua plugins

The signatures in `red/plugin/runtime/`, `lua/`, `host/` and `registry/record.blood` are declared, but the bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run. This covers improvements 20, 21 and the storage part of 23 in `IMPROVEMENTS.md`.

**Translate** all of `rust/red/src/plugin/lua/tests.rs`, and from `rust/red/src/plugin/runtime.rs` the tests about the host itself: reloads and their order of effects, failed exports, teardowns and activations, dialogs and their owners, timers, snapshots, commands and their arguments, requests, results that don't fit into a plugin's memory, and the native helpers for diffs and Git status. Not the tests of single bundled plugins such as neotree or git: another job does those.

**Add tests for the promises of improvement 21** in `IMPROVEMENTS.md`: listeners of several plugins run in the order they were added, a reloaded plugin goes last, a failed reload changes nothing, and the old version's teardown takes effect before anything the new one asked for. Take the expected order from `red/plugin/fixtures/lifecycle.jsonl` or a Rust test.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- `PluginRequest` is smaller here than in Rust: most requests are `.Call { owner, call, reply }` with a `HostCall` that has the fields of the Rust request. `red/plugin/host/request.blood` explains it.
- Leave out Husk, unless the same test makes sense for Lua. Leave out everything about the agent plugin (`bundled_agent_…`, `host_accepts_explicit_agent_context…`), which comes in a later phase. List in your reply what you left out and why.
- The clock, random numbers and programs come from services. Pass in test layers, so that no test waits or starts a program.
- Close every runtime at the end of a test, also when it fails.
- Test files read well and stay under 500 lines. Put shared helpers in the `testing.blood` named above, not into each file. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
