model: ada
effort: xhigh
kind: signatures
write: red/system/
check: blood check && blood lint red/system

# Declare red's system layer in Blood

Write every type and function signature of the package `red.system`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files. This task includes **improvement 4** from `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- Under the same name as in Rust: `file_io`, `framing`, `logger`, `perf`, `private_storage`, `publication`, `utils`, `workspace_access`, `clipboard` and `clipboard/transport`.
- New, for improvement 4: `save/write` and `save/saver`.
- Later phases add `download`, `workspace_paths`, `children` and `json_rpc`. Leave them out.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives and constants are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/file_io.rs:43 write_new_file")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

**Decisions that matter most**

- **One way to save (improvement 4).** `write` puts a temporary file next to the real one, syncs it, renames it and syncs the folder. Eight places in the Rust do this today, each a bit different. Read all eight, which improvement 4 names, then find the smallest set of options that covers what they need: permissions, whether a link may be followed, whether an existing file may be replaced, a limit on its size, and what callers learn when it fails. `file_io`, `private_storage` and `publication` keep their own rules and call `write`. Put a table of the eight in your reply, with the options each one uses.
- **`:w` is different.** It writes into the existing file (`buffer.rs:862`). It isn't part of this package, but say whether `write` needs an option for it.
- **`saver` is a thread that saves in order.** For settings it takes a lock, reads the file again, applies only this window's changes and writes. Declare it so that callers can wait for one save, for all of them before red quits, and get the errors. The code that changes a settings file lives in packages above this one, and Blood can't store closures. Find a design for that, try it in a small test program, and say what you rejected.
- **A crash at any point has to leave the old or the new file complete.** The check for that stops the program at every step of a write, so give that test a way in that costs nothing in normal use.
- **Capabilities:** nothing below the entry points should ask for more than it uses. Tests need to run against temporary folders.
- **The clipboard** has a native part in `pkg/clipboard`. Read its README before you declare the rest. `pkg/clipboard` and the Rust in `clipboard/transport.rs` overlap.
- **`perf` and `logger`** are global in Rust. Blood has no mutable globals that several threads can share freely, so see what `std` offers. Both have to cost next to nothing when they're switched off, since they're called for every key.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, and with anything in the Rust that you couldn't express.
