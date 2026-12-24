model: astra
effort: high
kind: translation
write: red/lsp/client/changes.blood
write: red/lsp/client/params.blood
write: red/lsp/client/start.blood
write: red/lsp/client/changes_tests.blood
check: blood check && blood lint red/lsp && blood test 'red.lsp.changes between two texts agree with every recording' && blood test "red.lsp.lines on a server's stderr are shown as in every recording" && blood test red/lsp/client/changes_tests.blood

# Document changes, parameters and a server's stderr

Fill in every body in `red/lsp/client/changes.blood` and `params.blood`, and those in `start.blood`. The Rust is `rust/red/src/lsp/client.rs`.

- `document_changes` is improvement 18: a client keeps the revision that a server has, and asks the buffer (`edits_since` in `red/text/buffer/`) for what changed since then. The text that a server ends up with must be the buffer's text, for any mix of edits, undo and redo, with incremental and with full sync. Test that with random edits of a buffer that has CRLF, characters outside the BMP and empty lines: apply the changes to the old text and compare. Limit the runs to a few seconds.
- `encode_outbound` uses the shared peer in `red/system/json_rpc/`. `start_queued` prepares nothing: it takes the `launch` that the discovery worker made.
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
