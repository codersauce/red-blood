# Red's terminals in Blood: what they need, and the plan

Written 2026-12-25 by Port terminals, before the pin. Read from Rust red `1fee481a7` (`origin/main`). Rows W26, W36 and W37 of `CATCHUP.md`. **Approved on 2026-12-25,** see section 6 for the answers and for what may happen before the pin.

## What the trials showed

`probes/ghosttyprobe/run.sh` runs both on macOS arm64. The library and the system calls work for us there. **Linux hasn't been tried.** It needs Zig, which only the CI may have.

| Question | Answer |
|---|---|
| Can Blood call the library? | Yes. The same steps through Blood and through red's own Rust crate print the same 220 lines: cells, colors, wide and combined characters, cursor, wrapped rows, scrolling, resizing, the text with its colors, answers to a program's questions, keys, mouse, paste, errors |
| Does anything leak? | `leaks` found 0 after 2,000 terminals were opened, drawn and freed |
| Is it fast enough? | Reading a full screen of 200x50 cells took 0.09 to 0.43 ms, and the library took in 137 to 636 MB/s. This Mac was busy, so these are rough, and there's no comparison with Rust red yet |
| Can Blood start a shell in a terminal of its own? | Yes, with `posix_spawn` and no C code: own session, controlling terminal, size, the group in front, Ctrl-C, exit code. Ten runs at once all printed the same |
| Can a worker wait for it with Blood's poller? | Yes, for output and for the end. Writing to a program that never reads fails at once instead of waiting |

Three things to remember from them:

- **Reset the signals.** A program inherits which signals red ignores. If red was started in the background, Ctrl-C did nothing in its terminals. `portable-pty` resets six signals, so the port has to as well.
- **Turn off the palette in the text with colors.** The library puts all 256 colors in front unless told otherwise. The Rust crate always tells it.
- **Ctrl-C right after a program starts can get lost,** in the shell itself. Tests have to wait until the program says it's ready.

## 1. What red uses from the C library

Only `session.rs` and `keys.rs` touch Ghostty, with about 60 functions. Results are numbers: 0 is fine, -1 out of memory, -2 invalid value, -3 not enough room (and how much is needed), -4 no value.

| Group | Functions (`ghostty_…`) | Who owns it, who frees it |
|---|---|---|
| Terminal | `terminal_new`, `_free`, `_vt_write`, `_resize`, `_scroll_viewport`, `_get`, `_set`, `_grid_ref`, `_grid_ref_track` | We own it. `_vt_write` can't fail. The title from `_get` is only borrowed until the next write, so we copy it |
| A place in the text | `grid_ref_row`, `_cell`, `_graphemes`, `row_get`, `cell_get` | Borrowed, and only valid until the terminal changes. Never kept |
| A place that moves along | `tracked_grid_ref_snapshot`, `_point`, `_free` | We own it. It may outlive the terminal and then has no value |
| Drawing | `render_state_new`, `_free`, `_update`, `_clean`, `_get`, and the same for `row_iterator` and `row_cells` | We own three handles for each terminal and use them again for every frame |
| Text with colors | `formatter_terminal_new`, `_free`, `_set`, `_format_buf` | We own it. It reads the terminal, so it goes first. We bring the buffer, so there's no memory from C to free |
| Keys | `key_encoder_*` (5), `key_event_*` (8) | We own both. The event borrows its text, so the text has to live until `_encode` |
| Mouse, focus, paste | `mouse_encoder_*` (5), `mouse_event_*` (7), `focus_encode`, `paste_encode` | We own encoder and event. `paste_encode` changes its input, so it gets a copy |

**Structs:** none of Ghostty's cross over to Blood. The trial declared twelve of them in Blood and compared their sizes. `pkg/ghostty` fills them in about 500 lines of C instead, and only numbers and bytes cross over. So the C compiler checks each field against Ghostty's headers.

**Callbacks:** nine, all during `vt_write` or `resize` and on the same thread: answers to the program, title, progress, "hold the picture", clipboard, version, size, light or dark, and device attributes. They may not write to the same terminal, and their data is gone afterwards.

- **C never calls into Blood.** A small C file of our own puts what happened into a list, and Blood takes it out after each write. Red's Rust crate does the same. So no Blood code can stop in the middle of a C call.

**Ownership in Blood:** a single `linear struct Terminal`, so the compiler finds a forgotten or a second free. Behind it is one C struct with all handles, which is what `Engine` holds in Rust red. The table's last column is what that C code has to follow. A terminal stays on the editor's thread.

**Instead of the other Rust packages:** `portable-pty` becomes our own code on `posix_spawn` and a few system calls (`posix_openpt`, `tcgetpgrp`, `tcgetattr`, `killpg`, and `proc_pidinfo` or `/proc`). Blood's own `pty` package can't tell which program is in front. `fragile` isn't needed. The one use of `shlex` is a short function. **No new dependency.**

## 2. Areas and sizes

About 9,500 lines of Rust in files of their own, 1,800 in other files (with some tests in them), and 4,800 in test files. That's more than the 11,000 we expected, mostly because of `agent_watch.rs` and the tests.

| | Area | Rust | Its test files | Needs | Who |
|---|---|---|---|---|---|
| A | **Library:** `pkg/ghostty` with the C file, the fetch script, CI | new | the trial | – | Port terminals |
| B | **Colors, keys, input queue:** `sgr.rs`, `keys.rs`, `input.rs`, `mod.rs` | 755 | in the files | signatures | Astra |
| C | **Starting and ending programs:** the process half of `session.rs` | ~700 | 870, with D | signatures | Ada |
| D | **The screen:** the other half of `session.rs` | ~950 | see C | A, B | Ada |
| E | **The user's windows:** `terminal_windows.rs`, `window.rs`, `:qa`, saved sessions | 1,887 | 833 | D, C for real programs | Astra, Ada for closing and quitting |
| F | **Watching the agent's commands:** `agent_watch.rs`, `watch_effects.rs` | 1,453 | 577 | D | Astra |
| G | **The agent's terminals:** `agent_terminals.rs`, `terminal_control.rs`, `agent_tools/terminal.rs` | 2,186 | 1,216 | D, E's windows, F | Astra |
| H | **Codex and Claude Code:** `codex/terminal.rs`, `claude/terminal.rs` and their hooks | 675 | 604 | signatures | Ada, because it decides what may run |
| I | **Terminals shared with the agent,** with W36 | 938 | 664 | C, E, G | Ada |
| J | **The end:** `--self-check` and licences (W37), whole-program checks, speed | 150 | – | all | Port terminals |

**Where the code goes.** `red/terminal` needs no library: types, colors, the input queue, the programs (C) and what may run (H, in `approval/`). `red/emulator` needs `pkg/ghostty`: keys and the screen (D). `red` depends on neither before the beta.

**A program starts a moment later than in Rust red,** where the editor waits for it. Here the worker starts it, so a slow disk can't freeze the editor. The window can open at once and collect what's typed. If the program can't start, E closes the window again and shows the same message.

**Programs that end at once keep their output.** On macOS, a trial by Ada lost all of it, 50 times of 50, but there the terminal didn't really control the program. Now that it does, macOS itself holds the program until its output is read, and 4,000 runs lost nothing even without help from red. The worker still keeps the program's side open until everything is read. That costs little, and it covers the case where macOS lets go early.

**H in two parts.** What decides is pure, and is done now. What talks to Codex and Claude Code (`Gate.call`, `start`, `control`, `output`, `ended`) belongs into `red/providers`, so it waits for the pin.

**Order:**

1. **Before any area:** the trial on Linux (question 1). It's the biggest unknown.
2. **Recordings,** and all signatures in one step by Ada, reviewed line by line.
3. **Side by side:** A, B, C and H. They share no files.
4. **D.** Everything visible waits for it.
5. **Side by side:** E and F, in jobs of up to 450 lines.
6. **G, then I.**
7. **J.**

E, G and I touch files that other sessions use: `run_loop`, `actions/windows`, `rendering/frame`, the session snapshot and the agent's service. I take those edits myself, in small commits, and list the files in `STATUS-terminals.md` first. Flare needs E and G.

**The beta stays free of it.** `red` only starts to depend on `pkg/ghostty` after the beta. Until then nobody else has to fetch the library, and `Later.Terminals` stays in the list.

## 3. Which checks prove it

| Check | What it compares | State |
|---|---|---|
| **Screens** (new recorder part) | Bytes in, then rows, colors, cursor, title, answers, text with colors, and what each key sends. Fixed cases and random bytes, cut at random places. From Rust red | **done:** `red/terminal/fixtures/`, 438 cases, 46,800 key encodings, 1,500 colored texts. A wrong recording is noticed for each of the 25 kinds of answers |
| **What may run** (area H) | 4,098 command lines and 720 combinations of settings, rules and commands: split, checked, asked, refused, with the same words. From Rust red's own functions | **done:** `red/terminal/fixtures/approvals.jsonl` |
| **Translated tests** | The 4,800 lines of tests, before the code they check | to do |
| **Recorded sessions with terminals** (new inputs in the recorder) | The whole editor after every key: windows, focus, text, messages, titles | to build |
| `tools/compare-keys --terminals` | Random keys with terminals open, in both versions | new option |
| `tools/check-editor` | Real shells in the finished program: open, type, resize, freeze, quit, `:qa!`. No program is left behind, also after a crash or a hangup | new checks |
| `tools/check-sessions` | A program goes on while nobody is attached, and shows its current screen after coming back | new check |
| `tools/crash-red` | Terminals among the random keys. Afterwards no shell is left, and no terminal is in the saved session | new keys |
| Memory | Open and close 1,000 terminals, with and without programs: no leak, no open file left | like `pkg/lua/check-memory` |
| Speed | A program that prints a lot, typing in a shell, and typing in a file while another terminal prints, against Rust red on the second Mac | new scenarios |

The recordings of the pin come from a build of red without the option `terminal`, as decided. Terminals get their own files from a second build with it, so none of the existing ones change.

## 4. How terminals become repeatable

Real programs depend on the clock, the system and the shell's version. So most checks don't use any:

1. **No program, only its bytes.** Rust red can already show a program that runs elsewhere, for commands in Codex's sandbox. The recorder uses that for every terminal: `Output`, `Exits` and `Front` (which program is in front, in which folder) become inputs of a recording, in exactly these pieces. What red sends to the program is part of the result. The port plays the same. This covers D to G and most of I.
2. **A clock that only moves when the recording says so.** The recorder has one (`Wait`). The terminal code reads the time in about 40 places, and the agent's half already takes it as an argument. In the port, everything gets `now` as an argument. That settles the limits of 6, 15, 200 and 500 ms and 2 s, and the animations.
3. **A stand-in program for C.** It does one thing at a time when told to, through a pipe of its own, and says when it's done: print, read, change modes, start a child, ignore a hangup, end. Tests wait for its word, never for a time.
4. **Real shells only where the shell is the point:** `sh`, `bash`, `zsh` and `fish` with an empty home and a fixed prompt. These tests compare the end state and wait for a condition with a generous limit. A shell that's missing counts as skipped, and the test says so.

**A check has to be able to fail.** Rust red plays its own recordings again, twice in a row and on a busy machine. Each kind of recording also gets one that's wrong on purpose. The trial did that by itself: it found the 256 colors.

## 5. Risks

- **Linux is untested.** Same calls, but a closed terminal reports an error there instead of an end, and the library comes from another compiler.
- **Ending programs.** A mistake leaves shells running or ends the wrong one. C and closing in E get a second review by Ada, and the checks look at real processes.
- **Rights.** H and I decide what an agent may run and see. Their tests come first, and Ada reviews with only the Rust next to it.
- **Red moves on.** Flare already changed three of these files. I compare again when the pin is named.

## 6. Decided by the user on 2026-12-25

- **The plan is approved,** with Astra and Ada as in the table.
- **The trial may run once in the CI,** on Linux x86-64 with Zig 0.17.1, through Port core.
- **The CI also builds the library for Linux arm64** and keeps it as a file, from the same source archive and with the same pinned action. Only inside this private repository, as an artifact or in the CI's cache. No release, nothing public.
- **Next to each sum** stands the commit and the run that built the file, and whether a second build gave the same one.
- **Before the pin moves:** the trial on Linux, the recorder part "Screens", the signatures, and A, B, C and H up to the point where they'd touch files of others. The rest waits.
- **`red` depends on `pkg/ghostty` only after the beta,** even if it'd be convenient earlier.
- **Codex workers get the signatures and the recordings,** not the library.

**To look at early,** because such code usually goes wrong there:

Rust red's answers are recorded in `red/terminal/fixtures/programs.jsonl`, with real programs, and area C has to give the same ones:

1. **A resize while a program prints:** after 200 changes of size during 20,000 lines, the program knows the last size, and its exit code arrives. `screens.jsonl` also has a resize in the middle of a word, a color and a title.
2. **Closing a window whose program ignores the hangup:** it gets 500 ms, then red kills it. So it is with the program in front of a shell. What the user left in the background there, and what ignores the hangup, stays. What an agent's command left behind ends.
3. **Red itself crashes:** the system hangs up for red, so ordinary programs end. One that ignores the hangup stays, because nobody is left to kill it. The port does the same.

For the third point, **no other program may hold red's side of the terminal.** Otherwise the system sees no hangup, and even ordinary programs stay. So it's closed for every program that red starts, from the moment it's opened. Area C gets a test for that, with a language server started at the same time.

## 7. The Linux library

`.github/workflows/terminal-library.yml` builds it for x86-64 and arm64, twice each, and runs the trial on x86-64. The files, the licence and `built.txt` with the sums are in the run's artifact `libghostty-vt-1.0.1-linux` for 90 days. `pkg/ghostty/library.txt` has the run and the sums too, and the tests of the terminals (`terminal-tests.yml`) take the file from there.

| Processor | SHA-256 of `libghostty-vt.a` | Commit and run | Same in a second build |
|---|---|---|---|
| x86-64 | `560ca5d55385f098324bd85cef8f4d248568ca58744fc046709d1977e24914ec` | 90867188, [run 51899358152](https://github.com/codersauce/red-blood/actions/runs/51899358152), 2026-12-26 | no |
| arm64 | `f9658d5256e2885e616ac716d27fa57f5a1117a2cca7bc63c36052e919a19dea` | the same | no |

Building twice gives different files, although the folder, the sources and Zig are the same. I don't know why yet. So the sources stay pinned by their SHA-256, and these sums only say which finished file the tests ran with.

On x86-64 all 220 lines of the trial are the same as with red's own crate. A frame of 200x50 takes 99 µs, and writing goes at 603 MB/s. Nobody has run the arm64 file yet.

**When the file has expired** (on 2027-03-26): push the branch `terminals-library`, which runs the workflow again and also the trial. Its sums will be new, so put them and the run's number into the table and into `library.txt`.
