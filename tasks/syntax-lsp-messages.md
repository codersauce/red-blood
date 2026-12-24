model: astra
effort: high
kind: translation
write: red/lsp/messages.blood
write: red/lsp/messages_tests.blood
write: red/lsp/waiting.blood
write: red/lsp/waiting_tests.blood
check: blood check && blood lint red/lsp && blood test 'red.lsp.messages of a server read as in every recording' && blood test red/lsp/messages_tests.blood red/lsp/waiting_tests.blood

# Fill in the messages of a language server, and the requests that wait for an answer

Write every body in `red/lsp/messages.blood` and `red/lsp/waiting.blood` that still calls `todo.port`. The Rust is `rust/red/src/lsp/mod.rs` 1 to 367, `lsp/client.rs` 570 to 680, `lsp/manager.rs:1300` and the 16 fields from `editor.rs:2136`, with `editor/signature_help.rs:23` and `editor/agent_lsp.rs:61` and `:589`. Follow `PORTING.md`, and improvements 5, 16 and 17 in `IMPROVEMENTS.md`.

`red/system/json_rpc/` is finished: `peer` decodes a body, `waiting` is the table. `red/lsp/types/` is finished too. `read_message` calls `peer.decode` with `LSP` and turns the result into what the client works with. `Peer` already names most mistakes, so the only thing left is the prefix that the user sees. Parse nothing twice: a typed notification can be read from the value that's already there, or say in your reply why it can't.

`file_uri` in `red/lsp/edit.blood` is being written by somebody else right now. Call it, and don't test through it.

**Tests**

- `recordings_tests.blood` has the messages. Don't change it, nor the recordings.
- `messages_tests.blood`: the text of every `LspError`, with durations as Rust prints them (`{:?}` of a `Duration`, such as `30s` or `1.5s`), reading and writing `ServerRequest` and `ParsedNotification`, and the parameters for documents, positions and code actions.
- `waiting_tests.blood`: this table replaces 16 maps, and the check in `PLAN.md` names each kind of request with an answer, an empty answer, an error, a timeout, a crash and a reload. Test one table with several servers and several kinds at once. Each request has to come back exactly once, with what the caller stored. Also: no server means no id and no entry, a late answer finds nothing, two servers for one code action, and a local wait for diagnostics that a server's answer can't end.

Don't change signatures without need. No stubs may remain in both files. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
