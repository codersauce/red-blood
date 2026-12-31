model: ada
effort: high
kind: review

# Review: going to another undo branch gets into the recovery journal

red is a text editor. This project translates it from Rust to Blood. Undo keeps a tree: new text after an undo starts another branch. The port also writes a journal of each change, and after a crash it plays the journal back on top of the last snapshot. Rust red has no such journal. In Helix mode, Alt-u, Alt-U, `:earlier` and `:later` walk through the tree in the order of time, so they can lead into another branch. Until now, the choice of the branch wasn't in the journal. The recovery then redid the wrong branch, noticed it and gave up on the whole journal. This commit repairs that. It is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/undo.rs` (branches and replay), `rust/red/src/editor/felix.rs` (the walk through the history).

**Blood:**

- `red/text/undo/branches.blood`: `chronological_path`, `branch_steps`, `select_branch`, `replay_index`
- `red/text/buffer/history.blood`: `choose_redo_node`, `select_next_branch`, `select_previous_branch`, `undo`, `redo`
- `red/editor/felix/navigation.blood`: `navigate_felix_history`
- `red/editor/edit/transactions.blood`: `replay_transaction`, `replay_closed_steps`
- `red/editor/documents/changes.blood`: `with_document_edit`, `finish_document_edit`
- `red/editor/session/replay_journal.blood`: how a `SelectBranch` and a replay are played back
- `red/editor/session/replay_journal_tests.blood`: `choose_random_branch` and the random test

**What's intended.** `choose_redo_node` goes from the selected branch to the wanted one in single steps, and each of them is recorded. The journal's format stays as it is. The choice and the redo happen in the same edit scope.

Questions:

- After any sequence of edits, undos, redos and walks, does playing the journal back give the same text, the same current state and the same selected branches as in the editor?
- Can the path from `chronological_path` be wrong by the time it's used? For example, `replay_transaction` first closes an open step, which can add a state to the tree.
- What happens if one undo or redo of the walk fails or finds nothing: does the walk end in a state that the journal doesn't know?
- Does a snapshot in the middle of a walk, or between the choice and the redo, still fit the journal after it?
- Are there other places, in `red/editor/felix` or elsewhere, that change the history or the text of a buffer without the journal noticing?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Put first what could lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
