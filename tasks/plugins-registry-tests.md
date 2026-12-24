model: astra
effort: high
kind: tests
write: red/plugin/registry/testing.blood
write: red/plugin/registry/lifecycle_tests.blood
write: red/plugin/registry/reload_tests.blood
write: red/plugin/registry/quarantine_tests.blood
write: red/plugin/registry/walks_tests.blood
write: red/plugin/registry/walks.blood
check: blood check && blood lint red/plugin

# Translate the tests for how red loads, reloads and stops plugins

The signatures in `red/plugin/registry/` and `red/plugin/runtime/` are declared, but the bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run. This covers improvement 21 in `IMPROVEMENTS.md`.

**Translate** the tests in `rust/red/src/plugin/registry.rs` that don't need a JSON-RPC plugin. Those come in a later job, so list them in your reply.

**Replay `red/plugin/fixtures/lifecycle.jsonl`:** 120 random walks with four Lua plugins. `tools/recorder/red_parts/plugins/lifecycle.rs` shows how they were recorded: the files it writes, its steps, and what each field means. States and commands are only recorded when they change.

- Each walk uses its own folder. `{root}` in the recording stands for it. Remove it afterwards, also when a walk fails.
- Compare the state of each plugin with its diagnostic, the commands, and what was asked of the editor, step by step. `red/plugin/calls/recorded.blood`, which another job writes at the same time, turns a call into the recorded form. Until it's merged, keep your own small function for the calls that occur in this file, in one place, so that it's easy to replace.
- Rust closes the dialogs of a plugin in no fixed order. The recorder sorted them, so sort them here, too.
- Split the walks over several `test` blocks, so that they run at the same time. Each counts its steps. A failure names the walk, the step and the field, and prints the steps that led there.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- `PluginRequest` is smaller here than in Rust: most requests are `.Call { owner, call, reply }` with a `HostCall` that has the fields of the Rust request. `red/plugin/host/request.blood` explains it.
- Leave out Husk, unless the same test makes sense for Lua. Leave out everything about the agent plugin (`bundled_agent_…`, `host_accepts_explicit_agent_context…`), which comes in a later phase. List in your reply what you left out and why.
- The clock, random numbers and programs come from services. Pass in test layers, so that no test waits or starts a program.
- Close every runtime at the end of a test, also when it fails.
- Test files read well and stay under 500 lines. Put shared helpers in the `testing.blood` named above, not into each file. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
