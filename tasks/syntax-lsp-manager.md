model: astra
effort: high
kind: translation
write: red/lsp/manager/manager.blood
write: red/lsp/manager/servers.blood
write: red/lsp/manager/routing.blood
write: red/lsp/manager/requests.blood
write: red/lsp/manager/receive.blood
write: red/lsp/manager/documents.blood
write: red/lsp/manager/methods.blood
write: red/lsp/manager/manager_tests.blood
write: red/lsp/manager/scripted_tests.blood
write: red/lsp/workspace/watch.blood
check: blood check && blood lint red/lsp && blood test red/lsp/manager red/lsp/workspace red/lsp/client/client_tests.blood && blood test 'red.lsp.sessions 1 to 110 with a server go as recorded'

# All language servers: which file goes to which, and who gets the answer

Fill in every body in `red/lsp/manager/` that still calls `todo.port`, and `LspManager.watched_files` in `red/lsp/workspace/watch.blood`. The Rust is `rust/red/src/lsp/manager.rs`, and the trait with its default methods in `rust/red/src/lsp/mod.rs`. `red/lsp/client/` is finished and tested, as are `cargo.blood`, `messages.blood` and `waiting.blood`.

**Tests decide here, and you write them.** There are no recordings for this part. So port every test of `manager.rs` that doesn't belong to a file outside this task, one by one, with its name, its setup and its expected values. List the ones that you leave out, each with a reason. Rust's tests start a small server script. Use `ServerPrograms.Scripted` from `red/lsp/client/client_tests.blood` or a small one of your own, and a clock that the test moves.

Rust had async calls and one map per feature. Here one table holds every request (improvement 16), and nothing waits. So add tests for what the new shape can get wrong:

- A request that waits because its server still starts: the server becomes ready, fails, gets replaced by a reload, or a second server becomes ready first. It ends exactly once each time, with the caller's context.
- A file that closes, or a reload, while discovery still runs. The late result is ignored.
- Two servers with one chatty and one quiet: both get their turn within one budget of 64, and `again` and `deadline` are right when nothing visible happened.
- A server that stops while it's replaced: its last messages reach nobody, and its requests end before the new instance gets the key.
- 2,000 waiting requests and 512 queued messages don't take quadratic time.
- Names of servers and folders with colons, and folders whose name isn't UTF-8.

Improvement 18: documents share one record per file. The manager never copies a text, except where a server wants the full text.

If a signature doesn't fit, change it only if `red/lsp` alone uses it, and say why in your reply.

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
