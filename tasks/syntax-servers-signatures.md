model: ada
effort: high
kind: signatures
write: red/lsp/
write: red/language/
check: blood check && blood lint red/lsp && blood lint red/language && blood test red/lsp/grammar_tests.blood

# Design the language servers themselves, Copilot and the installing of servers

Write the type and function signatures of the second half of phase 6, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. The tables in `PLAN.md` ("Language servers and tools", "Small files", "What the improvements change") decide the files. Read improvements 3, 5, 16, 17 and 18 in `IMPROVEMENTS.md` first, then `PORTING.md`.

**What's there**

- `red/system/children/` runs all programs (improvement 3). Its `README.md` explains it. The bodies are being written right now, the signatures stay. It cuts output into whole message bodies, limits every wait, and stops a program with its children.
- `red/system/json_rpc/`: `peer` turns bodies into messages and back, `waiting` keeps open requests with deadlines.
- The first half: `red/lsp/types/`, `messages`, `uri`, `edit`, `capabilities`, `waiting` and `workspace_edit/`. Other workers fill in those bodies now, so don't change these files. If a signature there doesn't fit, say so in your reply.
- `red/config` has the settings of servers, `red/text` the buffer with its list of edits (`edits_since`), revisions and diagnostics.

**Files to declare**

- `red/lsp/client/`: `src/lsp/client.rs` without the framing: starting, the first messages, the queue of what waits until the server is ready, opened and changed documents, requests, answers, shutdown. With improvement 18 a client keeps the revision of a buffer that it sent last, and asks the buffer for what changed since then. It never holds a copy of the text.
- `red/lsp/manager/`: `src/lsp/manager.rs`: which servers a file gets, which server gets which request, restarts, settings, what happens when a server is gone.
- `red/lsp/rustup`, `red/lsp/workspace/settings` and `watch`: `rustup.rs`, `workspace_settings.rs`, `workspace_watch.rs`.
- `red/lsp/copilot/`: `src/copilot.rs`, on the shared JSON-RPC connection.
- `red/language/language_tools/`: `src/language_tools/`, with `tool_installer.py` as an embedded file that stays as it is. The part that shows windows belongs to the editor and waits.

**The most important rule:** the editor's loop never waits for a server. Not for its start, its answers, a full pipe or its end. In the Rust this went wrong in several places. For each function that the editor calls, say in the doc comment why it can't wait. There's no second thread or task for a client: the program service wakes the editor, which takes what has arrived and goes on. A turn handles a limited number of messages, so that a server that floods red can't freeze it.

**Rules**

- Every type with its fields, variants and doc comments. Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.
- Messages that the user sees keep the Rust's words.
- The clock and all programs come from services in `needs`, so that a test can drive a client without a program. `red/lsp/fixtures/sessions.jsonl` has 330 such sessions, recorded from the Rust with stand-in channels: steps, what red sent, what it reported. The design has to allow a test that plays them. `tools/recorder/red_lsp/client/sessions.rs` shows how they were made.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Husk or async Rust needs.
- Where the Rust uses a trait only to test the editor with a false server, use a service.
- `red.lsp` and `red.language` mustn't depend on `red.editor`. Files stay under 500 lines, functions at about 60.

Don't write tests into the project. Reply with the design decisions, each in a few sentences; what callers have to do differently from the Rust; what the editor has to connect later; which files can be filled in at the same time and in what order; and what you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
