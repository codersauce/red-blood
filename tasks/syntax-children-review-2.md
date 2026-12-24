model: ada
effort: high
kind: review

# Check the repairs of the program service

You reviewed `red/system/children/` and found nine problems. `tasks/syntax-children-review.md` has that task, with the rules. Eight are repaired now, each with a test in `race_tests.blood`. The ninth, that a program can join another one's group on purpose, is only documented in `README.md`, because Rust red has it too.

Somebody else made the repairs, so assume mistakes in them. `git show` the commit "Program service: eight findings of the review, each with a test", and the one after it that adds `Programs.Alone` and `Service.run_here`. Then look at the code as it is now. Look hardest at:

- `settle_queued`, `still_wanted` and `unwanted` in `stopping.blood`: a program that's stopped, released or out of time before, during and right after its launch, together with quitting, and the counters of programs and slots.
- `commit_stop` in `adopt_launch`, and whether a program that ended by itself before a release still leaves its background programs alone, as the design wants.
- `send_signal` with both the group and the leader: can it reach a program that isn't red's?
- `Service.serve` after its own poller failed: does it always join, and does the editor hear of the ends?
- The grace that ends with the leader, in `advance_stop` and `child_deadline`: can the worker spin?
- `Service.run_here`: one program after another on the same service, a failure in the middle, and a second caller.

Prove findings with a small test in the style of `race_tests.blood`, and give the test, what it showed and the repair. Reply with the findings, the worst first, each with file and line. Say which of your eight findings are really repaired. Leave out matters of taste.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
