---
name: port-red
description: Rules and context for porting the red editor and its vimlet library from Rust to Blood. Use it for any work in this project, including planning the migration, translating Rust code, building a Blood library that red needs, comparing the port with Rust red, or reviewing ported code, even when the request doesn't mention the port. The only sources are ~/code/red, ~/code/vimlet and Blood itself, never red-k1 or other repos in ~/code.
---

# Port red to Blood

red is a terminal editor and vimlet is its Vim engine. Both are written in Rust. The goal is a Blood version that behaves the same way. Its design only changes where `IMPROVEMENTS.md` says so.

Four files at the project root hold the context:

- `RESEARCH.md`: measurements, the rules red depends on, what Blood covers and lacks, probe results, and lessons from other AI ports. Read it before planning or starting a new area.
- `PLAN.md`: the approved plan, with the strategy, the pinned commits, which Blood files each Rust file becomes, and when to wait for the user's OK.
- `IMPROVEMENTS.md`: the numbered design improvements, and the behavior each one has to keep.
- `PORTING.md`: the code style, and how each Rust pattern is written in Blood. Follow it in everything you write. The pilot starts the patterns, from the "Look-alikes" section of `RESEARCH.md`.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## How to port

1. **Rust red decides what's correct.** Neovim decides Vim questions inside vimlet. The port fixes the problems listed in `PLAN.md`. If anything else looks like a bug, port it as it is and note it, because fixing while translating hides regressions.
2. **Build the check first.** Before translating an area, record what Rust red does there as fixtures both versions can run: starting text, config, inputs, and the state after each input.
3. **Never weaken a check to make it pass.** Changing a fixture, snapshot, tolerance or skip list needs the user's approval and its own commit. Other AI ports shipped bugs behind loosened assertions.
4. **Translate, don't improvise.** Keep names and the order of operations close to the Rust, so both can be compared, but split big files and functions as `PORTING.md` describes. Depart further only for a planned improvement, or where Blood has no equivalent, such as async, stored closures or shared ownership. Add the pattern you chose to `PORTING.md`.
5. **Don't stub to get a build.** Code that isn't ported yet should fail loudly and be listed in `PLAN.md`.
6. **Turn repeated mistakes into rules.** When the same error shows up twice, add it to `PORTING.md`, or to an automated check if one can catch it.
7. **Review with fresh eyes.** Give a reviewer the Rust, the Blood, the fixtures and the task's improvements, but not the author's reasoning, and ask it to find differences in behavior. No model reviews its own work.
8. **Keep parallel agents apart.** Give each its own worktree, and don't let them use `git stash` or `git reset`. Agents sharing a folder have overwritten each other's work.
9. **Limit what you run.** Start anything that runs random or generated input, or that runs in the background, with `tools/limited`, which stops it at a memory or time limit. A program that can allocate very fast also needs a limit inside, as in `tools/recorder/limits.rs`.

## Handing work to Codex

You plan, write the checks, split the work, review and merge. Codex workers in a jail write most of the code.

`tools/codex-job` gives a worker one task in its own copy of this project, where it can compile and test. Then it runs the check and the linter on this machine, and commits the result to `job/NAME` if both pass. Its `--help` covers the setup and the task format. Commit the tests and fixtures first, because workers get the project as last committed. Run jobs in the background, several at a time when they touch different files. `PLAN.md`, "How jobs run", says how to keep them busy and what to do yourself. Use the script instead of `ssh`, so every job is checked and logged.

| Model | Give it |
|---|---|
| `astra` | Work a check can prove, now or once the area is merged. That's most of it: translating a module, C bindings, compile errors. |
| `ada` | Work no check can prove, or where a mistake is expensive: the text buffer, crash safety, memory shared with C. Also anything Astra failed twice, and reviews of Astra's work. |

- **Keep tasks small.** One module or one group of functions, with a check that fails before the work, passes after it, and only needs code that the task writes or that's already merged. Name the improvements it includes, or say there are none.
- **A passing check isn't a review.** Read the diff and the worker's notes before you merge. Compare the code with the `vimlet/` files that `PORTING.md` names, and send back what reads worse, above all where `editor.rs` gets split up. Review Ada's work yourself.
- **Keep bugs and ideas.** Before you merge or run `clean`, go through every reply, also for versions you don't merge. Bugs go in `BUGS.md`: try to confirm each with a small test. If one can lose work, hang or crash the user's installed red, put it at the top and tell the user right away. Good ideas for a simpler design go in `IDEAS.md`, and nothing there gets built without the user's approval. Show the best three to five at every stop, with your recommendation, or sooner if waiting would mean redoing work.
- **Let Ada go first, then Astra.** When Ada solves a new kind of problem, put the pattern in `PORTING.md` so Astra can do the rest.
- **Go by results.** On vimlet both models were equally good (`PLAN.md`, phase 1). Check `tools/codex-job log`, and update this table when it turns out wrong.

## When an area is done

- Its fixtures pass in Rust red and in the port. For anything that keys can reach, `tools/compare-keys` also finds no new difference. Teach it the keys of each new area.
- `blood test`, `blood check` and `blood lint` pass.
- It meets the speed limits in `RESEARCH.md`, measured on the same machine as Rust red.
- `PLAN.md` lists every difference that remains.

## Working with Blood

Blood is pre-alpha and breaks compatibility between versions. Stay on the version pinned in `PLAN.md`, and treat an upgrade as separate work. If `RESEARCH.md` disagrees with the signature lists, trust the lists and correct the file.

Blood doesn't accept outside pull requests. Put missing libraries in packages of our own, and ask the user before filing an issue, since it's posted publicly under their account.
