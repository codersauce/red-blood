model: astra
effort: high
kind: translation
write: red/plugin/rpc/connection.blood
write: red/plugin/rpc/closing.blood
write: red/plugin/rpc/operations.blood
write: red/plugin/rpc/params.blood
write: red/plugin/rpc/results.blood
check: ! grep -rn "todo.port" red/plugin/rpc && blood check && blood lint red/plugin && blood test red/plugin/rpc --timeout 120 && blood build red -o /tmp/plugins-rpc-red

# Talk to red's plugins that are programs of their own

Write every body in `red/plugin/rpc/` that still calls `todo.port`. The Rust is `rust/red/src/plugin/rpc.rs` for the connection and `rust/red/src/editor.rs:24275` to `25308` with `rust/red/src/editor/rpc_commands.rs` for the parameters and results of the 23 methods. The declarations and their doc comments say what has to hold, and all tests in `red/plugin/rpc/` are written. They have to pass, among them the replay of 2,235 recorded requests in `red/plugin/fixtures/rpc.jsonl`.

`connection.blood` gets too long with bodies. Split it: what closes a connection goes into `closing.blood`. In `operations.blood`, only the types stay, and the readers go into `params.blood` and the results into `results.blood`.

Improvements 3, 5 and 22 in `IMPROVEMENTS.md` are included, and no other one:

- **3 and 5:** The connection is a state that takes events and the time and gives back effects. It never waits, reads a clock or starts a program. Messages go through `red.system.json_rpc` with its `PLUGIN` options, `Sequence` and `Waiting`. Its limits and `red/system/children/README.md` explain the rest. Don't write a second decoder, encoder or list of waiting requests.
- **22:** What a program asks for becomes the same `HostCall` that a Lua plugin's call becomes. Use the readers in `red/plugin/calls/` where they behave the same, and read the parameters yourself where the messages or the accepted values differ. The recordings show where.

**Look closely at:**

- **The order of checks.** Of several mistakes in one request, only the first is reported. An unknown field, a missing field and a wrong type give serde's texts.
- **Bytes and counts.** Each of the budgets (incoming bytes, outgoing bytes, 64 requests in each direction, 64 frames in each queue) is given back at one point, never twice and never too early. An answer that's too long gets replaced, and one byte less doesn't.
- **The end.** The first reason stays, everybody who waits hears it once, and what the program wrote to stderr is added at the end. A timeout, a damaged message, a full queue and a program that exits by itself all take this way.
- **Nothing here may end the editor.** Numbers and texts come from another program, so no arithmetic may overflow and no index may be out of range.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write in it at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. If a test is wrong, don't work around it, but say why in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
