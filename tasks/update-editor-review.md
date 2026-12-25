model: ada
effort: high
kind: review
on: update-editor

# Review `:update`, `red update` and `--self-check`, and the repairs to the quick journal records

Another model wrote both parts. The folder has no older commits, so here is what to read.

**1. The updater's use** (Rust: `src/editor/update.rs`, `src/self_check.rs`, `src/cli.rs`, `src/main.rs`; the package `red/update/` itself was yours and is done).

- `red/editor/red_update.blood`: the state, `:update`, the daily check with its stamp, and the messages. Called from `service_children` (`red/editor/state/children.blood`), `editor_deadline` (`red/editor/service_background.blood`), `red/editor/actions/app.blood` and `red/program.blood`.
- `red/editor/self_check.blood` and `print_self_check` and `update_red` in `red/utilities.blood`.
- `guard_installation` in `red/program_sessions.blood`: `--detach` and the owner of a session hold the shared lock of a managed installation.
- `red/cli.blood`: `update [--check | --auto]` and the hidden `--self-check`.

On purpose: the port has no releases of its own, so every way to update says "This version of Red has no releases to update from yet." and no daily check is planned. There is no desktop app. A damaged stamp counts as expired, where Rust red stops checking for good.

**2. Three repairs in the crash journal,** after your review of `append_more`: `flush_journal`, `path_check_due` and `finish_journal_action` in `red/editor/session/journal.blood`, `session_deadline` in `red/editor/service_background.blood`, and `append_more`, `verify_path` and `finish_append` in `red/session/journal/append.blood`. The tests are in `red/editor/session/late_start_tests.blood` and `red/session/journal/append_tests.blood`.

Look above all for:

- **Differences from Rust red** in what a user sees, in exit codes, and in when a check runs or a message stays.
- **An editor that waits, spins or never hears of an answer:** the child's output, its end, a quit or a detach in between, a second `:update`, and the new deadlines.
- **A lock that's held too long, not at all, or released twice,** also when the start of the owner fails.
- **Records that `--resume` can't find,** or a warning that stays or never comes, after the repairs in part 2.
- **A self-check that passes although something in the program is broken,** or fails depending on the user's settings, folder or environment.

Prove a finding with a small test if you can, and say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
