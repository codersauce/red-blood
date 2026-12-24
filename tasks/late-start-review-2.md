model: ada
effort: high
kind: review
on: late-start-2

# Review the repairs to crash recovery

Your last review had seven findings about a start without a first snapshot, and about sessions that Rust red went on with. Another model has repaired them, and this review is only about that. The folder has no older commits, so here is what changed:

1. **A stale marker:** `begin_replay` in `red/session/journal/set_aside.blood` removes a marker whose generation is lower than that of the newest snapshot, and then goes on as if there were none. Every rotation, also Rust red's, raises the generation by one.
2. **The journal's own base:** when the marker has no position, the archive also gets `older.json`, the raw bytes of `previous.json`. A damaged one is left out. `discard_staging` removes it with the rest.
3. **A marker that can't be taken back:** `take_back_marker` in `red/editor/session/late_start.blood` keeps the host's copy after an error, and `SessionHost.close` tries again.
4. **A resume without anything to replay** still gets later attempts, on purpose: it has no marker, and all of its edits are in the snapshot. `late_start_tests.blood` plays that case. Is there an edit it could lose?
5. **Which errors wait for a shorter text:** only the ones about size (`Error.is_too_large`). Text of the same length that takes less space in JSON gets no new attempt, on purpose.
6. **The writer of a late start:** `claim_late_session` keeps `unclaimed` until `start_writer` has worked.
7. **The growing interval** and `late` are only reset once the journal is open.

Three smaller changes belong to it:

- `finish_append` in `red/session/journal/append.blood` opens the session's whole path only once per record, after the write. Before the write it only looks for a marker in the folder that's already open. Can a record now be acknowledged, or damage anything, that wasn't possible before?
- `SessionHost.close` doesn't sync a journal that an earlier failed write stopped (`is_ready`). The editor has shown a warning for as long as that lasted.
- `preferred_session` in `red/session/old_sessions.blood` says "no session snapshots found" if the folder is missing.

Look above all for text that a crash still loses, for states in which `--resume` opens an older text than it could or refuses a healthy session, and for what happens if red is killed between two steps of the repairs.

`blood test` of the session folders fails in your sandbox, because it can't open `/Users`. So read the code, and say so. Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
