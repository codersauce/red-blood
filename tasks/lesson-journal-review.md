model: ada
effort: high
kind: review
on: lesson-fixes

# Review how lessons keep the user's work safe

A first review of the tutorial and Learn Red found ways to lose the user's work. Another model has repaired them, and this review is only about the repairs. The folder has no older commits, so here is what changed:

1. **The journal goes on during a lesson.** It used to be taken out of the editor. Now `ActionJournal.exercise` names the practice buffer, and `journal_skips` in `red/editor/session/journal.blood` leaves it out everywhere a preview is left out. Snapshots still stop during a lesson (`persist_session_snapshot`, `session_deadline`), because the windows aren't the user's.
2. **Coming back from a lesson or the tour:** `forget_practice_buffer`, `repair_windows` and `return_from_practice` in `red/editor/onboarding/learning.blood`, `finish_tutorial` in `tutorial.blood`. During a lesson, `reconcile_readonly_previews` and `open_readonly_split` in `red/editor/plugins/previews.blood` do nothing.
3. **Work that waits:** a lesson doesn't start while a file waits for its formatter (`save_waits_for_formatter`), and a language server that wants to edit gets a no (`intercept_learn_action`).
4. **Vim keys:** `pause_lost_lesson` runs before vimlet gets a key, and `Onboarding.undone` tells the tour about an undo that vimlet did.
5. **Release notes count as seen** once their frame is out: `note_notes_presented` in `run_loop.blood`, and `DetachedEditorCore.mark_frame_presented`. A new request replaces the one that still waits in `release_worker.blood`.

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
