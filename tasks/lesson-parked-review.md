model: ada
effort: high
kind: review
on: lesson-fixes

# Review the windows that lessons and the tour put aside

Your last review of the tutorial and Learn Red had six findings about crash recovery, zoom, previews, cursors and release notes. Another model has repaired them by changing the design, and this review is only about that. The folder has no older commits, so here is what changed:

1. **`red/editor/onboarding/parked.blood` is new.** `Onboarding.parked` holds the user's own windows, zoom and current buffer while an exercise is shown. `park_view` puts them there, `return_from_practice` brings them back. The tour works in copies of the windows (`park_view_behind_copy` in `tutorial.blood`), a lesson in a single new one.
2. **Snapshots go on during a lesson and the tour.** `persist_session_snapshot` in `red/editor/session/snapshot.blood` calls `swap_parked_view` before and after, so that a snapshot sees the user's windows, buffer and registers. `session_deadline` no longer stops the timer.
3. **The journal leaves the exercise out,** for the tour too (`ActionJournal.exercise`, `journal_skips`). A restarted journal keeps that (`seed_session_journal`), and a blocked one still notes that buffers opened or closed (`journal_document_event`).
4. **`repair_windows` and `clamp_window`** put cursors and scroll offsets back into text that got shorter, and show another buffer in windows whose buffer is gone.
5. **Release notes** only count as seen if their dialog is still the open one (`note_notes_presented` in `welcome.blood`).

The new tests are in `red/editor/session/restart_tests.blood` and `red/editor/onboarding/{learning,welcome}_tests.blood`.

Think above all about `swap_parked_view`: is there a way out between its two calls, or code in between that sees the user's windows but the lesson's other state, such as mode, marks, jumps, previews, dialogs or `lesson_frame`? Does the first call, whose `repair_windows` changes the parked windows, cost the user anything? Can a buffer or window be gone at the second call?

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
