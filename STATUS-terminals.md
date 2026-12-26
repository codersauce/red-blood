# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`, worktree `/Users/fcoury/code/red-port.terminals`. Last updated 2026-12-26. The plan and the list of C functions are in `TERMINALS.md`.

**Now:** the user said on 2026-12-26 not to wait for the pin in `main`, but to build the next areas on top of it (`pin-ready`, 1267b5b8). Work happens on `terminals-try`, which is ahead of `terminals`.

- **Linux:** the library builds for both processors and answers like red's own crate (run 51899358152, section 7 of `TERMINALS.md`). Building twice gives different files, so only the sources are pinned. The trial of a shell hung there, but not because of the terminals: `sh` is dash on Linux, and an interactive dash goes back to its prompt after Ctrl-C. The trial is gone, and `terminal-tests.yml` runs the real tests instead. Port core pushes `terminals-linux` for that.
- **Area D, the screen:** done on macOS. All 438 recorded cases give Rust red's 28,484 answers, and the 46,800 keys still do. Nobody else has reviewed it yet, and Rust red's own `session_tests.rs` isn't translated yet.
- **Area E, the windows:** started in `red/terminal/windows/`. Names, prefix keys and where a new terminal goes match 4,788 recorded answers of Rust red. Next come the inputs for whole-editor recordings, then the parts in `red/editor`.
- **Codex jobs wait** until Port core says that this Mac is free again. A film is being made on it, so all sessions together may use 8 cores: ask Port core before big runs, and use `BLOOD_JOBS=2` and `nice -n 10`.
- **Area C:** done on macOS and read against `session.rs` by this session. The second review by Ada was stopped by OpenAI's security filter, after it had shown five differences with small tests. As the project does it, the job isn't sent again in other words. A separate Claude that doesn't know the authors' reasoning reviewed commit b7ab205e instead. It found three of the five again, and more:
  - On macOS, a stubborn program in a pipeline often survived its closed terminal, because the pipeline's first program had ended but wasn't collected yet.
  - A closing window dropped what was typed but not yet written.
  - A terminal whose program red may not end, such as `sudo`, stayed open until red quit.
  - The message for a shell that isn't executable lacked the system's reason.

  All of it is fixed, with tests in `trouble_tests.blood` and `stopping_tests.blood`.
- **A difference that stays:** if the wanted folder is missing and `HOME` isn't UTF-8, the program starts in `/`. Rust red takes the home folder from the user list. A missing `HOME` makes no difference, because red sets it at the start.
- **The review of those fixes** found a serious mistake in one of them. A half-typed command could run when its window closed, because the end of the input went out before the hangup. Now nothing goes into a terminal between the decision to stop it and its hangup. Also fixed: a script without `#!` keeps its name on macOS, quitting doesn't wait for a program that red may not signal, input that still waits when the shell ends first gets written, and the worker doesn't wake every second for programs that it let go. A program that red let go is collected the next time the worker has something to do, not at once as in Rust red. Nobody can see the difference except in a list of processes.
- **The same reviewer then checked those changes** (up to 1aeb561a) and found no serious mistake. With the real worker thread, a half-typed command ran in 0 of 80 closings while others were busy. One rare point is fixed: megabytes of waiting input could hold up the editor for 0.4 s. At the end red now writes at most 128 KB of it.
- **A third reviewer looked at that limit** and found that it counted pieces, so 256 typed keys used it up. It counts bytes now, with a test. Another finding is a difference that stays, see below: what red writes right before it closes a terminal mostly gets lost.
- **Two more differences that stay,** both only for programs that red may not signal, such as `sudo`. Red tries only once to end one, right after the hangup, so a program that gives up its special rights within the next half second isn't killed, but still loses its terminal. And quitting can take 0.1 s longer.
- **Not tested, because it needs a program that runs as root:** everything about refused signals. The tests imitate it.
- **What waits for a program that red may not end,** such as `sudo`, mostly gets lost when its window closes, because the terminal closes 100 ms after the attempt and the system then drops what the program hasn't read. In Rust red such a program still gets all of it, as long as it prints nothing. Seen on macOS, 4 of 4 times.
- **One test may fail on a very busy computer:** "closing a window first hands over what was typed" failed once in 14 runs under heavy load, probably because `cat` was killed after 500 ms before it had read everything.

| Area | State |
|---|---|
| A, library | done |
| B, colors, keys, input queue | done: `red/terminal/{sgr,input,terminal}.blood`, `red/emulator/keys.blood` (reviewed by Ada, no difference) |
| C, programs | done on macOS and reviewed. On Linux not yet run |
| D, the screen | done on macOS, review and translated tests missing |
| E, the windows | started |
| H, what may run | done: `red/terminal/approval/`. The part that talks to Codex waits for the pin |
| F, G, I, J | not started |

**Taken early,** newer than the pin 881ac1915:

- **73ff1788a (#631), "refuse a line as soon as a Codex rule forbids one of its commands":** all of it, `src/codex/terminal.rs` and its tests, in `red/terminal/approval/rules.blood` and `rules_tests.blood`. The user's decision of 2026-12-25. No recording changed: `approvals.jsonl` hands each answer of the rules to red's decision, and that code is the same before and after. When the pin moves past this commit, nothing is left to do for it.

**Differences from Rust red that stay:**

- **No `HOME`: no difference in the finished red.** `red/program.blood` fills it in from the system's user list before anything else runs (`red/assets/home.c`). Only a test that calls `red/terminal/approval/` directly sees commands as not checked. This session had reported it as a difference on 2026-12-25, which was wrong.
- **A project folder, or Codex's own, whose path isn't UTF-8** (on Linux only, macOS doesn't allow it): the port counts every command there as not checked, even without any rules, because Blood's functions for listing a folder take text. Rust red reads the folder. Reported on 2026-12-25, after the decision about `HOME`.

**Reaching the session that gave the job:** it reads the last message in this session's tab. Messages to it get held and expire, so end with what's needed.

**Done:**

- The list of what red uses from Ghostty's C library
- The recordings in `red/terminal/fixtures/`, made and compared by `tools/recorder/record-terminals [check] [DOWNLOADS]` from the pin, red 881ac191
- Area A: `pkg/ghostty` with tests and `check-memory`. It's in the workspace, so after a merge a `blood test` of everything needs `pkg/ghostty/lib`, on every machine and in the CI
- The trial `probes/ghosttyprobe`. `run.sh [DOWNLOADS]` runs it. With `--rust` it also makes `expected.txt` again, for which Cargo needs `ghostty-vt` 0.9.0 in its cache

**Files I'm changing:** `TERMINALS.md`, `STATUS-terminals.md`, `probes/ghosttyprobe/`, `.github/workflows/terminal-library.yml`, `.github/workflows/terminal-tests.yml`. `pkg/ghostty/`, `red/terminal/`, `red/emulator/`, `tools/recorder/terminals/`, `tools/recorder/record-terminals`. All of them are new, and nobody else has them.

**Good to know:**

- **How the parts fit:** a `Session` in `red/terminal/session*.blood` only talks to two services. `Emulator` is Ghostty in `red/emulator`, `PlainEmulator` for tests without the library, or `NoEmulator` for a build without terminals. `TerminalPrograms` is the worker of area C (`LivePrograms`) or `NoPrograms`.
- **`red.terminal` needs no library, `red.emulator` does.** So workers in the jail can test the first, and `red` depends on the second only after the beta.
- `blood test` needs a target, such as `blood test pkg/ghostty`. Without one it builds the whole workspace and needs more than 4 GB.
- Downloaded so far: the release's macOS file (16 MB), and its two source archives, only to check the script. All three sums are right. The Codex jail runs macOS on arm64 too, so the same file works there.
- This Mac has Zig 0.15.2 from Homebrew since August. It's the wrong version, and nothing here uses it.
- Rust red's own terminal files last changed with #599 (Flare) and #603.
