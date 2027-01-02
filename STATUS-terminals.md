# Where the terminals stand

For a session that starts fresh. Session Port terminals, branch `terminals`. Last updated 2027-01-02. The plan and the list of C functions are in `TERMINALS.md`.

## Helix mode: what the review left open

From the review of `with-helix` against Rust red (881ac1915) on 2026-12-31. The repairs are in `helix-repairs`, one commit each. Nothing below is known to lose text or to end red. Line numbers are from a6a37622.

**Next:** new random keys with `compare-keys --helix`. The repair of 8 is on the branch `helix-changed-files`, all others are on `helix-repairs`.

**Where Helix mode has another default or path than Vim mode,** compared with Rust red (624916cf) on 2027-01-02. Different and repaired:

- **Defaults:** `wrap` and `scrolloff`, if the config doesn't set them (`helix-view-defaults`).
- **Windows at the cursor,** such as hover help and diagnostics, used the column that only Vim mode remembers (`helix-cursor-places`, like the rest of this list). So did the column that a plugin asks for.
- **The guide** was told Vim's keys, its undo didn't bring Helix selections back, and it ended typing the Vim way. After an edit of the guide in the middle of an insertion and the guide's undo, the next `u` then ended red (a failed assertion in `edit/replace_range.blood`, seen in the test without the repair).

The same: the cursor's shape, key hints, prompts and their completion, the command palette, pickers, the mouse, windows, Markdown, suggestions, signature help, snippets and undo. Some of that is only read, not played. Neither program can change the mode while it runs, and the settings have no entry for it.

**`tools/compare-starts RUST PORT`** starts both finished programs with an empty home and only the line for the mode, and compares the screens, the cursor's place and shape, and the saved text. 14 scenes, all the same at 9f7f83b6. With a program from before the repair of the defaults, "helix, moves" differs from the first screen on.

**Measured:**

1. Every key gets slower with the size of the file. With 20 MB, `l` takes 4.2 ms (Rust red 0.5) and `j` 3.8 ms (0.7). Typing is faster than in Rust red, 3.8 against 9.2 ms. With 1 MB all of them stay under 3 ms. **Repaired for moves, not yet measured in the finished program:** each key copied the whole text twice. Now it only gets copied when typing starts, and when something keeps it. In a test without a screen, `l` in 20 MB went from 0.7 to 0.01 ms.

**Only read, not tried, with another result than Rust red:**

2. `j` and `k` in rendered Markdown count the rows of the file, not of the screen (`felix/visual.blood` 23). The one case tried was the same in both.
3. The preview of a completion draws Markdown tables as plain text, and only in the active window (`felix/render.blood` 120).
4. `gf` stops at combining letters (`felix/navigation_targets.blood` 302).
5. The patterns `a)|(b`, `(?x)foo # note` and `\0`.
6. `Ctrl-a` on `0x+ff`.
7. A paste or replacement above 64 MiB is refused (`pkg/felix_core/command_context.blood` 5 and 191).
8. **Repaired:** `Space g` a second time waited for the scan before, up to 30 s in a slow repository, and of more than four waiting ones the newest got lost. Now only the last one counts, and Git stops for the others.
9. A completion list that's open and filtered, and then a second request: Rust red keeps the first request's place in the text, the port takes the new one. That only matters for an answer without a range of its own.

**Only read, slow in extreme cases:**

10. `:sort` and edits with very many selections take quadratic time (`command_typed.blood` 51, `command_surround.blood` 92, `felix_core.blood` 282). `:sort -i` with 20,000 selections finished in the finished program, with the same result.
11. So do `mm`, `mim`, `mam`, `mdm` and `mrm` with very many cursors (`felix/visual.blood` 123), and the dot with a huge count builds all its steps in memory first (`repeat.blood` 92).
12. **Repaired:** the prompt for shell commands read all folders of PATH for each key. Now it does so once per start, as in Rust red. Links that lead nowhere or to a folder count as programs there, so now they do here too.
13. In Vim mode, two windows on the same text compute their colors twice (`rendering/colors.blood` 59), and the Helix keys are parsed at every start.

**The same as in Rust red:** what's yanked in Helix mode is gone after `--resume`. Tried on 2026-12-31 with `y`, `d`, `c`, a named register and several selections: the session's `registers` stay empty. Yanks from Vim mode are kept. `:+5` goes to line 5 and `gf` finds a name next to a file that was opened without a folder, both only read, with a small test of the library calls.

**New random keys in Helix mode,** wider than `compare-keys --helix`: short and odd texts, many selections, macros, more keys while typing. Played on 2027-01-01 with 7715a2c7, in pieces:

- **360 sequences, about 28,000 keys:** the text was the same after every key. Three differ by one row of scrolling (1021, 1037, 1105), with the cause of 81 below. One differs in the cursor's place on a last line that is only a carriage return (1099), because that's a letter in the port and ends a line in Rust red (improvement 32).
- **Rust red couldn't play two of them in time.** 1137 puts up to 81,000 selections, and the port plays it, with at most 0.13 s for a key. 1036 repeats a macro ten times that pastes three copies of the text at every selection. Rust red wasn't through after 2 minutes, and the port was stopped at a limit of 10 GB, so this one isn't compared.

**More of them on 2027-01-02,** with the repair for typing without an undo step (c4fb550b and 9bbe2f81): plain 3000 to 3299 and auto 1000 to 1249, 549 sequences that Rust red could play. 544 are the same. Without the repair, the same five differ at the same keys:

- **3152, 1092, 1143 and 1132:** the cursor is one column further right on a line that ends with a lone carriage return, as in 1099.
- **1018, stays:** one row of scrolling in its shortest form (`%so*<Enter>f"10o<Esc>CA<Esc>r2` in a window of 40 columns and 20 rows, with `scrolloff` 5). The cause is the second step of 81 below: after an edit in Helix mode, Rust red only draws the windows (`felix.rs` 2058 to 2060), and the port also brings back the margin of `scrolloff` (`check_bounds`). Only read, not tried with a changed program.

- **3166, which Rust red can't play in time:** both finished programs get through and end with the same text. Rust red's slowest key is a `q` that repeats a macro ten times, with 284 s, and the port needs 3 s for it. The port's slowest was a `C` with 124 s, which is 5 s since 227f1bd2 (Rust red: 3 s). `BUGS.md` has the cause.

**And once more with the new sorts** (9ba79603): plain 4000 to 4299 and auto 2000 to 2249, 548 sequences that Rust red could play. 545 are the same, and with the old sorts the same three differ at the same keys:

- **4055 and 2242:** the lone carriage return again.
- **2173, stays:** one row of scrolling, in its shortest form `210o<C-d>` in a window of 60 columns and 14 rows, with `scrolloff` 99. The same cause as 1018: the cursor is on the second line, the margin is 6, so the port goes back to the first line.
- **4168 and 4171** weren't recorded, but the finished programs end with the same text and need at most 0.5 s for a key.

**Typing without an undo step:** `resume_felix_insertion` in `insert_keys/stop.blood` opens one whenever Helix's session still types and something else has ended the typing. In Rust red, that text is missing in the undo history. An action that starts typing the Vim way while Helix's session is in Normal leaves its step open, as in Rust red, and the next edit joins it.

**Crashes in Helix mode:** `tools/crash-red --helix` (branch `crash-helix`, 1453d283) ends red at a random place while it edits two files, with many selections, shell commands and steps through the history, and then compares what `--resume` brings back. With the finished program of 8add11ce, all 200 random runs passed on 2027-01-01. With a port that saves one action too late, 11 of 24 runs noticed it. In 4 of the 200, `--resume` was killed too: red then shows its last snapshot and says that later edits are missing. Not covered: big files, two reds on one file, and a crash of the whole computer.

**Random runs with split windows** (17 seeds of Port speed, and 1080 and 3030 of `compare-keys --helix`), looked at on 2026-12-31. The text is the same after every key in all 19. What differed:

- **1105, 1142, 1252, 1255, 215 and 256, repaired:** after an edit that changes nothing, such as `<` on a line without indentation, Rust red still moves the other windows of the file into their bounds. The port left them alone.
- **149, 176, 200 and 1020 depend on the clock,** not on the port. After `r` over a large part of the file, the other window's cursor follows a comparison of the old and new text, which both programs stop after 250 ms. With the limit used up, 149 and 176 are the same as in Rust red's recording. 1020 was never different here. In 200, three steps remain, with the same cause as the next point.
- **81, 183, 1236, 1264 and 3030, open:** one or a few rows of scrolling. If the last line doesn't fit into the window, one step scrolls until its end shows, and another scrolls back for `scrolloff`. They undo each other, so the last one wins. After a key in Helix mode, that's the first of them in Rust red (`felix.rs` 2055 to 2085) and the second in the port, which also settles the view before every frame. A repair would have to change that for all modes.
- **1080, stays:** a slip in Rust red. If the window starts inside a wrapped line that has a tab in its hidden rows, a click behind the end of the line's last row puts the cursor on the last letter. Everywhere else, and always in the port, it goes behind it. So a letter typed with `i` lands one place further left in Rust red. The changes of columns of the hidden rows stay in the list for the first visible one (`display_layout.rs` 1228 to 1246). Tried with one line of 306 letters in a window of one row, 57 columns wide: with a tab in the second row, Rust red makes `enXd` out of `end`, without it `endX`. The port always gives `endX`.
- **249 and 1048, open:** the color of a `}` and of another word in a Bash file. The cause isn't known.
- **213:** only slow in the player.

## Flare and the terminals

**`flare-terminals`** (2026-12-27) switches Flare on. The user said yes that day, see `QUESTIONS.md`. It goes into the bundle for the ninth package.

- **In it:** the switch (07165240), the palette's new recording (450b59ee), red's #632 and #643 for Flare, and two repairs that the try found. What was decided is in `BEFORE-FLARE.md` at 841760e2. Its differences from Rust red are in `PLAN.md` now, "From phase 10, Flare".
- **The palette:** `RED_ONLY=palette RED_QUICK=1 tools/recorder/record-parts` takes 20 seconds. In each of the 16 rows only Flare is new.
- **Before the switch, a complete round passed** on 31075883: `check-editor` 59 of 59, all 258 sessions with terminals, `compare-terminals`, and `check-flare` 12 of 12 with both kinds of model.
- **After the switch, with `next-bundle` e34ec8bc merged,** these pass at 496ea471: `blood check`, `blood lint` (only advice), 45 small tests about Flare, sharing and the terminals' keys, and `check-flare` 13 of 13 with both kinds of stand-in model. The new check `both_keys_in_a_terminal` presses Alt-g and Ctrl-w Enter in live and in frozen output. `check-editor`, `compare-terminals` and the recordings haven't run on it yet.
- **Next:** Port plugins runs the complete round on the bundle's final commit. The recording `prefix_shows_its_keys` and the scene `windows` in `compare-terminals` fail there because of the new line "Enter Take or return control". The user has the question about it (`QUESTIONS.md`). When the round leaves a gap, `tools/time-flare` runs again alone with 1, 10 and 60 MB and with four files, and the table in `PLAN.md` gets corrected if the times have changed.
- **Not tried yet:** the real Claude Code or Codex together with red's terminals, a limit of the account that's been reached, a lost connection, several questions at once with the real programs, and what those write into their own folders meanwhile.
- **Rust red's weak spot too:** a formatter that Flare starts holds up the editor for as long as it runs, at most 30 seconds. Read, not tried.

**`recording-player`** (2026-12-27) goes into `main` with Flare's pull request. An exported function in `red.editor` made nearly every test compile the whole editor, see "An `@export`" in `PORTING.md`. Now each of the two players has a package of its own.

- **Memory:** 17 of the editor's 25 test groups take 8.4 to 13.0 GB instead of 19.4 to 24.0 (second Mac, `--release`, 4 jobs). The other 8 contain files with `RecordingHost`. Port syntax puts those files together on `recordings-together`.
- **Building red** from an empty store takes 17.2 GB and 136 s, on `main` 25.8 GB and 188 s. The program is 83 KB smaller. 164 functions are gone, 111 are new, and in the pairs looked at, the caller grew by about what the missing function had. That fits other choices when inlining.
- **The same behavior** at 4d6c9fc5 and on `main` (71482a3d): all recordings (3,096 of 3,199 pass, of the plugins' 445 of 446, of the terminals' 144 of 144) and random keys give exactly the same output.
- **Random keys:** `tools/recorder/on-main tools/compare-keys --edit --runs 300`, and the same with `--more`, from seed 0. In `on-main`, it needs `setup`, `cargo build --example replay` in `.rust/red`, and the sources of `red-plain` in `.rust`. The differences, all on `main` too:
  - `--edit`, 7 of 298: seeds 53, 179, 185, 201 and 263 differ in the cursor or the view. At 173 and 251, Rust red ends the dot with an error.
  - `--more`, 10 of 289: at 2, 20, 37, 44, 84, 124 and 254, Rust red loses `q` or `@` (`BUGS.md`). 289 differs in the view after `gJ`. At 25, only the player has nowhere to save the layout.
  - 132 runs into the player's limit of five seconds, so its last 40 steps haven't been compared. It's a Rust file called `a.py`, and tree-sitter needs that long for it. Rust red takes 12.3 s for this seed (debug build), and 1.7 to 8.3 for eleven others with such a file.
- **Nothing in the usual checks builds the players any more,** only `blood check` reads them. Port syntax proposes a build of both.

**The terminals** are in `main` and can be opened since PR 46. What follows is from the work on `terminals-connect`.

- **`main` with the repairs for `--resume` and saving (7e2344f2) and `agents-try` are merged** (2026-12-27). Found on the way: after a save that waited for its formatter, red silently stayed open if a program ran in a terminal. Now it names the program. `quit_tests.blood` fails without that. `tools/check-editor` has the new `texts_beside_terminals`. **The complete round ran on 85e7c094** (2026-12-27), and Port core has the text for the pull request. It found no fault in the terminals.
- **What the round needs to be read right:** on a Mac without `--release`, red's own test files and `red/detach` take more than 24 GB (`main` too for the first), and three tests of `red/session` run out of time. With `--release` all pass. On arm64 Linux, 12 tests of `red/update` fail as known. `crash-red` fails at seed 80, where the port differs from Rust red without a crash too: checked with the same keys on this commit.
- **After it came only 72fc9ba5 and documents:** `pkg/ghostty/fetch-library` removes the debug information of the library for macOS, so that no path of the build folder gets into the program. Every checkout on a Mac that builds packages has to run `pkg/ghostty/fetch-library pkg/ghostty/lib` again.
- **In `main` since PR 46 (239211e3, 2026-12-27).** The paid run passed 1,550 of 1,550 on x86-64, with 21.3 GB at most.
- **The editor's largest test run, 24.0 GB on the second Mac** (`agent/lsp/replay_tests` with nine more files): two stand-in agents on different hosts share it, and I expected that to be the cause. Measured at 85e7c094 with a new store each: 22.6 GB without `annotations_tests`, 22.1 without `replay_tests`, and 22.9 for the eight agent files on `SaveTestHost` in one run. So each of the two costs 1.4 to 1.9 GB, like any heavy file, and `tools/test-parts` stays as it is. The old group wasn't measured again with a new store. Port syntax measured in a small program: Blood compiles a function again only if a stand-in that it needs itself differs. So `inline/provider_tests` (`FilesAtOnce`, `StartedIn`) and `agent_terminals/claude_tests` (`Env.Test`) don't fit with the other six.
- **It may only go into `main` after the user has the beta,** because `red` then depends on `pkg/ghostty`. That's the user's decision. The order is `agent-runs`, then this. If Flare is switched on by then, W34e in `CATCHUP.md` on `flare` has to be in before. Port catch-up does that part.
- **How it's connected:** `red/program_terminals.blood` opens the service for programs and Ghostty's screens, runs their worker beside the editor and ends every program once everything is saved. If the service can't open, red still runs, and opening a terminal says why.
- **Checked with the finished red** on the second Mac: `tools/check-editor` has `terminal` and `ends_terminals`, which pass in Rust red too, and `failed_terminals`. `tools/compare-terminals RUST PORT` plays 60 steps with real programs, and every cell is the same. `tools/check-loops` finds nothing on all three platforms.
- **Reviewed** by Port agents at 7a399715, by reading: nothing has to change. They're adding a check with an agent that uses a terminal, on a branch of their own.
- **For the notes of the version that brings the terminals:** a Codex conversation from a red without them never gets the agents' terminals, only a new one does. Rust red does the same.
- **Quitting waits for the worker without a limit.** Only a start that the system blocks could hold it up, such as a folder on a network drive that's gone. Everything is saved by then, and Ctrl-C ends red. Rust red would freeze right at that start.
- **At 47889fe6:** `tools/check-editor` 49 of 49, `compare-terminals` all 9 scenes the same, the recordings 4 of 4 (at 0663604f, with the same code).
- **Memory of the release build:** 26.4 GB from nothing, `main` 25.5. It was 33 GB for a while, because a second `provide` around the editor compiled the whole editor twice (`PORTING.md`). The number of jobs hardly matters.
- **A session with a terminal, opened by a red without terminals** (the package of 888d003b): tried on 2026-12-26 with six layouts, among them a focused terminal, one that fills the screen, and two files with unsaved text beside one. After `kill -9`, `--resume` in the older red, another edit, `kill -9` and `--resume` in the new one, all text was there and the files on disk were as before. The older red shows the session without the terminals, exactly as the new one does. The format hasn't changed.
- **The user has a build to try** since 2026-12-26, `~/red-blood-terminals`, from 47889fe6. Agents are switched off there.
- **Linux arm64** (Port syntax, 39175a23, in a container): the package builds with 16 GB and passes the self-check, `terminal`, `ends_terminals` and `agent_terminals`. Not tried there: the other 46 checks and other shells than `sh` and `bash`. x86-64 is open.
- **`check-loops`** at 83c5017c, with PR 43 in: nothing on all three platforms.
- **One paid CI run for the pull request** (the user, 2026-12-26). Before Port core opens it, the state with the repairs for `red --resume` and saving has to pass locally: all tests on the second Mac, with the finished program's checks, and in the Linux container `tools/linux/check packages` and the editor's runs with terminals. Start the container with `docker run --init`, or two tests in `trouble_tests.blood` fail for no reason.
- **Never push `terminals-linux` or `terminals-library` without the user's OK.** Each push starts a paid run.
- **On Linux arm64 at ef4f8206:** `red/terminal` 113 of 113, `red/emulator` 3, `red/terminal_check` 6, `pkg/ghostty` 10.
- **With PR 43 in, at cd052ecd:** the finished program (`connect-43` on the second Mac, 26.0 GB to build) passes `check-editor` 49 of 49, all 9 scenes of `compare-terminals` are the same, and the recordings pass 4 of 4 (16.9 GB).
- **Speed of `connect-43`** (Port speed, alone on the second Mac, medians, above 1.00 the terminals' branch is better):
  - Against `main` 0e4edb64: the seven plain starts 0.99 to 1.01, `quit` 1.06, scrolling 1.01, idle 0.95 in processor time. Two starts with a key right away and `type-rust` looked 5 to 8% slower at first. That was chance: with 15 rounds in both orders there's no difference, and the number of instructions is the same.
  - Against Rust red with terminals: open 2.01, print 20 MB 59.5, type beside a printing program 0.93 (0.91 to 0.97), scroll beside it 1.01 (0.70 to 1.05). Instructions while idle 0.61.
  - Slower than Rust red: typing beside a printing program, and idling with a terminal (0.69 in processor time).
  - red's own limits don't fit that Mac: Rust red breaks the same two. The port's time for each scroll event also includes drawing, Rust red's doesn't.
- **Still to do:** the try with real agents (`tasks/agents-terminals-try.md`).
- **The 15 rows with the step `terminals` in `later.tsv`** also need Flare, because the palette counts 122 commands with both. They've left the list on `flare`, so this branch doesn't touch them.
- **Speed** (Port speed, 5 rounds alone on the second Mac, Rust red to the port): opening 37 to 16 ms, printing 20 MB 11 to 0.2 s, typing 2.6 to 2.9 ms per key, scrolling 4.3 to 4.2 ms. No output gets lost: 200,000 lines arrive the same in both.
- **For after the beta:** one test of the agent takes 15.5 GB to build with the terminals and 11.7 without. About 2.5 GB came with opening, keys and output, not with the services.
- **An idea:** the port draws about 35% more pictures than Rust red while a program prints, exactly every 15 ms.
- **On the second Mac,** this session has `~/port/big/.blood/speed/{rust-terminal,connect,terminal-trial}`.

- **What the recordings can't show:** they call each round of the terminals themselves. So they didn't notice that red would have slept with output left to show. `Session.next_pump` and `terminals_deadline` wake it now, tested in `service_tests.blood` and `session_tests.blood`.
- **How the windows get checked:** Rust red plays whole sessions with stand-in programs, and the port has to do the same step by step: `red/fixtures/terminal_windows.jsonl`, 145 recordings with 6,543 steps. `tools/recorder/record-terminal-windows` makes them, in about 3 minutes with less than 8 GB.
- **Playing them quickly:** `blood build red.terminal_player.play --dev -o .jobs/play-terminals` (up to 20 GB, 1 to 3 minutes), then `.jobs/play-terminals [PART OF A NAME]` (14 seconds). `blood test red/terminal_recordings` needs more than 20 GB, so it runs on the second Mac.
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
| J, the end | on `terminals-connect`, with the self-check (W37). Waits for the beta |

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
