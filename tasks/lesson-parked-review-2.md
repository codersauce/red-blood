model: ada
effort: high
kind: review
on: lesson-fixes

# Review the repairs of the windows that lessons put aside

Your last review had five findings about `red/editor/onboarding/parked.blood`. Another model has repaired them, and this review is only about that. The folder has no older commits, so here is what changed:

1. **Two functions instead of one swap.** `show_own_view` shows the user's own windows, buffer and registers, and repairs them whatever buffer the exercise showed. `show_practice_again` goes back. `persist_session_snapshot` in `red/editor/session/snapshot.blood` and `persist_workspace_on_quit` in `red/editor/session/workspace_session.blood` call both.
2. **No buffer of the user's own left:** `own_buffer_index` returns an `Option`, and `repair_windows` leaves the windows as they are then. The next capture repairs them once a buffer is open.
3. **Text that's short only for a moment:** `repair_windows` returns the places it changed as `WindowPlace`, and `show_practice_again` puts them back. Only the end of an exercise keeps the repair.
4. **Left as it is, because Rust red does the same:** what the user copies in the tour stays in their registers, and the cursors of windows put aside don't follow edits.

The new tests are in `red/editor/onboarding/learning_tests.blood`.

Is there still a way that a snapshot fails or saves the wrong windows during an exercise, or that the user comes back to other windows, buffers, cursors or registers than Rust red shows?

Look above all for:

- **Text that a crash still loses.** Kill the editor in your mind at every step: while a lesson starts, during it while a program or a plugin changes a hidden file, opens or closes a buffer, or a journal write fails, and while the lesson ends. Do the journal's order, its count of documents and the next snapshot's `indices` stay right in each case? What if a buffer opened during the lesson, or if a macro or shell command starts the lesson within an edit?
- **Assertions that can fail** in `journal.blood`, `revisions.blood`, `snapshot.blood`, `windows.blood` and the code that looks up a window or buffer by its ID.
- **The practice text ending up** in a session, a workspace or a file.
- **Windows that come back wrong:** cursors, zoom, a buffer that's gone, one that got shorter.

Prove a finding with a small test in the style of `red/editor/onboarding/learning_tests.blood` if you can, and say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
