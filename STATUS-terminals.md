# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`, worktree `/Users/fcoury/code/red-port.terminals`. Last updated 2026-12-26. The plan and the list of C functions are in `TERMINALS.md`.

**Now:** the windows (area E) and the agent's commands in Follow (area F) are written and reviewed, together on branch `terminals`. `main` with PR 37 to 39 is merged in: `:qa` and saved layouts are `main`'s, with only the terminals' parts added. The pull request goes through Port core, and into `main` only when the user has the beta. Nothing is connected in the finished `red` yet

- **Tests:** all 128 editor tests of the terminals and of what the merge touched pass (2026-12-26), on this Mac with `blood test --release` in 20 GB. Files with the same stand-ins go into one run, with one small file from another folder; otherwise at most 7 tests in a run (`.jobs/run-here.py`). `red/editor/agent`, `agent/lsp` and `inline` need the CI.
- **`red/terminal_recordings` with `--release`:** 308 s and 21 GB, built anew (`.jobs/fresh.sh`). The CI stops a package after 300 s, so Port syntax and Port core decide how it runs there.
- **The editor doesn't need Ghostty's library:** 9 window tests pass in a checkout without it.
- **The PR (2026-12-26):** `main` with PR 38 and 39 is merged in. At 0e09906c, the recordings give the same numbers as before, 156 tests pass (all 62 of the windows, all 28 of `red/editor/detached`, 66 of what the merge touched), and `check-loops` finds nothing on all three platforms. After that only the text for a red without terminals changed, with its test. Port core tries the finished red and opens the PR.
- **Asked the user on 2026-12-26:** may `a_dialog_over_a_terminal` go into `red/fixtures/later.tsv` until Flare is in? It's in question 8 of `QUESTIONS.md`, together with Flare's ten. Without a yes the CI fails on it.
- **For the pull request:** when the terminals are switched on in `main`, every row with the step `terminals` has to go from `red/fixtures/later.tsv`. They only say that the palette shows fewer commands without them. There are 15 on 2026-12-26, and nine more come with `flare`.
- **On the second Mac** (looked at on 2026-12-26, 09:50) this session has no folder of its own outside the shared checkouts. No longer needed: `~/port/big/.jobs/parts.sh` (5 KB). Can go, and comes back by itself: `~/port/big/pkg/ghostty/lib` (27 MB, Port agents' runs use it too) and `~/port/big/.rust/terminals` (42 MB, Ghostty's download for the recorder, not made by a run of this session). The space went into the shared `~/port/big/.blood/store-main` (71 GB), to which this session's test runs added a part that can't be told apart.
- **To write when `agent-runs` is in:** a test that output of a command opened from Follow wakes red (`Session.has_news`). Port agents' fix covers it, but no test does.

- **What the recordings can't show:** they call each round of the terminals themselves. So they didn't notice that red would have slept with output left to show. `Session.next_pump` and `terminals_deadline` wake it now, tested in `service_tests.blood` and `session_tests.blood`.
- **Open, in Port agents' files:** `agent/context.blood` and `inline/target.blood` give the agent text from frozen or finished terminals. Rust red leaves it out (`editor.rs` 8112, 8175, 8380). It has to be fixed before the windows get connected.
- **Connect the windows only after `agent-runs` is in.** Two places with `todo.port` can be reached as soon as a window exists that was opened from a command in Follow: `mouse.blood:83` (a click in its title row) and `toggle.blood:43` (going to the next terminal). They'd crash red, and `agent-runs` fills them. Until then nobody can reach any of the 15 places, because no terminal opens. Found by Port core.
- **For connecting them, after the beta:** `Host` gets Ghostty's runtime, `Pty`, `LaunchSystem` and `ProcessInfo` (as on `self-check-terminals`), and the worker of `red/terminal/programs/driver.blood` has to start with red and end at quit, where Rust red calls `end_programs()` last. That needs a test with a real shell, and the main loop a comparison with Rust red in a real terminal.
- **How the windows get checked:** Rust red plays whole sessions with stand-in programs, and the port has to do the same step by step: `red/fixtures/terminal_windows.jsonl`, 145 recordings with 6,543 steps. `tools/recorder/record-terminal-windows` makes them, in about 3 minutes with less than 8 GB.
- **Playing them quickly:** `blood build red.terminal_recordings.play --dev -o .jobs/play-terminals` (up to 20 GB, 1 to 3 minutes), then `.jobs/play-terminals [PART OF A NAME]` (14 seconds). `blood test red/terminal_recordings` needs more than 20 GB, so it runs on the second Mac.
- **The one that fails:** `a_dialog_over_a_terminal` counts 122 commands in the palette, and the port has 121 until Flare's `editor.guide` is in.
- **The recorder was wrong once:** it left out that the last terminal is gone. 28 recordings failed only because of that. Recorded again on 2026-12-26, with nothing else changed.
- **W37, the self-check:** done by Port plugins on `self-check-terminals` (7b4567b6). It makes `red` depend on `pkg/ghostty`, so it comes in with the connection of the windows, not before the beta.
- **Area F, from Ada:** `red/editor/terminals/watch_{events,view,input}.blood`, over `red/terminal/watch/`. Opening, the wheel and jumping to errors wait for the next round of the terminals, where Rust red does them at once. That's still before the next frame, except inside a macro. The commands red runs for an agent are left for area G, with `todo.port`.
- **Linux:** everything passes on x86-64 (run 51904747385, commit 58083a395): the library, all 87 tests of `red/terminal` twice, the 438 screens, the keys and real shells. Rust red's own recorder gives the same screens there as on macOS. Only 918 keys with Super held differ, because Ghostty sends no text for them on macOS, so `keys-linux.jsonl` is Rust red's own recording from that run. On arm64, only the library has been built.
- **Area D, the screen:** done, and reviewed by Ada. All 438 recorded cases give Rust red's 28,484 answers, and the 46,800 keys still do. Ada found that a program elsewhere has three separate ends (it exits, it says nothing more, nobody hears it), a session's first second counted from the wrong moment, and three smaller points. All are fixed, with tests in `session_tests.blood`.
- **Differences of area D that stay:** `red/emulator/screens.blood` reads eight properties of a screen together, and a drawing that fails halfway drops the whole frame. Both only matter if Ghostty fails on a valid terminal. And `remote_output` accepts a 65th piece although `has_room()` says no, so its caller has to ask first.
- **Codex jobs:** three at once, each with `BLOOD_JOBS=2 nice -n 10` (Port core, 2026-12-26). Runs above 10 GB need a word with Port core.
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
| C, programs | done and reviewed, on macOS and Linux |
| D, the screen | done and reviewed, on macOS and Linux |
| E, the windows | done and reviewed, 144 of 145 recordings |
| F, the agent's commands in Follow | done and reviewed |
| G, the agent's terminals | Port agents, on top of E and F |
| H, what may run | done: `red/terminal/approval/`. The part that talks to Codex is open |
| I, terminals shared with the agent (W36) | Port syntax has started with `shared_terminals.rs` |
| J, the end | the self-check (W37) is done on `self-check-terminals`. Connecting the windows in `red`, and with them its merge, waits for the beta |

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
