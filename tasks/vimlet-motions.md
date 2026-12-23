model: astra
kind: translate
write: vimlet/motion/resolve.blood
write: vimlet/motion/operator.blood
check: blood test vimlet/motion/motion_tests.blood

# Port vimlet's motions and operator ranges

Fill in every `todo.port` in `vimlet/motion/resolve.blood` (`rust/vimlet/src/motion.rs`, lines 358 to 606 and 742 to 813) and `vimlet/motion/operator.blood` (lines 607 to 741). This task includes no improvements.

- **The signatures are final.** Private helpers can be added, with names that are unique in the package. If a signature can't work, say why in your reply instead of changing it.
- **Split `resolve` and `operator_range`** into named steps, in the order of the Rust. Vim's special cases, such as `cw` and the last word of a line in `dw`, deserve a name and a comment that states the rule.
- **Motions run on every key.** Don't walk through more of the text than the Rust does, and don't allocate where it doesn't.

The tests try every motion with several counts, and every operator, from every position in 19 texts. Run the check in the project's root.
