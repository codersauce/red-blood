model: astra
kind: translate
write: vimlet/registers.blood
check: blood test vimlet/registers_tests.blood

# Port vimlet's registers

Fill in every `todo.port` in `vimlet/registers.blood`. The Rust is in `rust/vimlet/src/registers.rs`. This task includes no improvements.

- **The signatures are final.** Private helpers can be added. If a signature can't work, say why in your reply instead of changing it.
- **Registers can hold a lot of text,** such as a whole file. Don't copy a text or a list of keys where the Rust moves or borrows it. Moving the numbered registers up by one must not copy their contents.
- `registers_yank` and `registers_delete` are private methods in Rust that the engine calls.

The test makes 600 writes in the same order as the Rust did, and compares the whole bank after each. Run it in the project's root with the check below.
