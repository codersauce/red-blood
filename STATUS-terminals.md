# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`, worktree `/Users/fcoury/code/red-port.terminals`. Last updated 2026-12-25, in the evening. The plan and the list of C functions are in `TERMINALS.md`.

**Now:** the plan is approved (section 6 of `TERMINALS.md` has the answers and what may happen before the pin).

- **Waits for Port core:** `tools/push terminals-linux`. That starts one run of `.github/workflows/terminal-library.yml` and no other check. No PR is needed.
- **Next:** the signatures and areas A, B, C and H.

**Reaching the session that gave the job:** it reads the last message in this session's tab. Messages to it get held and expire, so end with what's needed.

**Done:**

- The list of what red uses from Ghostty's C library
- The recordings in `red/terminal/fixtures/`, made and compared by `tools/recorder/record-terminals [check] [DOWNLOADS]` from the pin, red 881ac191
- Area A except the CI: `pkg/ghostty` with tests and `check-memory`. It's in the workspace, so after a merge a `blood test` of everything needs `pkg/ghostty/lib`, on every machine and in the CI. That's why it waits for the pin
- Two trials, `probes/ghosttyprobe` and `probes/ptyprobe`. `probes/ghosttyprobe/run.sh [DOWNLOADS]` runs both on macOS arm64. With `--rust` it also makes `expected.txt` again, for which Cargo needs `ghostty-vt` 0.9.0 in its cache

**Not tried:** Linux. `fetch-library` has the build with Zig 0.17.1, copied from red's crate, but it has only run with a stand-in for `zig`.

**Files I'm changing:** `TERMINALS.md`, `STATUS-terminals.md`, `probes/ghosttyprobe/`, `probes/ptyprobe/`, `.github/workflows/terminal-library.yml`. `pkg/ghostty/`, `red/terminal/`, `red/emulator/`, `tools/recorder/terminals/`, `tools/recorder/record-terminals`. All of them are new, and nobody else has them.

**Good to know:**

- **`red.terminal` needs no library, `red.emulator` does.** So workers in the jail can test the first, and `red` depends on the second only after the beta.
- `blood test` needs a target, such as `blood test pkg/ghostty`. Without one it builds the whole workspace and needs more than 4 GB.
- Downloaded so far: the release's macOS file (16 MB), and its two source archives, only to check the script. All three sums are right. The Codex jail runs macOS on arm64 too, so the same file works there.
- This Mac has Zig 0.15.2 from Homebrew since August. It's the wrong version, and nothing here uses it.
- Rust red's own terminal files last changed with #599 (Flare) and #603.
