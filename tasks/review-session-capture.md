model: ada
effort: xhigh
kind: review

# Review: snapshots of the editor

This code decides what a user gets back after a crash. Compare `red/editor/session/{snapshot,revisions}.blood`, `red/editor/state/sessions.blood` and `red/session_writer.blood` with the Rust: `rust/red/src/editor.rs` from line 27780 to 28140 and the other places that the comments name, plus `rust/red/src/session/`. "Crash safety" in `PLAN.md` says what's new, and improvement 28 belongs here. `red/session/store.blood` is still being written, so judge the calls by its signatures. The revision flags have no producers yet: check that the list of flags is complete, and name each place in the editor that has to set one.

Another worker wrote the code and its tests. Look for these first:

- An edit that no snapshot and no journal record holds at some moment, above all between taking a snapshot, writing it, and trimming the journal. Walk through each order in which edits, a slow write, a failed write and a quit can meet.
- A journal position that's trimmed before two good snapshots on disk cover it.
- A failed write that's never tried again, or tried again so often that it keeps the disk busy.
- A buffer, window, mark, register, undo tree or setting that Rust's snapshot has and this one doesn't, and wrong values for previews, scratch buffers, lists of folders and buffers without a name.
- State shared by the main thread and the writer: who owns it, what happens when the writer is still busy at exit, and what a second request does while the first one runs.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
