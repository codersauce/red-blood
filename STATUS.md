# Where the work stands

For a session that starts fresh. Last updated on 2027-01-01, in the evening. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## The finish line, and who does what

The user decided on 2026-12-25 how the port gets finished: first a beta without terminals and Flare, then both of them, then speed. `PLAN.md` has it under "The finish line". The areas:

| Area | Who | What |
|---|---|---|
| Merges, pin, beta | Port core | The merge queue, the new pin, and the beta |
| Terminals, after the beta | Port terminals | #587 and what followed (W26, W36, W37). The user said yes to Ghostty's library, see below |
| Flare, after the beta | Port catch-up, on `flare` | #599 (W34). Done and switched on with PR 50 |
| Finishing | Port agents, Port plugins and Port syntax | See "What the beta still needs" |

- **Port speed** finishes `speed-typing`, and then only runs the comparisons on the second Mac.
- **Codex workers write most of the terminals and Flare:** small tasks, each with a check, side by side.
- **The second Mac** (its name is in the local Git setting `port.secondmac`) gets all big runs: `check-editor`, `check-sessions`, `crash-red`, release builds and measurements. 
  - **Since the night of 2026-12-26 the first Mac takes big runs too,** because the user freed it. All sessions together stay under 80 GB of memory and 14 cores, with only one part above 40 GB at a time. While the user makes a film there it's 8 cores, and 12 since 03:00 on 2026-12-26, always with `nice`. The second Mac has 340 GB of disk again since that night, and one run may use 38 GB there. Ask Port core for a lane above 10 GB. No speed measurements there meanwhile.
  - **How:** push the branch with `tools/push BRANCH` (without a PR that starts no CI), then `ssh $(git config port.secondmac) port/run BRANCH COMMAND`. It queues. `--side` is for small runs beside a big one (up to 12 GB), `--alone` for measurements, and `--list` shows what runs. The limit is 90 minutes.
  - **Build and check in one command,** because all sessions share the checkout: `ssh $(git config port.secondmac) port/run BRANCH sh -c "'blood build red.main --release --lto thin -o .jobs/red && tools/limited --gb 26 --seconds 900 tools/check-editor .jobs/red'"`.
  - **Only `~/port` is ours there.** No logins, settings or installs without asking. Rust red and the recorder aren't there yet: `tools/recorder/setup` in a lane.
  - **Speed numbers** say which Mac they come from.
- **Terminals use `libghostty-vt` 1.0.1,** Ghostty's own C library. The user's conditions are in `QUESTIONS.md` under "Decided".
  - **What to pin:** the values are in `GHOSTTY.lock` of the crate `ghostty-vt-sys` 0.9.0 (`~/.cargo/registry/src/…/ghostty-vt-sys-0.9.0+ghostty-vt.1.0.1`). That's the xcframework for macOS, and for Linux the source archive and the one with its dependencies. The licence is `LICENSE-GHOSTTY` there.
- **For the beta's release: which Linux systems can run the port?** Red's releases need glibc 2.34. **A build on the CI's Ubuntu 24.04 needs glibc 2.38** (PR 33, 2026-12-26), so it wouldn't start on Ubuntu 22.04 or Debian 12, for example. Only one function asks for that, `fmod`. The rest is fine with 2.34. **`beta-packages` changes that:** `pkg/lua/old_glibc.c` calls the first `fmod`, and `:blood` no longer uses `hypotf` (2.35). Checked with a C program around Lua on Linux arm64: it needs 2.34, with the same results. Not checked yet: x86-64, and the port itself built on Linux. `needed-glibc` now fails above 2.34, so the CI run of the next PR shows it.
  - **The CI says it from now on:** `tools/linux/check` makes a release build, and `tools/linux/needed-glibc` prints the version and each function that needs more than 2.34. It fails above 2.34 since PR 35, whose build on x86-64 needs 2.34, as Rust red does (215 functions checked).
  - **Also to check then:** Blood asks for a processor with AVX2 on Linux (`RESEARCH.md`), and red's releases don't.
- **The CI's test of the editor** only runs in a complete run, on one machine since PR 48, with small parts bundled (PR 31). It takes about 10 minutes instead of 28. Since PR 37 no run has more than 7 different sets of stand-ins, because a part with 11 went over its 20 GB. **Single test files of the editor need 30 GB and more on a Mac,** with the terminals merged in and perhaps on `main` too. Port syntax looks for the cause, which has to be known before the PR of `terminals`.

**The pin is red 624916cf1 (0.18.1) and vimlet 0.2.2** since 2026-12-31, in `PLAN.md` and the recorder. All recordings come from there. `CATCHUP.md` says for each group why it changed.

### What the beta still needs

| What | Who | Waits for |
|---|---|---|
| Trying it by hand: a picture to the real Claude Code and Codex, Ctrl-V with a copied picture, the real clipboard, and pictures in Ghostty, Kitty or iTerm | the user | – |
| Trying the two Linux packages by hand. `packages.yml` built them on 2026-12-26 from 888d003b (run 51990183699, the one run that the user had allowed): x86-64 with 16.8 MB and arm64 with 16.4. Both need glibc 2.34, and installed and passed their self-check on Rocky Linux 9. GitHub keeps them until 2027-01-02 | Port syntax, then the user | – |
| Does the port need AVX2 on Linux x86-64, as Rust red doesn't? For the beta yes, and the installer says so. `BLOOD_CPU=generic` builds without it, but Blood's guide only mentions that for arm64. Before the release, measure what it costs | Port syntax, then the user | the beta |
| One complete run on Linux arm64. The 45 checks of `tools/check-editor` passed there with a trial package, all but the window's title | Port core | – |
| Where the releases come from, who signs them, and the second push to the public repository | the user | only once somebody else gets the beta |

**`tools/check-loops` isn't needed any more** since the port is on Blood 0.0.25. It looked for loops that 0.0.21 and 0.0.22 can compile wrongly, and never found one in a package.

**The version to try is 4f1e8cae,** with PR 38: keys that quit red from a macro, and faster typing in text. Its macOS package is in `~/code/red-port.syntax/.jobs/packages/.jobs/release-4f1e8cae`. `tools/check-loops` found nothing on all three platforms, and `tools/check-editor`, `tools/check-sessions` and the 18 recorded situations with splits pass with that package. The package of de4e223b stays beside it. `main` has moved on since, with PR 39: faster selecting, and nothing else that one notices. PR 40 brought the terminals' code (2026-12-26, 13:55), not connected yet: `:terminal` says that this version doesn't have them. Since then, also on 2026-12-26:

- **PR 63, the twenty-second package,** installed on 2027-01-01: the pin red 0.18.1 with its "What's new", repairs in Helix mode, and Mermaid diagrams laid out and drawn as merman does it, both still off by default, and `std.os.Libc` declared for newer versions of Blood. The package is the one from 9c9e8eaf. After it, only three test files and documents changed, and the repaired tests and the comparisons with Rust red 0.18.1 ran on 7e441772 and 7eb5a2fa. **Next:** the complete Linux arm64 round with Flare. Then the twenty-third with `resume-ends-early` (waits for its second review), `mermaid-readers`, `helix-macro-limit`, `after-next-package`, and `later-edits` (its changed recordings wait for the user's answer).
- **PR 62, the twenty-first package,** installed on 2027-01-01: red checks the commands that Claude Code runs in its terminals against the user's Claude Code rules for `Bash`, as red 0.18.1 does (`CATCHUP.md`). All complete tests ran on b86f8c36, on both Macs and on x86-64 Linux, and the package is the one they ran with. After it, only documents, `tools/check-linux` and `tools/older_helix.py` changed.
- **PR 61, the twentieth package,** installed on 2026-12-31: the nineteenth together with Helix mode and Mermaid diagrams, both off by default, and faster moving and typing in very long lines. The editor's tests, the comparisons with Rust red and `crash-red` ran on 8add11ce, everything that Mermaid can reach and the finished program on c30d6ef6, on both Macs and on x86-64 Linux. Only `pkg/merman*`, `red/ui/mermaid` and documents differ between them. The package is the one from c30d6ef6. Flare's three recordings that failed on `main` since PR 60 pass again. **Next, in this order:** the user's Bash rules in red's terminals (`claude-rules-hold`), the move to red 0.18.1 (`pin-red-0181`), and the complete Linux arm64 round with Flare. The Bash rules alone are the twenty-first. The twenty-second takes `later-edits`, `mermaid-routing`, `helix-repairs` and what `red --resume` does after it ended early (question 19).
- **Mermaid diagrams are off by default in `main`** since 2026-12-31, the user's decision, until they're right (`BUGS.md`). `markdown_mermaid = true` or `:markdown-mermaid` switches them on. **The nineteenth package** was tested on 79dac629 and was installed on 2026-12-31 in that form, without Helix mode and diagrams.
- **PR 59, the eighteenth package,** installed on 2026-12-31: a detached session starts on a full disk, a macro at its limit ends only itself, and our tools can't open the browser. All complete tests ran on c75d0c6d, on both Macs and on Linux, and the package is the one they ran with. A second build from an empty cache gave the same file. **Next, in this order:** the nineteenth with `edits-while-typing`, `selection-after-reload` (after a reload or a formatter, `'<,'>` covers the whole file, see `BUGS.md`) and `one-package-copy`, and then the pin to red 0.18.1 (`pin-red-0181`, waits for questions 9, 10 and 11). Port speed builds the two typing speedups (question 5). **The user adds Mermaid diagrams and Helix mode themselves** on `integrate` and other branches of their own, see `QUESTIONS.md`.
- **PR 58, the seventeenth package,** installed on 2026-12-30: the last selection stays on its text after undo, redo, joins and changes in place, as in Neovim. All complete tests ran on b29ddfb5, on both Macs and on Linux, and the package is the one they ran with. A second build from an empty cache gave the same file. The last steps of two recordings are compared with the port's own values (`red/fixtures/next/block_start.jsonl`).
- **PR 57, Blood 0.0.28.** Its package, the sixteenth, was never installed: a second build had other sums than the tested one, because a release build can depend on what's in Blood's cache. Comparison builds start from an empty one since then.
- **PR 56, the fifteenth package,** installed on 2026-12-30: undo, redo and the revert in Insert mode end the open undo step first, so they no longer damage text (`BUGS.md`, the first entry). `red --resume` keeps a copy of a recovery copy that it can't open. In ten recordings, the port has its own values from an undo while typing on, with the user's yes. The small run 52621240310 and all complete tests ran on 9b1fc966.
- **PR 55, the fourteenth package:** the range `'<,'>` no longer takes a line too many after `J` (`BUGS.md`, the first entry), and characters such as `é` are counted in groups, so typing in such text is faster. The small run 52483394001 and all complete tests ran on e352852d. Taking over a paste in one piece waits for the user's answer (question 4).
- **PR 54, the thirteenth package:** `red --resume` names every session that it can never open each time, and ends with an error if only the disk keeps it from going back to the right text. The packages list what they use, still with Blood 0.0.25, and `tools/check-unsaved` ends red between a save and its note too. The small run 52453421947 and all complete tests ran on b11f824f.
- **PR 53, the twelfth package:** `red --resume` goes on past a session it can't read and names the folder, files up to 256 MB get their room at once, the start's crash check waits for the marks, and the slow tests of `red/session` are split. The Bash rules of red 0.18.1 are in, but nothing calls them. All complete tests ran on 85945c8a.
- **PR 52, the eleventh package:** Blood 0.0.25. All complete tests, and the comparison with 0.0.22, ran on 7cea2354 or f9515e3e. `BUGS.md` lists what changes without a word from the compiler. **The user decided on 2026-12-28 to skip 0.0.26,** so nothing runs with it any more. The branch `blood-26-trial` keeps the notes. The trial of the next version starts when the user's other session says so.
- **PR 51, the tenth package:** red says at the start that there's unsaved text after a crash, `red --resume` shows it first, `red --stop` waits and refuses if text would be lost, smaller recovery copies (improvement 35), and the question before `RM -rf`. The complete tests ran on a724cacf, whose program is the same, and what the `RM` question can't change on 9715a864.
- **PR 50:** Flare is switched on (the user's yes of 2026-12-27), Ctrl-w Enter takes back every mentioned terminal, and red ends when its terminal is gone, also without a signal. The small job 52231997645 tested 75008070, and all complete tests ran on it or on 33da323d, which has the same program: both Macs and Linux x86-64. Next, each with its own tests: `unsaved-after-crash`, `stop-waits`, `smaller-snapshots`, `claude-bash-rules` (nothing calls it yet, and no model outside of Claude has read it), then the pin to red 0.18.1.
- **The port is on Blood 0.0.28** (the user's yes of 2026-12-30). It's installed on this Mac, and Blood takes the version from `workspace.blood`, so no `BLOOD_TOOLCHAIN` is needed. The default there is still 0.0.25. On the second Mac it's in our own folder, so put `tools/own-blood $HOME/port` in front of each command. **Set `BLOOD_PKG_CACHE` to `$(tools/blood-packages)`,** never to `third_party/blood-packages`: the new Blood refuses a cache inside of the checkout. **The jail still has 0.0.22,** so Codex jobs that compile have to wait until the user has said yes to 0.0.28 there. Reviews that only read work.
- **PR 49:** each message to the agent shares only its own terminals, the user's answers about their terminal reach the agent, discussions get into the agent's window, and two crash searches are more exact. The small job 52174913410 tested 65561d98, and all complete tests ran on 0446e582. Next, in one bundle: `mentions-as-red`, `compare-without-updates`, `check-older` and `linux-machine`, and Flare, switched on (the user's yes of 2026-12-27). Then `smaller-snapshots`, which the user hears about before the merge.
- **PR 48:** Flare, switched off in a normal build, and the complete CI run on one machine with 16 processors. The complete run 52144627242 tested 04cf8ff5: 1,570 of 1,570 editor tests in 617 s, at most 18.9 GB. Next: `next-bundle`, with repairs for agents and terminals, two more exact crash searches and `tools/check-older`. Then the smaller recovery copies. Flare gets switched on (`flare-terminals`) after the user has read `BEFORE-FLARE.md` on that branch and said yes.
- **PR 47:** reads the smaller recovery copies (it still writes the old form), wakes up less often while nobody types, and searches for lost text with several reds in one folder. The small job 52108711815 tested 913f5af6, and the complete local tests ran on e814df57. 
- **PR 46:** red's terminals can be opened, also by agents, in detached sessions and beside unsaved texts. The complete run 52086597778 tested b3abcd10, and the complete local tests ran on 85e7c094. Only Flare is still missing. Next: the small bundle (reading smaller recovery copies, fewer wake-ups, lighter tests), then Flare.
- **PR 45:** `red --resume` finds crashed files behind kept texts, quitting after it keeps the notes, "written" only appears once the text has been handed to the disk, and ordinary PRs only pay for the small CI job. The complete run 52037073528 tested fe160805. In 226 runs with a marked copy of red, none of 1,057 finished lines was lost.
- **PR 41:** packages for Linux that start on glibc 2.34, and two groups of the editor's tests side by side in the CI, each with a store of its own. It saves about a minute per run. `tools/crash-red --start` kills red at every step of its start.
- **PR 42:** the agents' terminals, still switched off, and text through a pipe on Linux (`git diff | red-blood /dev/stdin` ended at once there).

- **PR 43:** open files that get renamed keep their new name after a crash, and heavy tests get spread over the CI's groups.

**The user works with the port as their everyday `red` on this Mac since the afternoon of 2026-12-26,** with real files. `~/.local/bin/red` is the port and `red-rust` is Rust red. Their other session installs the updates.

- **Off limits for every session:** `~/.local/bin`, `~/.config/red` and `~/.config/red-blood`. Every run needs a home of its own. The user's windows are processes called `red`, so stop only programs you started, by id.
- **What loses text, damages a file or ends red comes first,** before the terminals and Flare.
- **Packages:** Port syntax builds a Mac package after each merge that changes the program, and tries the update with unsaved text from the versions before, there and back. **The fourteenth (db9f2998, SHA-256 c2fc0168…) is the user's red since 2026-12-29, 06:13.** It's the tested program byte for byte, and its folder is `release-db9f2998`. The thirteenth (18926ed2, SHA-256 28308335…, `release-18926ed2`) was it from 02:33 and is still there as "previous". The twelfth (cf555e51, SHA-256 01f31e77…) was it from 20:59 on the day before. It's the tested program byte for byte, and its folder is `release-cf555e51`. The eleventh (e703b840, SHA-256 5511ae54…) was it from 18:16. Before that, the user had the tenth (3681c84f, SHA-256 fac4b683…) from 13:46. Before the ninth, the user had the eighth (77acd65e, SHA-256 438e5ac0…) and the sixth (443a92b2). The user said yes to the smaller recovery copies on 2026-12-28. The ninth (9b97e342, SHA-256 e5926675…) was it from 03:01 on that day: Flare is switched on, and it's the tested program byte for byte. Its folder is `release-9b97e342`.
- **A change to the format of sessions or settings:** the user hears of it before the merge. The one that's known is improvement 35, smaller snapshots.

**The next ones, in this order:**

1. **The locked keyboard:** `d`, `y`, `c` or `>` in a folder listing, and no `:` command works any more, also in Rust red (Port agents). The way out: close the window, then `red --resume`. `steady-tests` goes along, a repaired test in `red/providers`.
2. **`red --resume` and texts without a name** (Port plugins): a crashed file can stay hidden, and a text without a name can get deleted. Rust red has both.
3. **Four rarer ones around saving** (Port plugins): `fsync` after overwriting, a file that gets replaced during the save, a key that saves and quits although the save failed, and `:w other` after a broken `:w! other`.
4. **The terminals,** `terminals-connect` (Port terminals). Then the user gets a package with them.
5. **Flare,** `flare-pr`, still switched off. Its tests need about 3 GB more per run, so their split has to be measured on top of the terminals.
6. **`flare-terminals`:** Flare and the terminals know each other, and the last commit switches Flare on. Before that, the user gets a list of what to know and to try.

Smaller snapshots (improvement 35, Port speed) go in between when they're ready and reviewed.

**Flare works with the real Claude Code and Codex** (2026-12-26): four questions each about a small file, all answered right, and it asked before saving. Long texts, limits and lost connections weren't part of it.

**Trying the beta on a Blood project, such as this one:** `blood lsp` needs the project's Blood packages, or every lookup says "No definition found". Without them it can't load the project ("discover failed: package.lock: …"). It's the same in Rust red, and red 0.18.1 gets a clearer message. Two ways, both in the project's folder:

- **Once and for all:** `blood pkg fetch`. It downloads 25 MB into `~/.cache/blood/pkgs`, where Blood looks by itself, and takes about 20 seconds. After that it works without a variable, in Rust red too. Run it again when `package.lock` changes. Tried with an empty home on 2026-12-26: the first lookup worked after 8 seconds, and `package.lock` stayed as it was. With a test home of its own, red looks for the packages there, so it has to be fetched with the same `HOME`.
- **Without touching the home:** start red with `env BLOOD_PKG_CACHE=$(tools/blood-packages)` in front. That uses a copy of the packages in this repository, so it only works for this project.

Paths in `provide` aren't highlighted yet, in both editors. The rule comes with red 0.18.1 and a later pin.

**Done for 5dffc412, the version before it:** 1,457 runs of random keys are compared with the new pin, and the one difference that was the port's is fixed. `tools/crash-red` lost no text in 2,336 crashes. Port plugins and Port catch-up walked through the finished macOS package, and `install/NOTES.md` was tried with it.

`:blood` is in as in red 519f91520, with `calm_blood` (#630, #635, #636). That's newer than the pin.

## Files I'm changing

Current at every start of an area. The other sessions read this first, and I read theirs before I start one.

**Phase 8, "Markdown and images".** Finished and merged, with links and pictures. All 146 picture recordings pass. Only the comparison of its speed is missing, which Port speed has now.

- `tools/recorder/`: `record-markdown`, `graphics.rs`, `red_parts/{ipc,detach}.rs` (new), and their lines in `red_parts/mod.rs`, `setup` and `record-parts`. `red/fixtures/{markdown,pictures}.jsonl` and `linked/`

**Now: the findings of the audit** (`AUDIT.md` in the audit's worktree), in the user's order. They come before the rest of phase 9.

| Who | What |
|---|---|
| This session | Done: A2 with A7, B6 to B11, B29, and the lines in `PLAN.md` for B3, B10, B18, B20 and B21. B19 and `:update` are done too, with the commands for red's built-in files, and PRs 8, 10 to 31, 33 (with 32), 34 (the new pin), 35 (the agent's pictures, `:blood`, packages, tmux), 36 (first start, faster typing, widths, the port's own name in messages) and 37 (`:qa`, saved splits, Follow, case changes after a mouse selection) are merged. From `CATCHUP.md`, N11, N16, N17, N19, N23 and N25 are done (PR 23). N12 waits for the next pin on the branch `pin-config`, because it changes recorded answers. `next-core` changes `pkg/tty/{reader,mode}.blood`, `red/editor/markdown/images/{startup,probe,hints}.blood`, `red/{program,startup}.blood`, `red/search/walk.blood`, `red/system/workspace_paths/{discover,stream}.blood`, `red/session/disk.blood`, `red/text/buffer/disk.blood`, `red/editor/session/restore.blood`, `red/editor/file_watch/conflicts.blood`, `red/editor/save/{write,format}.blood`, one field in `red/editor/state/editor.blood`, a few lines in `red/editor/{language_servers/documents,actions/pickers}.blood` and the `:learn` commands, and `tools/check-editor`. Next: the merge queue, then "Overwrite" as in the newer red (`write_over`) |
| Port catch-up | Done: B4, A3, B12 to B17, the completions for PowerShell and Elvish, `:w ~bob/x`, B2 and A4. So are the audit's other entries, W20 and W5 (PRs 13 and 16). W21 and W22 from `CATCHUP.md` are done too (PR 18): detached sessions change hands at once, and say how to open unsaved work after a crash. W23, which you decided on 2026-12-25, is done too (PR 22): the port deletes old recovery folders under Rust red's conditions. W13, W14 and W8 are ported on `catch-up` and wait for the next pin. The leftover motions in Markdown and N13 are merged (PR 23), and so are N24, N14 and W6 (PR 27). Text from the shell is only read once, so `:e!` and `:diffdisk` can't hang there any more (PR 29). Next: W10, then the pin with "Overwrite" as in the newer red |
| Port plugins | `phase-7-packages` and B28 are merged. So are PR 17 (red ends in order after a hangup or `kill`) and the review of what program plugins can ask for. The last recordings of plugins and `tools/time-plugins` are merged too (PR 19). N20 (a damaged package no longer stops red), N18 (deleted values of plugins stay deleted after a crash) and N10 (the terminal comes back even if red ends late) are merged (PR 23). Slow text patterns of a plugin get stopped (W7), Git commands only take the commit message (W15), and lists that fill up later preview unsaved text (W9, first part): merged with PR 29. Workers of `red plugin check`, `test` and `try` end by themselves when their red is gone (PR 30). The second part of W9 waits for the next pin on `symbols-after-pin` (179a881b), which starts from `pin-config` |
| Port syntax | Done: B5, A5, A6 with A1. `red language` and `:explore` with its keys and clicks (phase 5) are done too, and so are Copilot in the editor and five mistakes that random keys found (PR 18). The first screen of a Rust file is faster (PR 21). Agents can use language servers (PR 25). A language server that stops reading is given up after ten seconds (W1, PR 26). `:languages reload` keeps the reports of other servers, and every licence has its text (PR 29). Selections, blocks and dot are as in Rust red after `gc`, `gJ` and macros with a count (PR 31). W2 to W4 of `CATCHUP.md` wait for the next pin on `syntax-after-pin` |
| Port agents | Phase 10. Parts 13 and 14 are done (PR 20): notes of agents, and going on with a conversation. What agents do with plugins and the preview of what an agent looks at are done too (PR 24). Inline requests are done too (PR 28): asking the agent about a few lines, with notes, edits and a history. That history is in a saved session too (PR 30) |
| Port speed (the audit session until 2026-12-25) | Measures the port against Rust red, scenario by scenario, and makes it faster step by step. The goal is twice as fast as Rust red with the same behavior. With the new pin it's 1.04 times as fast (5dffc412), because Rust red no longer waits 60 ms at the start. Before, it was 1.30 (PR 27). Big files need much less memory, and red writes only one recovery file while quitting (PR 29). Typing a line of Rust takes 23% fewer instructions than before (PR 31). From now on only comparisons, on the second Mac. Branches in `~/code/red-port.audit/.jobs/speed/tree`, notes in `STATUS-speed.md`. It also has the comparisons that phases 4, 8 and 9 still miss, and the one of the release builds (full, `--lto thin`, `--dev`). Slow quitting too, because it goes through `red/session` |

- A2 changes `red/assets/{resolve,own_folder}.blood`, `red/program.blood`, `red/startup.blood`, one field in `red/cli.blood`, and tests that name the folder

**Phase 11:** the tutorial, the lessons of Learn Red, the welcome and "what's new". Finished and on `main`. Ada has reviewed it four times, and what they found is fixed or listed under "Decided overnight". `:update` came after it, with `red update`, `--self-check`, `--agent-check`, `--runtime-files` and `--eject`. Ada reviewed `:update`. `--no-typecheck` and `red husk` say that this version has no Husk.

- `red/update/` (new), `red/editor/{red_update,self_check}.blood` (new), `red/assets/{runtime_files,lua_bundle}.blood` (new), `red/cli/runtime_files.blood` (new), `red/{cli,utilities,program,program_sessions}.blood`
- `red/session/journal/append.blood`, `red/editor/session/journal.blood` and `red/editor/service_background.blood` for B19

- `red/onboarding/`, `red/ui/onboarding/`, `red/editor/onboarding/` (new), `red/ui/{dialogs,ui}.blood` and `red/ui/markdown/renderer.blood`
- A few lines each in `red/editor`: `construct`, `interactive_turns`, `run_loop`, `service_background`, `state/{editor,screen,services}`, `actions/{dispatch,execute,pickers}`, `edit/blocks`, `input/modes`, `panes/layout`, `prompt/{commands,ex_commands}`, `rendering/{frame,motion,splash}`, `session/snapshot`, `detached/core`
- `red/startup.blood`, `red/program_{hosts,sessions}.blood`, `red/cli.blood` and `red/config/later.blood`
- `red/assets/bundled/release/` (new) with its lines in `bundled.blood` and `files.c`, one field in `red/system/download.blood`
- `tools/recorder/`: `whats_new.rs` and `red_parts/onboarding.rs` (new), and their lines in `red_parts/mod.rs`, `setup` and `record-parts`

**Earlier: `main` was on Blood 0.0.22** from 2026-12-24 to 2026-12-28. The jail has 0.0.22 next to 0.0.20, and `blood` there follows `workspace.blood`. **The jail is ready too:** it has the packages of both versions, and a small job passed `blood check` and the tests of `red/text` on each. So Codex jobs can start from a branch on either version.

- **Merge `main` at your next good point.** Your first build takes longer, because Blood's caches start over.
- **Install it next to 0.0.20:** `blood toolchain install 0.0.22`, on this Mac that's done. Blood picks the version from `workspace.blood` by itself. **Leave the default at 0.0.20,** because the user's editors have a language server running that a switch would break.
- **What changes in code:** `Mutex.with_try` is now `with`, and `priv` fields can't be read from another package. `PORTING.md` says what to do instead. `blood check` finds every place, but only the first one of an expression at a time.

**For everybody: a paid CI run only starts once everything has passed on the second Mac and in the Linux container** (the user's rule of 2026-12-26). Push your branch with `tools/push BRANCH`, which costs nothing. The first session opens the PRs, with one run each. `PLAN.md` has the rules under "A paid CI run only starts once everything has passed locally".

- **No test should fail on `main` any more.** The three of `phase-10` that failed on Linux are fixed since `phase-11` came in. If your PR shows one, merge `main` first.
- **`tools/recorder/setup` works again,** also since `phase-11`. Before that it stopped at a change that two patches made.
- **Playing recordings goes much faster with a built player:** `blood build red.recording_player.play --dev -o FILE` once, then `tools/limited --gb 8 --seconds 200 -- FILE [--plugins] --file NAME --all`. That takes seconds, while `blood run` compiles every time and can reach the memory limit with that alone.
- **`blood test --dev` isn't faster everywhere.** Port catch-up measured 34 seconds instead of 4.5 minutes for 16 tests. For 109 tests of `red/editor/{session,agent,input}` it made no difference: 344 and 312 seconds of processor time with it, 314 without. Try both for the files you work on. The last run before a hand-over is always without it.
- **The Mac crashed on 2026-12-25 at 02:19** because of an error in the firmware for the external display, not because of our work. Nothing in this repository was lost, and the usual rules for builds and tests hold.
- **`tools/check-editor` needs 26 GB,** so start it with `tools/limited --gb 26 --seconds 580`. Without `failed_start`, 16 GB are enough. Its last check, `failed_start`, compiles a copy of the editor. On a full Mac that alone takes longer than the limit, so run it by itself: `tools/check-editor FILE failed_start`.
- **The CI builds `red` for x86-64 Linux only** (since PR 35), so run `blood build red.main --release --lto thin -o FILE` on a Mac before a hand-over.
- **The first run,** without any cache (whether loading one is faster than compiling again hasn't been measured):

  | Job | Time | Most memory | `.blood` | `~/.cache/blood` | `/opt/blood` |
  |---|---|---|---|---|---|
  | All packages but the editor | 5:51 | 6.9 GB | 4.7 GB | 2.3 GB | 241 MB |
  | The editor's tests, three parts at once | 11:24 | 7.2 GB | 9.0 GB | 7.4 GB | 241 MB |

**For everybody: `red/assets/files.c` looks different now,** because `make-embed` changed (5e8a0531). If it conflicts in a merge, take either side and run `pkg/embed/make-embed -o red/assets/files.c bundled` again.

**Phase 9, "Detach".** `--detach`, `--attach` and `--stop` work, in every mix of the port and Rust red. While nobody types, the port's owner uses 4 ms of processor time a second, Rust red's 20. It's reviewed and on `main` (5f8eaf7d). What's missing: the comparison of speed on a quiet Mac.

- `red/detach/`, `red/session/session_ipc.blood` and `red/session/session_ipc/`, `red/editor/detached/`
- **The editor without a terminal shares the main loop,** so parts of `red/editor/run_loop.blood` move into functions of their own
- In `red/syntax`, one word in the tests that compare trees (`Documents.without_time_limits()`), done
- `red/cli.blood`, `red/program.blood`, `red/program_hosts.blood`, `red/program_sessions.blood` (new), `red/startup.blood` and `tools/check-sessions` (new). Later a few lines in `red/session/old_sessions.blood`

The plugin session writes its own test editor for `red plugin test` and `try` in `red/editor/plugins/fixture.blood`. It doesn't wait for this.

The other sessions may keep working in `red/editor`. I resolve the conflicts when I merge.

## Decided overnight

- **Exclude lists and Git are checked more strictly than in Rust red** (f47b5bf4): the real place of a folder counts too, and an exclude list is only read from the path that was checked.
  As in Rust, red doesn't check what the user or a plugin chooses: `GIT_DIR` in the environment, Git's own arguments from a plugin, the user's ignore file for all repositories, and links inside a `.git` folder.
  Following Rust would copy two gaps in a safety rule, see `BUGS.md`.
- **A question to a language server also counts as outdated if the text changed while the server was still starting** (`content-modified`, #623). Rust red forgets such a change, and asks again about a place that has moved. Everywhere else both do the same: a question that a server breaks off with "content modified" is asked again, unless the text has changed or the user has moved on.
- **A question that a server broke off ends earlier than in Rust red if nobody needs it any more** (`content-modified`, #623, found by Ada's review). Rust red ends it after the pause when the text has changed, and still asks again when the document was closed or when a newer definition already has its answer, so a late answer could jump to a place that nobody waits for. The port ends it at once, without a message. What's asked again otherwise, and when, is the same.
On 2026-12-24 the user let me decide some things alone until morning. Each one is listed here with its reason and commit.

- **After `O` or Enter below a partly scrolled line, the port shows the first line from its start.** Rust red keeps the old offset and starts the first line in its middle (`BUGS.md`). Following it would copy a drawing bug. Text and cursor are the same. The port has done this since 3b, so there is no commit of its own.
- **`gv` after `U`, `~` or `r` in the middle of a line selects the same characters again,** as Neovim does. Rust red takes one more, so `veUgvd` deletes a character too many. At the end of a line the port did this already. Commit 263d06e.
- **`tools/crash-red` asks Rust red about `:w` too.** One run of 200 seemed to come back with another text. Rust red gives the same text once it gets the same keys: `2gp`, Escape leaves a count waiting, and `:w` uses it up. The check is stricter now, not looser. Commit 3764e04.
- **Down or Up from a new line removes its untouched indentation,** as Neovim does and as the recording `generated_indent_cleans_up_when_insert_mode_moves_to_another_line` says. With real keys, Rust red leaves the spaces behind. Commit cceace7.
- **`compare-keys` no longer counts a wheel turn with a very big `scrolloff` as a difference.** Improvement 33 limits the margin to half of the window. The recorder's copy of Rust red had that everywhere except for the wheel. No recording changed. Commit 70caff4.
- **Two mistakes of Rust red with macros and ranges aren't copied.** It loses `q` and `@` right after `gc` or `gq` over a selection, so `qa` starts Insert mode and types into the text. And after `Vrf` the range `'<,'>` covers one line too many. The port does what Neovim does in both cases (`BUGS.md`). It has done so since the parts were ported, so there is no commit of its own.
- **When the message history is full, the port still warns that crash recovery isn't being saved,** in the status line. Rust red shows nothing then, and someone could lose work without knowing. Commit 994155e.
- **`tools/crash-red` also accepts the port's own text after Down or Up from a new line.** The port differs from Rust red there on purpose, see above. Only when those keys were typed, only if the port had exactly that text before the crash, and the last line counts these runs.
- **`tools/crash-red` goes without completion.** Four of its runs looked like lost work, but the completion list was open, and Down chose an entry instead of moving the cursor. Rust red's replay, which says what the text has to be, never opens that list. The other checks keep completion. Commit b408caae.

- **After phase 4 I go on with phase 8.** Phases 5 to 7 belong to the other two sessions, and phase 8 needs nothing that isn't finished. It also doesn't touch their files.
- **While a theme gets saved, the editor waits,** as Rust red does. The first version kept drawing meanwhile, but the main loop, macros and key sequences had to stop and continue for that. Commit 887202f.
- **The recording player finds the Git branch like the editor does.** It showed `main` for every file, also for those outside the repo. Six recordings get past their start now, and none got worse. Commit 2fdd983.
- **The check of a Codex job may use 16 GB of memory instead of 8.** The tests of `red/editor` need 13 now, because Blood compiles them together. This Mac has 128. Commit 887202f.
- **If the threads behind the pickers have stopped, an open picker closes with a message.** Rust red has nothing like it, because its pickers can't lose their threads. Commit c02e40b.
- **A Markdown file is copied once per change, but not parsed only once** (improvement 19). The five parts that read it need different options, and those decide what counts as a table or struck text. One shared parse would need special cases inside `cmark`. So each part parses on its own, once per change, and only if its feature is on. If typing in a big file turns out slower than in Rust red, I look at this again.
- **15 new Markdown recordings were replaced within half an hour.** The recorder had written blank screens for them, because its folder was gone. No other recording changed. Commit edceea2c.
- **Pictures have Rust red's exact pixels,** without any tolerance. You had allowed a difference of 1 for 16-bit PNG, but the port can round them as Rust does, so `gray.png` stays as it is and its recordings didn't change. Commit 869deb8c. For JPEG red's version of its decoder is off by up to 4 of 255, so the recorder's copy uses the version after it, as you approved. 25 recordings changed, all with `photo.jpg`. Commit 1ed1ea3.
- **A Markdown table with a flag that markup splits doesn't end the port.** Rust red crashes there (`BUGS.md`, at the top). The port shows the leftover half of the flag. Commit a50eddfc.
- **Pictures are limited by the memory their own format needs, as in Rust red.** The first version counted four bytes for every pixel and refused photos above 8 megapixels. Rust red shows them up to 11. No recording covered that, so I asked Rust's `image` directly. Commit 4dc41f89.

- **`later.tsv` has two new rows, both "never",** as you approved: the Husk file and `damaged_reports`. The two with Markdown tables pass, so they never got in. Three that waited for Markdown pass too and are off the list. Commits 2b155f8 and 5078a66.
- **A click in Visual mode finds the text that's on the screen, in all of Markdown.** Rust red does that only for tables. With tables off, it looks at the rows as they will be after Visual mode ends, and can hit another character.
- **A detached session never waits for a special file.** Rust red hangs if a FIFO is in the place of a session's PID file. The port refuses anything but a regular file there.
- **A detached session that ended with unsaved text keeps it when you start one with the same name.** The new session uses another folder, and `red --resume` brings the old text back. Rust red deletes it (`BUGS.md`, at the top).
- **With pictures switched off, a picture's text no longer says "not found" or "unsupported image".** The plan says that nothing gets read from disk then (improvement 19), and without reading, nobody knows. The recorder's copy of Rust red follows the same rule, so five recordings with pictures off changed (68b17153).
- **Quitting the editor inside an attached session ends without an error.** Rust red's client says `Broken pipe` and ends with status 1, because nobody tells it that the session is over. The port's owner does.
- **Files given to `--detach` can't be mistaken for options.** Rust red passes them on as they are, so a file named `plugin` would start something else.
- **A session without a terminal shows Markdown pictures as blocks,** as Rust red does, because it can't know what the terminal of its next client can draw. Commit 21606cb4.
- **`tools/check-sessions` reads the screen while it types,** as a terminal does. It used to type first, and then both sides waited for each other. No check got looser. Commit 8281feec.
- **OpenAI refused Ada's review of the detached session's owner** as a possible security risk. I didn't send it again in other words. A separate Claude that hadn't seen my reasoning reviewed it instead. It found no way to lose text, hang for good or get in without the token. Its three findings are fixed: big frames left in pieces with a pause after each, a session that was ending used a whole processor core for up to 5 seconds if its client had stalled, and a crashed client recommended `--resume` although the session went on.
- **`tools/test-parts` lets a part use 18 GB instead of 15.** Compiling five files of `red/editor` needs slightly more than 15 now. The limit only stops a program that runs away. The time limits stay.
- **The guided tour goes on after the `u` it asks for.** Rust red's tour doesn't notice that key and stays at "press u to undo" (`BUGS.md`). Following it would copy a bug. Commit 15a241f7.
- **A lesson doesn't start while a file waits for its formatter,** and says so. In Rust red the lesson seems to swallow that save. A language server that wants to change files during a lesson gets a no instead of no answer, and a plugin can't show a preview until the lesson is over. Commit 15a241f7.
- **During a lesson, changes to your own files still reach the crash journal,** for example from a running shell filter. Only the practice text stays out. Rust red has no journal, so this is about the port's own promise. Commit 15a241f7.
- **A crash or a quit during a lesson brings back your own windows, not the exercise.** Your windows wait aside meanwhile, and every snapshot saves those. Closing your last file during a lesson opens an empty one, so that recovery always has a file of yours. Commits 10692b7e, 8a018ad8 and 654184c0.
- **After the guided tour you come back to the same file and zoomed pane.** Rust red remembers the file by its place in the list, so deleting a file during the tour can bring you back to its neighbor. It also forgets the zoom. What you copy in the tour stays in your registers, and the cursors of the windows put aside don't follow a file that changes meanwhile. Both as in Rust red. Commit 10692b7e.
- **The port has its own folder now, `~/.config/red-blood`,** as decision 2 in `PLAN.md` says. Its first start copies `config.toml`, `preferences.json`, your themes and loose files in `plugins/`, and tells you so. Where the plan was silent, I decided:
  - Sessions, histories, plugin data, grammars and installed packages stay with Rust red. So the port can't resume a session of the installed red, or the other way around.
  - A linked `config.toml` becomes a file of its own, so a change in the port doesn't reach your dotfiles.
  - Tools for language servers go to `~/.local/share/red-blood` in the same way, or below `XDG_DATA_HOME`.
  - If the copy fails, the port starts with its defaults, says why, and tries again the next time.
  - Rust red's folder stays the same, down to its timestamps. `tools/check-editor FILE own_folder` checks that with the real program.
- **Without `HOME`, as in a cron job, the port takes the account's home folder,** as Rust red does. It used to crash (A7 of the audit).
- **`tools/check-sessions` waits until the text is on the screen before it closes the terminal.** It used to wait a second, which was too short on a full Mac. It also lets the next client try again for up to 5 seconds, because both versions refuse one until they have read that the last one is gone. The rest of the check is the same, and it kept every line of 80 closed terminals. Commit 654184c0.
- **After `--resume` on a full disk, the port doesn't try to save for a crash later on.** Rust red does. In the port, the old snapshot and journal stay instead, so the next `--resume` finds the same edits. What's typed in between isn't protected, and the warning says so. Everywhere else the port tries again, too (B6 of the audit). Commits 4d761db4 and 52a9f1ab.
- **When Rust red went on with a session of the port, its snapshot counts, not the port's older journal** (B7 of the audit). The journal and the snapshot it belongs to move to `failed-journals/`, so nothing gets deleted. Commits 852a00c7 and 52a9f1ab.
- **A record of the journal may go into a folder that was just moved away, for up to 0.1 seconds.** Checking the whole path of the session's folder after every key made a macro with 3,000 changes take 1.2 to 1.8 seconds of processor time, against 0.6 in Rust red. Now it's 0.7. The path is checked at most every 0.1 seconds, and once more when you stop typing. So `--resume` can only miss something if someone moves red's session folder while you type and red also crashes in the same tenth of a second. Even then, the text is in the moved folder. In Rust red, up to five seconds are at risk. Ada named this as the price. Commits 121b3045 and 5930ecff.
- **`:update` never installs a release of Rust red over the port.** It says "This version of Red has no releases to update from yet.", and nothing looks for updates once a day. Where the port's own releases will come from is a question for you, below. Commits dbc795bf and bf1e384e.
- **A damaged note about the last daily check counts as expired.** Rust red never checks again after one. Commit bf1e384e.
- **`--self-check` leaves the settings alone.** The port copies Rust red's settings on its first start, but not for this check, because an update runs it in a program that isn't installed yet. Commit 855bb925.
- **Ctrl-C during a counted repeat such as `50000.` stops after the current round** and keeps the finished rounds. Before, the port didn't react at all. Rust red does, but then types the first key of every round that's left, 48,341 stray letters in my test (`BUGS.md`). The terminal's layer now answers whether Ctrl-C was pressed (`Interrupts` in `red/editor/state/services.blood`), and keeps every other key for later. It asks after 512 steps or 16 ms, as Rust red does, so a Ctrl-C right behind a short `.` doesn't cancel it. Commits 5351c952 and 824be6f0.
- **Named pipes and "Overwrite" work differently from Rust red,** because copying it would freeze the editor or lose somebody's text (`BUGS.md`). The port refuses a named pipe while it runs, for opening, reloading and saving, also with `:w!`. And if a file changed again while `:diffdisk` was open, "Overwrite" shows the new difference and asks once more. That also holds for a played macro and a repeat. Commits 42eeade0 and 7ee58376. Ada's review was stopped by OpenAI's security filter, so a separate Claude that didn't know my reasoning reviewed it, together with Ctrl-C. It found two more places that opened a pipe (a plugin that restores its files, and an agent that reads one), and that a Ctrl-C right behind a short `.` cancelled it. Both are repaired.
- **`main` doesn't repeat a run that a PR has just had.** When a PR already contains `main`, the merge has exactly the files that its run tested. Then only my status changes come on top, and that commit says `[skip ci]`, which saves half a dollar. You agreed on 2026-12-25, if the two trees (`git rev-parse COMMIT^{tree}`) differ in nothing but status files. The first time was with Port plugins' PR for the signals, whose run also covered PRs 14 to 16.

- **A signal or a closed window ends the port in order** (Port plugins, from `phase-7-programs`). I asked for a limit of 5 seconds, after which red ends as before, and that unsaved text comes back with `--resume` in both cases. The text gets written before the settings, because a slow disk could hold those up. `check-editor` tests both, also with a save that never ends.
- **The recordings' player only saves preferences that the editor asked to save.** It used to ask itself after every step. That hid that the editor never asked to save Copilot's hint, so after a crash the hint would have come again. No recording changed, the check is stricter. Commits c23d48c1 and 2fa8a593.

- **The tests play all recordings now** (PR 18). Before, they left out all of `markdown` and `pictures`, parts of `dialogs`, and much of the older files. In `editing.jsonl`, the test for the file played 83 of 598 sessions, and other tests only some more by name. The rest passed when somebody played them by hand, but nobody did that for each merge. So a turn of the wheel in Markdown broke on `main` with PR 15, and a green run didn't show it. Port catch-up found it, and I added the older files. `markdown` and `pictures` were my own omission from phase 8. Everything passes except the sessions with Helix mode, which the port leaves out, and two that wait for other parts. A new test fails if no test plays a file. No recording changed.

- **Old recovery folders without a lock (W23): where the port is stricter than Rust red.** You wanted Rust red's conditions, and to keep a folder when in doubt. So the port also keeps one if its older snapshot is damaged or newer than the latest one, if a link is inside, or if anything changes while it gets deleted. Then it moves the folder back. One start deletes at most 20 folders, because quitting waits for it. That limit also holds for finished sessions with a lock, and the next start goes on. Nothing goes from a folder that Rust red uses, also through a link. A separate Claude finished Ada's review, and I read all of it too. **It deletes nothing until the release,** because the port's own folder never had such sessions. When the port takes over Rust red's folder, `rust_folders` in `red/assets/own_folder.blood` has to change.

- **What `next-core` takes from the newer Rust red** (#588 and #589, which your installed red doesn't have yet). No recording changed.
  - **Keys that you type while red starts now arrive in the text (N25).** Text that comes through a pipe no longer runs as commands. Red also shows its first screen sooner, 82 instead of 139 milliseconds in a rough measurement on a busy Mac. Commit 4e73f930.
  - **A folder that can't be read only hides its own files in the picker (N11).** The newer red also logs which one it skipped, the port doesn't. Commit dfe527bf.
  - **The symbol pickers with incomplete settings, and your plugin settings merged over red's defaults (N12),** are finished on the branch `pin-config`, but wait for the next pin. They change six recorded answers. The first half was in PR 23 already and came out again after its CI run, because I hadn't run the tests of `red/plugin` before. Commits 26db3830 and 7ae9d01d.
  - **Wrong arguments for `:learn` and `:tutorial` give a warning (N16).** Commit d52ec7c0.
  - **Without a terminal, red says that it needs one (N19),** also if the settings folder is a link. Commit c65fd247.
  - **After `--resume`, red notices files that changed since they were opened (N17),** at every resume, not only the first one. Before, a later `:w` could replace somebody else's version without asking. Commit 5d0f188f.
  - **A save that fails before it writes stays visible until one succeeds (N23),** for example if the current folder is gone, and a waiting `:wq` doesn't quit any more. Commit 29089126.
- **Text that a full disk cut off in its file stays unsaved after `--resume`.** Ada found this while reviewing N17: if a save broke the file, you had undone your edits, and then red crashed, the port took the recovered text for the saved one and loaded the broken file over it. Now the failed save itself notes that no text is saved any more, also in the journal, and after a crash `:w` asks first. Rust red doesn't remember such damage, also without a crash. Commits 7b23e088 and b3b9022f.
- **A language server that reads too slowly is given up after one second once 128 MB wait for it** (on `next-pin`, e47c2090). Rust red holds about as much and also waits for a second. Below that, the port stays more patient, with ten seconds, because nothing waits for the server. Three of Ada's points stay: requests that the manager holds back until a server is known (as in Rust red), large messages that count as progress only once they're through (Rust red allows a tenth of the time), and requests that ended while waiting, which keep a few hundred bytes.
- **The faster sessions of Port speed go in, although Ada would hold the merge.** Ada reviewed them twice and I read them too. The first review found four real problems, and all are repaired. Of the five points of the second one, two are the same on `main`, and one doesn't happen because red resolves links when it starts. The last two are new, but need a snapshot that changes while its identity, its length and both times in nanoseconds stay the same, or damage in the short moment between reading it back and opening the journal. Closing them costs one more full read for each snapshot. If you'd rather have that, say so. Commits 42876950 and 6131d617, and Ada's replies are in `.jobs/phase-11/tree/.jobs/speed-session-*`.
- **The journal learns that an agent saved a file.** Before, undoing after such a save and then a crash made `--resume` put the later edits aside. Agents are still switched off, so nobody could run into it. Found by Ada.
- **A recovery file that got damaged but is still valid JSON is to count as damaged.** So far, red only checks whether it can read the file, as `main` and Rust red do. A separate Claude found that in the review of Port speed's change for less memory, because OpenAI stopped Ada's review. The writer knows the right bytes, so comparing them costs next to nothing. Port speed repairs it on `speed-memory`.
- **`:e!` refuses text from the shell,** as in `red <(git diff)`, because it can be read only once. Rust red empties the window there, and `u` brings the text back. Commit cd6b813c.
- **`:w` never writes back to where text from the shell came from.** On Linux, `:w` in `red <(git diff)` hung, and with a terminal behind `/dev/stdin` it did on macOS too, as in Rust red. Now it says "Permission denied". `:w!` still reaches a program that the shell started for red. Found by the CI run of PR 27 and by Port catch-up's review. Commits d9484fa9 and 33ff81a0. The same waits while reading (`:e!`, `:diffdisk`, `red >(command)`) are Port catch-up's next task, on `shell-reads`.
- **What came from the shell never counts as changed on disk,** as in `red <(git diff)`. Rust red reads it again after a refused `:w` and an undo, gets nothing, and shows an empty text as saved (`BUGS.md`, also in the installed red). Found with Port catch-up. Commit 6cb696ac.
- **The Git plugin came from the newer red before the pin did (W15), and twelve recorded answers with it.** The old one can commit the text of another file as its message, or close that file with its unsaved changes. With the pin of 2026-12-26 they're ordinary recordings again. Commit 97356ea5.
- **Red waits up to 100 ms for the plugins' last values before it writes its last recovery file.** Otherwise it writes the file twice at every quit, because the file tree always stores something. If red is ended from outside, it doesn't wait. Commit fc16f345.
- **`--resume` goes back one snapshot if the journal block of the newest one is damaged** (PR 30). Before, it refused to start, although the snapshot before it and the journal still had everything. Because the damaged file can have text that the journal lacks, red first copies it to `failed-journals/` and says where it is. A checksum over the block finds wrong digits. A separate Claude reviewed all of it three times, because OpenAI's filter stopped Ada's review. Commits bf22fb25, 6f5797a7, fc6cc5b4 and 8ea95fd4.
  - **Two rare cases stay,** each after three faults in a row. An archive whose marker can't be removed, followed by a damaged snapshot, can bring back older text than `previous.json` has. So can Rust red's use of the session in between, if the snapshot's own number was damaged. The newest text is in the copy or in Rust red's file.
- **Left for later, from the same reviews:** a Save As whose folder can't be synced gives the buffer its old name back, although the new file is there. The same can happen if you rename the buffer with `:file` while a Save As waits for a formatter. All of that needs a failing disk or bad timing, and no text gets lost.

**With the new pin (2026-12-26):**

- **`author.jsonl` and the plugins' walks are recorded without the plugin part of #592,** because the port has no pictures for plugins and agents yet. They get recorded again with W33.
- **Rows that change only because of the agent's pictures, terminals or Flare keep their old answers,** so that a failure still means something. `CATCHUP.md` lists them. Commits 50265d62 and d5b4a250.
- **Of 120 new conversations with pictures the tests name the eight that pass,** until W25 is in.
- **Questions with choices ignore keys that weren't meant for them (W45),** as in the newer red. Commit b0babffe.
- **The player for recordings gives up questions that nobody waits for,** as the editor does before each turn. Without that, three sessions with broken-off lookups failed although the port was right. Commit 0964e24e.
- **The hint of a resize key says "Resize window down",** because red makes it from the name of the action. Commit 4dc4a179.
- **The last row of an agent's preview is cleared before it's drawn.** The new pin leaves room for text there, and letters of the file underneath stayed. Commit a9794a18.

- **OpenAI refused Ada's review of the fix for renamed files** as a possible security risk (2026-12-26). A Claude of another model that didn't know the author's reasons read it instead and found no mistake in it. I read it too.
- **A removed file that's still open counts as unsaved in the port** (41f2220e). Following Rust red would lose the text at `:bd`, although its message says that the file is kept as unsaved.

## New bugs in your installed red

All of them are at the top of `BUGS.md`. The third session lists more in `STATUS-plugins.md`.

- **Text from the shell can disappear.** After `red <(git diff)` or `… | red /dev/stdin`: change something, `:w` (refused), `u`. Then the window is empty and counts as saved, so `:q` doesn't ask. Another `u` brings the text back. Save such text under a name of its own first, for example with `:w diff.txt`.
- **A named pipe freezes the editor.** `:e PIPE`, or an open file that somebody replaces by a pipe, waits until another program opens it. `echo > PIPE` in another terminal frees it.
- **"Overwrite" in `:diffdisk` can replace a version that you never saw,** if the file changed again while the dialog was open.
- **Closing the terminal's window, or `kill`, loses what you typed since the last snapshot.** `red --resume` shows the text without the last words. Port plugins confirmed it with the installed red. Save before you close the window. The port keeps every word.
- **`:s foo` saves the text to a new file named `foo`**, although it is a mistyped substitution in Vim. You decided on 2026-12-25 that this stays, so the port does the same.
- **Ctrl-C during a repeat such as `50000.` types stray letters,** one for every round that's left. `u` takes them back.
- **Starting a detached session again after a crash deletes its unsaved text.** `red --detach` starts over in the same folder, and your second edit removes the old snapshot. Until it's fixed, run `red --resume` first.
- **What you type at the end of a very long paragraph can land below the window's edge.** An example is 750 letters without a line break in a window of 80 by 24. Nothing gets lost. The port does it too until the next pin: the repair is on `catch-up` (6287ebdc) and changes shared recordings.
- **The guided tour of `:tutorial` stays at "press u to undo".** `:tutorial next` goes on.
- **A damaged PNG in a Markdown file crashes red 0.17.0,** also when the picture comes from a web address. So somebody else's file can end your editor. It takes a PNG made for that. `markdown_images = "off"` avoids it.
- **red 0.17.0 crashes on a Markdown table with a split flag,** such as ``🇦`🇧🇨`|`` followed by `-|`. It's rare, but red ends as soon as it opens such a file. `--resume` works afterwards.
- **Saving with a formatter can write another buffer's text,** in an unusual order of steps.
- **`:bd` closes a file that you've just removed in the file tree without asking,** if nothing in it was changed before, and then its text is gone. `:q` keeps it for the folder. Tried with 881ac1915, and the code is the same in 0.17.0 and 0.18.

## Questions for you

They also wait in `QUESTIONS.md`.

1. **The public repo:** one fix is waiting, the newer checkout action. I'd collect more before I ask for a second push.
2. **Releases of the port:** where should they come from, and who signs them? `:update` is ready, but it needs an address and a public key. The repository is private, so its releases can't be downloaded without an account. This can wait until the port gets packaged at the end of phase 11.

## In short

- **Phase 3 is finished,** with all of 3a to 3d merged and checked. Its results are below. **Phase 4, "Everyday editing", is finished too:** pickers, the command palette, macros, comments, the mouse, multiple cursors, shell commands, themes and more. Only the comparison of its speed is missing. **Phase 8, "Markdown and images", is running:** the editor draws Markdown and moves in it, with tables, hidden markup, folded front matter, formulas, task lists and the outline. Links can be followed. All 223 Markdown recordings pass. Pictures are being connected. Mermaid diagrams stay as text for now. **Phase 9, "Detach", is almost finished, and phase 11 is running:** see above. Completion works too, from Port syntax, and its Linux run passed.
- **Try it:** `blood build red.main --release -o red-blood`, then `./red-blood FILE`. It works from any folder, and so does `blood run` inside `red/`. It edits, saves, notices changes on disk, and `--resume` brings the edits back after a crash.
- **The repository:** `codersauce/red-blood`, private. Until 2026-12-25 it was called `red-port`, and the old address still leads there. So nobody may create a repository called `red-port` in `codersauce` or `fcoury`. The local folders keep their names. `tools/push` after merges, or `tools/push BRANCH` for a branch of your own, both over HTTPS with GitHub's command-line login, which the user approved. The Git config and the SSH settings stay as they are.

## Results of phase 3

### Checks

The first two rows and the recordings of 3c are from phase 4, at the commit named in each. The rest is from the end of phase 3.

| Check | Result |
|---|---|
| Tests on macOS | `red` with all of phase 4 (7c17525): 3,079 of 3,084. One waits for question 1, four plugin tests fail on purpose until `red plugin test` and `try` work. Everything at 15a1aa7: red 2,879 of 2,883, vimlet 19, tty 20, langpack 5, grammars 1, 1 skipped. Four plugin tests fail on purpose until `red plugin test` and `try` work. |
| Linux arm64 (5f53cab) | All packages passed, now with `red/editor` and `red/ui` |
| All recordings of phases 3 to 6 so far (2fdd983) | 1,447 of 1,532. The other 85 belong to later phases (Helix mode, Markdown, completion, the tutorial), except for the four in question 1. |
| Recordings of 3a and 3b | 285 of 285 |
| Recordings of 3c (d91dae1) | 961 of 963, with the new ones of dialogs and the prompt. The other two draw Markdown tables, which comes in phase 8. |
| Killing the editor while someone types (phase 4, with the child programs) | 550 of 550 runs brought everything back, 231 of them after a trap, and 17 from the last snapshot because the first `--resume` was killed too |
| The other crash tests in `PLAN.md` | All passed: a record that crashes the replay, one of an unknown kind, one that doesn't fit the text, and old sessions that have to stay. Two of them also with a settings folder that is a link. |
| The finished editor in a terminal, `tools/check-editor` | All 9 passed: `:!`, a filter, Ctrl-C, quitting with a program still running, the file picker, choosing a theme, an idle editor that needs no processor time, too few file handles, and a start that fails halfway |
| Session files next to Rust red's | 200 of 200 agree. Rust red runs without plugins there, because with them it scrolls one row further in two runs. |
| Random editing keys next to Rust red | 600 runs with 88,604 keys: no difference in text, registers or undo. 24 runs stop at something else, listed below. |

### The changed recordings

45 recordings got new values in the commit for improvement 9, because red's own actions now do what the same keys do. Most of them fill the registers `-`, `1` and `"` now, or leave Visual mode after deleting or pasting. `red/fixtures/as-keys.tsv` has the list.

- **39 agree with Neovim** in text, line, mode and registers.
- **4 can't be compared:** three use two buffers (`test_buffer_delete_requires_force_for_dirty_buffer`, `test_dirty_isolated_per_buffer`, `test_undo_history_is_per_buffer`), and the first step of `test_visual_line_selection_uses_buffer_lines_after_scrolling` has no key.
- **2 differ from Neovim,** as Rust red's keys do too: after undoing a deleted block, the cursor is one line lower (`test_undo_visual_char_line_and_block_delete-2`), and Enter on an untouched indented line leaves one line less (`untouched_generated_indent_is_removed_on_escape_and_carried_across_enter-2`).

The 45 by name:

- `delete_word_action_preserves_line_breaks_and_deletes_through_eof`, and `-2` to `-6`
- `visual_paste_matches_selection_and_register_kinds`, and `-2` to `-9`
- `deleting_default_register_writes_system_clipboard`, `dot_repeats_trailing_actions_from_a_compound_visual_indent_mapping`
- `test_buffer_delete_requires_force_for_dirty_buffer`, `test_change_line`, `test_change_word`, `test_delete_at_end_of_file`, `test_delete_char`, `test_delete_current_line_yanks_for_linewise_paste_before`, `test_delete_line`, `test_delete_word`, `test_dirty_isolated_per_buffer`, `test_paste`, `test_redo_stack_clears_after_new_edit`
- `test_undo_delete_current_line` and `-2`, `test_undo_delete_range_and_word`, `test_undo_does_not_create_new_undo_entries`, `test_undo_history_is_per_buffer`, `test_undo_indent_and_unindent`, `test_undo_paste_and_paste_before`, `test_undo_redo`, `test_undo_visual_char_line_and_block_delete-2` and `-3`
- `test_visual_line_selection_uses_buffer_lines_after_scrolling`, `undo_tree_preserves_and_traverses_sibling_branches`, `untouched_generated_indent_is_removed_on_escape_and_carried_across_enter-2`
- `test_delete_char_with_emoji`, `test_delete_emoji`, `test_delete_word_after_zwj_grapheme`, `test_visual_delete_removes_entire_zwj_grapheme`

**The two of the 47 that were left out** don't belong to improvement 9. I had counted them by mistake:

- `generated_indent_cleans_up_when_insert_mode_moves_to_another_line`: after `o` on an indented line, Down should remove the untouched indentation. The recording and Neovim agree on that, and only the keys in Rust red leave it. So the recording is right and stays. The port does that now.
- `open_line_commands_continue_comment_leaders-2`: `o` continues a comment. That works since phase 4.

38 more recordings are marked as "Helix mode, never", which you approved.

### Differences from Rust red

`PLAN.md` lists all of them under "Differences from Rust red". What's new in 3c and 3d: editing actions fill the registers, dot after joining a selection works, a full disk doesn't cut off a file, `--resume` keeps edits up to the last key, and `gv` doesn't select a line break too many.

**Bugs of Rust red that end the editor or lose work** are at the top of `BUGS.md`. Phase 3 found three: `o`, an arrow key and Escape crash it, `vjJ.` ends it, and `--resume` can drop a folder's notes. A fourth loses typed lines when suggestions are open: `2ob`, Escape adds one line instead of two.

### Speed next to Rust red

In turns on the same Mac, Rust red measured before and after the port. Rust red also loads plugins and highlighting, which the port doesn't have yet.

| | Rust red | Port |
|---|---|---|
| Typing, the slowest 5% | 1.8 to 2.4 ms | 2.1 ms |
| Typing in a file of 60 MB, typical and slowest 5% | 20 and 45 ms | no single key above 40 ms |
| Start | 93 to 116 ms | 35 ms |
| Search, the slowest 5% | 5.7 to 7.8 ms | 1.2 ms |
| Processor time for 200 scroll keys | 500 to 850 ms | 270 ms |
| Output for 200 scroll keys | 2,135 to 2,156 KB | 1,379 KB |

**Phase 4 isn't settled yet.** On 2026-12-24 I timed both editors twice in turns, but this Mac was too busy (load 43 to 65). The slowest 5% of the same editor varied up to tenfold, so they say nothing. Only the typical times are worth a look, and they need a repeat on a quiet Mac:

| Typical time per key, two runs | Rust red | Port |
|---|---|---|
| Typing | 1.9 and 1.6 ms | 2.0 and 2.5 ms |
| Search | 3.6 and 1.9 ms | 1.4 and 2.3 ms |
| Pickers | 0.8 and 0.8 ms | 1.1 and 1.3 ms |

Pickers were slower in both runs. That's the one to check first.

**One thing was slow and is fixed:** in very big files, the snapshot every five seconds stopped the editor for up to 437 ms.

### Known view and cursor differences

`tools/compare-keys --edit` still counts all of these. None of them changes the text, a register or the undo tree. All that are left are on purpose.

The seeds are those of `tools/compare-keys --edit`, with the shortest known keys.

| What | Seeds | Keys | Rust red | Port | Cause |
|---|---|---|---|---|---|
| Cursor or sideways scrolling after `gv` | 70146, 70167, 70272, 70341, 70459, 70469, 70482, 70531, 70544 | `v U g v` on the last word of a line | also selects the line break | selects the word | On purpose, as in Neovim (`BUGS.md`) |
| The `>` mark in `tools/compare-sessions` | 9, 17 | `U`, `~` or `r` over a selection | is one character further | stays on the last character | On purpose, the same difference as in the row above. Without that one condition in `red/editor/edit/anchors.blood`, seeds 9 to 17 are all equal |
| `skipcol` after `O` or Enter | 70216, 70253 | `o Escape 312a) Escape O`, window 30 by 9, `scrolloff` 99 | the first line starts in its middle | it starts at its beginning | On purpose (`BUGS.md`) |
| `skipcol` after `0`, `^` or `$` | 70274, 70342, 70381, 70586 | `0` in a partly scrolled line | keeps the offset | goes back to the start | Known since 3b, see `PLAN.md` |

The other eight aren't differences of this kind. In 70035, 70206, 70244 and 70545, Rust red ends with an error at dot after joining (`BUGS.md`, top) and the port goes on. In 70039, 70083, 70327 and 70572, a text object needed a syntax tree. That's merged, but these seeds haven't run again yet.

Five more that were on this list are fixed: 70195 (`12u` with a split window), 70023, 70517, and those after `Ctrl-d` followed by a change of mode (`f85c438`).

### Reviews

OpenAI refused six of Ada's reviews of saving and sessions as a security risk. Another Claude model or this session did those instead, and found nothing that loses work. Everything they found is fixed, except that a network disk can report "full" after a save, as in Rust red.

### The forecast

Phases 4 to 11 without phase 5: about 27 to 55 hours of Codex and 20 to 40 hours of Claude, now spread over up to three sessions. `PLAN.md`, "Forecast", has the numbers behind it.

### Ideas worth a look

From `IDEAS.md`, none of them built:

- **Random keys in red's own tests.** You want this one later, in red. It would have found two of the crashes above.
- **Workspace search without an index in red.** It saves a crate and a background thread, but searches in big folders take longer.
- **One test program instead of 16 in red.** The tests build faster.

## The other sessions

- **Port syntax** works in `~/code/red-port.syntax` on phases 5 and 6, and keeps its state in `STATUS-syntax.md`. The program service (`ca215f8`), downloads (`863c3e0`), language servers with Copilot, and installing language servers (`ce7941e`) are merged. Next it takes what's left of both phases in `red/editor`, one area at a time.
- **Port plugins** works in `~/code/red-port.plugins` on phase 7, and keeps its state in `STATUS-plugins.md`. Plugins load and run in the program. Panels and workspaces come next.
- **Port agents** works in `~/code/red-port.agents` on phase 10, branch `phase-10`, and keeps its state in `STATUS-agents.md`. It writes most of it itself, first `red/agent` and `red/providers`, which don't need the editor. It hands over whole areas, and its jobs are called `agents-*`.
- **This session owns `main`:** it reviews, checks and merges what the others finish, and pushes. It never changes their worktrees or branches, and reads their lists of files before it starts an area.
- **Jobs:** the jail allows 20 at once. This session keeps to 6. Its pins and packages only change with the user's OK.
- **The Mac is full.** One full test suite at a time, and no higher time limits.
- **Changes here that could break their work,** in a shared file, get a line below:
  - `red/syntax`: tests that compare trees use `Documents.without_time_limits()` (f2f3e0a). No code changed.

## Open

1. **The public repo** `fcoury/red-blood-libs` has one commit, `91547cc`. [Its first run on Linux x86-64](https://github.com/fcoury/red-blood-libs/actions/runs/51500171102) passed. It covers the libraries as of `76b7862`. Later changes to them, and all of `red`, haven't run on x86-64. Every later push needs the user's OK. `tools/linux/workflow.yml` has the newer `actions/checkout@v7` for then.
2. **13 finished job folders** in `.jobs` can't be cleaned, because workers left extra files in them. They take space but do no harm.
3. **Two tests can hit the 30-second limit** on a very busy Mac: `resident memory stays bounded over 20000 edits and questions` and `rust indents after edits agree with Rust`. The full checks use `--timeout 120`.
4. **The test in `red/syntax` that failed once** (24 December, 10:15) ran into the time that red allows for a parse: 1.5 seconds, and 25 ms for an indentation. On a busy Mac that isn't always enough. The parse is then refused, as in Rust red, and tests that only wanted to compare trees failed with it. I don't have the name of the test from that morning, but with the tests slowed down on purpose (`taskpolicy -b`), `sample edits` and `resident memory stays bounded` failed in the second run. Those comparisons run without the limit now, as the recordings do, and the limit keeps its own tests. Commit f2f3e0a.
5. **`red/editor` isn't fully tested on Linux at the moment.** Its tests take more than the 300 seconds or 8 GB that `tools/linux/check` allows, and the check ended without saying so. The plugin session changes it to run the tests in parts, and to fail if the last line is missing.

## Killing the editor while someone types

`tools/crash-red --runs 200 --from SEED --at-once N` starts the port, types random keys, kills it or makes it trap, and resumes. Rust red's replay program says what the text has to be.

**The 3 of 200 runs that seemed to lose their last edits** (seeds 5038, 5040 and 5149, with 24 editors at once) hadn't lost anything: those keys had not reached red before the kill, because it hadn't started on them yet. The old check expected every key typed more than 0.25 seconds before the kill, and a Mac with 24 editors is slower than that.

- **How the tool measures it now:** the killed editor is a copy of the port that writes a mark before and after each key. The text that comes back has to hold every key with an "after" mark, and may hold none without a "before" mark. The tool also counts the bytes that still wait in the terminal.
- **What I can't show:** the journals of the three original runs weren't kept. A repeat of them passed.
- **Seeds 20091 and 41041** were reported as not ending in time. The tool had waited only 30 ms, and waits up to ten seconds now.

## How to check everything

- `blood check`, `blood lint red pkg/grammars vimlet pkg/tty`, and `blood test P --timeout 120` for `red`, `vimlet`, `pkg/grammars`, `pkg/langpack` and `pkg/tty`
- `tools/play-recordings` has to end with 285 passed, 0 failed, 55 left for later. `red/fixtures/later.tsv` gives the reasons.
- `tools/play-recordings --3c`: 886 of 888 pass, the other two need Markdown tables.
- Don't run `play-recordings`, `blood build` and `blood test` for the same package at the same time. One of them stops with "superseded".
- `tools/compare-keys --runs 2000 --from 20000`: 1,992 passed on 2026-12-23. The other eight stop at `0`, `^` or `$` in a partly scrolled line, a known difference.
- `tools/compare-keys --edit --runs 600 --from 70000` types random keys that also change the text. The last line counts what differs: only `vtop`, `cx`, `skipcol` and the like may appear there. `--shrink SEED` finds the shortest keys of a difference.
- `tools/compare-sessions --runs 200` compares the session files that both reds leave behind.
- `tools/recorder/record-as-keys --check` plays the 45 recordings of improvement 9 with keys in Rust red. `tools/time-letters` times typing in big files, and `tools/compare-packs RUST_RED PORT` compares `red plugin`.
- `tools/crash-red` kills the editor, see above. `tools/check-recovery` runs the other three tests under "Crashes" in `PLAN.md`, except for the detached session of phase 9.
- `tools/check-linux` for Linux arm64. It names the packages that still contain `todo.port`, and runs their tests too.

## Learned, not written down elsewhere

- **The jail's checks run in a sandbox without file events.** Tests that need them carry `@tag("file-events")`, and checks in `tasks/` use `--skip-tag file-events`. Before that, a worker built a second file watcher to get its check to pass.
- **Signatures change under parallel jobs.** After every merge run `blood check` on `main`: two jobs that pass on their own can disagree, as with `PendingFiletype`.
- **Workers get the last commit.** Merge and commit what a job needs before you start it.
- **A job that OpenAI stops as a security risk** isn't sent again in other words. The main session does that work itself, as with the review of `red/system`.
- **A package that provides C-backed services in tests** needs `ffi: Ffi {}`, and every `Dep` on it `allow_ffi: true`.
- **Tests of dialogs and file types** need a fixed clock and `HOME`, because Rust red had both while recording.
- Run red's own tests only through the recorder, which gives them an empty home folder. The user's config is never committed.
