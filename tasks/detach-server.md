model: ada
effort: high
kind: translate
on: next-merge
write: red/detach/connection.blood
write: red/detach/connection_tests.blood
write: red/detach/connection_input.blood
write: red/detach/server.blood
write: red/detach/server_tests.blood
write: red/detach/package.blood
check: blood check && blood lint red/detach && blood test red/detach --timeout 120

# The owner of a detached session

Fill in the bodies of `red/detach/connection.blood` and `server.blood` from `rust/red/src/headless/mod.rs` 20 to 440. This program holds somebody's unsaved text while no terminal is attached.

- **One loop with `poll`** over the listener, the attached client, those that are turned away, and the waker of the workers. A client that writes half a message, reads nothing, or answers no clipboard question never stops the editor's background work, other than while one input runs, as in Rust red.
- **Improvement 7:** `DetachedEditorCore` tells you when its next deadline is, and what the caller has to do (the comment at the function in `red/editor/detached/core.blood`). Sleep until then instead of every 10 ms. A detached editor with nothing to do uses no processor time.
- **Whatever happens to a client, the editor goes on.** Every way out of a connection calls `clear_pending_paste` and `client_disconnected` before the place is free again. Only a valid stop, or the editor quitting by itself, ends the owner. It then shuts down with the core's `shutdown`, also after an error in `tick`.
- Keep the Rust's order in the handshake: version and token before the size, then resize, focus, welcome and What's new. `mark_frame_presented` only follows a completed write. Compare tokens without leaving early at the first wrong byte.
- **At most eight clients that are being turned away at once.** Rust red has no limit there. More than that are closed at once.
- The files of a session belong to this owner until the last text is written: `BoundSession.close` comes after `shutdown`.

**Tests:** port those of the Rust from 776 on that concern the owner, by name, with `std.sys.Unix.pair()` on both ends and the finished `HeadlessClient`. Add: a client that disappears in the middle of a paste, of a clipboard question and of a frame, one that never reads, a second client while the first is attached, a stop from a second client, a wrong token, a lease that runs out (with a test clock), and that an idle owner doesn't wake up. The program that runs the check can't create sockets in a folder, only pairs. Tests that need one go into `server_tests.blood` with a name that starts with "socket", and I run them. Leave them out of your check with `-k` if they fail there, and say so.

**Rules**

- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.
- Another job writes `attach.blood` and `owner.blood`.
- Never touch the real clipboard or `~/.config/red`.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, and anything that you could not express or test.
