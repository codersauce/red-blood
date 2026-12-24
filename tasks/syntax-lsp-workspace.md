model: astra
effort: high
kind: translation
write: red/lsp/manager/cargo.blood
write: red/lsp/client/launch.blood
write: red/lsp/rustup.blood
write: red/lsp/workspace/settings.blood
write: red/lsp/workspace/watch.blood
write: red/lsp/workspace/workspace_tests.blood
write: red/lsp/workspace/watch_tests.blood
check: blood check && blood lint red/lsp && blood test red/lsp/workspace/workspace_tests.blood red/lsp/workspace/watch_tests.blood

# Where a server starts, with which program and settings

Fill in every body in `red/lsp/manager/cargo.blood`, `red/lsp/client/launch.blood`, `red/lsp/rustup.blood`, `red/lsp/workspace/settings.blood` and `watch.blood`, except `LspManager.watched_files`. The Rust is `manager.rs`, `client.rs`, `workspace_settings.rs` and `workspace_watch.rs` in `rust/red/src/lsp/`, and `rust/red/src/rustup.rs`.

- All of this runs on a worker, never in the editor's loop. Programs run through `red.system.children.run_captured` and the service `Programs`, whose worker is still being written. So give tests a `Programs` layer that answers from a table and notes what was asked: arguments, folder, environment.
- `Spec` in `red/system/children/spec.blood` says how a program runs. For a server: own group, whole LSP messages on stdout, lines on stderr, `End.Leader`, and the limits that `client.rs` has. Choose the numbers from the Rust and name them in a comment.
- Files that a project controls are read with a size limit, as in the Rust, and never run anything.
- `LspError.message` is being written by someone else. Don't use it in tests.

**Rules**

- `red/lsp/` and `red/language/` have the signatures with doc comments, which hold the design. Read improvements 3, 5, 16, 17 and 18 in `IMPROVEMENTS.md` first, then `PORTING.md`. Rust red decides everything else, also the words of messages.
- Don't change signatures that other files use. If one doesn't fit, say so in your reply. Private helpers are up to you.
- Port the Rust's unit tests of what you fill in, by name, into the test file. Leave out those that need code of others, and list them in your reply.
- Files stay under 500 lines, functions at about 60. Don't touch other files.
- In your reply: what differs from the Rust and why, what you couldn't test, and likely bugs in the Rust with file, line and shortest input. Leave bugs as they are.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
