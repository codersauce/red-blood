model: ada
effort: high
kind: signatures
write: red/lsp/
write: red/system/json_rpc/
write: red/system/package.blood
check: blood check && blood lint red/lsp red/system && blood test red/lsp

# Declare the language server's messages, the JSON-RPC connection, waiting requests and workspace edits

Write the type and function signatures of the first half of phase 6, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. The tables in `PLAN.md` ("Language servers and tools", "Small files", "What the improvements change") decide the files. Improvements 5, 16, 17 and 18 in `IMPROVEMENTS.md` belong to this task, and 4 for workspace edits. Read them first.

**What's there**

- `red/system/save/` is improvement 4: writing a file safely. `red/system/framing.blood` is `src/framing.rs`. `red/lsp/grammar.blood` is finished, don't change it.
- `red/config` has `src/lsp/config.rs` (server settings). `red/text` has the UTF-16 positions, `unicode_utils/edits` and the buffer with its list of edits (`edits_since`, improvement 1).
- Another worker designs `red/system/children/` right now, the service that runs all child programs (improvement 3). It cuts output into whole message bodies, checks the `Content-Length` headers, and takes bytes to send. So this task starts and ends at message bodies, and never reads a pipe.

**Files**

- `red/lsp/types/`: `diagnostics`, `responses` and whatever else of `src/lsp/types.rs` is left after improvement 17. The first message (`src/lsp/capabilities.rs`) becomes a JSON file with places for the values that change. A server's answer stays JSON, and one table says which key belongs to which request (`src/lsp/manager.rs:75`). A test compares the message with Rust red's, byte for byte after sorting keys.
- `red/lsp/messages`: `src/lsp/mod.rs` 1 to 367, with the errors and their texts, because the user sees them. Leave out what only async Rust needs.
- `red/lsp/uri`, `red/lsp/edit`: `src/lsp/uri.rs` and `src/lsp/edit.rs`. `Buffer::uri` and `position_to_lsp` become functions here that borrow the buffer.
- `red/system/json_rpc/peer`, `waiting`: improvement 5. Four Rust connections share it: `lsp/client.rs` 478 to 680, 1034 and 1203, `plugin/rpc.rs` 175 to 440 and 772 to 1010, `copilot.rs` 333 to 440 and 570 to 706, `codex/mod.rs` 2666 to 2780. Options cover what differs: strictness, the form of ids, the largest message, and what each does with a damaged one. `peer` knows no program: it turns a value into bytes to send, and a body into a request, a notification, an answer or an error. `waiting` keeps open requests with deadlines. Blood has a `jsonrpc` package. Use it only if it keeps those rules.
- `red/lsp/waiting`: improvement 16. PLAN.md puts it in `red/editor/lsp/`, but it needs nothing from the editor. It's a map from the id to the server, the deadline, where the request started and what it's for. The last two are types that the caller brings, so the table is generic. One function ends a request, with an answer, an error, a timeout or a lost server, and gives the caller its entry back. Without a server there's no id and so no entry. Look at the 16 fields (`editor.rs:2136`), `editor/signature_help.rs:23` and `editor/agent_lsp.rs:61` to be sure that each fits. One code action can go to several servers. If it's the same table as `json_rpc/waiting`, write it once.
- `red/lsp/workspace_edit/`: `types`, `prepare`, `apply`, `secure/files`, `secure/write`, `secure/root` from `src/lsp/workspace_edit.rs`. **Take special care here:** a failed edit has to leave every file as it was. Use `red/system/save` where it does the same, and name what it can't do. Keep every check against links and against files outside the workspace. State in `apply`'s doc comment in which order things happen and what's undone when each step fails.

**Rules**

- Every type with its fields, variants and doc comments. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away. The existing tests have to keep passing.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs.
- Text is a rope. Where the Rust copies a text only to compare it later, the port has the buffer's revision (18).
- Only `\n` ends a line (improvement 32), but a language server counts lines by its own rules. Say where that matters.
- `red.lsp` mustn't depend on `red.editor`. Files stay under 500 lines. Follow `PORTING.md`.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
