model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/detach/paint.blood
write: red/detach/keys.blood
write: red/detach/attach.blood
write: red/detach/attached_tests.blood
write: red/detach/package.blood
check: blood check && blood lint red/detach && blood test red/detach --timeout 120

# What an attached terminal draws, and the keys it sends

Fill in the bodies of `red/detach/paint.blood` from `rust/red/src/main.rs` 1157 to 1330, and `is_detach_key` and `detached_key_input` (1068 to 1118). Move those two out of `attach.blood` into a new `keys.blood`. Leave everything else in `attach.blood` as it is, because another job writes it.

- **Same bytes as Rust red.** `red/detach/fixtures/attached.jsonl` has its answers: 534 frames in 150 sequences, one frame whose painting fails, and 576 keys. The comment at the top of `tools/recorder/red_parts/detach.rs` explains the lines. Test all of them, frame by frame with the rows kept in between.
- The styles go out as in `tty` and `red/ui`. Look for a function that writes them already before you write one.
- **One difference is allowed.** Rust red makes room for any row number that an owner sends, up to all memory. The port refuses a row from 4096 on (`MAX_TERMINAL_ROWS`) with an error, before it changes anything. Test it.
- A frame that fails still gets its end, and the first error is the one that's reported.
- Also port the unit tests of the Rust by name, `main.rs` 1393 to 1640, as far as the recording doesn't check the same.

**Rules**

- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.
- Never change a recording. If one can't pass, say why.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, and anything that you could not express or test.
