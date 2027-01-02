# The third port session: phase 7, "Plugins"

In `~/code/red-port.plugins`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2027-01-01.

**Files I'm changing** (`mermaid-readers`): `pkg/merman`, `pkg/merman_ascii`, `pkg/merman_parse`, `tools/recorder/merman` and the Mermaid entry in `BUGS.md`.

**For a later package: `mermaid-sorts` 54f1d3ed,** on top of `mermaid-readers`. The actors in the text form of a sequence diagram are sorted by Blood's own sort, with a recording of 900 actors. Checked so far: the 68 tests of `pkg/merman*`. Not run: `red/ui`, `red/plugin` and the recordings of the editor.

**Ready to merge: `mermaid-readers` 289d30a3,** from 7e441772. Checked on exactly this commit: all tests of `pkg/merman*` (68), `red/ui` (457) and `red/plugin` (743), and all recordings of the editor with `--all` and `--plugins`. The only differences there are the known ones: 253 recordings with terminals, and step 67 of `indent_guides_dashboard_lua`. The most memory was 2.6 GB for the tests and 14.0 GB for building the player. Of 7,600 ordinary diagrams, 7,397 are the same as merman's.

Five places where Rust red draws an ordinary diagram and the port doesn't, or draws another one:
- blanks at the end of lines in flowcharts, and a comment before the first line of a timeline
- a state that several frames name belongs to the last one
- a flowchart without a direction goes from top to bottom
- `accTitle` and `accDescr` in class, state, C4, architecture and Gantt diagrams, also with braces
- texts on the lines of architecture diagrams, such as `a:R -[reads]-> L:b`

And one where the port drew more than merman: very long chains. Now both end at 505 boxes from left to right and 735 from top to bottom.

Random diagrams with few names and all documented syntax found more of the same kind, repaired too:
- state diagrams: one start and one end for each frame, several notes at one state, empty frames, texts on a choice or a fork, `direction lr`
- class diagrams: classes that are named again, types of types, names of several words
- block diagrams: shapes, labels and widths on both sides of an arrow, and statements over several lines
- flowcharts: a `subgraph` that's opened again

The recordings are in commits of their own, and no old one changes.

**Closed: `mermaid-limits` (24de6fbf),** merged into `with-helix`. In it:
- Limits for the steps and the memory of a diagram, and the drawing runs beside the typing.
- **Nothing gets lost silently:** a drawing in which an edge, a label, an end sign or a frame would be missing or wrong is refused with the reason, and the source stays visible. Of 2,800 ordinary diagrams this refuses 629, all of them drawn by merman. 1,163 are the same as merman's, and 1,003 are complete but look different.
- The ER parser is ported anew, and names, titles and arrows are read as in merman.
- Recordings of 700 ordinary diagrams and 131 rare options from merman 0.13.1. No old recording changed.
- The licence texts of what merman and dugong contain of others.

**Merged: `mermaid-last` (a6d435e1),** a small repair, is in the twentieth package (`with-helix` c30d6ef6). Its Mermaid tests pass on Linux x86-64 too, and the slowest diagram there is at 10.4 times the median (limit 20).
- A Gantt chart with letters such as 年 in its `dateFormat` can't end the program any more.
- Three costs are counted that weren't: the digits of very small and very large axis numbers, a mind map node that stays open over many lines, and each token of a sequence diagram.
- The test of the steps has five parts now, each far below the time limit. All diagrams, all widths and the factor of 20 are as before.
- 303,229 diagrams look the same as before the repair. 1.8 million random ones with unusual letters in the settings: none ended the program.

**In the twenty-second package: `mermaid-routing` (d2a8f1c7),** merman's layout and routing, joined on `next-package` 9c9e8eaf. It has `mermaid-last` a6d435e1.
- **New since ac2ea7ed:** merman's date formats are ported completely (names of months, AM and PM, offsets, excluded days in the chart's own format), with 14 new recordings in a commit of their own. Before, 02:30 PM was drawn as 02:30. No old recording changed.
- A new random test covers settings with letters from many scripts, in every kind of diagram.
- **All recordings were played on exactly this commit:** 3,426 of 3,679 passed, and the other 253 are the ones with terminals, which this player can't play (the same 253 as before). With plugins, 453 of 454 passed, and the one that fails is the known `indent_guides_dashboard_lua`, step 67.
- All nine steps are written, and the old routing is gone.
- **`a_review` in `explores.jsonl`:** it ran into the player's time limit at step 74 once, on f921dba0. On d2a8f1c7 it passed 13 of 13 times, so the cause of that one run isn't known. `explores.jsonl` passed three times there and `flare.jsonl` once, without a failure.
- Port core has read the branch and has no findings.
- **Three recordings in `flare.jsonl`** failed on f921dba0 too (`no_line_numbers`, `other_sizes`, `the_model_is_gone_while_it_answers`), because of new words in the manual. They pass on d2a8f1c7, which has the repair from `with-helix`.
- **For reading:** `.jobs/mermaid/reading.md` says which file comes from which of merman's, what's left out or different on purpose, where the budget is paid, and the licences (nothing new).
- **The 2,800 ordinary diagrams** at a width of 100: 2,779 look exactly like merman's (1,163 before), 5 are refused by both, and 16 only by the port (629 before). None is drawn differently. Of merman's own 429 examples, 428 are the same and one is refused by both.
- **The 16:** a label stands right behind an end sign, such as `o│oplaces` or `◆error`. The stricter rule for this stays, as decided.
- **600 random flowcharts** with all shapes and directions, at widths of 60 and 200: all that merman draws are the same.
- All 1,412 recorded graphs get merman's places and lines. No old recording changed. 18 new ones are in a commit of their own (f921dba0).
- The slowest diagrams take about a quarter to half of the original's time. One case in the cost test is shorter now, 700 boxes in a row instead of 1,100, because merman's own limit refuses the longer one.
- **Still different:** some states with several descriptions, and six parsers (flowchart, class, state, block, architecture, C4) that draw many invalid diagrams which merman refuses.

**The seventeenth package is merged,** with `block-start-exception` and `marks-after-undo` from below.

**The fifteenth package is merged** (fbf1b8b0, 2026-12-30), and the user has said yes to its ten recordings. **Its round was through on 730763a0 and 9b1fc966** (`typing-bundle`). The two differ only in test code, a fixture and notes, and give the same program (d2878627). Everything passed. Ten recordings of `completions.jsonl` with an undo while typing count with the port's own values from the undo on. The table is in `.jobs/typing-bundle/table.md`, and Port core has it.

**The 16 new `compare-keys` seeds of that round are looked into,** and e352852d has them all in the same way.
- **7327** (`--more`) is repaired on `macro-limits`, see below.
- **Bugs of Rust red in `BUGS.md`:** 7338, 7386, 7394, 7431, 7499 and 7581 (`q` and `@` lost after `gc`, `gq` or `gJ`), 7408 (no range after `gJ`), 7321, 7574 and 7557 (`gv` a column too far after `~` or `r`), 7476 (`.` after a macro that undoes).
- **In `PLAN.md`:** 7424 and 7402, a last line about as tall as the window with a scroll margin. 7402 fits, but its cause isn't followed in the code.
- **Only in the recorder:** 7347 and 7366. In a real terminal both show the same.

**Rule since 2026-12-29 (Port core): a frozen commit needs all recordings,** so `tools/play-recordings --all` and `--plugins` beside the last package's results, not only the tests around the change. Without `--all`, `play-recordings` leaves out whatever phase 3b didn't need yet, such as recordings that change text. The "518 of 518" therefore says nothing about most of them. The same was missed twice that day: `found.jsonl` on `marks-after-undo`, and `completions.jsonl` on `undo-in-open-step`.

**Merged: `block-start-exception` (b29ddfb5, pushed), the seventeenth package.** It has main 89119c76 (Blood 0.0.28, the sixteenth package), the selections of `marks-after-undo` with `marks-after-join`, the exception for two recordings, and the tools' branches 9cb205a8 and 1221abb6. The ends of the last selection stay right after joins, undo, redo, changes in place and a dot, as in Neovim. **The complete list ran on exactly this commit on 2026-12-30, and all of it passed.** Port syntax's part passed too. The table is in `.jobs/marks-after-undo/table.md`, and the text for the pull request in `pr.md` beside it. Port core tells the user about the exception, and they can object until the merge.

**An earlier run of the list, on 89fea366** (2026-12-29, Blood 0.0.25), had the same results. The scripts are in `.jobs/marks-after-undo/s16`, and take the Blood version from the commit.

**`compare-sessions` has nine known seeds on this branch,** all accepted by Port core. New are 1 and 37 (the column of `'>` after `V`; in 37 `u` also brings back the older selection, as in Neovim) and 12 (`u` brings back the older selection, with a line that `P` had put right above it, see "text right above a selection" in `BUGS.md`). 39 was known, and the port now keeps the block on its line after `12g~~`, as Neovim does.

**For the pull request:** a wrong range that an older package saved stays wrong after the update, until the user selects again.

**Two recordings of Rust red will differ, each in its last step:** `comment_and_change_case_of_a_block` and `comment_and_replace_a_block` in `found.jsonl`. After `U` or `r`, `gv` has the block's own columns, as in Neovim. An exception for exactly these two steps is one commit on `block-start-exception` (09e4d94e), on top of ee610c84, with the reason. Its tests pass, and the two recordings play with it in the complete list. Port core has read it. It rests on the user's standing rule for recordings where Rust red clearly has a bug and Neovim shows the right result. Port core names it to the user, who can object until the merge. The older branch `selection-exceptions` isn't needed any more.

**`edit_core_tests` found a mistake in 1a3f0465:** a new text of the same length with its line breaks elsewhere could put `'<` on the line below. Repaired in 33296dd4, the test is unchanged. An earlier list of tests was my own choice and left out `comments_tests`, so now all of the editor's tests run.

**Not in the branch: `gq-range` (fd6b4c8c).** After `gq` over several lines, `gv` takes a line too many, as in Rust red (`BUGS.md`). The repair finds the ends by comparing text, which can be wrong. Port core looks at it after the seventeenth package.

**NOT READY TO MERGE: `macro-limits` (53c542bd, pushed, with ee610c84 in it),** for a bundle after the selections, on top of `marks-after-undo`. A macro that reaches the limit of 10,000 keys, nests too deep or meets an empty register only ends, as in Rust red. Port core has read it. The round on c56fe3a5: check, lint, all recordings, `crash-red` (200) and `check-recovery` as expected, the editor's tests except for the two block recordings, and `compare-keys` with 0 to 299 and 7300 to 7599. Only `BUGS.md` has changed since. The round runs again on top of the merged selections, in Port catch-up's `after-selections`.

**Three new `compare-keys` seeds in 7300 to 7599 come from `marks-after-undo`,** not from the macros: 313cc65e has them in the same way, and that branch hadn't played these numbers before. Port core has accepted all three.
- **7497** (`--edit`) and **7493** (`--more`): `u` brings back the selection that belonged to the text, as in Neovim.
- **7315** (`--more`): after `J`, Rust red has moved the start of the selection to the start of the line (`BUGS.md`), the port and Neovim keep it on its character. The `:s` that splits the line afterwards moves the start along in Rust red and in the port alike.

**`compare-selections`** (a643c467, pushed, with 33296dd4 in it): the new tool against Neovim, for the same package. Seeds 1 to 1700 are used, and the next run starts at 1701.

**New differences from Rust red in `compare-keys`, all explained and accepted by Port core on 1a3f0465:** `--edit` 60, 67, 101, 125, 7128, 7130, 7131 and 7299, `--more` 90, 210 and 7192. The port has Neovim's lines and ends in all of them.

**Seeds that `compare-keys` has used in rounds:** 0 to 299 in every round, and 7000 to 7299 for d0f009ee, b11f824f and e352852d, each with `--edit` and `--more`. 7300 to 7599 are used for 730763a0 and c56fe3a5, 7600 to 7899 for b29ddfb5, and the next round takes 7900 to 8199. In 7600 to 7899, 13 differ. Only 7600 comes from the selections: after `Vgc`, another selection and a `.`, the port keeps the user's selection, as Neovim does. The other 12 are the same on `main` and known. What differs in 7000 to 7299 is all known (`BUGS.md`): 7188 is `.` after `J` on a selection, 7242 is `gv` right after `gJ`, 7140 and 7274 are the lost `q`, and 7009 is a range that Rust red makes one line too long.

**The second Mac's round for `count-bundle` is through, on e352852d.** Everything passed. The only change from d0f009ee, the same without the repair, is seed 7197, which agrees with Rust red now. The table is in `.jobs/count-bundle-e352852d/table.md`, and Port core has it. The start isn't slower than in the twelfth package: three runs each gave 69 to 75 ms there and 75 to 78 ms here.

**The second Mac's round for the bundle of the thirteenth package is through, on b11f824f.** Everything passed, with no new difference from Rust red. `check-unsaved` has 18 scenes now, and all pass with the finished program. The table is in `.jobs/next-bundle-b11f824f/table.md`, and Port core has it.

**The second Mac's round for the twelfth package is through, on 85945c8a.** Everything passed, with no new difference from Rust red. The table is in `.jobs/next-bundle-85945c8a/table.md`, and Port core has it. `red/session` needs no special number of jobs any more. It's merged with PR 53.

**The second Mac's round for the move to Blood 0.0.25 is through, on 7cea2354.** No new difference from Rust red, nothing slower when saving, no more memory worth naming. The table is in `.jobs/blood-25-pull-request/table.md`, and Port core has it. Two things stay for the bundle after the move: Port speed's split of the slow tests in `red/session` (d6347dc5, measured), and the scene in `check-unsaved` that can kill red between the new file and its record in the journal. Port core asks the user about changing that check.

**The second Mac's round for the tenth package is through, on 9715a864 and a724cacf.** The table with every result is in the text of PR 51. Nothing in it is a new difference from Rust red. `crash-red --start --big` failed once, 1 of 278: 3,040 repeats of that case never missed a key that red had finished, and then the whole check passed three times. The cause is likely, not proven, because the failed run's marks are gone.

**In next-bundle: `start-waits-for-marks` (17b77d6e),** for the bundle after the move to Blood 0.0.25. `crash-red --start` waits until red has finished the typed keys, instead of half a second. The user said yes on 2026-12-28 (question 4). It still finds a red that loses finished keys, and it prints how long the slowest one took.

**The complete round for the ninth package is through, on 75008070.** Nothing in it is new or unexplained. Every result, with its commit, is in the text of the pull request, which Port core opens. Only the times of `time-flare` come later, from Port terminals. The first round, on 0eef93c0, found two mistakes:

- **Red went on without its terminal** if that closed without a hangup signal. Port syntax has repaired it (`closed-terminal`). The installed eighth package still has it.
- **`texts_beside_terminals` searched what red had sent** instead of the drawn screen, and red only sends the cells that change. Repaired on `checks-read-the-screen` (a2a108ae, in 75008070), together with eleven more waits.

**In `main` with PR 49: the bundle 0446e582, after a complete round on the second Mac.** Every result, with its commit, is in the text of the pull request. Nothing had to be repaired in the port itself. Two things around it were:

- The list in `every_action_tests` still had Flare's `GuideAnswer`, which red handles now (234e3333, in the bundle).
- The formatter's recording `a_program_returns_other_bytes` depended on which program was faster. The user has said yes (2026-12-27) to a stand-in that reads its input first (b84bec4b, in the bundle). On Linux under load the old one failed 22 of 2,000 times, the new one never.

- **Explained:** `agent_terminals/calls_tests` and `windows_tests` together were stopped at 24 GB, because Blood builds the whole folder from 19 chosen tests on (`BUGS.md` on `compare-without-updates`). It's the same on c401efe6. `tools/test-parts` avoids it when it runs the whole editor.

**In the ninth package's bundle: `compare-without-updates` (df6b9685).** It also has `tools/check-preferences`, which the rehearsals of packages ran from an ignored folder until now, and the rule about Blood's memory. Since red 0.18 is out, the pinned Rust red finds it online and says so in the last row, so `compare-terminals` failed in all nine scenes. The home that the checks share now switches that off for both reds, and `time-plugins` has a line of its own. Tried with it: `compare-terminals`, `check-sessions`, 20 runs of `crash-files`, and five checks of `check-editor`. Not tried: the speed tools and `check-older`. **With the next pin:** switch it off in `tools/recorder/record-sessions` too, which starts a finished Rust red normally.

**In `main` with PR 48: Flare, switched off in a normal build** (`flare-off`, 422a448d). The setup of Rust red in `~/port/big` on the second Mac ("setup and patches 50408947710f") is `main`'s too since then.

**In `main` with PR 49: `crash-red-differences` (22d6d061).** The user has said yes (2026-12-27). A known difference from Rust red no longer hides lost work, and `--looked-at 80` names the one that's understood. In the bundle: 200 normal runs, 60 with `--big`, and 278 checks each with `--start` and `--start --big`, none failed.

**Waiting for the user, in `IDEAS.md`:** reading a saved file back before saying "written".

**In `main` with PR 45 (da4864c6): `find-text` and `safe-saves`.** `red --resume` finds crashed files and texts without a name again. Saving syncs the text, notices a file that another program replaced, and repairs only its own broken file. A key that saves and quits stays if the save fails, and a damaged saved workspace is kept.

**The complete run of 38f9a085, the commit of PR 45, on the second Mac found nothing to repair:**

- All 1,546 editor tests and the other packages pass. `red/system` had one timeout in the first run and none in the second.
- `red/session` passes with `--release` and in the Linux container. Built as in the CI, 4 of 197 tests take longer than 30 seconds on that Mac, and the same 4 do so on `main`.
- `check-editor` 48 of 48, `check-sessions` 15 of 15, `check-tty` complete. `crash-red`: `--big` 200 of 200, `--start` and `--start --big` 278 checks each.
- `crash-red` with small files: 199 of 200. Seed 80 isn't lost work, the port has the same text without a crash. After `r`, `gv` selects one character less than in Rust red (`PLAN.md`), so `>gg` indents one line instead of two.

**Explained: two suspicions about crashes.** The reds that stood still in a `write` to the terminal were the measuring script's fault: `Window.read(0)` in `tools/crash-red` reads nothing, so a red that drew more than 1,024 bytes before its save waited forever, Rust red too. And seed 9150 of `crash-files --nameless` lost no finished line: Port agents marked the keys that red had handled, and with PR 45 none of 1,057 finished lines was lost.

**Next:** a look at `terminals` or `flare-terminals`, if Port terminals asks. The complete round on Linux arm64 before the beta is still open. After the beta, `self-check-terminals`.

**In `main`: `helper-names`.** The test of a plugin's helper program names the helper that didn't answer in time and goes on with the others. Only that test changes, and its limit of five seconds stays. It passes on this Mac, and with a limit of 40 ms it names seven helpers. The branch also has the rare programs that only fail when started (`PLAN.md`), and what the next pin means for plugins, files and the file tree (end of `CATCHUP.md`).

**In `main`: e48d40f5 (`removed-files`),** on top of `journal-renames` (f6c021da).

- An open file that a plugin or a language server renames, moves or removes has its new name after a crash. Until now the old one could stay, also after a normal quit. The same goes for a "save as" that fails or gets cancelled.
- An open file that was removed counts as unsaved, so `:bd` asks first. Rust red closes it without asking if nothing was changed before, and the text is gone (`BUGS.md`).
- Ten new tests, which all fail without the changes. The related tests pass on this Mac: sessions, journal, saving, servers, plugins and the text buffer. No test covers one line in `finish_save`, which only runs if the current folder is gone.

**In `main`:** the check that a recorder uses the pinned Rust red (`pinned-recorder`, PR 39), the repair of `setup` for a `target` folder that a Cargo cache has cleared (8f488164), and the warning of recorders if the status lines show another branch than `main` (585b2478). `setup` has run in this checkout.

**In PR 35:** `blood-moments` (red #630, #635 and #636) and `tmux-title` (M7).

**In `main`: 61069e89 (`small-fixes-2`),** for the beta.

- `:qa`, `:wqa` and `:xa` close every read-only preview and quit, as in Rust red. Unsaved text still stops `:qa`, but not `:qa!`.
- `u`, `U` and `~` after a mouse selection from Insert mode leave the cursor where Rust red has it, also after a triple click or if nothing changes.
- 99 new recordings in `red/fixtures/next/mouse_insert.jsonl`. `gv` after `r` isn't among them, because the port differs there on purpose (`PLAN.md`).
- Passed: 59 editor tests on this Mac, 43 small ones and the linter on the second Mac.

**In `main`: de7c2569 (`long-socket`).** A detached session whose socket path is too long gets a message with the path and the limit, before anything starts. Rust red only says "run red --self-check". `install/README.md` has a line about downloads with a browser. Tried with a release build at 103, 104 and more bytes.

**For after the beta: 7b4567b6 (`self-check-terminals`, on top of `terminals`).** W37: `red --self-check` runs a command in a real terminal and says whether that works, and Ghostty's six licenses come along. It stays off `main` until red may depend on Ghostty's library.

**Reviewed: the terminal windows (area E, e5672ca3).** Eight differences from Rust red, found by reading and not run. Port terminals has fixed theirs in f8bd1fb5, which I've read. The one in Port agents' files, terminal output in the agent's context, is fixed on `agent-terminals`, which I haven't read.

**Reviewed for Port catch-up, by reading only:** `macro-quit` (c106ebcb) and Flare up to dade5118 on `flare`, with the terminals and PR 42 merged in. Nothing has to change before PR 43. Two places where Flare doesn't tell terminals from files yet still have to go into `CATCHUP.md` (W34e): `guide_file_windows`, and `file.save_all` in `outcome.blood`.

**Reviewed for Port syntax, by reading only:** the editor's half of the user's shared terminals (1d402df7 on `agent-runs`). One real bug: the agent's command can still start in the same turn in which the user takes the terminal back. That and two small findings are fixed in 9a001a52, which I've read too. Port terminals reviews the editor's half of the agents' own terminals.

**Answered for Port core on 2026-12-26, without code:**

- **A plugin's program that can't be started.** Tried in both real editors on this Mac: a program that's missing or not executable, or whose `#!` line names a missing one, fails at once in the port too, and the rest of the key runs. The port still finds out later, and drops the rest, for a program built for another processor and for a `#!` line with a relative path, a very long one, a folder or a file that isn't executable. My advice is to leave that for the beta.
- **`a plugin hears what went wrong with its helper program`** failed once because an answer took more than the test's own five seconds. The likely reason is load, which isn't proven. The test now names the recording when that happens.

**On the second Mac** my logs and test programs are in `big/.jobs/final`, and Port speed's measurements in `big/.blood/speed` stay where they are. The pinned Rust red for recordings is in `.rust/on-main` of both lanes, with today's setup in the big one.

**Measured for Port agents:** `edit_decision_tests` needs 46.1 GiB on this Mac, on `main` as well as on their branch, and each half of it 27.9. In the CI it passed under 20 GB in PR 36's run.

`first-use` is in `main` with PR 36.

**The beta package of 5dffc412,** installed as a user would and tried next to Rust red on 2026-12-26: `kill -9`, a crash of red itself, detached sessions with a killed window and a killed owner, a full disk (a small image), files that can't be saved, and the whole first walk again. Nothing lost work. Open: macOS may refuse to start the program if the archive was downloaded with a browser, because it isn't notarized. Not tried: that, Linux, real agents, and terminals other than tmux.

**What `first-use` was:** what a first user of the beta would stumble over in panels, plugins, onboarding and `:blood`. I walked through both editors side by side, each with an empty home of its own: first start, tour, Learn Red, help, tree, Git screen, pickers, agent pane, language packs, blood mode, small windows, mouse, and the commands in the shell.

- **The file name above the text was gone after the tour.** Fixed. After a lesson of Learn Red, Rust red loses it too (`BUGS.md`).
- **A click on "Follow" in the agent's header did nothing,** and "new", "clear" and "sessions" left the preview of an edit open. Fixed. `Alt-f` always worked.
- **Nothing said that plugin packages and language packs have to be installed again.** The first start now has a message for that, which stays until it's dismissed and has the commands for up to three of each. That's new and not in Rust red, so the user may want to see the text.
- **Two small oddities of Rust red** in the tour are in `BUGS.md`. The port does the first one too.
- **Everything else looked the same,** except for what's known: the start says what isn't ported yet, and there are fewer commands without terminals.

**Already in `pin-ready`:** `panel-copies` (W16 to W18), `blood-mode`, `blood-pictures`, `symbols-after-pin` and `plugin-purge`.

**The view differences 1344 and 3324** stay, and are in `PLAN.md`: in 3324 Rust red puts the cursor on a wrong row (`BUGS.md`), and in 1344 it moves another window after an edit that changes nothing. 2102 and 2312 match.

**Files with `\r\n` or mixed endings:** 540 cases with suggestions and snippets, 160 runs of a plugin with 30 random edits each and 100 runs of an agent with about 30 each, played in `catch-up` 7d7a5fec and Rust red 9ca8e4c1d with undo, redo and saving. The saved bytes were the same in all.

**What's left of phase 7:** I compared the "Done when" list in PLAN.md with what's there.

- **The 12 bundled plugins of this phase run,** and all 124 calls and 28 events that don't belong to agents have a recording from Rust red, or a check that also passes with Rust red. The last 17 calls and one event came with `rare.jsonl` (16 sessions) and `plugin_programs` in `tools/check-editor`.
- **Session files with plugins turned on:** 22 of 24 random sessions leave the same files (`tools/compare-sessions --plugins`). Seeds 9 and 17 differ in the `>` mark after `U`, `~` or `r` over a selection, also without plugins. That's a known, deliberate difference (263d06e5, `gv` in BUGS.md).
- **`RED_PERF` shows what plugins cost,** with the labels of Rust red. Before, red's own benchmark for the Git screen couldn't run with the port. The time for drawing panels is a part of `render:prepare`.
- **Speed, measured with a load of 20 to 40, both editors in turns:**
  - A callback after moving the cursor takes at most 1.0 ms for 95 of 100 (Rust red: 1.2). The limit is 4 ms. In red's benchmark for the Git screen it's 0.15 ms (Rust red: 0.47).
  - Starting with all plugins takes 86 ms with a text file (Rust red: 77). That's 11% more, and the limit is 25%. Loading the plugins takes 26 ms of that (Rust red: 14), because Rust red loads them side by side and the port one after the other. A Lua state must stay on its thread here, so changing that would be a new design.
  - **With a Rust file the start is over the limit:** 100 to 109 ms (Rust red: 77 to 79), because `render:prepare` of the first frame takes 15 to 20 ms. With a text file it takes 0.1 ms, so it's probably the highlighting. That's not phase 7. The second session knows.
- **Still to do:** the calls and events of agents, which belong to phase 10.

**Merged into `main`:**

PR #29 (d5decc15): W7 (limits for slow text patterns), W15, and the first part of W9.

PR #23 (053cb2e8): N20, N18 and N10. A damaged package no longer stops red, a value that a plugin deleted stays deleted after a crash, and the terminal comes back even if red ends late.

PR #17 (ad8ba844), CI run 51724037856, all green:

- **The review of how red handles requests from program plugins,** by a Claude agent that hadn't seen the code. Of its eight findings six are repaired: two crashes from huge numbers, typing that froze while large answers came in, programs that went on after a closed window, and missing limits. One is the same in Rust red on purpose (companions get red's whole environment, improvement 3), and stored values are Port catch-up's.
- **Red ends in order after `kill`, a hangup or a closed window,** with a second review by Ada and its repairs.
- **101 recorded cases of programs that go wrong:** 54 calls to the companion of a package, and 47 programs that a plugin starts itself. They showed four small mistakes in the errors of the port, now repaired. Three calls to companions differ on purpose, see "Decided overnight".

Before that:

- **PR #12** (9cac8209): what `red --resume` gives back to plugins (B28), and the four scenes for improvement 22.
- **PR #8** (9c435c9c): the screens of the package manager and of the language tools, what plugins ask of language servers, `:plugin-status`, and the mode and cursor that plugins hear of after `o` and `O`. All 47 + 24 + 8 new recorded sessions match Rust red, with one exception for the system's own words, see "Decided overnight".
- **PR #2** (5ead1e21), all of `phase-7`: panels, trees, workspaces and dialogs of plugins, files, searches and Git, `red plugin test` and `try`, packages that load at startup, plugins that are programs of their own, and keys that wait for them.

**With Port catch-up:** B27, B1, B24, B32, the plugin half of B23, and removing `Later.Plugins`. **With the fourth session:** agents' calls and events.

## Files I'm changing

Before each area I read the same list at the top of `STATUS.md` and `STATUS-syntax.md`.

- **`first-use`:** `red/editor/onboarding/parked.blood`, `red/editor/plugins/{events,commands,panel_keys}.blood`, `red/plugin/package/reinstall.blood` (new), a few lines in `red/program.blood` and `red/startup.blood`, and tests next to them.

The fourth session, `phase-10` in `/Users/fcoury/code/red-port.agents`, writes `red/agent` and `red/providers`. I read its list in `STATUS-agents.md` too. Agents' calls and events are its area.

## For the other sessions

- **All, about signals on Linux:** the kernel gives a signal to any thread that doesn't block it, and Blood's `Signals.open` only blocks it on the thread that opens the watcher. Another thread then ends red at once, with its programs still running. So `run_until_asked` in `red/program.blood` blocks the watched signals before any other thread starts (`hold_signals` in `red/program_signals.blood`), and `end_by_signal` unblocks them again. Whoever watches another signal has to add it there. macOS doesn't need it.
- **Second:** the port opens native grammars with `RTLD_NOW`, Rust red with `RTLD_LAZY` (seen in `native_install`). A grammar that lacks a function is refused at once here, and in Rust red only fails when the function is called.
- **Fourth:** `state/pickers.blood` and `plugins/{dialogs,requests}.blood` are yours for the composer.

## For the morning

- **A damaged package stops red 0.17.0 from starting,** also `red --resume`, and even if the package is disabled. `red plugin remove ID` helps. At the top of `BUGS.md`, confirmed with your installed version.

- **363 of Git's file monitors run on this Mac and use 1.9 GB of memory.** Your Git settings switch them on for every repository, and each one keeps running until its folder is deleted. Most belong to repositories and worktrees in `~/code`, a few to temporary folders of Claude sessions. I didn't stop any. `git fsmonitor--daemon stop` in a repository ends its monitor.

- **red 0.17.0 can crash:** dock the conversation with an agent at the bottom, focus its messages, hide it and show it again. Confirmed in the installed version with a small plugin, at the top of `BUGS.md`. Until it's fixed, keep that pane on the side.
- **red 0.17.0 can throw away an unsaved file:** open a commit message in the Git plugin, close it with `:bd!`, change another file, then run "Cancel Git message". At the top of `BUGS.md`. Rust red closes the unsaved file when a plugin asks for its number, that's confirmed. I haven't tried the whole way through the Git plugin.
- **A plugin that undoes its own edit while you type can delete the wrong text** in red 0.17.0. None of the bundled plugins does it by itself. At the top of `BUGS.md`.

## Decided overnight

On 2026-12-24 the user let me decide some things alone until morning. Each one is listed here with its reason and commit.

- **`red.buffers.close_scratch` only closes buffers that a plugin opened.** Rust red closes whatever has that number, also your unsaved file. No recording shows the difference. Commit d226ecd.
- **Timers of plugins wait until a long counted mapping ends.** Rust red runs them in between, about every 50 ms. In the port they'd need the plugin host inside of the editor, which improvement 7 rules out. Macros do run them in between. Nothing gets lost, only later. Commit 8cb3169.
- **A plugin can't undo an older edit while you're typing.** Rust red deletes the wrong text there, and `u` can't bring it back (`BUGS.md`). The port refuses. No recording shows the difference.
- **The editor gets a plugin's call as it was read.** Rust red copies most of its 149 calls into a second list of 135 requests. Improvement 20 wants each call described once, so `PluginRequest` now holds the call itself. Plugins notice nothing. Commit 6bc4ea3.
- **Showing a panel again won't crash the port.** Rust red draws the panel with an endless width there and ends. The port uses the real width. The recording leaves this case out, and the code comes with the panels.
- **I corrected my own recording of file operations.** It contained the path of this Mac's temporary folder. No answer of Rust red changed. Commit 5c4e045.
- **I corrected my recording of panels.** The rows that my test plugin sent lacked a field that Rust red requires, so it stopped the plugin, and 29 of 59 sessions showed nothing of the panel afterwards. Ada noticed. The other 30 sessions are unchanged, three now show such a refusal on purpose, and one is about `:panel-layout-reset`. The recorder now rejects a session whose plugin stops unexpectedly. No code used the old recording yet.
- **I corrected my recording of workspaces.** It labeled the metadata lines of a diff wrongly, so no recording showed `M` folding them. The keys and clicks are the same. No code used the old recording yet. Commit cb10785.
- **I corrected my recording of loading and unloading plugins.** Rust red lists the open dialogs of a broken plugin in a random order. The recorder sorts them now, which changed one line. The port lists them oldest first. Commit 73253ac.
- **I build the Markdown view (`red/ui/markdown`),** which the plan has in phase 6, because panels need it first. Agreed with the second session.

- **`red.color.is_light("#€€")` won't end the port.** Rust red cuts such a text in the middle of a character and ends. The port answers as for any text that isn't a color.
- **Clicks in a conversation will hit what's drawn.** Improvement 24 asks for that. Rust red counts differently when a row of shortcuts, the session picker or a preview is on the screen. A click on a margin, a divider or the row of hints still focuses the pane, as in red. The recordings showed the old places, so `tools/recorder/red-panels.patch` corrects the recorder's copy of red, as the patch for the scroll margins does. No key, size or setting in the walks changed, and 28 of 97 lines of the recording did (the commit message says 27). In line 18 two clicks, steps 56 and 58, also landed in other places, because the recorder picks its targets from what a click finds on the screen. The patch follows Rust red's own drawing code. The port failed some of these lines before, so the adviser looked at it: it can stay. Commit b23b282.
- **Code keeps its colors when a picker closes.** Rust red forgets them for the conversation behind the picker, because it swaps the text but not the colors. Improvement 24 asks for one view that's swapped as a whole, which fixes it.

- **I corrected five translated tests of the registry.** Rust's versions use Husk plugins. We had turned them into Lua and still expected what red does with Husk. The recordings show what it does with Lua plugins in the same cases. Commit e299cfe.
- **On a Linux disk, 35 of the 866 recorded file operations are left out of the comparison,** along with the sizes of folders. They use names that differ only by case, such as `a.txt` and `A.TXT`, and on the Mac that made the recordings those are the same file. A test keeps count of them, and on a Mac everything is still compared. Commit 77172a6 had 26 of them, the Linux run showed the other nine.

- **`red plugin check` and failing plugins show Lua's own traceback.** I first added the line that Rust red has at its top as fixed text. That was wrong for some errors, because Lua names it after what failed. A plugin's entry now runs under an error handler, as in Rust red. 125 more recorded commands show it, in two added lines. No recorded line changed. Commits f3f8470 and 9c1cca6.

- **The history of edits in the recording `edits` has the fixed date now.** The user agreed. Only three texts changed, from "356d ago" to "just now". Commit 0382e4a.
- **The spinner in the recording `conversation` has the recorder's clock now.** The user agreed. Rust red read the real clock there, so after 200 ms the recording still showed the first picture. One row in one step changed, step 23. All other sessions are the same to the byte. Commit b1ab4ed4.
- **I corrected my recording of a program's storage.** It couldn't show that a plugin removed something. One step changed, in the session `storage`. Commit dfb0c74e.

- **If a package changes while you decide about it, the port asks again or refuses.** Rust red approves or removes whatever is there by then, without a word (`BUGS.md`). Ada found it in the review. No recording shows the difference, because it takes a second editor. Commit 671062ce.

- **Plugins hear when the window scrolls sideways.** Rust red never tells them, because it only draws after the event (`BUGS.md`). It's what the event is for, and following Rust red would leave plugins with a wrong column. The recording that showed it plays with wrapped lines now, and a test of the port covers this case.

- **In step 7 of the recorded session `native_install`, the system's own words aren't compared.** red tries to load a grammar there that isn't a library, and macOS and Linux explain that differently. A replay has no real file there either. Everything around the explanation still has to match, in the error and in the message, and there has to be one. The recording is unchanged, and a test checks that no other step gets the exception. The coordinating session decided this on 2026-12-24, and you can overrule it. Commit 795cefed.

- **Red ends in order after `kill`, a hangup or a closed window.** Rust red ends at once and loses the last words, and in the port programs of plugins would have stayed. Red gets five seconds, then the signal ends it. After `nohup` a hangup stays ignored. Agreed with the first session. Commits 5b1a7fbd and the one after a8e9086b.
- **Limits for broken plugins:** 100 documents without a name, 8 MB of stored values, 64 messages per plugin, and 16 MB of progress reports of a companion. Without them such a plugin can use up the memory. Commit 5b1a7fbd.
- **Large messages of programs are decoded outside the main thread.** Before, typing could freeze for more than 15 seconds while a plugin sent large answers, now a letter takes up to 0.05. Commit 286ec4a5.
- **What a companion says without being asked isn't the next answer,** and one that closed its output starts again. Rust red hands over the wrong answer or fails the call. The three recorded cases are named in the test. Commit a8e9086b.

- **Two steps of the recording `a package from start to end` come from a newer Rust red now.** The pinned one stops with every command once a package is damaged (`BUGS.md`). 3e11bc81d (#588) repairs that. The last two commands moved from `red/fixtures/plugins.json` to `red/fixtures/next/plugins.json`, with all the steps before them. The newer red answers those like the pinned one, and nothing else in the old file changed.
- **Two sessions with language tools come from the newer Rust red too:** "a damaged pack" and "a pack for a newer red". The pinned one answers with the error and shows no tools at all, while 9ca8e4c1d leaves such a pack out, like the port. They moved from `red/language/fixtures/tool_sessions.jsonl` to `red/fixtures/next/tool_sessions.jsonl`. The new `tools/recorder/record-damaged-language-packs` also plays the other 259 sessions with the newer red, and all end as before. I had missed these two, and the CI run of PR 23 found them.
- **If an installation record is valid JSON with a value of the wrong type,** the port explains it in its own words. Cut-off and empty records and missing fields read as in Rust red.

- **A snapshot also calls the values of plugins unsaved while they're still being saved.** Rust red saves them at once, so there it only means that saving had failed. In the port, a crash in that moment would lose the value otherwise. So that this stays rare, a snapshot that's due waits up to a second for a running save. When red ends, it writes the last snapshot again if it had said so. **What's left:** if saving takes longer than a second, a value that a plugin deletes in the next five seconds can come back after a crash. And if an older red resumes a session that says "unsaved", it keeps that field as an unknown one and writes it back for good, so a deleted value can come back once.
- **A field that a package takes over from an old session leaves the session.** Before, the value came back at every `--resume`, even if the plugin had deleted it. Rust red drops all such fields with its first snapshot. The port keeps those that no package claims, so that a missing package loses nothing.
- **A second hangup doesn't shorten the wait, and a second `kill` or Ctrl-C leaves red one second to save.** When a window closes, the system and the shell both send a hangup, and bash even sends a hangup and a `kill` together to a paused red. Rust red then loses what was typed last (`BUGS.md`).
- **Ctrl-C from outside ends red at once while it's still reading its files,** as before. There's nothing to save at that point. If a script started red with Ctrl-C ignored, it stays ignored.
- **After `--resume`, Ctrl-C and `kill` let red finish repeating the last edits first.** An independent review of N10 found that a Ctrl-C there made the next `--resume` leave them out. New check: `interrupted_resume`.

**Found by the same review, small, and left as it is:** `kill %1` on a red paused with Ctrl-Z only ends it after `fg`, as in Rust red. If a signal comes while red waits for the terminal's first answers, for example over a slow ssh, they can show up in the shell as a few odd characters. Rust red waits for them. Nothing is lost in the text in either case.

**Known and left as it was before** (from Ada's review of the endings): if red gets a `kill` while it's still repeating the journal after `--resume` and hangs for five seconds, the next `--resume` shows the older snapshot and puts the journal aside in `failed-journals`. And a `kill` in the middle of writing a file that must be overwritten in place can leave it cut off, if the write takes longer than five seconds.

**If red itself is stuck, its programs can stay:** when red can't end within the five seconds after a `kill` or a closed window, for example because a disk doesn't answer, the signal ends it before it has stopped the programs of its plugins. The text is saved before that.

**A harmless difference in one message:** if a program plugin sends more than 8 MB in one message, the port stops it like Rust red, but may add what the program then wrote to its error output, such as a Python traceback about the closed pipe.

## Questions for you

None are open. The leftover folder in the jail, `worktrees/red-port.plugins-registry-rpc`, is deleted: Port core compared its 778 files with Git first, and all were there. The stopped job's unfinished files were already gone. Its task was done again from the start (4a5dc489, in `main`).

## Where it stands

| Area | Recorded | Signatures | Tests | Code |
|---|---|---|---|---|
| A. Host calls | 17,630 calls | done | done | done, all calls pass |
| B. The Lua host | with D | done | done | done |
| C. Sources, metadata | Rust's tests | done | done | done |
| D. Registry | 120 walks | done | done | done |
| E. Small models, tree | walks | done | done | done |
| F. File operations | 866 operations | done | done | done |
| G. Programs | Rust's tests, 101 cases that go wrong | done | done | done |
| I. Panels | 96 walks | done | done | done, all walks pass |
| Markdown view and links in text | 4,064 links, 2,009 renderings | done | done | done, all renderings pass |
| J. Workspaces | 48 walks | done | done | done, all walks pass |
| H. JSON-RPC plugins | 2,235 requests | done | done | done |
| K. Tools for authors | 2,142 commands | done | done | done, all commands pass |
| Bundled plugins | Rust's tests | - | done | all 96 tests pass, 20 of them with a real Git |

- `RED_ONLY=plugins tools/recorder/record-parts` records all seven fixtures again. A run with the release build and two with the quick one gave the same files.
- Full checks on a05ddaf, on top of `main` at fa739a3, on macOS and Linux: check, lint and build pass, and 2,870 of 2,876 tests in `red` (one more only runs on Linux). In `red/plugin` 668 of 672 pass. The other four run `red plugin test` or `try` and need the editor without a screen. In `red/editor` two tests count the recordings and don't know the new ones of dialogs and the prompt yet. The same recordings stop `tools/play-recordings` at 41 of 348, on `main` as well, because their code is being written. All other packages pass.
- **Not recorded:** a plugin whose state can't be exported after it changed its own tables, and copied files' times and attributes. Folders with names that aren't UTF-8 can't be deleted with their contents, and modules behind links with such names are refused.

## The split

Everything in the first table works without `red/editor`. "Needs" names areas of this table.

| Area | Rust | Blood | Improvements | Needs |
|---|---|---|---|---|
| A. Host calls | `runtime.rs` 1105 to 2560 and 3405 to 3560, `host.rs` | `red/plugin/calls/`, `red/plugin/host/` | 20 | the models of E, as types |
| B. The Lua host | `lua/mod.rs`, `command.rs`, `resources.rs`, `value.rs`, `agent.rs`, `runtime.rs` 586 to 1105, 2850 to 3300 and 3664 to 4500 | `red/plugin/lua/`, `red/plugin/runtime/`, `red/plugin/registry/record` | 20, 21, 23 | A |
| C. Source files and modules | `source.rs`, `lua/source.rs`, `metadata.rs`, `lua_bundle.rs` | the same names | - | - |
| D. Registry for Lua plugins | `registry.rs` without JSON-RPC | `red/plugin/registry/` | 21 | B, C |
| E. Small models | `decoration`, `gutter`, `overlay`, `window_bar`, `document`, `document_symbols`, `timer_stats`, `tree` | the same names | - | - |
| F. File operations | `filesystem.rs` | `red/plugin/filesystem/` | - | - |
| G. Programs of plugins | `process.rs`, `companion.rs` | `red/plugin/process/`, `companion` | 3 | - |
| H. JSON-RPC plugins | `rpc.rs`, and their parts of `registry.rs` | `red/plugin/rpc/`, `red/plugin/registry/rpc_*` | 3, 5, 21, 22 | D |
| I. Panels | `panel.rs` | `red/plugin/panel/` | 24, 28 | E |
| J. Workspaces | `workspace.rs`, `workspace/` | `red/plugin/workspace/` | 6, 13 | - |
| K. Tools for authors | `lua_catalog.rs`, `lua/check.rs`, `author/` without the test runner | `red/assets/lua_catalog`, `red/plugin/lua/check`, `red/plugin/author/` | 20 | A, B |

**For the start of the editor:** `Runtime.set_logger` has to get a shared handle of red's log before the first plugin loads. Without it, what plugins write to the log is dropped.

**Later, because it needs `red/editor`:** carrying out requests (`red/editor/plugin_requests/`), drawing in the window, keys and mouse, the snapshots for improvement 23, `package_actions`, `plugin_status`, `rpc_commands`, `surfaces`, `red plugin test`, and the hook-up at startup.

**Phase 10:** what the 25 calls and 22 events of agents do. Their calls are read here already, because `calls/table` lists all 149.

### Order of work

1. Recordings of A: every call with missing, empty, wrong and extra arguments, through real Lua code. Then the signatures for A, B and D together (Ada), because improvements 20 and 21 decide who owns what.
2. Next to that, what depends on nothing: C, E, F, G and J, each with its recordings and signatures first.
3. The code of A, then B and D. The 12 bundled plugins get loaded and driven here, against Rust red's requests.
4. I, the biggest area with 8,200 lines, in about eight jobs. Then H and K.
