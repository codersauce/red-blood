model: astra
effort: high
kind: translate
write: red/ui/picker/preview.blood
write: red/ui/picker/preview_reader.blood
write: red/ui/picker/preview_syntax.blood
write: red/ui/picker/preview_text.blood
write: red/ui/picker/preview_work.blood
write: red/ui/picker/preview_tests.blood
write: red/ui/picker/preview_reader_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The picker: preview

Fill in the bodies of the five `preview*.blood` files in `red/ui/picker/`. The Rust is `rust/red/src/ui/picker.rs`, and each body names its line. A preview shows text or a part of a file, with highlighted matches, scrolling, wrapping and syntax colors.

Improvement **12** applies: drawing only borrows the picker, so `prepare` decides what's needed, `PreviewRequest.read` reads the file on a worker, and `apply_preview` takes the result. Improvement **6** applies to syntax colors as the comments say. Nothing else from `IMPROVEMENTS.md`.

- **A preview can't hold up a key or grow without a limit.** Keep every limit of the Rust for bytes, lines and cached spans, and check for cancellation inside each loop that reads.
- A folder, a pipe, a missing file, invalid UTF-8 and a file that changes between two reads each give what Rust red shows. Test them with temporary files.
- The files in `red/ui/fixtures/preview/` are the ones the recordings show.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs fill in the files next to yours at the same time and call them. If one can't work, change as little as possible and say so in your reply.
- Functions of other files may still call `todo.port`. A test of yours can't go through them yet. The 170 sessions in `red/ui/fixtures/pickers.jsonl` get played by a later job, once all parts of the picker are there. Read how they were made in `tools/recorder/red_parts/dialogs.rs`, because every value and cell in them will be compared.
- Port the unit tests of the Rust file by name if they only need your files, into a `_tests.blood` file next to the code. List the others by name in your reply, with the file they wait for. Never skip one silently or loosen it.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
