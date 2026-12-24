model: astra
effort: high
kind: translation
write: red/system/children/launch.blood
write: red/system/children/descriptors.blood
write: red/system/children/service.blood
write: red/system/children/launch_direct_tests.blood
check: blood check && blood lint red/system && blood test red/system/children/launch_direct_tests.blood

# Start programs for the program service

Fill in `launch.blood` and `descriptors.blood` in `red/system/children/`, and in `service.blood` only `Service.open`. Everything else in `service.blood` belongs to a later job. Each function's doc comment says what it has to guarantee, and `README.md` there explains the whole. Read both, `PORTING.md`, improvement 3 in `IMPROVEMENTS.md`, and `probes/childprobe/main.blood`, which starts programs on macOS and Linux arm64.

What often goes wrong here:

- Every POSIX call that returns an error number instead of setting `errno` has to be checked: `posix_spawn` and all calls on actions and attributes.
- A pipe that a concurrent `posix_spawn` elsewhere in the process inherits never closes. On macOS that's why `pipe` and `FD_CLOEXEC` happen under `std.sys.WatchedSpawn`, together with `POSIX_SPAWN_CLOEXEC_DEFAULT` (0x4000). On Linux use `pipe2`.
- If red itself runs with one of the descriptors 0, 1 or 2 closed, a pipe can get that number. Move such ends up before any `dup2`.
- With `dup2(n, n)` a descriptor keeps its close-on-exec flag, and the program starts without it.
- `PATH` is the child's, the search happens in the child's folder, and empty entries mean that folder. `EACCES` only counts if nothing else is found. A script without a `#!` line runs through `/bin/sh`, as `execvp` does it.
- An error at any step must close everything that was opened before.

Write `launch_direct_tests.blood`: call `launch` itself with `Service.open()`, read the parent's ends, and collect the program with `waitpid`. Cover: output, errors and input of a small program; its status; a missing program, folder and permission with their error numbers; a relative and an empty `PATH` entry; a script without `#!`; bytes that aren't UTF-8 in arguments, folder and variables; variables given twice; a program that sees no other open files while three other pipes are open; untouched signals; its own process group and red's; and that a failed launch leaves no descriptor open, counted in `/dev/fd` and in `Counts`. `launch_tests.blood` and `stand_in_tests.blood` show how, and `fixtures/stand_in.py` is a program with steps to choose from. Those tests need the later job, so leave them as they are. Tests may only stop programs that they started. All of this has to work on Linux too, where I run it after you.

No stubs may remain in `launch.blood`, `descriptors.blood` and `Service.open`. Don't change signatures without need. If you have to, say why. Say in your reply what you couldn't check.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
