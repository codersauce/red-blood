model: astra
kind: translate
write: vimlet/motion/objects.blood
check: blood test 'vimlet.every text object covers the same ranges as in Rust'

# Port vimlet's text objects

Fill in every `todo.port` in `vimlet/motion/objects.blood`. The Rust is in `rust/vimlet/src/motion/objects.rs`. This task includes no improvements.

- **The signatures are final.** Private helpers can be added, with names that are unique in the package. If a signature can't work, say why in your reply instead of changing it.
- **Split the long functions** into named steps, in the order of the Rust.
- `sentence_target` has no test here. The next job uses it for the motions `(` and `)`, so translate it just as exactly.

The test asks for every object from every position in 19 texts, some with spans the cursor can't enter. Run the check in the project's root.
