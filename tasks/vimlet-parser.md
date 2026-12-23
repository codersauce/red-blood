model: astra
kind: translate
write: vimlet/engine/parser.blood
write: vimlet/engine/state.blood
write: vimlet/motion/types.blood
check: blood test vimlet/engine/parser_tests.blood

# Port vimlet's key parser and the state it changes

Fill in every `todo.port` in these files. This task includes no improvements.

- `vimlet/engine/parser.blood` from `rust/vimlet/src/engine/parser.rs`
- `vimlet/engine/state.blood` from `rust/vimlet/src/engine/mod.rs`, lines 157 to 372
- `vimlet/motion/types.blood` from `rust/vimlet/src/motion.rs`. Only `TextObjectKind.from_key` is missing there.

- **The signatures are final.** Private helpers can be added. If a signature can't work, say why in your reply instead of changing it.
- **Split the long functions.** `parse`, `parse_target` and `parse_suffix` are long in Rust. Name the steps after what they decide, and keep the order in which the Rust tries them.
- **A key shouldn't allocate,** because the parser sees every key the user presses.

The test feeds 16,000 random keys to 400 parsers in the same order as the Rust did. After each key, it compares the command and the parser's state. Run it in the project's root with the check below.
