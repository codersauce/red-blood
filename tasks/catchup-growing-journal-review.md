model: ada
effort: high
kind: review

# Review: a snapshot is saved while the journal grows

The editor's main thread appends each edit to a journal. A worker thread saves snapshots of the session. Before it does, `check_capture` in `red/session/store.blood` reads the journal and checks that the snapshot's checkpoint lies inside it. It used to fail with "journal changed during scan" whenever an edit arrived meanwhile, and then the user saw a false warning that crash recovery isn't being saved.

Now `check_capture` calls the new `scan_growing_journal` in `red/session/journal/read.blood`. It reads up to the length that the file had at the start, and then allows a larger length and newer times. All other callers keep the strict `scan_journal`. Two tests at the end of `red/session/journal/read_tests.blood` cover it.

Look above all for these:

1. Can the worker now accept a journal that it should refuse, so that a crash loses text or `--resume` refuses a healthy session? Think of an append that is only half written when the scan starts, of a failed append that gets cut off and written again (`finish_append` in `journal/append.blood`), and of a trim that replaces the file (`journal/trim.blood`).
2. Can the check still fail for a healthy journal that the main thread writes to?
3. Does anything between the check and the end of the publication depend on the journal not having grown?

`blood test` of the session folders fails in your sandbox, because it can't open `/Users`. So read the code, and say so.

Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
