model: astra
kind: translate
write: vimlet/motion/resolver.blood
write: vimlet/motion/block.blood
check: blood test 'vimlet.the resolver finds columns, lines and opaque spans as in Rust' 'vimlet.every block covers the same columns and rows as in Rust'

# Port vimlet's motion resolver and its blocks

Fill in every `todo.port` in `vimlet/motion/resolver.blood` (`rust/vimlet/src/motion.rs`, lines 196 to 357) and `vimlet/motion/block.blood` (`rust/vimlet/src/motion/block.rs`). This task includes no improvements.

- **The signatures are final.** Private helpers can be added, with names that are unique in the package. If a signature can't work, say why in your reply instead of changing it.
- **These functions run on every key.** Don't walk through more of the text than the Rust does, and don't allocate where it doesn't.
- `char::is_whitespace`, `is_alphanumeric` and `is_ascii_punctuation` decide where words end. Check that the Blood functions you use agree with them for every character, and say in your reply how you did it.

The tests ask from every position in 19 texts, some with spans the cursor can't enter. Run the check in the project's root.
