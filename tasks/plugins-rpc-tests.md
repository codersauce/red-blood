model: astra
effort: high
kind: tests
write: red/plugin/rpc/recordings_tests.blood
write: red/plugin/rpc/shutdown_tests.blood
write: red/plugin/rpc/requests_tests.blood
write: red/plugin/rpc/connection_tests.blood
write: red/plugin/rpc/testing.blood
write: red/plugin/registry/testing_rpc.blood
write: red/plugin/registry/rpc_activation_tests.blood
write: red/plugin/registry/rpc_commands_tests.blood
write: red/plugin/registry/rpc_events_tests.blood
write: red/plugin/registry/rpc_resources_tests.blood
check: blood check && blood lint red/plugin

# Tests for plugins of red that are programs of their own

Besides Lua plugins, red runs plugins that are programs and talk JSON-RPC over their input and output. The declarations are in `red/plugin/rpc/` and `red/plugin/registry/rpc_*.blood`, and their bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run. Improvements 3, 5, 21 and 22 in `IMPROVEMENTS.md` are in the signatures.

**1. Replay `red/plugin/fixtures/rpc.jsonl`** in `rpc/recordings_tests.blood`: 2,235 requests to all 23 methods. `tools/recorder/rpc.rs` recorded them and explains the short forms (`$repeat`, `$copies`, `$current`, `$other`, `$bytes`, `$items`, `$transaction`).

- `RpcMethod.read_params` gets the parameters. No command is running, and `$current` is the current document. A line without `read` fails while reading: compare the code and the whole text.
- A line with `read` and an `error` fails either in a check of the parameters, which `read_params` does, or later in the editor, which this test can't show. Later are: the codes -32001, -32002, -32003 and -32004, the code -32005 with `RPC plugin connection is not active`, `path and document_id refer to different documents`, `document_id must be a decimal u64 string` and `unknown syntax`. Keep this list in one place, count those lines, and compare what was read, as below.
- When it reads, compare every field of the operation with `read`. Say in a comment what `read` shows from before the checks, such as `expected_revision` as text.
- One `test` block for each group of methods, each with its exact number of lines, so that none can get lost. A failure names the method and prints the parameters, shortened. Count on after a difference and show the first ten.
- `encode_result`: the results in the recording whose value follows from the line, and the errors for a result that doesn't fit the method.

**2. The connection** in `rpc/connection_tests.blood`: the tests in `rust/red/src/plugin/rpc.rs` (from line 1089) and `rust/red/tests/rpc_connection.rs`, as a conversation with `RpcConnection` in which the test plays the child: bytes in, effects out, and a clock that the test moves. No test starts a program or waits. Add the cases that the comments in `connection.blood` and the Rust name: the exact limits for the length of a line, the bytes in the queue and the open requests, a second request with the same ID, unknown answers, damaged lines, a program that ends in the middle, the last 16 KiB of its error output, and closing in each phase. Expected texts come from the Rust code, with the line in a comment.

**3. The registry** in `registry/rpc_*_tests.blood`: every test in `rust/red/src/plugin/registry.rs` that needs a JSON-RPC plugin (`rpc_command_messages…`, `rpc_quarantine…`, `pending_rpc_commands…`, `starting_rpc_conflict…`, `metadata_quarantine_watches_missing_rpc_executable`), `registry_discovers_and_lazily_executes_an_rpc_command` from `rpc_connection.rs`, and from `tests/rpc_connection/editor.rs` those facts that show without an editor: document watches (joined changes, closing, the limit of two), panel actions that only reach their owner, reloading and retiring without waiting, and an old version's answer that gets ignored. A scripted `PluginPrograms` layer in `registry/testing_rpc.blood` plays the plugin. `registry/testing.blood` has the helpers for Lua plugins.

**Rules**

- Expected values come from the Rust tests, the Rust code or the recording, never from the port. Each translated test keeps its name as a sentence, its inputs and all its assertions.
- Leave out what needs `red/editor`, and Husk. List in your reply every Rust test that you left out, with the reason.
- All files share the namespace `red.plugin`, and other jobs write in the package at the same time. Start the names of private helpers with `rpc_test_`.
- Release every program and close every runtime at the end of a test, also when it fails.
- Test files read well and stay under 500 lines. Split one further if it needs that: more files named `rpc/..._tests.blood` or `registry/rpc_..._tests.blood` are fine if the header allows them, otherwise say what's missing. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
