model: astra
kind: translate-unproven
write: vimlet/command_line.blood
check: blood check && blood lint vimlet

# Port vimlet's command line editor

Fill in every `todo.port` in `vimlet/command_line.blood`. The Rust is in `rust/vimlet/src/command_line.rs`. This task includes no improvements.

- **The signatures are final.** Private helpers can be added, with names that are unique in the package. If a signature can't work, say why in your reply instead of changing it.

Someone else is writing the tests at the same time, with the 14 cases in `vimlet/fixtures/command_line.json`. Try some of these cases yourself in a temporary test, and delete it before you finish. `TextSource` for `str` may not be ported yet when you start, so use `std.text` in your temporary test where you can.
