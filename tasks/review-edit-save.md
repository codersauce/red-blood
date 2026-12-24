model: ada
effort: xhigh
kind: review

# Review: saving, reloading and quitting

This is the code that can lose a user's work. Compare `red/editor/save/write.blood`, `red/editor/session/quit.blood`, `red/editor/buffer/do.blood`, `red/editor/documents/open.blood`, `red/editor/actions/files.blood` and `red/text/buffer/disk.blood` with the Rust: `rust/red/src/editor/save.rs`, `editor/buffer_do.rs`, `buffer.rs` from line 780, and the places in `editor.rs` that the comments and `git log -p` of the old stubs name. Improvements 2, 4 and 7 are included.

Another worker wrote the code and its tests. Look for these first:

- A way to close the editor, a window or a file with unsaved text, where Rust red asks or refuses. Try every command that saves or quits, with one and several changed files, hidden ones, ones without a name, in insert mode, and after a save that failed.
- A message that says "written" when it isn't, or a file that counts as saved when the text on disk is different.
- A transaction, a hold on the list of changes or a lock that stays open after an error, above all in `:e!` when reading fails, and in a save during insert mode. After each error, type and undo something.
- Undo after a save, after `:e!` and after Save As: the text, the "modified" mark and the file name.
- What another program does between two steps: it changes, deletes or replaces the file, or puts a folder or a link in its place.

Two things are known, so don't report them: a full disk can cut the file off, and a binding of your own such as `["Save", { Quit = true }]` quits after a failed save. Both are the same in Rust red (`BUGS.md`).

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
