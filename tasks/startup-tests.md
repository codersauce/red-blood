model: astra
effort: high
kind: tests
write: red/startup_tests.blood
write: red/session_writer_tests.blood
check: blood check && blood lint red/startup_tests.blood red/session_writer_tests.blood && blood test red -k session

# Tests for starting with a session, and for writing one

`red/startup.blood` and `red/session_writer.blood` have no tests of their own. Write them. Test names start with "session", so that the check finds them. This task includes no improvement from `IMPROVEMENTS.md`, and "Crash safety" in `PLAN.md` explains the rules.

**Starting**

- Without a session: an empty config folder, one file, several files, and a file that doesn't exist yet.
- The saved workspace of a folder comes back on a plain start in that folder, and doesn't when files are named.
- `--resume` with a snapshot, with none, and while another editor still owns the session. Each says what happened, and the claim is free again after a failure.
- `disabled_plugins`, a theme that doesn't exist and a config with a mistake don't stop a session from coming back.

**Writing**

- Two sessions in a row reuse the parts that didn't change, and the second file on disk still holds everything.
- A write that fails: the error reaches the caller, and the next write holds every buffer again.
- Buffers come out in the order of the Rust, also when some closed and others opened between two writes.

**Rules**

- The Rust is in `rust/red/src`: `main.rs`, `session.rs` and `editor/session_manager.rs`. Expected values come from there, from its tests, or from the recordings in `red/session/fixtures`. Never write one that you only took from the port.
- Each test uses its own temporary folder, and never the real home.
- If a test shows a mistake in the port, leave the test out and describe it in your reply with the shortest way to get there. Don't change other files.
- The tests read as well as those in `red/editor/session/restart_tests.blood`.
