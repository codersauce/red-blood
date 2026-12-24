model: astra
effort: high
kind: translation
write: red/system/json_rpc/peer.blood
check: blood check && blood lint red/system && blood test red/system/json_rpc

# Fill in the JSON-RPC messages

Write the bodies in `red/system/json_rpc/peer.blood` that still call `todo.port`. This is improvement 5: four Rust connections share it. Read their rules in `rust/red/src/lsp/client.rs` 478 to 680, `plugin/rpc.rs` 175 to 440 and 772 to 1010, `copilot.rs` 333 to 440 and 570 to 706, and `codex/mod.rs` 2666 to 2780. The doc comments on `Rules`, `Damage`, `Oversize` and the functions say how they differ. Follow `PORTING.md`.

`peer_tests.blood` checks plugins and Codex against recordings of the Rust. The tests for language servers are in `red/lsp` and need another job. Try those rows too, from `fixtures/language_server.jsonl`, and write the same kind of test for Copilot from `copilot.rs` into your reply if you find a rule that no test covers.

- Rust stops at 128 nested levels, and so does `std.json`. Rust keeps the last of two equal keys, Blood keeps both, and `get_view` finds the last. A message that's passed on whole must hold only the last one.
- `serde_json` writes 1.0 as `1.0` and 1E2 as `100.0`. `id_key` needs those forms, because two spellings of a number are one id.
- Error texts have to match, except the words of the JSON parser itself.
- Bodies reach 16 MiB. Don't copy a body or a value without need, and don't parse it twice.

Don't change signatures without need, and don't change tests or recordings. If one contradicts the Rust, say so in your reply. No stubs may remain. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
