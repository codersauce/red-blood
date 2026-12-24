model: astra
effort: high
kind: translation
write: red/lsp/copilot/bridge.blood
write: red/lsp/copilot/protocol.blood
write: red/lsp/copilot/bridge_tests.blood
write: red/lsp/package.blood
check: blood check && blood lint red/lsp && blood test red/lsp/copilot red/lsp/client/client_tests.blood

# Copilot: suggestions, signing in, and which files it may see

Fill in every body in `red/lsp/copilot/` that still calls `todo.port`. The Rust is `rust/red/src/copilot.rs`. `red/lsp/client/` shows how this project talks to such a program: `ServerPrograms`, `Turn`, one step at a time, nothing waits.

**The recordings decide.** `red/lsp/copilot/sessions_tests.blood` plays 273 sessions with the server and asks 375 times whether Copilot may see a file. The test calls `request`, `handle_message`, `control`, `cancel`, `complete`, `parse_item`, `item_value` and `end_position` directly. `outgoing` holds whole messages with their header, as `encode_frame` writes them. An `Error` holds the text after "Copilot: ".

Which files Copilot may see is about privacy, so take special care. An unclear answer always means no: a broken pattern, a missing folder, or a link that leads out of the project or to an excluded file. Rust uses the `ignore` crate. Use Blood's `walk` package, as `red/syntax/explore/index/ignore.blood` does, and add it to `red/lsp/package.blood`. If `walk` accepts a pattern that Rust refuses, such as `[a`, check for it yourself.

**Write tests for the rest** in `bridge_tests.blood`, with a scripted `ServerPrograms` like `Controlled` in `red/lsp/client/client_tests.blood` and a clock that the test moves. Port Rust's tests from `copilot.rs` with their names and values, and add:

- Commands before the server is ready wait, at most 32 of them, and go out in order afterwards. Rust drops the rest without a word, and so does the port.
- Only the newest request for a suggestion survives until it's sent. A cancelled one never shows.
- Starting takes too long (15 seconds), a suggestion takes too long, the program can't start, ends, or closes its output. Each gives the same text as in Rust, once.
- The pipe is full: nothing is lost, sent twice or sent out of order, and `poll` doesn't spin.
- `stop` releases the program exactly once, also while it starts.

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
