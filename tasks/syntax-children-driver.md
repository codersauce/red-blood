model: astra
effort: high
kind: translation
write: red/system/children/driver.blood
write: red/system/children/service.blood
write: red/system/children/run.blood
write: red/system/children/deliver.blood
write: red/system/children/streams.blood
write: red/system/children/stopping.blood
check: blood check && blood lint red/system && blood test red/system/children

# Run child programs: the worker, the service and `run`

Fill in every body in `red/system/children/` that still calls `todo.port`: the worker in `driver.blood`, the functions that callers use in `service.blood`, and both functions in `run.blood`. `output.blood`, `launch.blood` and `descriptors.blood` are finished and tested. Read `README.md` in that folder first, and all doc comments, because together they're the design. Then `PORTING.md` and improvement 3 in `IMPROVEMENTS.md`. `probes/childprobe/main.blood` shows `Poll`, a watched exit and a wake-up from another thread.

**This is the most dangerous code of phase 6.** The editor waits for nobody here, and no program may stay behind. So these rules come before everything else:

- Nothing blocks except `Poll.wait`, and that always has a deadline or a wake-up. No lock is held during a system call or a callback.
- Whoever holds the leader's token may send signals. Never send one to a PID that was already collected, because the system may have given it to another program.
- Every descriptor has one owner and is closed once, also when a step fails. Every program that started is collected, or named as `Pending`.
- One child with a full mailbox, a program that doesn't read or one that writes without end mustn't delay the others.
- Exactly one `Finished` per admitted ID, as the last event, whatever happens.

**The check** is all tests in the folder. They use `fixtures/stand_in.py`, a program with steps to choose from. Every test ends by checking that no program is left and that no descriptor is open. Start with `life_tests.blood`, then `launch_tests`, `stop_tests` and `run_tests`. Run the whole folder at least 20 times at the end, also with `--release` and while other work keeps the processors busy, because mistakes here depend on timing. Use `tools/limited`. Don't change tests. If one contradicts the design, say which and why. A test may only stop programs that it started.

Functions stay short, at most about 60 lines, and files under 500 lines. `driver.blood` will grow beyond that, so move parts to `deliver.blood` (mailbox and events), `streams.blood` (reading and writing) and `stopping.blood` (stops, signals and collecting). Don't change public signatures without need. If you have to, say why.

It has to work on Linux too, where I run it after you. Name in your reply what you couldn't check, which rule was hardest to keep, and anything in the design that's wrong.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
