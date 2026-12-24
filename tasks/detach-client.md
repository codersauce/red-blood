model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/detach/client.blood
write: red/detach/client_tests.blood
write: red/detach/client_clipboard_tests.blood
write: red/detach/attach_input.blood
write: red/detach/attach.blood
write: red/detach/package.blood
check: blood check && blood lint red/detach && blood test red/detach --timeout 120

# The client of a detached session

Fill in the bodies of `red/detach/client.blood` from `rust/red/src/headless/mod.rs` 440 to 770. Also `send_detached_input`, `deliver_detached_clipboard` and `send_detached_paste` from `rust/red/src/main.rs` 998 to 1050 and 1123 to 1155: move those three from `attach.blood` into a new `attach_input.blood`. Leave everything else in `attach.blood` as it is, because another job writes it.

- The messages and the framing are finished, in `red/session/session_ipc/`. Every wait has the deadline that Rust red gives it, and a partial answer never starts it again.
- **An answer has to belong to its question.** Keep the Rust's checks of sequence, version and message kind, their order and their error texts.
- The owner may ask for the clipboard while the client waits for a render. A native clipboard text that's too long for a frame becomes an error reply. It doesn't end the connection.
- A copy that arrives in pieces is delivered once, whole, and only after its last piece. It survives the answers in between until somebody takes it.
- `HeadlessClient` is linear and owns the socket. Every way out closes it once, also after an error, and closing never sends `Stop`.

**Tests:** play the owner on the other end of `std.sys.Unix.pair()`, as the Rust tests do, and port those of the Rust that concern the client by name (`headless/mod.rs` from 776). Add: an owner that closes in the middle of a line, one that never answers (with a test clock, not by waiting), a wrong sequence, a wrong version, an `Error` in place of each answer, clipboard requests before a render, a failing clipboard, and a paste of 128 KiB and one byte more whose cut falls inside a character. The program that runs the check has no permission to create a socket in a folder, only pairs. Don't touch the real clipboard: use the memory layer.

**Rules**

- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, and anything that you could not express or test.
