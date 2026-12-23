model: ada
effort: high
kind: review

# Review: keys, events, commands and documents in the editor

Compare `red/editor/events`, `red/editor/input`, `red/editor/actions/{dispatch,execute}.blood`, `red/editor/prompt`, `red/commands`, `red/editor/documents`, `red/editor/buffer`, `red/editor/panes` and `red/editor/windows.blood` with the Rust that their comments name, mostly `rust/red/src/editor.rs`. Improvements 7 and 11 are included.

274 of red's recordings already pass, so look at what they don't show: the order of the tail after an action on early returns and errors, damage that's too small for what changed, keys that start a group and then don't match, counts with groups, user bindings with several actions, macros, opening missing, unreadable, binary, huge and duplicate files, `:e`, `:b`, `:bd`, `:sp`, `:only` and `:q` with unsaved text or several windows, and jumps and marks into closed documents. The preview is gone: `red/program.blood` runs this editor.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
