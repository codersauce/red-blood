model: astra
effort: high
kind: tests
write: red/plugin/calls/recordings_tests.blood
write: red/plugin/calls/table_tests.blood
write: red/plugin/calls/recorded.blood
write: red/plugin/calls/decode_tests.blood
check: blood check && blood lint red/plugin

# Write the tests for reading the calls of red's Lua plugins

Lua plugins ask red for things with 149 host calls. `red/plugin/calls/` describes each call once: a row in `table`, a case of `HostCall` in `call`, and one place that reads its arguments. The bodies that read arguments still call `todo.port`. Write the tests they will have to pass. They compile now and fail when they run. This covers improvement 20 in `IMPROVEMENTS.md`.

**`recordings_tests`** compares with `red/plugin/fixtures/calls.jsonl`, which has what Rust red did for 16,782 calls with missing, empty, wrong, odd and extra arguments. `tools/recorder/red_parts/plugins/calls.rs`, `samples.rs` and `printed.rs` show how it was recorded. A line is a call, and a case is `[ARGUMENTS, REQUESTS]` or `[ARGUMENTS, {"error": TEXT}]`.

- Rust's requests are `PluginRequest` in `rust/red/src/plugin/host.rs`, as JSON made from their `Debug` text. Ours is the `HostCall` itself. `recorded.blood` turns a `HostCall` into the recorded form. Most cases have the same name and fields, so derive that part, or keep a short table for the names that differ. Calls that Rust turns into an `Action` need their own arm. Aim for something short that a reader can check against `runtime.rs`. Numbers of requests and dialogs are assigned by the runtime, so leave them out on both sides.
- Give `read_call` the arguments as `lua.Data`, with exactly the values, the count and the number types that the recorder's Lua code passed. A trailing `nil` isn't the same as a missing argument.
- For dialogs, pass callbacks as the recorder did. If a `Handler` can't be made without a Lua state, say so and leave those lines to a test of the runtime.
- Some errors come before the arguments are read, such as for a picker or a resource that belongs to another plugin. List the texts of those errors in one place in the test and check that they're the only cases left out. Count them, too.
- Compare error texts exactly, including those of Rust's JSON library.
- One test per file of readers (`editor`, `dialog`, `surface`, `panel`, `agent`, `request`), so that they can turn green one after the other. Each counts its cases. A failure names the call, the arguments, and what differs, and a test shows at most ten.

**`table_tests`** compares `HOST_CALLS` and `NATIVE_HELPERS` with `rust/red/src/plugin/host_api.json`. Tests can't read `rust/red`, so look for a copy in `red/assets` or the fixtures. If there's none, say so, and test what the recordings know: that both have the same calls. Also check that the names and Lua names are unique, that each `cancel` and each resource names a call that exists, and that calls of the kind `Request` match `rust/red/src/plugin/runtime.rs:2247`.

**`decode_tests`:** the order of errors in objects and in lists, unknown and doubled fields, and numbers out of range, with cases and texts taken from the recording.

Expected values come from the recordings or the Rust, never worked out by hand. If a signature makes a test impossible, don't change it, and say so in your reply. Test files stay under 500 lines and read well.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
