model: ada
effort: high
kind: review
on: late-start

# Review two changes to crash recovery: a start without a snapshot, and sessions that Rust red went on with

The port saves what a crash would lose in a session folder: a snapshot, which it rotates, and a journal of every edit after it. `PLAN.md` describes the rules under "Crash safety". Rust red has only the snapshot. Another model has made two changes. The folder has no older commits, so here is what changed:

**1. Red starts even if its first snapshot can't be written** (a full disk, a folder without permission, more text than a snapshot can hold). It used to end with an error.

- `red/editor/session/late_start.blood` is new. `go_on_without_snapshot` warns, plans the next attempt and blocks the journal quietly. `claim_late_session` makes the session's folder later if that failed at the start, and `postpone_session_store` takes the place of `set_session_store` meanwhile (`prepare_session_editor` and `claim_session` in `red/startup.blood`).
- `persist_shown_view`, `finish_first_snapshot` and `start_session_after_draw` in `red/editor/session/snapshot.blood`: a late first snapshot seeds the journal again with new buffer IDs (`start_journal_over` in `restart.blood`), waits for the answer, and only then lets the journal take records.
- `SessionManager.late` in `red/editor/state/sessions.blood` says when to try again. After `--resume` it's 0, so there is no later attempt. The marker of the replay is taken back at once, so that the next `--resume` repeats the same journal. The old snapshot and journal must stay as they are until then.
- `session_deadline` in `red/editor/service_background.blood` and `SessionHost.start_writer`.

**2. `red --resume` opens a session that Rust red went on with.** Rust red's snapshot has no binding, and the port's old journal still lies next to it. That was the error "unbound journal". Now the journal goes to `failed-journals/`, with a marker that has no position (`begin_replay`, `read_marker` and `archive_pair` in `red/session/journal/set_aside.blood`, `decode_base` in `read.blood`), and `rank_session` in `red/session/old_sessions.blood` goes by the snapshot.

The tests are in `red/editor/session/{late_start,resume_twice}_tests.blood`, `red/session/journal/set_aside_tests.blood`, and in `tools/check-editor` and `tools/check-sessions` (`no_room_for_recovery`, `taken_over`).

Look above all for:

- **Text that a crash loses although red claims to save it,** or that a later `--resume` can't reach any more. Kill the editor in your mind at every step of both changes, also between two starts. What if the snapshot is published but opening the journal fails? What if the first attempt after `--resume` fails only after its snapshot is on disk? What if another window resumes, or cleans up old sessions, meanwhile?
- **A journal that describes another text than its snapshot,** such as edits, opened or closed files, reloads or a lesson between two attempts, or an edit that's still open when the late snapshot comes.
- **Assertions that can fail, and states nobody leaves again:** an attempt on every turn of the main loop, no attempt at all, a warning that stays after it works again, or one that never comes.
- **A resume that opens the wrong session** or refuses a healthy one since `rank_session` changed.
- **Anything that made the start fail for a good reason before** and is now ignored, such as a session that another window has open.

Prove a finding with a small test in the style of the tests above if you can, and say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
