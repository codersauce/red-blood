# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`, worktree `/Users/fcoury/code/red-port.terminals`. Last updated 2026-12-25, in the evening. The plan and the list of C functions are in `TERMINALS.md`.

**Now:** the plan is approved (section 6 of `TERMINALS.md` has the answers and what may happen before the pin).

- **Linux:** the user said tomorrow morning (2026-12-26), before `merge-32`. Port core pushes `terminals-linux` (90867188) then and tells me. Don't change that branch without telling Port core the commit. Afterwards the table in section 7 of `TERMINALS.md` gets filled.
- **Area C:** done on macOS and read against `session.rs` by this session. The second review by Ada was stopped by OpenAI's security filter, after it had shown five differences with small tests. As the project does it, the job isn't sent again in other words. A separate Claude that doesn't know the authors' reasoning reviewed commit b7ab205e instead. It found three of the five again, and more:
  - On macOS, a stubborn program in a pipeline often survived its closed terminal, because the pipeline's first program had ended but wasn't collected yet.
  - A closing window dropped what was typed but not yet written.
  - A terminal whose program red may not end, such as `sudo`, stayed open until red quit.
  - The message for a shell that isn't executable lacked the system's reason.

  All of it is fixed, with tests in `trouble_tests.blood` and `stopping_tests.blood`.
- **A difference that stays:** if the wanted folder is missing and `HOME` isn't UTF-8, the program starts in `/`. Rust red takes the home folder from the user list. A missing `HOME` makes no difference, because red sets it at the start.
- **The review of those fixes** found a serious mistake in one of them. A half-typed command could run when its window closed, because the end of the input went out before the hangup. Now nothing goes into a terminal between the decision to stop it and its hangup. Also fixed: a script without `#!` keeps its name on macOS, quitting doesn't wait for a program that red may not signal, input that still waits when the shell ends first gets written, and the worker doesn't wake every second for programs that it let go. A program that red let go is collected the next time the worker has something to do, not at once as in Rust red. Nobody can see the difference except in a list of processes.
- **The same reviewer then checked those changes** (up to 1aeb561a) and found no serious mistake. With the real worker thread, a half-typed command ran in 0 of 80 closings while others were busy. One rare point is fixed: megabytes of waiting input could hold up the editor for 0.4 s. At the end red now writes at most 128 KB of it.
- **Two more differences that stay,** both only for programs that red may not signal, such as `sudo`. Red tries only once to end one, right after the hangup, so a program that gives up its special rights within the next half second isn't killed, but still loses its terminal. And quitting can take 0.1 s longer.
- **Not tested, because it needs a program that runs as root:** everything about refused signals. The tests imitate it.
- **Next:** a run on Linux in the CI, through Port core. Until then nothing of area C has run there. It needs glibc 2.34, like Rust red's packages.

| Area | State |
|---|---|
| A, library | done, except Linux |
| B, colors, keys, input queue | done: `red/terminal/{sgr,input,terminal}.blood`, `red/emulator/keys.blood` (reviewed by Ada, no difference) |
| C, programs | done on macOS, second review running. Nothing has run on Linux yet |
| H, what may run | done: `red/terminal/approval/`. The part that talks to Codex waits for the pin |
| D to G, I, J | wait for the pin |

**Taken early,** newer than the pin 881ac1915:

- **73ff1788a (#631), "refuse a line as soon as a Codex rule forbids one of its commands":** all of it, `src/codex/terminal.rs` and its tests, in `red/terminal/approval/rules.blood` and `rules_tests.blood`. The user's decision of 2026-12-25. No recording changed: `approvals.jsonl` hands each answer of the rules to red's decision, and that code is the same before and after. When the pin moves past this commit, nothing is left to do for it.

**Differences from Rust red that stay:**

- **No `HOME`: no difference in the finished red.** `red/program.blood` fills it in from the system's user list before anything else runs (`red/assets/home.c`). Only a test that calls `red/terminal/approval/` directly sees commands as not checked. This session had reported it as a difference on 2026-12-25, which was wrong.
- **A project folder, or Codex's own, whose path isn't UTF-8** (on Linux only, macOS doesn't allow it): the port counts every command there as not checked, even without any rules, because Blood's functions for listing a folder take text. Rust red reads the folder. Reported on 2026-12-25, after the decision about `HOME`.

**Reaching the session that gave the job:** it reads the last message in this session's tab. Messages to it get held and expire, so end with what's needed.

**Done:**

- The list of what red uses from Ghostty's C library
- The recordings in `red/terminal/fixtures/`, made and compared by `tools/recorder/record-terminals [check] [DOWNLOADS]` from the pin, red 881ac191
- Area A except the CI: `pkg/ghostty` with tests and `check-memory`. It's in the workspace, so after a merge a `blood test` of everything needs `pkg/ghostty/lib`, on every machine and in the CI. That's why it waits for the pin
- Two trials, `probes/ghosttyprobe` and `probes/ptyprobe`. `probes/ghosttyprobe/run.sh [DOWNLOADS]` runs both on macOS arm64. With `--rust` it also makes `expected.txt` again, for which Cargo needs `ghostty-vt` 0.9.0 in its cache

**Not tried:** Linux. `fetch-library` has the build with Zig 0.17.1, copied from red's crate, but it has only run with a stand-in for `zig`.

**Files I'm changing:** `TERMINALS.md`, `STATUS-terminals.md`, `probes/ghosttyprobe/`, `probes/ptyprobe/`, `.github/workflows/terminal-library.yml`. `pkg/ghostty/`, `red/terminal/`, `red/emulator/`, `tools/recorder/terminals/`, `tools/recorder/record-terminals`. All of them are new, and nobody else has them.

**Good to know:**

- **For area D:** `sent_for` in `red/emulator/keys_tests.blood` has the order that `send_key` needs. If Ghostty can't tell the Kitty flags, Rust red still encodes the key.
- **`red.terminal` needs no library, `red.emulator` does.** So workers in the jail can test the first, and `red` depends on the second only after the beta.
- `blood test` needs a target, such as `blood test pkg/ghostty`. Without one it builds the whole workspace and needs more than 4 GB.
- Downloaded so far: the release's macOS file (16 MB), and its two source archives, only to check the script. All three sums are right. The Codex jail runs macOS on arm64 too, so the same file works there.
- This Mac has Zig 0.15.2 from Homebrew since August. It's the wrong version, and nothing here uses it.
- Rust red's own terminal files last changed with #599 (Flare) and #603.
