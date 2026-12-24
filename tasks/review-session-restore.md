model: ada
effort: xhigh
kind: review

# Review: restoring a session

This code brings a user's unsaved work back. Compare `red/editor/session/{restore,workspace_session}.blood` and the session half of `red/startup.blood` with the Rust: `rust/red/src/editor.rs` around `restore_session`, `rust/red/src/main.rs` and the places that the comments name, plus `rust/red/src/session/`. "Crash safety" in `PLAN.md` says what's new. `red/session/store.blood` is still being written, so judge the calls by its signatures.

Another worker wrote the code and its tests. Look for these first:

- Unsaved text, undo history or a cursor that comes back wrong or not at all, or a restored buffer that counts as saved when the file on disk is different.
- A file that changed, vanished, became a folder or can't be read since the snapshot: the conflict, the warning, and what the next save does. No restored buffer may overwrite a newer file without asking.
- A snapshot that's damaged, from a newer version, or refers to things that don't exist (a window to a missing buffer, positions beyond the end). None may crash the editor or half restore it.
- The lock on a session's folder: two editors that start at once, a claim that isn't given back after an error, and a session that another editor still uses.
- The marker that a restore leaves before it begins: every way out has to keep or remove it as the plan says.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
