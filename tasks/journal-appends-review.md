model: ada
effort: high
kind: review
on: journal-appends

# Review a shortcut in crash recovery: fewer path checks while a macro runs

The port writes every edit to a journal in the session's folder, so that a crash loses nothing. `PLAN.md` describes the rules under "Crash safety". Each record used to walk the folder's whole path again after the write, to be sure that the folder is still the one it was opened as. In a macro with thousands of edits that took most of the processor time. Another model changed it. The folder has no older commits, so here is what changed:

- `red/session/journal/append.blood`: `JournalWriter.append_more` is new. It does the same as `append`, but after the write it only runs `require_unmarked` on the open folder instead of `verify_unmarked_claim`, which walks the path. Both use `stage_append` and `finish_append`, whose new `checks_path` says which.
- `red/editor/session/journal.blood`: `flush_journal` uses `append_more` if a record checked the path less than `PATH_CHECK_INTERVAL` (a tenth of a second) ago, by the clock in `services.now`. `ActionJournal.path_checked_at` holds that time. Everything else still checks the path: `retry`, `sync` and maintenance.

The accepted cost: if somebody moves or replaces the folder, records of up to a tenth of a second can go to the old folder before red notices.

Look above all for:

- **Text that a crash loses although red claims to save it,** beyond that tenth of a second. What happens to the records that went to the moved folder once the next check fails: does red save them again, or are they gone for good? What if no edit follows, so that no later record checks the path?
- **A stale `path_checked_at`:** after a new snapshot, a rotated or reopened journal, a late start (`late_start.blood`), `--resume`, a retry, or a clock that stands still during a long turn.
- **A check that `append` made and `append_more` lacks** although it has nothing to do with the path, such as the lock, the marker, or the end of the file.
- **States that `finish_append` can now leave behind** when it fails half way.

Prove a finding with a small test in the style of `red/session/journal/append_tests.blood` or `red/editor/session/*_tests.blood` if you can, and say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
