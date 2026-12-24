model: astra
effort: high
kind: translation
write: red/lsp/client/state.blood
write: red/lsp/client/receive.blood
write: red/lsp/client/requests.blood
write: red/lsp/client/documents.blood
write: red/lsp/client/shutdown.blood
write: red/lsp/client/client_tests.blood
check: blood check && blood lint red/lsp && blood test 'red.lsp.sessions 1 to 110 with a server go as recorded' && blood test 'red.lsp.sessions 111 to 220 with a server go as recorded' && blood test 'red.lsp.sessions 221 to 330 with a server go as recorded' && blood test red/lsp/client/client_tests.blood red/lsp/client/changes_tests.blood

# One language server: its state, its messages and its end

Fill in every body in `red/lsp/client/{state,receive,requests,documents,shutdown}.blood`. The Rust is `rust/red/src/lsp/client.rs`. The other files there are finished: `changes`, `params`, `start`, `launch` and `programs`, as are `red/lsp/messages.blood` and `waiting.blood`.

- 330 recorded sessions decide: `red/lsp/client/sessions_tests.blood` plays them with `ServerPrograms.Scripted`. Never change that file. If you think that it's wrong, say so in your reply, with the session and the step.
- **No function here waits.** Each `recv_response` does at most one thing with the program and returns. Every message, write, timer and outcome is charged to the `Turn`, so that a server that floods red can't freeze it. When nothing is left, the turn stays whole, and `deadline` has the time of the next timer.
- Messages leave in the order in which they were queued, also when a write is refused with `Full`, and also when the first answer comes. The client can only try again after `Written`.
- Every request ends exactly once: with an answer, an error, a timeout, or because its server is gone. A late answer to a finished request is nothing to the editor's own requests, but still reaches it as a message, as in the Rust.
- A server that failed is stopped with its children, once, and its mailbox is released after `Finished`. Nothing is sent to it or read from it afterwards. The status stays "failed".
- Improvement 18: the client never keeps a document's text. `DocumentSync` says which revision the server has. A change that waits in the queue holds only its edits, and a full text only where the server wants one.
- Take care of size: `fail_server` and the queue with 512 messages mustn't take quadratic time. Take events from the front with `head`, not with `remove(0)`.
- Shutdown: `shutdown`, then the answer or a second, then `exit`, then the program service's grace. A server that never answers, never reads or has already ended doesn't hold it up. Test each of these with a scripted server and a clock that the test moves.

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
