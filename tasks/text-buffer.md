model: ada
effort: xhigh
kind: new
write: red/text/buffer/
write: red/text/undo/
check: blood check && blood lint red/text && blood test red/text -k red.text.undo -k red.text.buffer

# Write red's text buffer and undo tree

Write the bodies in `red/text/buffer/` and `red/text/undo/`, which you designed. Every edit that a user makes goes through this code, so a mistake here loses work. The Rust is in `rust/red/src/buffer.rs`, `buffer/` and `undo.rs`.

- **The tests are finished,** among them 40 random histories with 30 steps each, 1,000 raw edits and the exact JSON of saved histories, all recorded from Rust red. Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- **Another job writes `unicode_utils`, `text_layout`, `text_position`, `tab_stops` and `indent` at the same time.** Call them as they are declared. If one of them isn't in your copy yet and a test needs it, fill it in locally to run the test, and undo that before you finish. In that case the check at the end may only fail in tests that call `todo.port` there. List them.
- **`red.system.save` and `file_io` may still be unfinished too.** The same goes for them, and for the tests in `disk_tests`.
- **Improvement 1, the list of latest edits,** gets filled in one place, so no way of changing the text can forget it. That includes undo, redo, branches, reload, generated text and an edit inside a transaction that gets cancelled.
- **Speed:** typing one character into a file of 100 MB may not depend on the file's size, and neither may undoing it. Measure both in a small temporary program with the rope's own cost next to them, plus the memory that 10,000 typed characters keep in the undo tree. Give the numbers.
- **Never trap on input from outside:** a damaged saved history, positions past the end, a file that isn't UTF-8, a file that changes while it's read.
- Only `\n` ends a line (improvement 32). There are no other improvements in this task. What looks like a bug in the Rust gets ported as it is and named in your reply, with file, line and shortest input. If it can lose text, put it first.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.

Reply with what differs from the Rust, what you measured, and which cases you think the tests miss. Add tests for those in new files.
