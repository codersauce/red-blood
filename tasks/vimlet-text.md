model: astra
kind: translate
write: vimlet/text.blood
write: vimlet/types.blood
check: blood test vimlet/text_tests.blood vimlet/types_tests.blood

# Port vimlet's text access and basic types

Fill in every `todo.port` in `vimlet/text.blood` and `vimlet/types.blood`. The Rust is in `rust/vimlet/src/text.rs` and `rust/vimlet/src/types.rs`. This task includes no improvements.

- **The signatures are final.** Private helpers can be added. If a signature can't work, say why in your reply instead of changing it.
- **The text is in chunks.** Red's real text is a large buffer, so nothing may copy it or walk through more of it than the Rust does. Only a slice across chunks allocates.
- **Grapheme boundaries** need care: a grapheme can span several chunks, and a chunk can be a single character. The Rust uses `GraphemeCursor` from `unicode-segmentation`. See what `std.text` offers before you write anything, and keep the work local to the boundary. Most boundaries lie between two ASCII characters, so give them a short way through.
- `unicode.text_width` in `pkg/unicode` stands in for the crate `unicode-width`.

The tests compare every function with what the Rust answered, once for a plain string and once for a text with one character per chunk. Run them in the project's root with the check below.
