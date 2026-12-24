model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/session/session_ipc.blood
write: red/session/session_ipc/messages.blood
write: red/session/session_ipc/messages_tests.blood
write: red/session/session_ipc/framing.blood
write: red/session/session_ipc/framing_tests.blood
check: blood check && blood lint red/session && blood test red/session --timeout 120

# The protocol between a terminal and a detached red

Fill in the bodies of `red/session/session_ipc.blood` from `rust/red/src/session_ipc.rs`. `endpoint.blood` belongs to another job. The file is near 370 lines already, so move the encoders and decoders to `messages.blood` and the frames to `framing.blood` as far as that reads better. Names and signatures stay.

- **`red/session/session_ipc/fixtures/messages.jsonl`** holds Rust red's answers. `tools/recorder/red_parts/ipc.rs` says what each question means. Decode every `client` and `server` line and encode it again: the result has to match byte for byte, and what Rust refuses has to fail. The wording of a JSON error may differ, all other error texts have to match. Then `size`, `paths`, `spaces` and `written`. Skip `paths` if `endpoint.blood` has no body yet.
- **Everything arrives from another process.** Nothing may trap, whatever the bytes are: invalid UTF-8, deep nesting, huge numbers, a line of 2 MiB. Nothing gets allocated from a length that somebody else names.
- `read_ready` and `write_ready` never wait. Partial lines and offsets survive until the next call. `read_frame_with_timeout` and `write_frame` have one deadline for the whole line, however many small pieces it takes.
- Test the frames over `Unix.pair()`: one byte at a time, two lines in one read, a line that ends without a line feed, exactly the limit and one more, a reader that never reads, and a peer that closes in the middle.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Use `std.Json` derives where they write exactly what serde writes, and write the rest by hand. `red/theme` and `red/system/clipboard` have some of the types already.
- **Never change a recording.** If an answer can't be reached, say why in your reply.
- Files stay under 500 lines, functions at about 60. Tests live next to the code.

Reply with what a reviewer should look at first, and anything that you could not express or test.
