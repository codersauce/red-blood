# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`, worktree `/Users/fcoury/code/red-port.terminals`. Last updated 2026-12-25, in the evening. The plan and the list of C functions are in `TERMINALS.md`.

**Now:** the plan waits for approval. No product code before that and before the pin. Questions to the user go through the session that gave the job.

**Done:**

- The list of what red uses from Ghostty's C library
- Two trials, `probes/ghosttyprobe` and `probes/ptyprobe`. `probes/ghosttyprobe/run.sh [DOWNLOADS]` runs both on macOS arm64. With `--rust` it also makes `expected.txt` again, for which Cargo needs `ghostty-vt` 0.9.0 in its cache

**Not tried:** Linux. `fetch-library` has the build with Zig 0.17.1, copied from red's crate, but it has never run.

**Files I'm changing:** `TERMINALS.md`, `STATUS-terminals.md`, `probes/ghosttyprobe/`, `probes/ptyprobe/`. Nothing in `red/`, `pkg/` or `tools/`.

**Good to know:**

- The release's macOS file (16 MB) is the only download so far. The Codex jail runs macOS on arm64 too, so the same file works there.
- This Mac has Zig 0.15.2 from Homebrew since August. It's the wrong version, and nothing here uses it.
- Rust red's own terminal files last changed with #599 (Flare) and #603.
