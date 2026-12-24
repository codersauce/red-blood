model: astra
effort: high
kind: translate
on: next-merge
write: red/detach/attach.blood
write: red/detach/attach_loop.blood
write: red/detach/attach_tests.blood
write: red/detach/owner.blood
write: red/detach/owner_tests.blood
write: red/detach/package.blood
check: blood check && blood lint red/detach && blood test red/detach --timeout 120

# Attaching a terminal, and starting an owner

Fill in the bodies that are left in `red/detach/attach.blood` and `owner.blood`, from `rust/red/src/main.rs` 762 to 1066.

- **The terminal is always restored,** after an error, a lost owner and a panic-free return alike. Do what the end of `red.program` does for the normal editor, with the same functions: `red/program.blood` 165 to 330, `red/editor/terminal_state.blood`, `red/editor/terminal_input.blood`. Setting up and restoring use the order of the Rust. A failed write must not be replayed after the terminal is restored.
- `attach_session` keeps the order of the Rust: input first, then a heartbeat once 100 ms have passed. It paints with `paint.blood`, asks with `client.blood`, and sends with `attach_input.blood` and `keys.blood`, all finished. Put the loop into `attach_loop.blood`, so that a test can drive it with a scripted reader and owner.
- One readable event at a time, with the queue of split events that `read_ready_event` has. If the terminal goes away (end of input, or an error), the client ends and restores what it can. It never spins.
- `start_detached_owner` starts this same program with `setsid` before exec, null for all three streams, and the arguments in the order of the Rust. Look at what `red/system/children/` and `std.sys.Process` offer for `setsid`. If neither can do it without a change outside of your files, leave a `todo.port` there and tell me exactly what's missing.
- The owner outlives this program, so nobody waits for it. Tell me what happens to it as a child: a zombie while the client that started it is still attached would be fine, a killed owner wouldn't.
- `wait_for_detached_owner` reads the PID file with the functions of `red/session/session_ipc/endpoint.blood`, never with a read that can hang on a FIFO.

**Tests:** a scripted terminal and an owner on the other end of `std.sys.Unix.pair()`. Cover: detaching with both shortcuts, resizing, a paste, a focus change, a heartbeat that brings new rows, an owner that disappears in the middle of a frame, a terminal that ends, and that every way out writes the same restoring sequences once. The arguments for the owner, with and without root, overrides and files. The program that runs the check can't create sockets in a folder, only pairs. Never start a real owner, and never touch the real clipboard or `~/.config/red`.

**Rules**

- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.
- Another job writes `connection.blood` and `server.blood`. Call `connect_session` as it's declared.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, and anything that you could not express or test.
