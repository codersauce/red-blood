model: astra
effort: high
kind: translation
write: red/syntax/
check: blood check && blood lint red/syntax && blood test red/syntax/formatter_tests.blood red/syntax/explore

# Move the formatter and Explore's git to the program service

`red/syntax/formatter.blood` and `red/syntax/explore/index/review.blood` start programs with `std.sys` themselves. Move both to `red/system/children` (improvement 3). The Rust is `rust/red/src/formatter.rs` and `rust/red/src/explore/index.rs`.

| Caller | Group | Limit | Input and output |
|---|---|---|---|
| Formatter | Own | 30 s | The document goes in. Both outputs are drained, keeping 16 MiB of the result and 64 KiB of the errors. More than 16 MiB is an error. |
| Explore's `git` | Own | none | No input, no errors. The folder after `-C` is raw bytes. More than 1 GiB is an error. |

Both use `End.Drained`.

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
