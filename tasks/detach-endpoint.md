model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/session/session_ipc/endpoint.blood
write: red/session/session_ipc/endpoint_tests.blood
write: red/session/package.blood
check: blood check && blood lint red/session && blood test red/session --timeout 120

# The private folder, socket and token of a detached session

Fill in the bodies of `red/session/session_ipc/endpoint.blood` from `rust/red/src/session_ipc/endpoint.rs`, with its tests.

- **Keep the Rust's order** of checks, permissions, locks and files. Whoever can connect to this socket and read the token controls an editor with somebody's unsaved work.
- **One difference is allowed:** a FIFO or another special file in place of the PID or token file blocks Rust red forever. The port refuses anything but a regular file, and never waits while opening one.
- `red/system/private_storage.blood` has the lock and private files. Use it where it does the same as the Rust, and don't change it.
- The process id of the peer needs `LOCAL_PEERPID` on macOS and `SO_PEERCRED` on Linux. If a C function needs a new entry in `red/session/package.blood`, add the smallest one.
- An owner that crashed leaves all three files behind. The next one with that name has to start, and two that start at the same moment must never both win.

**Tests:** those of the Rust by name, plus: a stale socket, a PID that now belongs to another program, a symbolic link in place of each file and of the folder, a FIFO, wrong permissions, a full folder path that's too long for a socket, and two owners at once. `paths` in `fixtures/messages.jsonl` has Rust's answers for names.

**Rules**

- Follow `PORTING.md`. If you see a likely bug in the Rust, name the file, line and shortest input in your reply.
- Tests use a temporary folder and leave nothing behind. They never touch `~/.config/red`.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, and anything that you could not express or test.
