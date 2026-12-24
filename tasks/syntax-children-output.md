model: astra
effort: high
kind: translation
write: red/system/children/output.blood
check: blood check && blood lint red/system && blood test red/system/children/output_tests.blood

# Fill in the message reader of the program service

`red/system/children/output.blood` has the types and the doc comments, and `decode` is still `todo.port`. Write it, split into functions that each do one thing: one per kind of output, and for `Lsp` one for the header lines, one for a single header, one for the body. Improvement 3 applies. Read `red/system/children/README.md` and `PORTING.md` first.

The Rust to match: `src/framing.rs` (`read_line`, `discard_line`), `src/lsp/client.rs:481` (`read_lsp_frame`, with its exact error texts and the order of its checks), `src/plugin/process.rs:413`, `src/codex/mod.rs:2714` and `src/claude/launch.rs`. `red/system/framing.blood` is an earlier port of the first for a reader that may wait. Here nothing may wait: bytes arrive in any pieces, and state stays in `Decoder` between calls.

`output_tests.blood` holds the check: recordings of the Rust, fed in pieces of 1, 7 and 4,096 bytes, and small cases for each kind. Don't change tests or recordings. If one contradicts the Rust or a doc comment, say so in your reply.

**Speed and memory:** never look at the same byte twice while searching for a line end, and never copy what's already collected when more arrives. A 16 MiB body in pieces of 4 KiB has to take well under a second. `Tail` may use up to twice its limit, so that it doesn't move its bytes for each piece. Nothing may grow beyond the limits, whatever a program writes.

Don't change signatures or fields without need. If you have to, say why. No stubs may remain in this file.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
