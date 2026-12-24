model: ada
effort: high
kind: review

# Look for ways in which child programs freeze red or stay behind

Review the service that runs all child programs: `red/system/children/`, without the tests. Start with its `README.md`, `spec.blood` and `service.blood`, then `driver`, `stopping`, `streams`, `deliver`, `run` and `launch`. `output.blood` and `descriptors.blood` were reviewed already.

It replaces the code in `rust/red/src` that starts programs: `plugin/process.rs`, `plugin/rpc.rs`, `lsp/client.rs`, `editor/shell_command.rs`, `formatter.rs`, `plugin/package.rs`, `download.rs` and `codex/`. Improvement 3 in `IMPROVEMENTS.md` says what may differ.

Mistakes here freeze the editor or leave programs running, and the tests pass. So assume that they miss something, and look hardest at:

- **Races**: a stop, a release, a write or quitting at every point between admission, launch, exit and collection. A wake that comes just before the worker sleeps. A deadline that nobody sleeps for, so that something only happens when another event comes, or that lies in the past, so that the worker spins.
- **Signals**: one that could reach a program that red didn't start, because its number was collected or belongs to another group.
- **Descriptors and tokens**: each closed and consumed once, on every path with an error.
- **Waiting**: anything but `Poll.wait` that can block, a lock held during a system call, a callback or work that grows with the data, and one program that holds up the others.
- **The end**: exactly one `Finished`, after all output, also when the consumer is slow, gone, or never comes back. Can `serve` fail to return, and can `run` wait forever after it did?
- **Differences between macOS and Linux**: exit watches, groups of zombies, `FIONREAD`, pipes that a stopped group leaves behind.
- Indexes and counters that can be wrong, such as `slot_number` for a slot that's gone.

**How to review**

- Follow each path in the code. Then prove each finding with a small test in the style of `stop_tests.blood`, whose helpers are in `stand_in_tests.blood`. Only stop programs that your test started. Give the test in your reply, what it showed, and the fix that you'd make. Say so when you couldn't run it.
- Say for each rule in `tasks/syntax-children-driver.md` whether the code keeps it.
- Say what's simpler than it is now without losing a rule, and which functions read badly.
- Reply with the findings, the worst first, each with file and line. Leave out matters of taste. If a part is fine, say so in one line.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
