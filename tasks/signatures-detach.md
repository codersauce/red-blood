model: ada
effort: high
kind: signatures
on: signatures-editor-programs
write: red/detach/
write: red/session/
write: red/editor/detached/
check: blood check && blood lint red/detach red/session red/editor

# Declare sessions that outlive the terminal

`red --detach` starts an owner in the background that keeps the editor, and `red --attach` connects a terminal to it. Write the types and signatures, so that other workers can fill in the bodies file by file. The plan's file names, from `PLAN.md`:

| Rust | Blood |
|---|---|
| `src/session_ipc.rs` and `src/session_ipc/endpoint.rs` | `red/session/session_ipc.blood`, `red/session/session_ipc/endpoint.blood` |
| `src/editor.rs`, `DetachedEditorCore` from line 2165 and its `impl` | `red/editor/detached/{core,input,frames}.blood` |
| `src/headless/mod.rs` | `red/detach/{server,connection,client}.blood` |
| `src/main.rs` 762 to 1326 | `red/detach/{owner,attach,paint}.blood` |

No improvement is included. `src/editor/native.rs` is left out.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Constants and derives are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.
- **Don't connect anything** and don't change files outside of your list. Say in your reply where `red/cli.blood`, `red/program.blood`, `red/startup.blood`, `red/editor/run_loop.blood` and the clean-up of old sessions (`red/session/old_sessions.blood`) have to call what.
- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.

**What to look at closely**

- **Protocol 5 has to stay the same, byte for byte.** A client of Rust red must be able to attach to the port's owner, and the other way round. The order of fields, what serde leaves out, how a key like `Character('é')`, crossterm's mouse event, a `Result` and a `Style` get written: all of it counts. Read what crossterm and serde really write, and note anything surprising in a comment.
- **One loop, not two.** `run_loop.blood` runs the editor with a terminal: actions, plugins, child programs, pickers, saving, the journal and quitting. `DetachedEditorCore` does the same steps without one. Say which functions both share, and where the port's loop has to be split for it. A second copy of the loop would drift apart from the first one.
- **The plugin runtime stays outside of `Editor`,** because it's linear and owns the Lua states. So the core holds both side by side, as `run_and_finish` in `run_loop.blood` does, and calls `initialize_plugins`, `deliver_plugin_notes`, `before_plugin_exit` and `deactivate_plugins` from `red/editor/plugins/lifecycle.blood`.
- **`red plugin test` and `red plugin try`** use `DetachedEditorCore` inside of one process, without a socket (`src/editor/plugin_fixture.rs`). So the core may not need the server. The plugin session writes that part itself in `red/editor/plugins/fixture.blood`, with 80 by 24 cells and only `new`, `service_background`, `key` and `render_text_rows`.
- **No async.** Say which tasks and threads exist in the owner and in the client, what each of them waits for, what wakes it, and how each one ends. The owner serves one client at a time, renews a lease of 15 seconds, and must not hang on a client that stops reading. Blood's `std.sys.Unix`, `Poll` and `Waker` are there. `run_loop.blood` and `red/system/children/` show how the port waits.
- **Security.** The socket, the token and the pid file are private to the user. Keep the Rust's order of creating them, its checks of owner and mode, the comparison of the token, and the limits for frames, pastes and sizes before anything gets allocated.
- **Crash safety.** The owner keeps the journal and the session folder like an editor with a terminal does. A client that disappears at any moment must lose nothing. The clean-up of old sessions must see that a detached session is still running.
- **The clipboard** goes through the attached terminal. Say how the owner asks for it in the middle of an action, and what happens if the client is gone by then. `red/system/clipboard/` has the types.

**What proves the bodies later**

The Rust's tests in `src/headless/mod.rs`, `src/session_ipc.rs`, `src/main.rs`, `tests/detach.rs` and `tests/mouse_selection_detached.rs`, recordings of the protocol, and each version's client attached to the other's owner. So parts should be testable alone: writing and reading messages, rows into spans, spans into terminal bytes, and one connection over `Unix.pair()`.

Reply with the split of the loop, the list of tasks and threads, the order in which the bodies should be written with one line for each job, the places to connect, and what you'd review first.
