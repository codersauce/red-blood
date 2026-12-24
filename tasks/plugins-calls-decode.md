model: astra
effort: high
kind: improve
write: red/plugin/calls/read.blood
write: red/plugin/calls/decode.blood
write: red/plugin/calls/editor.blood
write: red/plugin/calls/request.blood
write: red/plugin/calls/agent.blood
check: blood check && blood lint red/plugin && blood test red/plugin/calls -k editor && blood test red/plugin/calls -k request && blood test red/plugin/calls -k agent

# Read the arguments of plugin calls: the shared part, the editor, requests and agents

Write every body in `read.blood`, `decode.blood`, `editor.blood`, `request.blood` and `agent.blood` in `red/plugin/calls/`. The other files of readers (`dialog`, `surface`, `panel`) come in a later job and use your `decode.blood`, so make its functions easy to use and give each a doc comment. You may change the signatures in `decode.blood`. Keep what the other files already call.

Lua plugins ask red for things with 149 host calls. A call is a case of `HostCall` in `red/plugin/calls/call.blood` and a row in `table.blood`. One place reads its arguments. In Rust that's `execute_with_handlers` (`rust/red/src/plugin/runtime.rs:1105`) and `request` (`:2247`).

**Improvement 20** in `IMPROVEMENTS.md` is included: arguments get read straight from `lua.Data`, where Rust converts them to Husk's type, to JSON and to a Rust type (`rust/red/src/plugin/lua/value.rs`, `runtime.rs:3599`). A plugin must not notice. Keep which numbers and strings count as numbers, what a missing argument does compared to `nil`, the defaults, the order in which errors are found, and every error text, those of Rust's JSON library too.

`red/plugin/fixtures/calls.jsonl` has what Rust red did for 16,782 calls. `calls/recordings_tests.blood` compares with it, one test for each file of readers. If a case seems impossible to match, explain it in your reply. Never change the recording or the test.

The code should read as a description of each call. Avoid a page of nearly identical code for each struct: `decode.blood` has the shared parts.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
