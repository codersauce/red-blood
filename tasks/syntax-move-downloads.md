model: astra
effort: high
kind: translation
write: red/system/download.blood
write: red/system/download_tests.blood
write: red/plugin/package/
write: red/plugin/catalog.blood
check: blood check && blood lint red/system red/plugin && blood test red/system/download_tests.blood red/plugin/package

# Move downloads and the git clone of plugins to the program service

`red/system/download.blood` starts `curl`, and `git_clone` in `red/plugin/package/prepare.blood` starts `git`, both with `std.sys`. Move them to `red/system/children` (improvement 3). The Rust is `rust/red/src/download.rs` and `rust/red/src/plugin/package.rs`. The Rust downloads with a library, so `curl` and its options are the port's own.

| Caller | Group | Limit | Input and output |
|---|---|---|---|
| `curl` | Shared | only if the request has one | No input, no errors. Every piece of output goes through the checks of headers and body, and a refusal stops the program at once. |
| `git clone` | Shared | none | No input, no output. Errors are drained, keeping the first 4 KiB. |

Both use `End.Drained`. Shared means that Ctrl+C in the terminal reaches the program too, and that it can ask for a password there.

- Callers need the service `red.system.children.Programs` and nothing else to run a program. Whoever provides it decides whether that is the editor's worker or the command line. Drop `std.sys.Process` where nothing else needs it, and keep the names of the bundles, such as `Worker` and `Git`, so that other packages stay as they are.
- What users see stays the same: messages, limits, and what counts as a failure first when several things go wrong. Compare with the Rust, not only with the present port.
- Arguments, folders and variables are bytes now. Remove every place that needed UTF-8 only because `std.sys` did.
- Delete the code that this replaces. The files should get shorter. Copy no limits or loops that the service already has.
- Tests: change only how they provide programs, never what they expect. Add one test per caller with a program that leaves a child behind that keeps the output open, and one that stops it in the middle. Afterwards no program and no descriptor may be left. `red/system/children/stand_in_tests.blood` has helpers for that.

Read `red/system/children/README.md` first, then improvement 3 in `IMPROVEMENTS.md`, and `PORTING.md`. Don't change files in `red/system/children/`. If something there doesn't fit, say what. Don't touch `red/editor`, `red/program.blood` or the command-line files either, and list in your reply what they have to provide.


## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
