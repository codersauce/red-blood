model: astra
kind: translate-unproven
write: vimlet/engine/put.blood
write: vimlet/engine/visual.blood
check: blood check && blood lint vimlet

# Port vimlet's puts, joins and Visual mode

vimlet's engine is being ported file by file, by several people at once. Every signature in `vimlet/` is final, but other files still end the program with "not ported yet". So no test can run your code yet, and the check only compiles it. Once all files are there, 718 recorded key sequences compare the engine with the Rust, step by step. Translate with that in mind: compare every branch with the Rust before you finish.

Fill in every `todo.port` in `vimlet/engine/put.blood` and `vimlet/engine/visual.blood`. The Rust is in `rust/vimlet/src/engine/put.rs` and `rust/vimlet/src/engine/visual.rs`. This task includes no improvements.

- **The signatures are final.** Private helpers can be added, with names that are unique in the package. If a signature can't work, say why in your reply instead of changing it.
- **Split long functions** into named steps, in the order of the Rust.
- **Watch who changes what.** The Rust changes `state` and `session` in the middle of a function. A `match` in Blood gives you a copy, so take a value out, change it and put it back, as the porting guide shows.
- **Don't copy** texts, lists or whole recipes where the Rust moves or borrows them.

In your reply, name the branches you're least sure about.
