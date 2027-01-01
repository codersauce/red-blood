# Plan: red and vimlet in Blood

**Status:** approved on 2026-12-23. The groundwork, the pilot, phase 2 and steps 3a and 3b are finished. Steps 3c and 3d are under way. [STATUS.md](STATUS.md) says what's running and what comes next.

**In one sentence:** build a small working editor first, porting the modules it needs from the bottom up, then add the rest feature by feature, and accept each piece only when it matches recordings of Rust red.

This builds on `RESEARCH.md`, and `IMPROVEMENTS.md` has the details of the design changes. Sizes come from a parser run on the pinned commits and leave out test code. "Checked" means I ran it with Blood 0.0.19 on 2026-12-23.

Two Codex models write most of the code: **Astra** does the work a check can prove, and **Ada** does the risky rest. They run in *the jail*, a locked-down macOS system on arm64 without internet access. `tools/codex-job` sends them there.

Sections: Strategy, Decisions, Scope and versions, How we know it's right, How an area gets ported, Architecture, Design improvements, Libraries to create, Phases, Astra and Ada, Keeping up with red and Blood, Risks, Differences from Rust red, Which Blood files each big Rust file becomes.

## Strategy

- **A separate Blood program.** Rust red keeps shipping, and stays the reference until the port passes the same checks.
- **Module by module at the bottom.** The libraries, vimlet and the text buffer have clear edges, so they can be checked alone and ported in parallel.
- **Feature by feature from the editor up.** Most features meet in `src/editor.rs`. The Blood editor starts small, and each phase adds a set of features.
- **Better inside, the same outside.** Where red's structure can get simpler or faster, the port changes it, as planned under "Design improvements". No feature gets lost.
- **Checks come before code.** An area's recordings and tests are committed before anyone ports it.
- **Each phase ends with something useful,** so stopping early doesn't waste the work.

## Decisions

| Question | Your answer |
|---|---|
| What does the first release include? | The core, plus Markdown view, images and AI agents. Helix mode and Revide come later. Mermaid diagrams wait too. |
| Which platforms? | macOS arm64, Linux x86-64 and Linux arm64. Windows and Intel Macs stay on Rust red. |
| Where does Linux x86-64 get tested? | In GitHub Actions. The libraries run in a public repo, and I ask you before every push to it. Since 2026-12-24 everything also runs in the private `codersauce/red-blood`, on machines of WarpBuild that you pay for. |
| How does unsaved work survive a crash? | A journal of every edit, on top of snapshots every five seconds |
| Which red commit do we port? | `main` as of 2026-12-23, ignoring Husk |
| Does work on Rust red pause? | No |
| Where do our libraries live? | In this repo, as separate packages |
| When do we move to a newer Blood? | Only between phases, as a task of its own |
| Is Husk ever ported? | No |
| May the port improve red's design? | Yes, as long as no feature gets lost |

### The finish line

You decided this on 2026-12-25:

1. **Beta.** Everything of red 0.17 and the newer changes, but without terminals inside of red (#587 and what followed) and without Flare (#599). Red says at the start that these two are missing. From then on you use it.
2. **Done.** Both are ported, all checks pass on macOS arm64, Linux x86-64 and Linux arm64, and you trust red for your own work.
3. **Twice as fast** comes after that. Until then, only what's slower than in Rust red gets faster, and what's already written gets merged.

What that means for the port:

- **The pin moves once more, to a commit on red's `main`** that you name, with the last pieces of 0.18. It doesn't wait for the release. What red gets after that is a short list of its own.
- **Rust red without terminals is the reference for the beta.** They are a build option, `terminal`, that is off by default and on in red's releases. So the recordings for the new pin come from a build without it, and nothing has to be left out of them by hand. Flare is in every build. Its command, its key and its settings go on the list of what's left out until it's ported.
- **Flare can be ported beside the terminals.** Red builds it without them too, and it only uses two small functions of theirs (read in the code of 4c391cf55, not tried).

### Five proposals, all decided

These came up while planning. You accepted 1, 2 and 4 as they were, and 5 with a change. What you said about the jail settled 3.

1. **Catch up with red twice instead of all the time.** `main` took 139 commits in the first 22 days of December. The pin stays where it is until the plugins work (phase 7). Then we port what changed in the areas we have, and once more before the release (phase 11). After every phase you get a list of what changed in red since the pin, so you can ask for something sooner.
2. **Call it `red-blood` until the release.** The first time it starts, it copies your red config into its own folder, `~/.config/red-blood`. Everything it writes goes there, including settings, sessions, plugins and language packs, so an unfinished version can't damage your real ones. Plugins and packs you've added to red have to be installed again. At the release it takes over red's name and folder.
3. **Test Linux arm64 on this Mac and Linux x86-64 in GitHub Actions.** Arm64 works in a container here (checked). For x86-64 there's an open report that Blood's build crashes under Apple's emulation (#955), so it needs a real machine, and the jail runs macOS on arm64. GitHub has such machines, free for public repos. So the plan is a public repo, and I ask you before I create it or push anything. Phase 2 says when and how.
4. **Fix the problems I found instead of copying them.** The `port-red` skill and the rules for workers say to port bugs as they are, so the groundwork changes both. "Design improvements" lists 12 problems in Rust red that the new design gets rid of, such as Ctrl-O going dead after a failed `gd`.
5. **Delete old session folders, but never one that's in use.** Rust red keeps one for every start, forever, with copies of the files you had open. The port keeps every session that's open, that's detached and still running, or that has unsaved work. Of the others, it keeps the newest 20. "Crash safety" says how it tells them apart.

### What approving this plan allows

- I run Codex jobs in the jail on your account, repeat its setup when a pin moves, and commit to this repo as described here.
- I push `main` to your private repo, `codersauce/red-blood`, after each merge and at the end of each step. Since 2026-12-24 every session may also push its branches there and open PRs. `tools/push [BRANCH]` first checks the new commits for credentials with `gitleaks`. Nobody forces a push, changes the repo's settings or makes anything public. It used to be `fcoury/red-port`, which redirects. A new repo with that name would end the redirect, so nobody creates one.
- **A paid CI run only starts once everything has passed locally** (your rule of 2026-12-26, evening). WarpBuild had become much too expensive, so this replaces "about 15 complete runs a day".
  - **First the second Mac and Linux: a Linux machine of the user's with x86-64, or the container on this Mac.** All are free. All tests, with the editor's, have to pass on the second Mac and with `tools/check-linux`, on the state that's meant for `main`. The usual way is `tools/check-linux --machine` (the user's yes of 2026-12-27), which leaves this Mac alone. A complete round took about 70 minutes with one run at a time. Since then, two of the editor's runs go side by side, and its tests take 26 minutes instead of 36. The container on this Mac is arm64. Only it shows what depends on that processor: Ghostty's library and the compiled code for arm64, and `red/update` without updates for its platform. So it has to run before a package for Linux arm64, and after a new version of Blood or of a C library. `tools/check-editor`, `tools/check-sessions`, `tools/crash-red` and the build stay local too, within the limits for each Mac.
  - **Before a branch with changes to the editor counts as finished,** all of red's recordings play on exactly that commit, with `tools/play-recordings --all` and `--plugins`, beside the results of the last package. Every recording that newly differs is explained first. Without `--all`, the tool only plays the 518 recordings from before the editor could change text, so a pass there says nothing about edits. On 2026-12-29, two branches were called finished without this, and the round found the differences.
  - **The PR's text says which complete tests ran locally, on which commit, and with what result.** Without that, nobody merges it.
  - **An ordinary PR pays only for the small job,** "Check, lint and all packages but the editor" (your yes of 2026-12-26). It runs once per PR. The first session bundles finished repairs, opens the PR, reviews and merges it. Unfinished work stays on its branch or in a draft. No run to measure or try something, no repeated run in the hope that it passes, and no Linux packages without your yes.
  - **The complete run has the editor's tests too, on one machine with 16 processors, and builds the two players of recordings** (your yes of 2026-12-27). Before, it took two machines. The first one, for Flare, cost about $0.60 instead of $0.93, by WarpBuild's list prices: 13 minutes on 16 processors and 11 on 8. It has to be green before each beta or release, for exactly the commit that gets packaged: `gh workflow run checks.yml -R codersauce/red-blood --ref BRANCH`. Compare the run's `headSha` with that commit afterwards, because `--ref` takes the newest one. A PR's own run doesn't count for a release: it tests GitHub's merge commit. A PR that could behave differently on x86-64, such as one with a new version of Blood, gets the label `complete run` while it's still a draft, and then `gh pr ready`.
  - **What starts a run:** a push to an open PR that's no draft, marking a draft as ready, a push to `main` without `[skip ci]`, and any push to `terminals-linux` or `terminals-library`. Pushing other branches and changing only documents costs nothing.
  - **After a merge,** the commit says `[skip ci]` if `main` then has exactly what the green run tested, apart from documents.
  - **A failure that `main` has too doesn't block a hand-over.** Name it.
- I don't create another repo, push anywhere else or publish anything without asking you first. I don't change your red and vimlet repos.
- After every phase I show you the results. Three times I also wait for your OK before going on, and show you the best ideas from `IDEAS.md` with a recommendation:
  - **After the pilot (phase 1),** because that's when we know what a job costs in time and tokens, for Codex and for Claude.
  - **After phase 2,** with an updated forecast. If the text buffer misses its speed limit, I stop right there and show you the numbers.
  - **After step 3b,** because the pilot tests none of the improvements. You get a comparison of how they're working out.

### What I'll still ask you about

- Any change to a recording, a tolerance or a list of skipped cases
- Anything else you'd notice that an improvement changes
- Moving the red pin. The Blood version stays close to Blood's releases: you try each new one on a copy of the port and send a list of what has to change, and then I move it on a branch of its own. It reaches `main` once the jail has that version too.
- Filing an issue about Blood, because it's posted publicly under your account
- Creating the public GitHub repo, and every push to it
- Where the Blood version gets released, how it updates itself, and what happens to the session folders you already have, before phase 11

## Scope and versions

| | Version |
|---|---|
| red | `881ac1915ccca24c3d02033f17e9506962513d3b`, close to 0.18, since 2026-12-26. Recorded without its Cargo feature `terminal`, because agent terminals come after the beta. Until then the pin was `a9af0d1f`, v0.17.0 plus one change (#563) |
| vimlet | v0.2.2, `4a021dc7f567e0c8c394154ba66008f018302647`, the version red builds with |
| Blood | 0.0.28 (the user's yes of 2026-12-30). Phases 0 to 2 were built with 0.0.19, then came 0.0.20, 0.0.22 on 2026-12-24 and 0.0.25 on 2026-12-28. |
| Neovim | 0.12.1, for vimlet's test cases. This Mac has 0.12.2. |
| C code we keep | Lua 5.5.1, tree-sitter 0.25.10 and red's bundled grammars, at the versions in red's `Cargo.lock` |

The port covers 201,625 lines of red and 6,688 of vimlet. Left out:

| Left out | Rust lines | What users see |
|---|---|---|
| Husk | 41,800 | Husk plugins don't load. The 13 bundled plugins are all Lua. |
| Helix mode | 11,100 | A message if the config asks for it |
| Revide | 11,000 | Nothing changes. The desktop app keeps using Rust red. |
| Mermaid | 600, plus a library of 148,000 | The diagram's source text |
| Windows-only code | 1,200, in about 130 places | Nothing changes on macOS and Linux |

## How we know it's right

**Recordings of Rust red.** 709 of red's 802 integration tests send an editor key presses or actions, and so do 307 of the tests inside `src/`. They reach it through three functions in `src/editor.rs`: `execute`, `process_editor_event` and `handle_event_with_runtime`. A recorder there turns up to 1,016 existing scenarios into recordings that both versions can replay.

- Each recording starts with the files, config, theme and screen size. After every input it holds the mode, cursor, selection, windows, scroll position, changed text, messages, and changed screen rows with their colors.
- It also lists the actions and features it uses. A phase isn't done until every recording that needs only ported ones passes. The rest are listed as waiting.
- Some tests inside `src/` also change the editor directly between two inputs. The recorder notices that, and those tests get translated instead.
- The recorder is a patch in `tools/recorder/`, applied to a copy of red in `.rust/`, which Git will ignore. Your red repo isn't touched.
- Rust red replays the recordings too, and a recording made wrong on purpose has to fail in both.
- A coverage run shows which lines of Rust red no recording reaches. I add scenarios for those before porting their area, because thin tests are where other AI ports hid their bugs.

**Random keys.** `tools/compare-keys` lets Rust red record keys that nobody chose, in random texts, windows and settings, and the port plays them. 2,000 runs with 150,000 keys take about three minutes. It found five mistakes in step 3b that no recording had shown. Each phase adds its keys.

**Other tests.** Another 3,164 tests don't fit into a recording: 89 integration tests and 3,075 tests that check one module each. They're translated before the code they check, into a `NAME_tests.blood` beside it.

**Libraries side by side.** Each new library gets the same generated inputs as the Rust crate it replaces. Every difference becomes a saved test.

**The whole program.** Both editors run in a pseudo-terminal with the same keys, and Blood's `vt` package compares the final screens. red's `test_keyboard_protocol.py` checks the keys themselves.

**Speed.** red's benchmark scripts can time both editors on the same machine. Most take `--binary`, and two need a small change first. They read the timings that red writes when `RED_PERF` is set, so the port writes the same ones. The limits are red's own:

| What | Limit |
|---|---|
| Key press to screen, and moving through a large file | p95 under 16 ms, and at most 20% slower than Rust red |
| Typing, search and pickers | p95 under 16 ms |
| Lua callbacks | p95 under 4 ms |
| Startup, with and without plugins | At most 25% slower |
| Terminal output for 200 scroll keys | At most 25% larger |

**Crashes.** The port gets killed, or made to trap, at random points in a recording. `--resume` then has to bring back every edit. Three more tests:

- **A journal record that crashes the replay.** A test version of the port knows one more kind of record, which traps on purpose. The first `--resume` crashes. The second has to open the last good snapshot and say so, and the journal must still be there, unchanged.
- **A journal record that doesn't fit.** The first `--resume` already has to do the same, without crashing.
- **Old sessions that have to stay.** One session is open, another is detached and running. Both are saved, and older than the newest 20. The clean-up has to leave them alone, and may only delete them after they've ended. A third one has ended, but has unsaved edits in its journal, so it has to stay as well.

`tools/crash-red` does the killing with random keys, and `tools/check-recovery` runs the three tests, except for the detached session of phase 9. `tools/compare-sessions` types the same random keys into both editors and compares the session files they leave behind. `tools/time-letters` measures typing in a big file while snapshots are written. A random key can open the agent pane, so the homes that `crash-red` and `check-editor` make always use a stand-in for Codex, and a path without a program for Claude. They never start the real ones.

**Fixed problems.** `probes/redproblems/run.py` shows eight problems in Rust red (checked). Each phase runs it on the port for the features it has, and none may show up.

**Linux.** Every phase ends with these checks on macOS and on Linux, with x86-64 on a machine of the user's and arm64 in a container on this Mac. From the end of phase 2 on, GitHub Actions runs them on Linux x86-64 too. The machines there can change from run to run, so speed only gets compared with Rust red in the same run.

**Locked checks.** Recordings sit in folders named `fixtures`, which workers can't change. Changing one takes your approval and a commit of its own.

## How an area gets ported

1. **Record.** I record Rust red in that area and commit the result.
2. **Signatures.** Ada writes the types and function signatures, in the shape that `IMPROVEMENTS.md` describes. Every body calls `todo.port("src/undo.rs:441 record_replace")`, which ends the program and prints that text (checked). `todo` is a tiny package of our own, removed before the release. This step decides who owns what, so I review it line by line. Blood also requires it: a test that names a missing function breaks every other test in its package (checked).
3. **Tests.** Astra translates the Rust tests. They compile and fail. I compare them with the Rust and commit them. A test that needs a later feature waits for that phase.
4. **Code.** Workers replace the `todo.port` calls, up to about 450 Rust lines per job. They follow the signatures and the improvements that their task names, and report any other bug instead of fixing it. They can't change the tests, because `codex-job` throws away changes to files the task doesn't list.
5. **Review.** The reviewer gets the Rust, the Blood, the recordings and the same list of improvements, but not the author's notes, and looks for differences in behavior. Ada reviews Astra's work, and I review Ada's. The code also has to read as well as the `vimlet/` files that `PORTING.md` names. If it reads worse, it goes back, even when its checks pass.
6. **Merge.** I read the diff, merge it and run the package's checks. The number of passing recordings never goes down.
7. **Learn.** A mistake that shows up twice becomes a rule in `PORTING.md`, or an automatic check if one can catch it.

**When code needs something from a later phase:**

- **Small helpers are ported early,** into the file the map gives them.
- **Features stay out.** The code keeps its question, such as "is a panel open?", and calls `todo.port` behind it.
- **Features that would start by themselves were switched off** in one list, `red/config/later.blood`, which the editor showed at startup. It went away with Flare, its last entry.

An area is done when its recordings pass in both versions, its improvements pass their own checks, `blood test`, `blood check` and `blood lint` pass, it meets the speed limits, and any remaining difference is listed at the end of this plan. `rg 'todo\.port'` shows what's still missing.

## Architecture

### Packages

red has a test that keeps its lower layers from using higher ones. In Blood, each layer becomes a package, so the compiler enforces it. A package only uses packages above it in this table, plus vimlet and our libraries. I checked this order against every import in red's code, and it has no cycles.

| Package | What it holds | Rust lines | Blood files |
|---|---|---|---|
| `red.system` | Files, private storage, paths, logging, clipboard, downloads | 3,357 | 13 |
| `red.filetype` | File type detection | 3,959 | 18 |
| `red.search` | Text search across the workspace | 479 | 3 |
| `red.text` | Text buffer, undo tree, position units, text layout | 4,579 | 20 |
| `red.editing` | Windows, splits, registers, text fields, comments | 4,604 | 23 |
| `red.agent` | Agent conversations, tools and inline history, without a provider | 4,921 | 22 |
| `red.assets` | Built-in themes, plugins and default config, and the plugin contract | 2,237 | 14 |
| `red.lsp` | Language server and Copilot clients | 10,825 | 46 |
| `red.theme` | Themes, colors, VS Code import | 2,486 | 10 |
| `red.config` | Actions, settings, key bindings, notifications | 5,494 | 38 |
| `red.syntax` | Highlighting, text objects, indentation, code exploring | 8,199 | 42 |
| `red.onboarding` | Welcome, tutorial, lessons, what's new, preferences | 2,313 | 10 |
| `red.providers` | Codex and Claude Code | 7,696 | 29 |
| `red.ui` | Pickers, dialogs, completion menu and other panels | 22,403 | 94 |
| `red.plugin` | Lua and JSON-RPC plugins, their panels, and the package manager | 29,988 | 132 |
| `red.commands` | Command palette and command completion | 2,227 | 9 |
| `red.language` | Language settings and tools | 3,217 | 12 |
| `red.session` | Snapshots, journal, saved workspaces, detach protocol | 2,040 | 9 |
| `red.update` | Updates | 862 | 3 |
| `red.editor` | The editor: state, input, edits, drawing and every feature that needs them | 76,506 | 356 |
| `red.detach` | The background owner, attaching, detaching | 1,337 | 6 |
| `red` | Command line, startup, self-check | 1,896 | 8 |

- **Small files keep their names.** `src/ui/dialog.rs` becomes `red/ui/dialog.blood`. The big ones are in the last section. That makes 917 files of about 220 Rust lines each, and none over 500. The improvements replace 26 of them and add 32.
- **Files that share a prefix get a folder,** as Blood's style guide asks. `agent_pane.rs` and `agent_lsp.rs` move to `agent/pane/` and `agent/lsp/`.
- **vimlet** lives in `vimlet/`, and our libraries in `pkg/NAME/`. Another Blood project can depend on just one of those folders.
- **The `red` package stays thin.** In a program, Blood's linter rejects tested code that nothing calls yet. In a library it doesn't (checked), so everything that's ported ahead of its callers goes into the packages above it.

### The editor

- **State in groups.** `Editor` has 213 fields in Rust. In Blood they form 26 groups: documents, sessions, agents, inline, lsp, completion, config, themes, plugins, panels, syntax, layout, markdown, screen, input, changes, marks, selection, prompt, search, notifications, onboarding, registers, update, dialogs and git. A function takes only the groups it needs, so it can change the screen while it reads the documents (checked).
- **Closed sets instead of `dyn`.** Blood has no trait objects. Dialogs, agent providers and clipboards become enums that list every kind. Blood writes the code that passes a call on to the right kind (checked).
- **Take it out, change it, put it back.** Blood's `match` can't change what's inside an enum in place, and red does that in about 640 places. Moving the value out and back works without copying (checked), so it's the first pattern in `PORTING.md`.

### Actions

- `Action` has 447 variants. Without Helix they fall into 18 families: motions, text motions, scrolling, edits, lines, multi-cursor, search, files, windows, pickers, language, completion, Markdown, messages, onboarding, plugins, agent and app.
- Each family gets one file for its type and names (`red/config/action/motions.blood`), and one for what it does (`red/editor/actions/motions.blood`). That also splits red's two dispatcher functions of 1,581 and 2,657 lines.
- Phases add families as they go. Using an action that isn't ported yet shows a message that says so. Settings for missing features are accepted and listed, so your config loads from phase 3 on.
- Names in configs and plugins stay the same. Blood's automatic JSON writes `{"EnterMode":{"0":"Insert"}}` where red uses `{"EnterMode":"Insert"}`, so these types write their own JSON.

### Main loop and background work

- **One owner.** As in red, only the main thread touches the editor. Workers send results, and the main loop applies them.
- **One wait.** Rust red checks for input every 10 ms. The port sleeps until a key, a resize, a timer or a worker's result arrives. A result wakes it in about 14 µs. The wait itself costs nothing, but red isn't quiet when idle: fixed intervals wake it about 35 times a second with a file open (`IDEAS.md`, "Wake up less often while nobody types").
- **One paint per round.** Actions only note what changed. The screen gets painted once, before the loop waits again (improvement 7).
- **Long-lived workers.** File watching, search, highlighting, snapshots, child programs and downloads each get a worker with its own queue.
- **Workers only wait in Blood's own calls.** Then 285 of them can wait at once, even with a single thread in Blood's pool. A worker that waits inside C keeps its thread, and by default there are only as many as cores (checked).
- **One worker for all child programs.** Language servers, agents, plugins and shell commands go through it (improvement 3). `probes/childprobe` shows that it works on macOS and Linux arm64.
- **No async.** Most of red's 2,370 awaits only call other async functions, so they become plain calls. About 360 really wait, and those move into workers.

### Text

- Positions keep red's five units, and every edit still goes through `replace_range` in a transaction.
- The code we port takes text snapshots in about 60 places. Most only read them, so in Blood they borrow the buffer. Seven places keep one: the saved copy, the backing file, the session writer, the language server's previous text, the diagnostic cache, picker previews and an agent's rename. Those make a real copy. An eighth, the window tracker, reads the list of edits instead (improvement 1). Copying 2 MB takes 0.08 ms and 10 MB takes 0.36 ms (checked), so we don't need shared memory.

### Crash safety

Overflow or a bad index ends a Blood program with exit status 101, and none of our clean-up code runs. Blood still puts the terminal back to normal and prints a text we registered in advance (checked).

- **Journal.** Only the text buffer can change text, so its list of edits (improvement 1) has every change: each edit, each finished undo step, every undo and redo, and a switch to another branch of the undo tree. Opening, reloading, renaming, saving and closing a buffer get a record too. Previews and directory lists don't, because they hold no work.
- **Writing it.** After each action, the editor appends the new records to a file next to the session's snapshots, readable only by you, like red's session files. A record takes about 2 µs to write and survives a crash of the editor (checked). Whether the session's folder is still at its place gets checked at most every 0.1 seconds, because that takes much longer than writing. This is new code: `red/session/journal/` with `record`, `append`, `read`, `trim` and `set_aside`, plus `red/editor/session/replay_journal`.
- **Snapshots** stay as they are in red: every five seconds, two generations, session schema 2. Each one notes its place in the journal, and older journal parts are removed once two good snapshots cover them. If nothing changed, none gets written (improvement 28). One thing is new: the first one gets written in the background as soon as the files are open, not after five seconds, so there's always one to go back to.
- **Power cuts.** Forcing data to disk takes about 4 ms, too slow for every key, so it happens along with the snapshot. Losing power can cost up to five seconds of work, as in Rust red.
- **Resuming.** `red --resume` loads the newest good snapshot and repeats the journal's records on top of it. It ignores a half-written last record. If a file changed on disk in the meantime, it warns, as red does today.
- **If repeating the journal goes wrong,** you still get the last good snapshot:
  - **A record doesn't fit.** The same `--resume` opens the snapshot without the journal.
  - **red crashes or hangs.** The next `--resume` knows, because the first one left a marker in the session's folder before it began, and a note that counts the early ends, `early-ends.json`. The marker only goes away once the screen is drawn and a new snapshot is saved. The note goes after ten seconds in which red really worked and showed the text, or when the user quits. If red ends in order in another way, for example after an error or a signal, only that one attempt doesn't count. What the next `--resume` does depends on where the last ones ended (question 19):
    - **While they repeated the journal:** it repeats the journal once more. After two ends there, it opens the snapshot without the journal.
    - **After that, usually at the first picture:** it repeats the journal and shows everything as always once more. After two ends, it shows the newest text plainly: no colors, no Markdown formatting, no pictures, no diagnostics and no plugins. A message says so, and saving works as always. Only that window is different, and nothing of it gets into the settings, the preferences or the session.
    - **If plain windows end twice, too:** it opens the snapshot without the journal, also plainly. That's so even if a full disk or a crash has left no marker: as long as the journal has edits that the snapshot doesn't have, they go into the archive first.
    - **If there's nothing older, or if that ends twice as well,** it changes nothing any more. It names the session's folder and how to try again, and `failed-journals` if edits went there. Then it goes on with the next session that has unsaved text.
    - **The note belongs to one snapshot.** It goes along with the snapshots that the same attempt saves. Before red draws while one is being saved, the note names that one, too, so an end in between counts. One small case remains: red ends just then, that snapshot wasn't saved, and an older package then saves exactly one. Its number is the one in the note, so the old count still applies. If the session has another one, somebody else went on with it, for example an older package. Then the count starts at zero, because one try too many is better than a refusal.
    - **If the note can't be read or written,** for example because the disk is full, nobody can count. Then a marker has the same effect as before the note: the snapshot without the journal, after the first early end. If the note can be read and says that two ends were at the picture, the window is plain all the same. If the disk gets full while the journal is repeated, the note goes, because it would blame the journal for what comes after it.
    - **If there's a marker but no note,** an older package has crashed, or red couldn't take its marker back and then went on for more than ten seconds. Neither says anything against the journal, so it gets its two tries.
    - **A journal that's repeated again keeps its marker,** so a crash at any moment still finds it.
    - **Older packages** ignore the note and leave it where it is.
  - **The journal is kept either way.** It moves to `failed-journals/` in red's own folder, along with a copy of the snapshot it builds on, because it can't be repeated without that. red never deletes anything there. A message that stays until you close it says which snapshot you see, that later edits are missing, and where the journal is.
- **If the newest snapshot no longer says where its journal goes on,** because that part of the file is damaged, `--resume` goes back to the snapshot before it. It only does that if the journal has everything since then, and otherwise refuses. A checksum over that part finds every wrong digit, because one in the number of the last action could make red skip edits without noticing. It first copies the damaged file to `failed-journals/`, because its text can be newer than the journal, and a message says where the copy is. If that copy can't be made, for example on a full disk, `--resume` stops and changes nothing. It never goes back behind a file from a newer red.
- **If the newest snapshot can't be read at all,** because it's empty, cut off, no valid JSON or has an undo history that doesn't fit, `--resume` goes back too, as Rust red does. The port first makes the same copy, with the same message and the same rule for a full disk. Rust red says nothing, and its next save deletes the file.
- **If the first snapshot can't be written,** because the disk is full, red's folder can't be written to, or the text is too large, red opens the files all the same and warns, as Rust red does:
  - It tries again after 5 seconds, then 10, up to every 5 minutes. Text that's too large only gets another attempt once it's shorter. Until one works there is no journal either, because it would have no snapshot to start from.
  - After `--resume` with edits from the journal, it doesn't try again. The old snapshot and journal stay as they are, and the next `--resume` finds the same edits. Rust red would go on trying, but it has no journal to protect.
- **If Rust red went on with a session of the port,** `--resume` opens Rust red's snapshot, because it's newer. The port's journal belongs to an older one, so both move to `failed-journals/`, and a message says so. That only works as long as Rust red has saved the session once. From its second save on, the port's snapshot is gone, and the journal can't be repeated any more. It's still kept.
- **Unsaved work.** Edits in the journal that never reached their file count as unsaved work, even if the last snapshot doesn't have them. Both `--resume`, when it picks a session, and the clean-up go by that.
- **Old sessions** get deleted in the background after each start, by `red/session/old_sessions` (proposal 5). This protects the ones in use:
  - A running editor holds a lock on its session's folder, whether a terminal is attached or not. The system frees the lock when the editor ends, even by a crash, and even if a language server it started goes on (checked).
  - The clean-up has to get that lock before it deletes a folder, and then looks for unsaved work once more. If it can't get the lock or can't read the session, the folder stays. `--resume` takes the same lock, so it never opens a session that's being deleted.
  - Red before 0.17 made no lock. As in the newer Rust red, such a folder goes if it's an ordinary editor's, hasn't been written for 30 days and has no unsaved work (W23). It first moves out of the sessions folder, and moves back if anything has changed by then. Nothing without a lock goes from a folder that Rust red uses, also through a link. **At the release,** the port takes over Rust red's folder, and then this rule keeps all of them. `rust_folders` in `red/assets/own_folder.blood` has to change with it.
  - One start deletes at most 20 folders, because the snapshots and quitting wait for it. That's about a second on this Mac when it's busy. A folder without a lock that stays because it can't be read is only in the log.
  - Rust red uses the same lock, but only from its first snapshot on, after five seconds (checked). The port takes it right at the start.
  - So nearly all of the folders that you have today stay. They're in Rust red's folder, and I ask you about them before the release.
- **Telling the user.** The crash message would vanish with the editor's screen. So the registered text ends with a line that stays visible: "red stopped unexpectedly. Run red --resume to get your edits back." (checked)

### Plugins, languages and built-in files

- **Lua plugins** run on the same C Lua. Their requests reach Blood as plain data, grouped the same way on both sides: `red/plugin/runtime/actions/` and `red/editor/plugin_requests/`. The host borrows its value type from Husk today, so the port gets its own.
- **Language packs** load unchanged through C tree-sitter. They're installed by the plugin package manager, so that part moves up to phase 5.
- **Built-in files** such as themes, plugins and queries become generated C data, because Blood can't include a file at build time.
- **Downloads** go through `curl`, because Blood's own TLS isn't audited. Blood's updater does the same.

## Design improvements

You said that improvements and simplifications are welcome, as long as no feature gets lost. Six reviews looked for them in Rust red, one area each, and I checked their main claims in the code. The result is 29 improvements. They touch about 37,000 lines of Rust, which should shrink to about 22,000. Those are estimates from reading the code, so the phases below still count the lines as they are in Rust. `IMPROVEMENTS.md` has the details: where the code is, how the new design works, and which small behaviors have to stay.

The rules:

- **Planned, not improvised.** Ada writes an improvement's types and signatures before its area gets ported, and I review them. After that, workers translate function by function into the new shape. They don't redesign anything on their own.
- **The recordings still decide.** They have to pass unchanged. If one contains a problem listed below, I ask you before I change it. Each improvement also has a check of its own, listed at the end of this plan.
- **Faster means measured.** Where an improvement is meant to save time, it's timed against Rust red.
- **There's a way back.** If an improvement fails its checks twice, that part gets translated as it is in Rust.
- **vimlet got none in the pilot,** which was meant to show how well plain translation works. You approved two small ones afterwards (30 and 31). The others start in steps 3a and 3b. After 3b you get a comparison, and I wait for your OK.

### Shared pieces

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 1 | Each buffer keeps a list of its latest edits | The indenter, the highlighter, paste and Vim compare or copy the whole file today to find out what changed. The crash journal needs the same list. | 450 → 250 | 3a |
| 2 | An edit names its document | Seven features switch the window to a file just to change it, and then switch back. | 200 → 80 | 3c |
| 3 | One service runs all child programs | Eight places start long-running programs and about 15 start short ones. Each has its own rules for stopping them, and for pipes that are full. | 1,900 → 750 | 4 |
| 4 | One way to save a file, on a thread of its own | Eight versions of this survive a crash or a full disk differently, and some save on the main thread. | 420 → 230 | 3a |
| 5 | One JSON-RPC connection | Language servers, Copilot, Codex and JSON-RPC plugins each have their own. | 900 → 450 | 6 |
| 6 | One store for languages | Every picker, hover popup and theme preview compiles its own copy of a language's queries. | 200 → 150 | 5 |

### Editor

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 7 | One finish step after each action, and one paint per round of the main loop | About 370 places ask for a repaint, and eight lists say which actions move, jump or can be grouped. One table of facts about each action replaces them, and the compiler checks that it's complete. | 1,550 → 800 | 3b |
| 8 | Screen rows are remembered per line, and one function walks over them | Eleven loops scroll row by row, and each step lays out the whole window again. One Ctrl-D in a window with 50 rows lays out about 1,250. | 760 → 420 | 3b |
| 9 | All Vim commands run through vimlet | Keys do today. The same commands from the palette, plugins, lessons and unusual key bindings run a second, older version. | 1,250 → 300 | 3c |
| 10 | Settings are described once | red repeats their names in up to three places to find typos in your config. | 300 → 100 | 3a |
| 11 | Commands are described once | Titles, `:` names and short forms are spread over four lists and a function of 661 lines. | 1,900 → 1,450 | 3b, 4 |
| 12 | Dialogs are a closed set | About 20 of the 34 methods a dialog can have only ask something like "are you the picker?". Each dialog also keeps its own copy of the theme. | 300 → 120 | 3a |
| 13 | Dialogs share their parts | There are seven hand-written text fields, seven loops that break lines, two copies of the list filter, and three popups that repeat the same scrolling code. | 1,110 → 530 | 4, 6 |

### Syntax, language servers and Markdown

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 14 | The visible rows get colored again after every edit | 830 lines decide, language by language, when old colors can be kept. Letting tree-sitter update its tree after each edit should be fast enough without them. | 830 → 60 | 5 |
| 15 | One syntax tree per buffer for text objects, indentation, task lists and exploring | Each of them parses the file on its own. After an edit, the next text object parses up to 2 MB on the main thread. | 300 → 200 | 5 |
| 16 | One table for requests that wait for a language server | 18 places hold them today, and some entries never get removed. | 870 → 450 | 6 |
| 17 | Server features stay JSON | 1,300 lines of types describe one message that hardly ever changes, and an answer of which red reads about 30 fields. | 1,700 → 330 | 6 |
| 18 | Diagnostics and servers are updated once per action | Replacing a word on 2,000 lines updates them 2,000 times. | 900 → 500 | 6 |
| 19 | One parsed document per Markdown file | Each time red works out a window's layout, it copies the whole file and checks every image on disk. Five modules keep their own copy. | 620 → 320 | 8 |

### Plugins

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 20 | Each host call is described once | All 149 calls are decoded by hand, and parts of the list are repeated in five other files. | 2,400 → 1,200 | 7 |
| 21 | One record per plugin | The registry spreads what it knows about a plugin over ten maps. | 950 → 500 | 7 |
| 22 | The same code behind Lua and JSON-RPC plugins | Text panels, storage and document snapshots are written twice. | 1,500 → 1,050 | 7 |
| 23 | Snapshots for plugins are built when one reads them | Every typed character builds them, even if no plugin looks. | 450 → 330 | 7 |
| 24 | Text panels have one view and one geometry | The scroll position is stored in three ways, and seven functions repeat the arithmetic for rows. | 370 → 170 | 7 |

### Agents and sessions

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 25 | The same commands and events for Codex and Claude Code | Codex has a set of its own that gets translated. Tools and approvals are written twice, and the Claude code contains a whole Codex client for inline assist. | 2,050 → 950 | 10 |
| 26 | One record per inline request, and one location per comment | Both are stored twice and kept in step by hand. Every edit moves both copies, and can search the whole file for each comment. | 7,250 → 6,350 | 10 |
| 27 | One record of the running turn | Five places hold it, and the agent pane reads it back from JSON. | 3,230 → 2,650 | 10 |
| 28 | Only what changed gets saved and laid out | While an agent works, red writes the whole session to disk every five seconds, even if nothing changed. For each new piece of its answer, it lays out the whole conversation. | Same | 3d, 7, 10 |
| 29 | Codex's request chains become plain code | Eleven states and their errors are spread over several functions. On a thread of its own, each chain is one function that waits. | 1,750 → 1,050 | 10, once its recordings pass |

### vimlet

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 30 | Sentence motions read only the text around the cursor | They split the whole file into sentences on every key. | Same | Before 2 |
| 31 | Pasted lines always end with a line break | Text gets lost when a copied line has none. | Same | Before 2 |
| 32 | One rule for where a line ends | red also ends lines at a form feed and five other characters, and vimlet doesn't. `dd` can delete two lines. | Same | Before 3a |

### From the comparison after step 3b

| | What changes | Why | Rust lines: now → after | Phase |
|---|---|---|---|---|
| 33 | Scroll margins take at most half the window | With larger ones, the view jumps back and forth with every key. | Same | Before 3c |
| 34 | A search stops at the first match | Each letter finds all matches in the file, but only the next one is needed. | Same | Before 3c |

### Problems in Rust red that the port fixes

The reviews also found these. `probes/redproblems/run.py` shows the first eight in your installed red 0.17.0. The other four come from reading the code.

| Today | In the port | Improvement |
|---|---|---|
| After `gd` in a file without a language server, Ctrl-O and Ctrl-I do nothing until you restart red. | They keep working. | 16 |
| A language server that stops reading freezes the editor. | The editor goes on, and a message names the server. | 3 |
| If servers get reloaded while a save waits for formatting, the file never gets written, and `:q` hangs. | The file gets written without formatting. | 16 |
| A server that describes certain features with an object instead of `true` is never used, although the protocol allows it. | It works. | 17 |
| If red can't write its settings file, for example on a full disk, a plugin that saves something ends the editor. | It shows an error. | 4 |
| Two open windows overwrite each other's search history and plugin data. | Each saves only its own changes. | 4 |
| `markdown_images = "off"` still reads and downloads the images in every Markdown file you open. | Nothing gets read or downloaded, so the text for a picture doesn't say "not found" either. | 19 |
| Every start leaves a folder with copies of the open files, and none is ever deleted. | Old ones get deleted, but never one that's in use or has unsaved work. | 28 |
| A crash or a full disk while red saves its settings can leave the file empty. The next start then uses the defaults. | The old file stays until the new one is complete. | 4 |
| A plugin's helper program that hangs can hold up quitting for 10 minutes. It also keeps running when its plugin gets unloaded. | It gets stopped with its plugin. | 3 |
| When the status line shows Git changes, the screen waits for `git status`. | Git runs in the background. | 3 |
| In a panel that lists its shortcuts in the last row, a click can land one row off. | It hits the right row. | 24 |

### What else can look different

- The number of Git changes in the status line can show up a moment after the rest of the screen.
- A plugin hears sooner that a program ended, if that program left another one running.
- After a report that makes no sense, a language server really stops, and the message about it comes once. Rust red says so too, but lets the server run.
- If a server reports problems for a closed file, opening it shows their signs at once. In Rust red they only appear with the next report.
- If two buffers have the same file, a save writes the right one, but without formatting it. Rust red can write the other one's text (`BUGS.md`).
- `:wqa` doesn't quit if a file couldn't be written, also if the buffer looks saved again without the spaces at its line ends.
- If you type on right after `:w`, before red has found out that a new file has no server, what you typed is saved, too.
- `V}gq` that ends on an empty line leaves the cursor one line lower than in Rust red, as Neovim does.
- Red looks for a new file's servers in the background, so its problems can show up a moment later than in Rust red, and in the status line also the project folder of a file outside of Git.
- What a plugin stores gets into `preferences.json` at the end of the turn, all values at once, and not inside each call. A plugin that's a program of its own still gets its answer after the write.
- A macro plays its next keys before Alt-t, Alt-j, Alt-k, a click or the wheel in the preview of an agent's command takes effect. Outside of macros, all of them take effect before the next frame.
- When red quits, its terminals end after everything is saved. Rust red ends them first.
- If what terminals need can't be set up when red starts, red still runs, and opening one says why. It doesn't try again until the next start. Rust red sets it up anew for each terminal.
- If a save of `preferences.json` fails, its message comes a moment later. The next change tries again, and so does quitting.
- After a crash, a session's copy of a plugin's value doesn't replace a newer one that another window has stored. In Rust red it does, if this window never saw the newer one.
- Where the older Vim commands (number 9) differ from vimlet, the check shows it. You get that list and decide.

### What stays as it is

- **Config, sessions, plugins and protocols.** Their formats don't change, so everything you have keeps working.
- **The lists of messages and earlier inline requests.** They keep separate key handling, because red's own notes say they differ on purpose.
- **The 30 or so functions that place the view after a jump or scroll.** They get translated one by one on top of number 8, because their small differences are easy to lose.

`IMPROVEMENTS.md` also lists eight small ones that get fixed along the way. Code that nothing uses doesn't get ported: `sync.rs`, the answer half of `dispatcher.rs`, eight plugin requests that no host call creates, the `recap` of a prompt, and `activity_title` in `agent_tools.rs`.

## Libraries to create

Each is a package in `pkg/`, with its own tests and README. `fields` is for improvement 10. Ported code keeps its original licence notice. It's all MIT or Apache 2.0, plus Unicode's licence for the tables. Ghostty's finished library also contains parts under BSD licences and LLVM's, listed in `pkg/ghostty/README.md`.

| Library | Replaces | How | Compared with | Model |
|---|---|---|---|---|
| `rope` | `ropey` | New. Text in blocks inside one buffer, with a tree of counts for bytes, characters, lines and UTF-16. | `ropey`, on generated edits | Ada |
| `tty` | `crossterm` (red's modified copy) | Port its key parser (906 lines, 34 tests). Use Blood's crash clean-up. Blood's own `terminal` package turns on other keyboard modes than red does and drops pastes over 1 MB. | Rust parser, real terminals | Astra, clean-up by Ada |
| `lua` | `mlua` | C Lua 5.5.1 behind a small C layer, from `probes/luaprobe`. Same limits as red: 64 MiB, and 2,000,000 instructions per turn. | `mlua` on the bundled plugins | Ada |
| `langpack` | `tree-sitter`, `libloading` | C tree-sitter behind a small C layer, from `probes/tsprobe` | Rust red's syntax trees | Ada |
| `embed` | `include_dir`, `include_str!` | A script that writes the files as C data | File contents | Astra |
| `unicode` | `unicode-width`, `unicode-ident`, `unicode-linebreak` | Tables generated from the Rust crates. Blood's own widths differ for 1,424 characters, including the soft hyphen (checked). | Every character | Astra |
| `skim` | `fuzzy-matcher` | Port the 784 lines that red uses, so picker results keep their order | Same scores | Astra |
| `cmark` | `pulldown-cmark` | Port about 7,000 lines. Blood's `md` has no positions for inline text, and red needs them. | Same events, plus the CommonMark tests | Astra, block parser by Ada |
| `clipboard` | `arboard` | System calls on macOS, helper programs on Linux. The copy through the terminal is red's own code. | By hand on each platform | Astra |
| `trash` | `trash` | System call on macOS, the FreeDesktop rules on Linux | Delete and restore | Astra |
| `minisign` | `minisign-verify` | [Monocypher](https://monocypher.org/quality-assurance/audit), a small C library that Cure53 audited in 2020, for the cryptography. Blood for the file format. | Real red releases, damaged files | Ada |
| `wrap` | `textwrap` | Port the line breaking that red uses, about 960 lines | The Rust crate | Astra |
| `jsonc` | `json_comments` | 160 lines | The Rust crate | Astra |
| `fields` | Nothing | New, from `probes/deriveprobe`. Lists the fields of a type and its nested types, with their descriptions. | red's own list of settings | Astra |

From Blood we use `regex`, `toml`, `diff`, `watch`, `walk`, `image`, `semver`, `tar`, `zip`, `jsonrpc`, `pty`, `vt`, and the built-in `cli`. They all resolve together (checked). For searches, `regex` has an ordered mode that picks matches like Rust's. On 35 patterns covering Rust's syntax, 34 gave the same result (checked). The exception is listed under "Differences from Rust red".

Three more dependencies don't need a library of their own. Workspace search gets a line scanner on top of `regex` instead of the `grep` crates, and a small filter that skips files without a match instead of `fff-search`. The one place that uses `html-escape` can read `cmark`'s table.

## Phases

"Jobs" counts only the jobs that port code, first Astra's, then Ada's. Signatures, tests and reviews come on top. A test counts for the phase that brings the last thing it uses. A script worked that out, so those numbers are rounded. The improvements aren't subtracted, because their savings are estimates.

| Phase | Afterwards you have | Rust lines | Jobs | Tests to translate |
|---|---|---|---|---|
| 0. Groundwork | Recordings and tools | | | |
| 1. vimlet | A Vim engine in Blood | 6,688 | 14 + 3 | 46, plus 407 recorded cases |
| 2. Libraries | The missing building blocks, tested on all three platforms | About 14,200, plus new code | About 60 | 10, plus each library's own |
| 3. First editor | A crash-safe editor for plain text | 53,711 | 118 + 31 | 770 |
| 4. Everyday editing | Command palette, pickers, macros, mouse | 21,440 | 65 | 390 |
| 5. Syntax | Highlighting and language packs | 11,680 | 29 + 8 | 210 |
| 6. Language servers | Completion, diagnostics, rename | 27,849 | 66 + 9 | 400 |
| 7. Plugins | 12 of the 13 bundled plugins | 36,299 | 86 + 16 | 610 |
| 8. Markdown and images | The Markdown view | 7,599 | 22 | 100 |
| 9. Detach | Sessions that outlive the terminal | 1,584 | 0 + 4 | 40 |
| 10. Agents | Codex, Claude Code, inline assist | 30,850 | 77 + 10 | 550 |
| 11. Release | A version for users | 6,175 | 20 + 2 | 100 |

That's about 640 porting jobs, 623 of them after the pilot.

### Forecast

Updated on 2026-12-24 with what all of phase 3 really took. It stands for 53,700 lines of Rust. Phases 4 to 11 without phase 5, which another session has nearly finished, have 131,800, 2.5 times as many. The low number assumes the same effort per line as phase 3, and the high one doubles it, because later phases need more checks against real programs (language servers, agents) and more work where a mistake is expensive. Neither is a promise.

| Phases 4 to 11, without 5 | Based on phase 3 | Time | Output tokens | Input tokens |
|---|---|---|---|---|
| Codex: signatures, code, tests, reviews | 99 attempts: 11.2 h, 2.26 million output and 885 million input tokens | 27 to 55 h | 5.5 to 11 million | 2.2 to 4.3 billion |
| Claude: checks, tasks, reviews, merges, fixes | 8.1 h, 1.07 million output and 264 million input tokens | 20 to 40 h | 2.6 to 5.3 million | 0.6 to 1.3 billion |

- **3c and 3d alone** took 29 attempts and 3.6 h of Codex, and 5 h of Claude for 8,300 lines of Rust plus the journal. That's more of Claude's time per line than 3a and 3b, because crash safety needed new test tools and OpenAI refused six of Ada's reviews. The merges of phase 5 and the program service are in those 5 h too.
- **Codex** counts the time of each job. Up to six run at once, so it isn't what we wait for. 97% of its input tokens came from the cache.
- **Claude is the slow part.** Since 2026-12-24 up to three sessions share the work, so the hours no longer add up to waiting time.
- **Your limits.** I can't see how much your two accounts allow per day or week, so I can't turn this into dates.

### 0. Groundwork

1. **Connect the jail.** Done on 2026-12-23: you ran `tools/codex-job setup` with the pins above, and both copies match. It has to run again whenever a pin changes. The jail runs macOS on arm64. `RESEARCH.md` lists its tools.
2. **Give workers Blood's packages,** since they have no network. Done: `third_party/blood-packages` holds a copy (12 MB), and `tools/codex-job setup` sends it to the folder that `BLOOD_PKG_CACHE` names in the jail. Workers can't make lock files, so I add packages here and commit `package.lock` before a job starts. Packages that need special permissions (`diff`, `walk`, `watch`, `pty`, `vt`) get added when their area starts.
3. **Set up the workspace.** Done: every package from the table, `todo`, a `.gitignore`, and a `red-blood` program that says what isn't ported.
4. **Build the recorder and the replayer,** then record what phases 1 and 3 need. For vimlet, that's Neovim 0.12.1's answers to its 393 key sequences. Its 14 command-line cases already contain theirs. The recorder replaces paths from this Mac with placeholders, so recordings work on other machines and show nothing private. Done: 1,118 recordings of red, each replayed twice without a difference, and a wrong one that fails. For vimlet also 325 random sequences, and what its text, motions, text objects, registers and key parser answer on their own.
5. **Measure Rust red's speed** on this Mac. Done: `tools/time-red` runs red's own benchmarks three times, and `red/speed.json` holds the medians. Typing varied between 0.8 and 2.0 ms with what else ran on this Mac, so a comparison times both versions one after the other.
6. **Write the first rules in `PORTING.md`.** Done, from "Look-alikes" in `RESEARCH.md` and what I checked for this plan:
   - signatures first, with `todo.port`
   - take an enum out, change it, put it back
   - unique names for private helpers, because two with the same name in one package don't compile
   - wrapping arithmetic only where Rust relied on it
   - workers wait only in Blood's own calls, never in C (checked)
   - the ordered regex search
   - in a method that takes and returns its value, move it into a local before changing a list in it (checked)
   - keep a buffer alive while C reads it (Blood issue #717)
   - copy a value before a call that changes it in another argument (#917)
7. **Update the rules for workers, together with the `port-red` skill.** Done. Both said to port bugs as they are and to redesign later, which contradicted the planned fixes and improvements. The new rule for workers:

   > **Follow the signatures and the improvements your task names.** Port everything else as the Rust does it, including its edge cases and anything that looks like a bug. Report other bugs instead of fixing them.

   The skill has the same exceptions and points to `IMPROVEMENTS.md`, which `codex-job` protects from changes like the other plans.
8. **Count Claude's own usage.** Done. Claude Code logs the tokens of every answer, for my subagents too, and how long my own turns take (checked). A small script, `tools/claude-usage`, adds them up by phase and model. It reads nothing else from the logs, and only sessions that belong to this port. Claude Code deletes its logs after 30 days, so the script saves its sums in `.jobs/`, next to the job log.

- **Done when** Rust red replays every recording twice without a difference, the wrong recording fails, and each model has finished one small job under the new rules.
- **Speed:** nothing to compare yet. This phase sets the numbers that later ones are measured against.
- **If we stop here,** Rust red has about 1,000 recordings to catch its own regressions.

### 1. vimlet

The pilot, because Neovim can judge it and it touches no terminal or files. The four jobs marked "Both" run on both models.

| Job | Rust file (lines) | Blood files in `vimlet/` | Model |
|---|---|---|---|
| Signatures | `lib.rs` (98) and all public types and functions | `vimlet`, and all files below | Ada |
| Tests and case runner | `examples/trace.rs`, 46 tests | `pkg/vimlet_host`, a package of its own | Astra |
| Text and types | `text.rs` (260), `types.rs` (155) | `text`, `types` | Both |
| Registers | `registers.rs` (165) | `registers` | Both |
| Text objects | `motion/objects.rs` (453) | `motion/objects` | Both |
| Key parser | `engine/parser.rs` (459), `EditingState` from `engine/mod.rs` (216) | `engine/parser`, `engine/state` 157 | Both |
| Resolver and blocks | `motion.rs` (161), `motion/block.rs` (102) | `motion/types` 9, `motion/resolver` 196, `motion/block` | Astra |
| Motions | `motion.rs` (456) | `motion/resolve` 358, `motion/operator` 607 | Astra |
| Session | `engine/mod.rs` (782) | `engine/pending` 31, `engine/session` 373, `engine/resume` 767 | Ada |
| Edits, 2 jobs | `engine/edits.rs` (550) | `engine/edits/resolve` 12, `engine/edits/operator` 275 | Astra |
| Commands, 3 jobs | `execute.rs`, `insert.rs`, `put.rs`, `visual.rs` (1,132) | Same names in `engine/` | Astra |
| Playback | `playback.rs`, `macro_transaction.rs` (267) | Same names in `engine/` | Astra |
| Command line | `command_line.rs` (239) | `command_line` | Astra |

The signatures already contain all of `engine/api.rs`. The engine's jobs run at the same time, so their check only compiles them. The recorded cases run once all of them are merged.

Numbers after a Blood file say where it starts in the Rust file. vimlet's `guide/` (423 lines) is only documentation and becomes the README.

- **Done when** all 407 cases match both Neovim's recorded answers and Rust vimlet, and the 46 tests pass.
- **Speed:** replaying all cases takes at most 20% longer than in Rust vimlet.
- **Then** I compare both models, update the table in the `port-red` skill, add the forecast here, for Codex and for Claude, and wait for your OK.
- **If we stop here,** Blood has a tested Vim engine that any program can use.

**Result (2026-12-23).** Finished, with every check passed:

- All 407 cases match Neovim and Rust vimlet. So do the 325 random ones and the 45 translated tests, also in a release build and with Blood's memory guards. The 46th Rust test is only about its Ropey adapter, which the port doesn't have.
- 6,000 new random sequences with 113,619 keys gave the same steps, text, state and registers as Rust. They aren't committed.
- To test the tests, I broke the port in eight ways. They noticed seven, and the eighth had no effect.
- **Speed:** 420 to 451 ns per key, and Rust 452 to 505, measured in turns. The Mac was busy, so both were slower than the 216 ns from the groundwork. In a 2 MB file, all ten motions we timed were faster than in Rust.
- **Differences that remain:** none known. The bugs of Rust vimlet that we found are in `BUGS.md`, and the port keeps them.

**The models.** Five jobs ran on both, with the same task and check:

| | Astra | Ada |
|---|---|---|
| Correct at the first try | 5 of 5 | 5 of 5 |
| Time per job | 120 s | 101 s |
| Output tokens per job | 9,400 | 6,100 |
| Input tokens per job | 1.5 million | 0.9 million |

- **Quality was the same.** In the review, Ada's version was a little simpler twice (registers, text objects), and Astra's fitted our style better once (parser). Both noticed the same bugs in vimlet.
- **Astra also managed the engine**, seven jobs whose check could only compile them. The recorded cases found no mistake in them later.
- **Ada used 35% fewer output tokens.** Whether that makes it cheaper depends on what the two cost you.
- **Three attempts count as failed in the log**, two of Astra's and one of Ada's. All three were my mistakes: a test that wrote a value in the wrong format, and one that called code from another task.
- **The split stays as planned:** Astra by default, Ada for work where a mistake is expensive. vimlet had none of that, such as crash safety or memory shared with C, so the pilot says nothing about it.

### 2. Libraries

Everything under "Libraries to create", plus the two that red already keeps apart from the editor: file type detection (`red.filetype`) and workspace search (`red.search`). `cmark` can finish any time before phase 6, where hover popups need it. The others run in parallel, with `rope` and `tty` first.

- **Linux x86-64.** The GitHub repo gets set up as soon as the first library with C code is merged, so there's time to fix what fails:
  1. I write the workflow. It runs every package's checks on `ubuntu-24.04`, which has a compiler that Blood can use. First it checks the processor, because GitHub doesn't promise one with everything Blood needs.
  2. I go through all files and commits, and list what the repo would show. For example, `tools/codex_job` names the Codex models and the jail's host, the `port-red` skill names other folders of yours, the commits have your email address, and copied code has licences.
  3. I ask you whether to create the repo, under which name, and what stays out. Nothing gets pushed before that, and I also ask before every later push. If you'd rather not have a public repo, this phase needs another Linux x86-64 machine before it can end.
  4. The workflow gets no passwords or keys, and GitHub can't reach the jail or this Mac.
- **Done when** each library gives the same results as the crate it replaces, on macOS, Linux arm64 and Linux x86-64. `red.filetype` detects the same type as Rust red for every file in red's detection tests.
- **Speed:**
  - `rope` needs at most twice `ropey`'s time to open, edit and look up lines in `src/editor.rs` (2 MB). If it can't, we stop and rethink it before building on it.
  - A Lua round trip stays under 1 µs. The probe took 0.05 to 0.1.
  - A first parse takes at most 20% longer than in Rust red.
- **Measured on 2026-12-23, all three limits met:**
  - `rope` takes 0.42 to 1.20 times as long as `ropey` in the 12 things that `tools/compare-rope` measures, with one rule for line endings in both.
  - A Lua round trip with a small record takes 0.63 to 0.72 µs, and 0.55 to 1.05 in Rust.
  - A first parse needs as many processor instructions as in plain C and with the libraries that Cargo built (within 0.2%). Times varied too much with what else ran on this Mac.
- **Differences so far:**
  - `cmark` takes twice as long as Rust: 1.25 against 0.63 ms for 55 KB of Markdown, and the time grows with the size only. Phase 8 checks whether that shows, because there red parses a file once per change instead of several times.
  - `red.search` has no index. In red's source it's about as fast as Rust with one, but misses the 20% in 7,800 files with 60 MB: a rare word takes two to three times as long, and a frequent one 11 to 13 instead of 2 to 3 ms. Question 3 in `QUESTIONS.md` is about that.
  - `red.search` can't look into folders whose names aren't valid UTF-8, because Blood's file system calls can't list them. It says so in its result. Rust red can.
  - `red.filetype` has the same limit when it looks for Hare sources (`.ha`) in the folders around a file.
  - `clipboard` uses helper programs on Linux, such as `wl-copy`, where Rust red talks to the desktop itself. `trash` refuses to move something to another file system, where Rust can lose changes. So on Linux it can't delete to the trash on a drive where the user may not create a trash folder. Rust red with `trash` 5.4.0 copies the file to the trash in the home folder then. An invalid search pattern gets another error message.
  - `red.filetype` takes 7 to 8 µs for a known extension, and Rust 5. When it depends on the text, it's faster: 19 to 25 µs, and Rust 35 to 41.
- **If we stop here,** each library is useful to other Blood programs.

**Result (2026-12-23).** All 16 libraries and packages are finished, and nothing in them is unfinished code. They pass their recordings on macOS, Linux arm64 and, since 2026-12-24, Linux x86-64 (commit `76b7862`).

**The jobs.** 34 jobs for the libraries and 3 for the two small ideas:

| | Astra | Ada |
|---|---|---|
| Signatures | None | 7 jobs, all right at the first try |
| Code | 19 jobs | 11 jobs |
| Failed attempts | 9 | 1 |
| of those, my mistake in a check or a tool | 7 | 0 |

- **The split stays as planned:** Astra by default, Ada for signatures and work where a mistake is expensive.
- **Seven of the ten failed attempts were my mistakes,** in a check or in `codex-job`, not in the work.

### 3. First editor

This is the biggest phase, because red can't start without its config, themes, status line and saved workspaces. So it has four steps, and each one has to pass its own check before the next starts:

| Step | What it covers | Rust lines | Done when |
|---|---|---|---|
| 3a. Base | Files, text, windows, config, themes, basic dialogs, and what red knows about each language | 25,500 | Its translated tests pass. red's default config and yours load with the same values as in Rust red, and all 134 theme files give the same styles. Yours only gets tested on this Mac and never gets committed. |
| 3b. Open and move | Startup, input, vimlet's motions, scrolling, wrapping, splits, search, marks, messages, status line | 19,900 | Every recording that only opens, moves and searches passes: 339 of 1,118 |
| 3c. Edit and save | Edits, registers, system clipboard, undo tree, repeat, saving, changes on disk | 5,500 | Every recording that uses only ported actions passes |
| 3d. Survive a crash | Snapshots, saved workspaces, `--resume` and the new journal | 2,800, plus the journal | 200 random kills and traps. Each time, `--resume` brings back the text and the undo tree as they were after the last finished action. The three tests under "Crashes" pass too, except for the detached session, which comes in phase 9. |

**After 3b I stop and wait for your OK.** By then six improvements are finished (1, 4, 7, 8, 10 and 12), and number 11 has started. You get a comparison with the parts of 3a and 3b that were translated as they are:

| Question | What I compare |
|---|---|
| Is the code as small as planned? | Lines of each improvement, planned and real |
| Is it harder to write? | Tries, tokens and time per 100 lines of Rust, for each Codex model |
| Does behavior get lost? | Differences that recordings and reviews found |
| Is it faster? | Startup, moving and scrolling, compared with Rust red |
| What didn't work? | Parts that went back to plain translation, and signatures that had to change |

For each improvement that's still to come, I say whether I'd keep it, change it or drop it. The forecast gets updated too. Number 1 has only its own tests by then, because editing starts in 3c.

Code in this phase calls about 350 functions that belong to later ones, mostly questions such as "is a panel open?". They follow the rules under "How an area gets ported".

- **Speed:** key press to screen, startup and scroll output, on files without highlighting.
- **If we stop here,** you have a small Vim-style editor that doesn't lose work.

**Result of 3a and 3b (2026-12-23).** The editor opens files, moves, scrolls, splits and searches. 41,000 lines of Blood stand for 45,400 of Rust, including declarations that later steps fill in.

- **Recordings:** 274 of 274 match, with 2,091 steps. As you agreed, the check leaves out 65 of the 339: 50 use Helix mode, and 15 come back in the step that `red/fixtures/later.tsv` names for each.
- **Random keys:** 1,992 of 2,000 runs with 151,455 keys match completely. The other eight stop at `0`, `^` or `$` in a first line that's partly scrolled out, which is listed under "Differences from Rust red".
- **Your config** loads without a complaint, on this Mac only.

**How the improvements worked out.** Lines without tests, comments and empty lines:

| | Rust | Planned | Real | What came of it |
|---|---|---|---|---|
| 1. List of latest edits | 450 | 250 | 258 | As planned. Editing uses it from 3c on. |
| 4. One way to save | 420 | 230 | 429 | Not smaller. One version instead of eight, stopped at every step in tests. |
| 7. One finish step, one paint per round | 1,550 | 800 | 851 | As planned, with a third of the processor time for scrolling. It also caused three of the five mistakes that random keys found, because Rust red settles the view whenever it draws. |
| 8. Remembered rows, one walk | 760 | 420 | 932 | Twice the plan. Part of it is new: very long lines get wrapped piece by piece. |
| 10. Settings described once | 300 | 100 | 160 | Plus `pkg/fields` with 312 lines, which any program can use. |
| 11. Commands described once | 1,900 | 1,450 | 730 so far | Finishes in phase 4. |
| 12. Dialogs are a closed set | 300 | 120 | 269 | Smaller by a tenth. The compiler now checks that no dialog gets forgotten. |

- **Is the code as small as planned?** No. Without number 11, the six come to 2,899 lines plus `pkg/fields`, where 3,780 were in Rust and 1,920 planned. That saves 23%, or 15% with the package, instead of half.
- **Is it harder to write?** None of Ada's 11 signature jobs failed. Of the 20 failed attempts, 19 were Astra's, and the log doesn't separate improvements from translation well enough to blame them.
- **Does behavior get lost?** Yes, a little, and mostly in number 7. The recordings missed it, and random keys found it.
- **What didn't work?** Nothing went back to plain translation.

| Speed on the same Mac, in turns | Rust red | Port |
|---|---|---|
| Start (Rust red also loads plugins and highlighting, which the port doesn't have yet) | 85 to 86 ms | 12 to 13 ms |
| Search, a typical key | 0.74 to 0.84 ms | 0.39 to 0.48 ms |
| Search, the slowest 5% (first letters, in a 2 MB file) | 3.7 to 3.8 ms | 7.7 to 8.6 ms |
| Processor time for 200 scroll keys | 360 to 370 ms | 110 to 130 ms |
| Output for 200 scroll keys | 2,160 KB | 1,384 KB |

The slowest search keys take twice as long as in Rust red, but stay under the limit of 16 ms.

**What that means for the improvements still to come:**

- **Keep** 2, 3, 5, 6, 9, 13, 15 to 18, 20 to 22, 24, 25, 28 and 29. They replace copies of the same thing with one, which worked here. Expect about half of the planned savings.
- **Keep, with a check first:** 14, 19 and 23 change when something happens, like number 7. Their recordings and random keys come before the code.
- **Decide again before phase 10:** 26 and 27 save little for their size (15%), and they touch work that isn't saved.

**Result of 3c and 3d (2026-12-24).** The editor edits, saves, notices changes on disk, and brings unsaved work back after a crash. `STATUS.md` has the results next to Rust red: crashes, recordings, random keys and speed.

### 4. Everyday editing

The command palette, pickers, substitute, macros, multiple cursors, comments, mouse, pane resizing, theme browser, shell commands, directory lists with Git status, the notification browser and key hints.

- **Done when** its recordings pass, and pickers show the same results in the same order.
- **Speed:** typing, search and pickers.
- **If we stop here,** it's a comfortable editor for plain text.

### 5. Syntax

Highlighting, text objects, indentation, code exploring, and `red plugin install` for language packs.

- **Done when** both versions give the same colors, objects and indentation on sample files for every bundled language, and `red plugin install` adds a language pack from the catalog, from GitHub and from a folder. A long editing run must not leak memory from C.
- **When the editor starts using it:** pasting several lines into a raw string in Rust code must not change their indentation. The paste in `red/editor` doesn't know about strings yet.
- **Speed:** the phase 3 limits, now with highlighting on.
- **If we stop here,** it's an editor for code, without completion.

### 6. Language servers

The client, completion, snippets, diagnostics, hover, signature help, rename, code actions, workspace edits, format on save, language tools and Copilot.

- **Done when** a scripted server gets the same messages from both versions, a failed workspace edit leaves every file as it was, and rust-analyzer and a TypeScript server work in a real project.
- **Don't forget:** Saving also removes spaces at the ends of lines without any language server, and that's on by default.
- **Speed:** `interaction_bench.py signature`, which types while a stand-in server answers, and `edit_replay_bench.py --lsp incremental`.
- **If we stop here,** you can write code in it every day, without plugins.

### 7. Plugins

The Lua host, panels, trees and workspaces, JSON-RPC plugins, `red plugin test`, and the package manager's screens. Host API 0.24.0 has 149 calls, 50 events and 59 helpers. This phase covers everything except the 25 calls and 22 events that belong to agents.

- **Done when** 12 of the 13 bundled plugins run unchanged, all but the agent plugin. Every call and event of this phase has a test that passes in both versions. A plugin that loops or uses too much memory is stopped the same way.
- **Don't forget:** `tools/compare-sessions` starts Rust red without plugins, because the port has none. Once it does, run it with plugins on in both. With them, Rust red scrolls one row further after `30Ox` or `12O` and Enter.
- **Speed:** Lua callbacks, startup with all 12 plugins, and `git_workspace_bench.py`.
- **Then** we catch up with red for the first time.
- **If we stop here,** it covers most of red's daily use.

### 8. Markdown and images

Hidden markup, tables, code blocks, math, front matter, links, and images in kitty, sixel and iTerm2 terminals.

- **Done when** both versions show the same screens for red's Markdown samples and send the same image data to each kind of terminal.
- **Speed:** scrolling through a large Markdown file.
- **If we stop here,** only detach and agents are missing for users.

### 9. Detach

The background owner, attaching and stopping, with detach protocol 5. The part that runs the editor without a terminal comes earlier, in phase 7, because `red plugin test` needs it.

- **Done when** each version's client can attach to the other's owner, which proves the protocol matches, closing the terminal at random points loses nothing, and the clean-up leaves a detached session alone while it runs.
- **Speed:** `detach_bench.py` takes at most 20% longer than with Rust red.
- **If we stop here,** everything but agents works.

### 10. Agents

Codex and Claude Code, the agent pane, inline assist, comments, history, reviews, following an agent's edits, commit messages written by AI, and the agent plugin with its 25 host calls and 22 events.

- **Done when** scripted stand-ins for both programs get the same requests and lead to the same screens, an agent's edit never overwrites unsaved text or moves your cursor away, the agent plugin runs unchanged, and both real programs finish a task in a live test.
- **Speed:** typing while an agent streams its answer, p95 under 16 ms.
- **If we stop here,** all planned features work.

### 11. Release

Updates, welcome, tutorial, lessons, what's new, self-check and the commands for red's built-in files. Then we catch up with red a second time, package the three platforms, and take over red's name and folder.

- **The beta comes first,** see "The finish line". It may still lack the terminals and Flare, and red gets built on your Mac instead of being packaged.
- **Before every package, `tools/check-loops`,** for each platform and on exactly the commit that gets packaged, as long as the port was on Blood 0.0.21 or 0.0.22. Since 0.0.25 it's no longer needed. Those two can compile one kind of loop wrongly (`BUGS.md`, "Blood"). A Mac checks the Linux packages too. If it finds a loop, there's no package until that one is looked at or rewritten.
- **Done when** nothing calls `todo.port` any more, all recordings, tests and speed limits pass on all three platforms, sessions from Rust red open, and you've used it for your own work long enough to trust it.

## Astra and Ada

Astra ports about 87% of the lines, because a recording or a test can prove them. Ada gets the other 13%, marked with a star in the last section:

| Ada's work | Why |
|---|---|
| Signatures for every area, including its improvements | Ownership gets decided there |
| The shared pieces under "Design improvements" | Several areas build on them |
| Text buffer, undo tree, `replace_range`, anchors | Everything rests on them |
| Journal, snapshots, restoring, saving, changes on disk, deleting old sessions | A mistake loses someone's work |
| Main loop, workers, detach | Tests rarely catch timing bugs |
| Lua host, tree-sitter memory, pack loading | Memory shared with C |
| Applying edits from agents and language servers | They can overwrite unsaved text |
| Package installs, plugin file access, updates | Security |
| The Codex and Claude processes | Long-lived processes and pipes |
| The first job of each new kind | Its pattern goes into `PORTING.md`, so Astra can do the rest |
| Reviews of Astra's work, and whatever Astra failed twice | Fresh eyes |

How jobs run:

- Up to four Astra and two Ada jobs at a time, on different files, each on its own `job/NAME` branch. A second session works on phase 5 with six places of its own (`STATUS.md`).
- **Keep the places filled** while there's independent work that's already approved. I write the next tasks before the running ones end. I don't start a later step or invent work for it.
- **No waiting loops.** Jobs, long checks and `tools/check-linux` run as background commands that report when they finish. Meanwhile I review, merge and write tasks.
- **Small things I do myself:** fixes after a review, small modules and leftover bugs, whenever writing the task and checking the result would take longer than the change. Expected values still come from the Rust, and the full checks run. Ada reviews risky code (saving, crash recovery, shared memory, the main loop), also when I wrote it.
- Reviews cover a whole feature, up to about 1,000 lines of Rust, so the reviewer sees how its parts fit together.
- Every task names the improvements it includes, or says that there are none. Jobs with an improvement get `kind: improve`, so `codex-job log` shows them apart from plain translation.
- Effort is `high`. Ada gets `xhigh` for the text buffer, the journal and anything shared with C.
- If the pilot's numbers don't support this split, I change it and tell you.

A task looks like this:

```
model: astra
kind: translate
write: vimlet/registers.blood
check: cd vimlet && blood test registers_tests.blood

# Port vimlet's registers

Port `rust/vimlet/src/registers.rs`. The types and signatures are already in `vimlet/registers.blood`.
Replace every `todo.port` call, keeping the order of operations and the Rust's edge cases.
Improvements: none.
```

## Keeping up with red and Blood

- **red.** After each phase, a script lists the commits since the pin, grouped by area. The next one goes to a commit on `main` that the user names, not to a release ("The finish line"). At a catch-up, the pin moves for everything at once: I run `tools/codex-job setup` with the new commits, so the jail gets the same code, and record the new version. You approve the changed recordings, and workers port the differences from the Rust diff.
- **Blood.** A new version gets installed next to the old one. All recordings, tests and speed checks have to pass on it before the pin moves. Between upgrades we stay on the pinned version, even if a newer one has something we want.
- **Blood bugs.** We work around them, note the workaround and its issue number in `PORTING.md`, and try to remove it at the next upgrade.

## Risks

| Risk | What we do about it |
|---|---|
| Red's tests miss behavior, and so do the recordings | Coverage run, comparison in a real terminal, reviews that look for differences |
| An improvement loses a behavior that nobody wrote down | The recordings, a check for each improvement, and translating that part as it is if it fails twice |
| Improvements make it harder to carry over later changes in red | Each Blood file names its Rust file on top, and the tables at the end show where every part went |
| Work on red goes on, and the port falls behind | Two planned catch-ups. The list after each phase shows how big they're getting. |
| Blood is early, with 348 open issues, some about wrong code | Pinned version. Recordings run on both debug and release builds. |
| An overflow that was harmless in Rust ends the program | Rule for wrapping arithmetic, random inputs in tests, and the journal |
| The edit that crashed the editor crashes it again on every `--resume` | The journal gets one try. After that, `--resume` opens the last good snapshot and keeps the journal. |
| The public repo shows something private | You get a list before it's created, your config never gets committed, and I ask before every push |
| Memory shared with C leaks or is freed too early | Only in `lua` and `langpack`, both written by Ada, with long-running memory tests |
| Our text buffer is too slow | Speed limit in phase 2, before anything depends on it |
| `blood test` passes when the tested code exits early with 0 (#403) | The check also compares the number of tests that ran |
| Nobody can review 900 files | Merges by feature, small files, and a comment on top that names the Rust file |

## Differences from Rust red

Each phase adds what it finds.

- Husk, Helix mode, Mermaid, Windows and Intel Macs, as listed under "Scope and versions"
- A crash in a background task ends the whole program. In Rust red, the file picker's two threads survive one and show an error. The journal makes up for it.
- The 12 problems listed under "Design improvements" are gone.
- A line copied without a line break of its own is pasted completely, on a line of its own (improvement 31).
- Only a line feed ends a line, and a `\r` right before it belongs to the ending (improvement 32). In Rust red, a lone `\r`, VT, FF, NEL, U+2028 and U+2029 also do.
- A color such as `#1éé1` in a theme is reported as invalid. In Rust red, it ends the editor.
- Old session folders get deleted (proposal 5).
- If red's private folder can't be read by its owner, because its permissions were changed by hand, the port reports an error. Rust red resets the permissions.
- `red --resume` brings back edits made after the last snapshot. Rust red loses those.
- Undo and redo in Insert mode, on a key of your own or by a plugin, end the open undo step first. So undo takes back the letters just typed, and then the step before them. Rust red undoes the step before them right away, over the wrong letters, and no red can open the session after that (`BUGS.md`). A plugin's revert of an older step ends the open step in the same way. Ten recordings in `completions.jsonl` have such an undo. From there on, they're compared with the port's own values in `red/fixtures/next/undo_while_typing.jsonl`, until the pinned red has its own repair.
- If a file changes on disk, or a formatter rewrites it on save, while you're in Insert mode in it, the cursor stays with its text. Rust red keeps the line number, and the next letters can go into another line (`BUGS.md`). Outside of Insert mode, after a reload, a formatter or trimming, cursor, running selection and window follow the text. After an agent's or a server's edit, they're as in Rust red 881ac1915 (cursor and selection as before this package).
  - If nearly all lines of a long file change at once and lines are also added or removed, or if comparing them takes more than 250 ms, the typing keeps its line number, as in Rust red after a reload.
  - If all line endings change and a line is added in the same step, typing on an empty line can go on in another empty line.
- After a reload, a formatter, a language server's edit or an agent's edit, `'<,'>`, `gv`, marks and the jump list stay with their lines, in every mode. Rust red takes them to the start or the end of the new text, so `:'<,'>s` can change the whole file (`BUGS.md`).
  - If all lines of the selection are gone, the range is the next line, as in Neovim. If they were at the end of the file, it changes nothing, or the last line if the file doesn't end with a line break. Neovim changes nothing then. After your own `d` at the end of the file, it's always the last line, as before.
  - A mark on a deleted line goes to the next line, or to the last one, as after your own `dd`. Neovim removes it.
- Ranges with marks, such as `:'a,'bs/x/y/`, don't exist, as in Rust red. There are only `%`, numbers and `'<,'>`.
- After a forced reload on a key of your own in Insert mode, `u` brings back the letters you just typed. In Rust red they're gone (`BUGS.md`).
- In all these cases, Ctrl-U in Insert mode deletes everything between the start of what you typed and the cursor. Text that somebody else puts into or over those letters, or exactly at the cursor, goes with it, and `u` brings it back. Of text that arrives exactly at the cursor, everything from the first line break on goes behind it, unless the cursor is at the start of a line. If somebody changes your line and also adds or removes a line that looks almost the same, the cursor can be at a wrong place, and `u` brings back the text. The same goes for an empty line if somebody changes all line endings and adds or removes a line in one go.
- After such an edit, `I` in Visual mode only writes into the row with the cursor, and text that somebody puts right beside a selected place of a snippet isn't part of it. In Rust red, the letters go into the wrong rows, and the next letter replaces that text (`BUGS.md`).
- If you go to another file on a key of your own without leaving Insert mode, the insertion starts anew there. In Rust red, Ctrl-U still stops at the place in the old file (`BUGS.md`).
- An agent's edit while you type in the same file is an undo step of its own, in the agent's name. In Rust red it goes into the step of your letters, and `u` takes back both (`BUGS.md`).
- The card of an agent's inline change doesn't offer `u` while you've typed newer letters in Insert mode. Rust red does, and `u` then hits the wrong letters (`BUGS.md`).
- If `red --resume` can't read the newest snapshot, it keeps a copy in `failed-journals/` and says so. If the copy can't be made, that session is left as it is. Rust red deletes the file with its next save (`BUGS.md`).
- `red --resume` first offers sessions with unsaved work that's nowhere else. In Rust red, a text without a name that `:q` kept for the next start can hide a crashed file for good (`BUGS.md`). An older version of a kept text counts as kept, too, if undo in the newer one leads back to exactly that step. Each text needs a kept one of its own. This only changes which session comes first, and clean-ups don't look at it.
- The hint about unsaved text after a crash doesn't come for a text without a name that the next start in its folder shows anyway. Rust red gives it there, too, once for each closed window (`BUGS.md`). The search goes by the journal and never touches the files of old sessions, which could be on a drive that doesn't answer.
- When a window from `red --resume` quits, the folder's saved workspace keeps its texts without a name, unless the window has the same text or went on with it. Rust red overwrites them (`BUGS.md`). If the workspace can't be read, red says so and doesn't write to it.
- If the newest file of a folder's saved workspace is damaged, the port keeps it as `damaged.json` in the same folder, only the last one, and says so at the start. If it only gets damaged while red runs, the copy is made when red quits, without a message. If the version before it is damaged too, nothing is moved, and red can't save the workspace. Rust red deletes it without a word (`BUGS.md`).
- **Saving over a file** does three things that Rust red doesn't:
  - It waits until the system has written the text to the disk. On a Mac, a save of 4 KB then takes 0.4 ms instead of 0.06, and one of 5 MB takes 2.2 ms instead of 1.5. On a slow drive red stands still for that long, because it saves on the main loop: on a disk image, usually 6 to 16 ms, and 115 ms at worst. A slow USB stick or network drive can take longer (not tried). If that fails, the save has failed. Drives that can't do it count as before.
  - If another program put a new file in the same place during the save, red says so, and the text stays unsaved. Rust red says "written" (`BUGS.md`).
  - After a save that broke the file, the next one repairs it without asking, but only if the file is still as that save left it. If somebody else has changed it since, red asks as always.
- **A key with a list of your own that saves and then quits,** such as `["Save", { Quit = true }]`, stops if the save fails, and waits for a formatter. That also holds if a macro or a plugin's program comes between the two, and for commands in such a list, such as `{ Command = "w" }`. Saving everything doesn't wait for a text without a name. Rust red quits and loses the text (`BUGS.md`). `:q!` and a key that only quits stay as they are. If a program still runs in a terminal once the formatter is done, the port stays open and names it, also after `:wq`, where Rust red says nothing.
- In a folder where you may write but not list the files, `:w new.txt` works in Rust red. The port says "Permission denied", because it holds on to the folder while it saves.
- Only one window per folder can write the saved workspace. A second one with a text without a name can't quit then, not even with `:q!`, as in Rust red. The port's message says how it can: `:w NAME` or `:bd!`. The same goes for a workspace that can't be read.
- If only the panes in a session file are damaged, `red --resume` leaves them out and still brings back the text. Rust red takes the snapshot before that.
- Downloads need `curl`.
- At most 64 shell commands run at the same time. The next one shows "shell command queue is full" (B3 in the audit).
- A file type rule with a pattern of more than 4,096 bytes, or with something repeated more than 4,096 times, is refused, and with it all of `[filetypes]` (B18).
- After `kill -TSTP` from another terminal, the shell also shows "red stopped unexpectedly", though red is only paused. `Ctrl-Z` doesn't (B10). Blood writes the registered text for every signal that stops the program.
- `:w` of a new file in a folder that you may write to but not list says "Permission denied", because the port syncs the folder too. `:w!` saves it (B20).
- Where macOS says "Operation not permitted", for example for a locked file, the port says "Permission denied". Blood has one kind of error for both (B21).
- `require` stops with an error inside a `table.sort` or `string.gsub` function of a plugin. In Rust red it works there.
- Searching the workspace uses no index. It finds the same.
- An `excludesFile` whose path has a space in it counts, as in Git. Rust red overlooks it.
- Searching for a raw byte, such as `(?-u:\xFF)`, finds nothing. Rust red shows an error.
- The cursor treats a few characters differently (checked). Blood and Rust agree on what counts as one character, except for 57 unassigned characters, and in broken Hindi or similar text, where a vowel-killing sign has no letter before it.
- `red husk` and `--no-typecheck` say that this version only runs Lua plugins. Both are only for Husk.
- red refuses to start if its output goes into a pipe or a file ("stdout must be a terminal"). Rust red writes the screen into it.
- A read-only preview isn't there after a crash. In Rust red it comes back as an editable "[No Name]".
- The actions `ClearDiagnostics`, `BufferText`, `ShowProgress` and `DoPing` are left out and say so. Nothing in Rust red uses the first three, and `DoPing` only sends the language server an empty search.
- Ctrl-C during a counted repeat such as `50000.` stops after the current round. Rust red types the first key of every round that's left.
- Text from the shell, as in `red <(git diff)`, never counts as changed on disk, because it can be read only once. Rust red can load an empty text instead (`BUGS.md`). `:w` refuses to write back to where it came from, also for a terminal behind `/dev/stdin`, where Rust red hangs. That includes `red /dev/stdin < /dev/null` on Linux, which Rust red should save. `:w!` still writes, except into a pipe that red got for reading. `:e!` and `:diffdisk` say that it can't be read again, where Rust red shows an empty text or hangs in a terminal. In a running editor, `:e /dev/stdin` refuses a terminal. red reads and writes through the descriptor that it was given, so on Linux nothing waits for a program at the other end of the path.
- `:update` finds no releases, because the port has none yet, and so nothing checks for them once a day.
- Quitting during `:update` also stops the update. It either hasn't touched the installed program by then or has already replaced it. In Rust red the update goes on after red has ended.

From steps 3a and 3b:

- An agent's edit keeps its lines in the right order, and a misspelled action in a key group gets reported instead of ending red. You approved both (`BUGS.md`, top).
- A motion that goes nowhere, such as `3k` on the first line, draws the cursor again. Rust red shows the terminal's own cursor until the next key.
- After `0`, `^` or `$` in a first line that's partly scrolled out, no empty or wrongly cut row appears on top (`BUGS.md`).
- If the last line is taller than the window and there's a `scrolloff`, `G` moves the view up by the margin at once. Rust red does that at its next full paint.
- The same goes for `p`, `gc` and other edits that end on such a last line. Rust red paints the view with the margin too, but then puts the cursor on the first row, as if the line started there (`BUGS.md`). The port has it where the line is.
- An edit that changes nothing, such as `:s/x*/$1/` without an `x`, leaves the other windows of the file alone. Rust red moves one whose cursor is below its edge after a split, by whole lines.
- A `scrolloff` or `sidescrolloff` takes at most half the window, as in Vim, and a `sidescroll` ends before the other margin. With larger ones, Rust red's view jumps back and forth. You approved this (improvement 33).
- A count before a key whose actions contain `Suspend`, such as `3` before Ctrl-Z, suspends once. Rust red stops three times. You approved this.
- Colors that get blended can differ by one step of 256 from Rust red on macOS, because Apple's `powf` rounds two values differently. On Linux both agree.
- In very big files, comparing two versions of a text can run out of its time earlier, and then shows one large change instead of several small ones.

From steps 3c and 3d:

- Editing actions from the palette, a plugin or your own key bindings do what the same keys do (improvement 9). They also fill the registers `-` and `1`, and end Visual mode. After `gJ` over a selection, `gv` selects it again, as after `J`. Rust red forgets it there (`BUGS.md`). `:join` over an empty line leaves no space at the end or the start, as with `J` and in Neovim. If a mapping of several actions first shortens the rows of a block and then pastes over it, the port goes by what is left at the block's corners and by columns on the screen. Rust red takes the same characters in every row. `ToggleCommentSelection` and `FormatSelection` stay in Visual mode as in Rust red, because their default keys leave it with an action of their own. `ToggleCommentLines` stays there too. With a count before a key that only has `ToggleCommentSelection` or `FormatSelection`, the port comments or formats once, like `2gc`. Rust red does it that many times, so that `2` comments and uncomments. If a line is too short for `ReplaceCharsAtCursor`, nothing happens and nothing is said, as after `9rx`.
- Dot after joining a selection works. In Rust red, it ends the editor (`BUGS.md`, top).
- If a disk is full, a save keeps the old file whole and says so. Rust red can cut the file off (`BUGS.md`, top). You approved this.
- A `--resume` that ends with an ordinary error, such as a current folder that was deleted, can be repeated without losing anything.
- If `red --resume` can't open a session, for example because its journal is missing, it goes on with the next one that has unsaved work, and a message names the folder of the first. If there's no other, it ends with the error and that folder. It only goes on if the session itself is the problem: with a full disk or a busy lock, it ends with the error, so that the next try starts with the same session. Every `--resume` also names the older sessions that nobody can open, because their journal is missing, belongs to another session or isn't private, or because their snapshot, their archive or a lock can't be used. It only does that if they have unsaved text, or a journal that could have some. It finds them without changing anything, and says nothing about a session that's open in another window. Rust red always ends with the error, without the folder.
- The message also names sessions without any readable snapshot. Rust red passes over those without a word (`BUGS.md`). Which session opens is the same.
- If the folder of a crashed session is gone, `red --resume` opens it in the current folder and says which one is missing. Rust red ends with an error, and always chooses that session again (`BUGS.md`). The current folder keeps its own saved session, and `:q` adds the texts without a name to it.
- After `G` onto a last line that wraps, plugins get the view's final first line. Rust red tells them the one from before its last scroll.
- With hidden markup and a very low window, the port and Rust red can remember a different `skipcol` after `}`. The screen is the same.
- A save that can't create its file names that file. Rust red names a temporary one, or none after `:w!`.
- A syntax error in `config.toml` has the same line, but its column can differ by a few characters, because the port has another TOML parser.
- Saving the status line's layout changes only its values in `config.toml`. Rust red writes the table again, without the comments inside it.
- `:w ~bob/x`, with the home folder of somebody else, only shows a message, as `:e ~bob/x` does. So do `:w new.txt` and `Ctrl-P` after red's starting folder was deleted. Rust red ends there, also with unsaved text, which `red --resume` brings back.
- After changing a selected word with `U`, `~`, `r` or `c`, `gv` selects the word again, as in Neovim. Rust red also selects the character behind it. At the end of a line that's the line break, and `d` then joins two lines (`BUGS.md`). A block keeps the columns of its start too, where Rust red moves the start to the beginning of the replaced text. So the last step of two recordings in `found.jsonl` (`comment_and_change_case_of_a_block` and `comment_and_replace_a_block`) is compared with the port's own value in `red/fixtures/next/block_start.jsonl`, which has the block where Neovim 0.12.2 selects it. All steps before it are compared with the pinned red. If red gets the same repair, the check says that the list has to go.
- After `J`, `gJ` or `:join`, and after undo and redo of them, `gv` selects the same text as before, as in Neovim. Rust red selects the whole joined line, or forgets the selection after `gJ` (`BUGS.md`). After `V` and a join, `` `< `` stays on the cursor's old character, in Rust red and Neovim it's the start of the line.
- After `U`, `~` or `r` on a part of the line around it, a selection keeps both ends, as in Neovim. Rust red moves them to the start and behind the end of the change (`BUGS.md`).
- After any undo or redo, `gv` and `:'<,'>` have the selection that belonged to that text, as in Neovim. In Rust red its ends follow the edits, so after `Vd` and `u` the range has a line too many (`BUGS.md`). A newer selection stays as long as its text is still there and wasn't edited after it. Neovim always goes back to the older one. If undo takes the newer selection's text away, the older one comes back in the port too: select two lines, `O`, Escape, `v`, Escape, `u`, and `:'<,'>` has the two lines again, in Rust red only the first. A `.` that repeats `gJ`, `gc` or `gq` over a selection isn't a new selection, so `gv` keeps the user's. The port remembers this for the last 1000 undo steps, and not over `red --resume`: after that, the ends follow the edits.
- After `O` or Enter below a line that's scrolled away in part, the new first line shows from its start. Rust red starts it in its middle (`BUGS.md`).
- A settings folder that is a link to a name that isn't UTF-8 (only possible on Linux) can't hold sessions, because Blood's `Fs` can't resolve such a link. Rust red can.
- A few view and cursor differences after random editing keys are listed in `STATUS.md`. They get fixed at the start of phase 4.

From phase 5:

- After an edit in code with syntax errors, a few colors or indents can differ, because tree-sitter repairs such code differently when it reuses an old tree. Rust red has the same two answers, depending on what was edited before (`STATUS-syntax.md`). In a code block in Markdown, the port always shows the colors of a freshly opened file, and Rust red shows others if you typed the broken code. With two windows on one buffer it can also happen in valid YAML: after an undo, Rust red paints some keys like strings, also after further redraws, and the port paints them right.
- How much code above and below a window gets parsed for its colors can differ, and with it the colors of code that starts further up or goes on further down. In Rust red it depends on how often it happened to draw: two windows of one buffer push each other's part of the text out, and `3` before Ctrl-O draws each jump. The port parses once for what it finally shows. After a split, and when a window changes to a text that another one shows, the port also parses twice, so its colors match there. But with two windows on one broken file, a name can stay without its color in one of them until you scroll or go to the other window. An edit doesn't always bring it back. In 600 random runs over colored code, 4 showed this. The other way round, Rust red can show normal Markdown text as code after an edit such as `3>>` with two windows, and the port shows it right.
- A window that's too narrow for its line numbers, which takes six splits in 40 columns, can leave the color of its numbers in one blank cell of the window next to it. Rust red clears each row before it draws text, and the port doesn't, because that's faster.
- While you type inside a comment or a string, code with a syntax error elsewhere on the screen can change its colors. Rust red keeps the old ones until something makes it parse again.
- If a language's color query fails, the text is shown without colors, and a message says why. In Rust red, the error ends the editor's current action.
- When red stops a language server, a plugin's program or a `:!` command, what that program left running goes too. Rust red only stops the program itself, except for `:!` (improvement 3).
- `red language check-indent` doesn't accept a fixture that's written as a list without names. serde_json does, although nobody writes them like that.
- `red language` names the general usage after a mistake in the arguments. Rust red leaves out the options that don't matter for it.
- `red language` refuses arguments that aren't UTF-8, as every other command does. Rust red takes them as file names.
- On a Mac, a language server hears the folder of a project as it was typed, such as `~/CODE/red`. Rust red takes upper and lower case from the disk.
- Packages with Husk are refused.

From phase 6:

- The problems of the last session show a moment after the first frame, because a worker reads them. If you type before that, they wait for the server. When red quits, the worker writes them while the servers say goodbye. Each version throws away what the other one kept, because they store a server's settings in another form.
- **Files that other programs change:** one worker watches the projects of all servers, where Rust red has a thread for each. A renamed file is reported as deleted under its old name and created under its new one, where Rust red calls both changed. A file that's deleted and written again within a moment can be called created instead of changed. The same goes for a file on Linux that another program replaces by renaming a new one into its place, unless it's in the folder of an open file or red has reported it as created before. On Linux, starting the watch walks through all folders of a project. red waits for that if you quit in just that time, and Rust red doesn't.
- **`:explore`:** one worker reads projects and another one long files, where Rust red starts a thread for each. red doesn't wait for a project when it quits, only for the parse of a long file. A click on a file whose language server is gone shows a warning, where Rust red passes the error on. A long file without a grammar shows its note at once, not after a parse in the background. The trail and the index look the same.
- A rename or a code action is refused if one of its files was closed, or closed and opened again, since red asked. Rust red puts the edit into whatever text is there now (BUGS.md).
- When a server's edit renames one file and changes another, the server hears of the change first and of the new name a moment later, because red looks for the new file's servers in the background. For each file, the order is right.
- Arrow keys and Delete keep working in Insert mode after a list was open, such as suggestions or the palette, and so does a count after suggestions. In Rust red, the keys do nothing until you leave Insert, and `2ob` adds only one line (`BUGS.md`). The recorder patches Rust red for that (`red-suggestions.patch`).
- When a server changes the text while a snippet or the list of suggestions is open, the port doesn't replace text that it no longer knows the place of. Two edits of an item that start at the same place come out in the right order (`BUGS.md`).
- A server that broke is gone. Rust red may report a second error of the same server.
- **`:languages reload`:** servers that go say goodbye in the background, while Rust red waits for each, up to a second. If a server can't be told of an open file, the new settings stay and the error shows. Rust red goes back to the old ones. A save that waits for a formatter gets written without it (improvement 16).
- When a detached session ends, its language servers are told. Rust red just kills them.
- **`:LspRestart`** (newer Rust red) doesn't stop the editor. It shows "Restarting NAME lsp", and the result follows once it's known. Rust red waits, with a stuck server for some seconds. In both, a new process only starts once the old one is gone. If you type while a save waits for a formatter that gets restarted, the port writes the file as it is by then.
- **A language server that stops reading** gets given up once more than 512 messages or 16 MiB wait, on top of what its pipe's writer already holds (as much again), and it has taken nothing for ten seconds: "… stopped reading messages". One that still takes a message now and then stays, however much is waiting. Rust red never keeps more than its limit. The editor goes on meanwhile. Rust red freezes for a second and then gives the server up.
- Each start of a detached session has a recovery folder of its own. In the newer Rust red, all starts share one until it holds unsaved work. The message about `red --resume` is the same. The owner takes 32 connections at once, and any more wait. Rust red has no limit.
- In Markdown, the message of a problem starts behind the label of an alert (`> [!NOTE]`). Rust red draws it over the label (B23).
- The log names the server in each line about language servers, and says how each one ended. `:di` writes the problems as JSON, sorted by file, where Rust red prints its own data types in any order.
- **Copilot:** its program starts a moment after the first request, because the loop starts all programs. When `config.toml` has a syntax error, the message about `:Copilot enable` can name other tokens than Rust red's. To offer Copilot, red looks for its program at most once a second. Rust red looks after every key, which takes most of a millisecond.
- `ClearDiagnostics`, `BufferText`, `ShowProgress` and `DoPing` answer "not ported yet". Nothing in Rust red uses the first three. `DoPing` asks the servers for all symbols of the project, only to see whether they answer.
- `ToggleMarkdownMermaid` and `:markdown-mermaid` answer the same until Mermaid diagrams are ported. `red/editor/actions/every_action_tests.blood` has the whole list. It runs every action once and fails if another one says so.

From phase 7:

- **Packages:** if another red replaces a package while you decide about it, the port asks again or refuses. Rust red removes or approves whatever is there by then (`BUGS.md`).
- With `wrap = false`, plugins hear when the window scrolls sideways. Rust red doesn't tell them (`BUGS.md`).
- When a plugin asks about a file without a language server, the answer can come a moment later, because red looks for servers in the background.
- **Ending from outside:** after `kill`, a hangup or a closed window, red puts the terminal back, saves what's unsaved for `--resume` and stops its programs. It has five seconds, then the signal ends it. The exit status stays the signal's. Rust red does the same (#593), with two differences: in the port, a second hangup doesn't shorten the wait, and red always gets a second to save (`BUGS.md`). The port's owner of a detached session still ends at once. If it started without room for its recovery folder, `--resume` then has nothing to bring back. That stays so after there's room again, until the next try, which can be five minutes away.
- **Limits for plugins that are programs of their own:** 100 documents without a name, 8 MB of stored values, 64 messages per plugin (also for Lua), and 16 MB of progress reports for one call of a companion. Rust red has none.
- **A plugin's program that only turns out not to start when red tries it:** the port first says that the plugin "is starting", then stops it, and the rest of the key that asked for it is dropped. Rust red opens its notice at once and runs the rest. That's so for a program built for another processor, and for a `#!` line with a relative path, a path over 255 bytes, a folder, or a file that isn't executable. Tried in both editors on macOS. A program that's missing, that isn't executable, or whose `#!` line names a missing one behaves as in Rust red, and so does one that starts and ends at once.
- **`red plugin remove --purge`** also removes what the plugin has stored in `preferences.json`, as in Rust red (#574). If the file has a value of the wrong kind, the port only names the place ("expected value at line 1 column 20"). Rust red also says what it found and expected. Messages of the system come without their number, as elsewhere.
- **A killed red and its plugins:** the worker of `red plugin check`, `test` and `try` ends after 20 seconds by itself, as in Rust red (#614). A companion ends when its input does, in both. One that never reads again goes on in both, and so does a program that a plugin started. If red was the terminal's first program, without a shell, Rust red's go down with the terminal, but the port's have process groups of their own and stay.
- **Wrong text patterns** in `string.find`, `match`, `gmatch` and `gsub` of a plugin get Lua's own message, with the line in front. Rust red leaves the line out.
- **Companions:** what a companion says without being asked isn't taken as the next answer, and one that closed its output starts again (`BUGS.md`). A companion ends with its plugin, also when the plugin loads again, and `$cancel` ends a running call at once, both as in Rust red.
- **The first start names what has to be installed again:** if Rust red has plugin packages or language packs, a message says so until it's dismissed, and `:messages` has the commands for up to three of each kind. Rust red has no such start.
- **The file name above the text** stays after a lesson of Learn Red (`BUGS.md`).
- **Commands in messages** start with `red-blood` until the release, for example `red-blood --resume` after a crash. `red` starts Rust red, which looks in its own folder and doesn't find the unsaved work.
- **Blood mode is newer than the pin** (red #630, #635 and #636, up to 519f91520): deleted text, new errors and saved files bleed while it's on, `calm_blood = true` makes all of it calmer, and the first `.blood` file bleeds once by itself. The pinned red only has the spill and the way back, and no setting `calm_blood`.

From phase 10, the user's terminals and agents:

- **Mentioning a terminal is newer than the pin** (red #643, 56f619ef7): a message that the agent's queue refuses shares no terminal. In the pinned red, the next message shares it (`BUGS.md`). The port has the part of #643 for Flare too: what its draft for the agent quotes names no terminal, however many `@` are in front.
- **Flare without Codex is newer than the pin** (red #632, f55a71a0a): it says how to go on with Claude Code, with `red-blood -c agent.backend=claude` until the release. The pinned red only says that Codex wasn't found.
- **The question before a terminal is handed over is newer than the pin** (red #634, 57c9d644f): with Claude Code it says "Your Claude Code rules for Bash do not apply there.", and "Hand over" only works once that was in sight. The pinned red doesn't say it. "Let it read" waits for that too, if the agent asked to run commands. Nothing changes for Codex, whose rules red checks, or if the agent only asks to read. The manual (`AGENT_WORKFLOW.md`) gets its sentence about this with the pin.
- **`red --stop` waits until the session is gone:** newer than the pin (red #652, 64f6b643b). It comes back once the owner has saved its work and given up the name, or fails after 10 seconds. `--detach` waits as long for an owner of the same name that is just ending. An attached window hears that the session is over and ends without an error. In the pinned red, `--detach` right after `--stop` can fail with "already running", and the window ends with "Broken pipe". The manual (`DETACH.md`) gets its sentences about this with the pin.
- **`red --stop` refuses if unsaved text would be lost:** if neither the journal nor a last snapshot can be written, for example on a full disk, the session goes on, and `--stop` names the texts and the reason and fails. Whoever wants to give the text up attaches and quits with `:qa!`. Rust red ends with status 0 there, and the text is gone (`BUGS.md`).
- **Red also asks before `RM -rf` and `SUDO`** in a terminal that was handed over: newer than the pin (red #661, ac77eb881). The pinned red only knows them in small letters, and on a Mac both start the same program (`BUGS.md`). None of the recorded command lines gets another answer.
- **Each message to the agent shares only the terminals that it mentions itself,** and only once the agent has it. That's newer than the pin too (red #651, b8c1e59f8). In the pinned red, all waiting messages have one list, so an earlier one shares the terminals of a later one, even if that gets discarded (`BUGS.md`). What follows from that:
  - After "Decline", the agent may ask again once it has your next message. In the pinned red, sending that to the queue is enough.
  - If sending fails, nothing is shared, and "Decline" still counts. The message then shares its terminal in the new conversation. So does "Retry". In the pinned red, the agent has to ask.
  - Taking a terminal back with Ctrl-w Enter counts for every message from before it, whether that waits, gets sent again, or may not have arrived. The message goes out unchanged, but doesn't share the terminal. If the agent couldn't see the terminal yet, red says "Your earlier message no longer shares @shell". In the pinned red, a waiting message shares it again.
  - **Ctrl-w Enter works in every terminal of the user's own,** also in frozen output. If no agent can use the terminal and no waiting message names it, red says "This terminal is yours · mention @shell to share it with the agent". In the pinned red, the key does nothing there, so nobody ever saw that sentence (`BUGS.md`). It stays that way with `disable_ai`. The list of keys after Ctrl-w has a line for it, which the pinned red doesn't have. So one step of the recording `prefix_shows_its_keys` and one of `tools/compare-terminals` are compared with the list as red e03a7092 draws it (`red/fixtures/next/prefix_keys*`). Both fail once the pinned red draws another list, and then the exceptions have to go. All of that is as in red #653 (d9c5bcd4) and #654 (e03a7092). **For the next pin:** since #653, Ctrl-w Tab also shows the next terminal in the frozen output of a terminal of the user's own. The port doesn't do that yet, because the recordings `random_14` and `random_69` show the pinned red, where the key does nothing there. Then the condition for Tab in `add_control_keys` can go (`red/editor/terminals/keys.blood`). What the user has assigned stays: their own Ctrl-w Enter and Ctrl-w Tab in a terminal that isn't shared, and in its frozen output also a prefix that means something else in Normal mode, such as Ctrl-b. So whoever has a Ctrl-w Enter of their own can only discard a waiting message, not take the terminal out of it.
  - A prompt that a plugin sends by itself shares nothing. In the pinned red, it takes the mentions of the messages that wait.
  - Waiting messages aren't saved in a session, so `red --resume` brings back neither them nor their mentions, as in Rust red.
  - The manual (`AGENT_WORKFLOW.md`) gets its sentences about this with the pin.

From phase 10, Flare:

- **A search that Flare no longer needs** doesn't hang: newer than the pin (red #640).
- **"Code actions" without a language server:** Flare's window stays at the bottom. In Rust red it jumps to the top.
- **A terminal whose program doesn't start within two seconds** is closed again. Rust red would wait for it. Until then, red waits too.
- **One more `u` in a rare case:** a macro agrees to a step that changes another file (W34d in `CATCHUP.md`).
- **Very large files:** before each step, Flare copies the text of all open files, and before the first step of a request that of each window's file once more. Rust red shares it instead. How long the next key waits, as the middle of three runs on the second Mac (`tools/time-flare`, at 75008070):

  | Open files | Step | Port | Rust red |
  |---|---|---|---|
  | one of 10 MB | split the window | 8 ms | 9 ms |
  | one of 10 MB | join two lines | 60 ms | 71 ms |
  | one of 60 MB | split the window | 32 ms | 10 ms |
  | one of 60 MB | join two lines | 219 ms | 215 ms |
  | four of 60 MB | split the window | 54 ms | 13 ms |
  | four of 60 MB | join two lines | 262 ms | 204 ms |

  Without Flare, the same join with `J` takes 15 ms in the port with 60 MB files, and 28 to 31 ms in Rust red. The port needs less memory, with the four files at most 1.7 GB against 2.5 GB.

From phase 10, language servers for agents:

- **Finding a server:** a worker looks for the servers of a file, so the first question about a file waits for that, at most 20 seconds. Rust red looks while the editor stands still. If red has several files open, their servers can hear of them in another order.
- **Plans:** a previewed rename remembers which folder and files it was made for, and a worker compares them before red applies it. Rust red keeps the folder open for up to two minutes. The worker prepares and compares one rename after the other, so with several huge ones at once, one can run out of its 20 seconds. Then nothing changes and the agent has to ask again.
- Once a turn of Claude is over, its open questions get no answer. Rust red still sends "agent turn changed" to nobody.
- **Two names for one file:** if a file is open under one name and the agent uses the other one of a hard link, the server hears the name of the open file. Rust red asks it about a file that it doesn't know, and then refuses the rename.
- If red can't tell a server about several files that a rename has changed, the agent hears of the first one only. Rust red lists all.
- When an agent's question gets cancelled before red has written it to the server, the server never hears of it.

From the pictures of 0.18:

- In tmux, red finds out which terminal shows it from tmux's list and from the programs around it. For three rare cases Rust red looks further, and the port shows block characters or text instead of pictures: if the variables of the pane are gone, for example after `sudo`, if somebody attaches through ssh to the same computer, and if the terminal of a client is only known from that client's variables. `markdown_images = "kitty"` still draws them.
- At most eight pictures are downloaded at once. Rust red has no limit.
- What you paste while red starts stays a paste, even if the connection cuts it right after its first byte. Rust red then takes the rest for keys.
- The owner of a detached session only looks at the variables, not at the programs that started it. It draws no pictures itself, only block characters.
- The numbers of Kitty pictures start at a place that comes from red's process ID. Rust red picks it at random.

## Which Blood files each big Rust file becomes

These are the 99 biggest Rust files. The 229 smaller ones keep their names and are listed at the end.

- The number after a name is the line where that part starts in the Rust file, at the pinned commit. Several numbers mean the file collects several parts.
- Files that share a number split one very long function or type between them.
- "Phase" says when a file gets finished. Files that come in another phase stand in a group of their own, followed by that phase in brackets. Helpers that earlier code needs arrive sooner.
- "Dropped" names parts of the file that are out of scope.
- A star marks Ada's files. The rest are Astra's.
- "Improvements" gives the numbers of the improvements that change a file. A † marks a file that one of them replaces. It only gets ported if that improvement fails. The new files are listed at the very end.
- A script checked that each of the 9,443 functions and types lands in exactly one file, that no function is cut in two, that no part goes over 450 Rust lines, and that no two files want the same name.
- Seven Rust files aren't listed. `plugin/api.rs` is only for Husk, `lib.rs` only lists modules, and nothing uses `sync.rs`. `agent_backend/testing.rs`, `codex/payload_goldens.rs`, `codex/golden_support.rs` and `editor/test_agent.rs` only help tests, and are translated with phase 10's.

### `editor.rs`

The files are inside `red/editor/`. This table goes by function and type, because `editor.rs` isn't sorted by topic.

| Blood files | Phase | Lines | What they get | Improvements |
|---|---|---|---|---|
| `state/editor`\*, `state/documents`\*, `state/input`\*, `state/screen`\*, `state/services`\* | 3 | 489 | `Editor` | - |
| `construct`\* | 3 | 396 | `with_clipboard`, `new`, `new_with_preferences`, `with_size`, `with_size_and_preferences`, `test_with_size`, `test_with_size_and_preferences` | - |
| `terminal_state`\* | 3 | 88 | `TerminalOutput`, `TerminalCursorState`, `reenter_terminal`, `invalidate_terminal_render_state`, `cleanup`, `restore_terminal_output`, `flush_terminal_output` | - |
| `run_loop`\* | 3 | 297 | `run`, `run_interactive`, `finish_interactive`, `shutdown_services`, `publish_resize`, `reconcile_observed_terminal_size` | 3, 7 |
| `service_background`\*; `plugin_requests/dispatch`, `plugin_requests/pickers`, `plugin_requests/documents`, `plugin_requests/panels`, `plugin_requests/text_panels`, `plugin_requests/workspaces`, `plugin_requests/overlays`, `plugin_requests/language`, `plugin_requests/files`, `plugin_requests/storage` (phase 7); `plugin_requests/agent` (phase 10) | 3 | 2,031 | `service_background` | 3, 4, 22 |
| `events/process`\* | 3 | 295 | `ProcessedEvent`, `EventRenderMode`, `MotionRender`, `process_editor_event`, `request_motion_render`, `active_buffer_visible_once`, `handle_event`, `handle_focus_event` | 7 |
| `events/runtime` | 3 | 240 | `handle_event_with_runtime` | - |
| `events/batches` | 3 | 199 | `can_batch_scroll`, `scroll_batch_accepts`, `read_scroll_batch`, `process_scroll_batch`, `finish_navigation_batch`, `drain_repeated_motion_events`, `drain_repeated_motion_with_reader`, `read_ready_event`, `flush_deferred_motion_render`, `should_drain_repeated_motion`, `should_defer_counted_relative_motion` | 7 |
| `events/changes`\* | 3 | 235 | `WindowLayoutEventSnapshot`, `EditorEventSnapshot`, `event_snapshot`, `action_cause`, `notify_editor_event_changes` | 7, 23 |
| `events/panels` | 7 | 380 | `handle_panel_event`, `row_panel_prefers_key`, `action_runs_from_panel`, `handle_workspace_event` | - |
| `events/panel_mouse` | 7 | 157 | `handle_panel_mouse_event`, `follow_text_panel_link`, `resolve_text_panel_file_path`, `validate_text_panel_file` | - |
| `events/panel_keys` | 7 | 109 | `panel_event_key_action`, `panel_global_key_action`, `key_action_for_panel`, `pending_panel_plugin_commands`, `collect_pending_panel_plugin_commands`, `push_pending_panel_plugin_command` | - |
| `input/key_actions` | 3 | 181 | `handle_key_action_with_deferred_motion`, `handle_resolved_key_action`, `handle_key_action_inner`, `key_string_for_event`, `is_waiting_for_key_sequence`, `handle_repeater`, `handle_waiting_command` | - |
| `input/key_to_action` | 3 | 191 | `event_to_key_action` | - |
| `input/modes` | 3 | 244 | `is_normal`, `is_insert`, `is_command`, `is_search`, `is_visual`, `has_term`, `handle_insert_event`, `handle_normal_event`, `handle_visual_event`, `directory_open_action` | - |
| `input/enter_mode` | 3 | 125 | `execute_enter_mode` | - |
| `input/keymap_hints` | 4 | 46 | `keymap_hints_for_waiting`, `clear_keymap_hints`, `markdown_outline_binding` | - |
| `repeat/record` | 3 | 219 | `KeySignature`, `SemanticChange`, `SemanticChangeStep`, `PendingSemanticChange`, `PendingSemanticRecipe`, `PendingSemanticRecipeToken`, `key_signature`, `record_semantic_change_event`, `finish_semantic_change_event`, `advance_semantic_change_past_history`, `replace_pending_semantic_change_event`, `pending_semantic_recipe_token`, `append_pending_semantic_action`, `event_is_replayable_input` | - |
| `repeat/replay` | 3 | 106 | `VisualLineShiftDirection`, `replay_semantic_change`, `replay_semantic_steps`, `execute_semantic_step`, `replay_visual_line_shift` | 9 |
| `macros/record` | 4 | 118 | `handle_macro_event`, `start_macro_recording`, `finish_macro_recording`, `invalid_macro_register`, `normalize_macro_register`, `record_macro_event`, `file_macro_key`, `file_macro_notation`, `single_macro_token_character` | - |
| `macros/play` | 4 | 191 | `FileMacroPlayback`, `play_macro`, `drain_macro_replay`, `macro_event_notation`, `macro_events_from_notation` | - |
| `actions/dispatch`, `actions/motions`, `actions/text_motions`, `actions/scrolling`, `actions/edits`, `actions/lines`, `actions/search`, `actions/files`, `actions/windows`, `actions/app`; `actions/multi_cursor`, `actions/pickers`, `actions/messages` (phase 4); `actions/language`, `actions/completion` (phase 6); `actions/plugins` (phase 7); `actions/markdown` (phase 8); `actions/agent` (phase 10); `actions/onboarding` (phase 11) | 3 | 4,238 | `dispatch_actions_before_commands`, `execute_action_inner_body` | 7, 9 |
| `actions/execute` | 3 | 37 | `execute`, `execute_action_inner` | 7 |
| `windows` | 3 | 191 | `ActiveBufferView`, `RenderedViewport`, `window`, `window_mut`, `select_window_buffer`, `active_buffer_view`, `restore_active_view`, `rendered_viewport`, `finish_cursor_motion`, `set_active_window`, `remember_active_position`, `show_buffer_in_window`, `BufferStateSnapshot` | 7 |
| `panes/focus` | 3 | 229 | `FocusTarget`, `focus_ring`, `current_focus_target`, `next_focus_target`, `focus_target`, `cycle_focus`, `move_window_in_direction`, `panel_side_for_direction`, `move_focused_window_to_edge` | - |
| `panes/layout` | 3 | 241 | `update_window_layout`, `clear_pane_zoom`, `toggle_pane_zoom`, `clear_replaced_panel_zoom`, `configure_pane_presentation`, `sync_compact_pane_views`, `resize_window_layout`, `resize_terminal_surface`, `apply_panel_layout` | - |
| `panes/resize` | 4 | 302 | `DividerResizeTarget`, `DividerDrag`, `PaneResizeMode`, `divider_resize_target_at_position`, `divider_resize_target_on_window_edge`, `focused_pane_resize_targets`, `move_divider_target_by`, `move_captured_pane_divider`, `resize_window_or_panel`, `balance_focused_window_or_panel`, `handle_pane_resize_event`, `handle_divider_mouse_event`, `consume_reactivation_click` | - |
| `panes/panel_sizes` | 7 | 143 | `set_panel_size`, `restore_panel_layout`, `persist_panel_layout`, `reset_panel_layout_preferences` | - |
| `geometry/window_layout` | 3 | 266 | `LayoutCacheKey`, `reserved_panel_widths`, `reserved_panel_heights`, `vwidth`, `vheight`, `inline_history_viewport_height`, `window_to_terminal_x`, `window_to_terminal_y`, `buffer_to_window_coords`, `window_vwidth`, `window_vheight`, `window_content_top`, `window_content_height`, `window_content_width`, `layout_for_window`, `break_indent_options_for_buffer_index` | 8, 19 |
| `geometry/gutter` | 3 | 33 | `relative_line_numbers_enabled`, `gutter_width`, `gutter_width_for_buffer_index`, `line_number_width_for_window`, `gutter_width_for_window` | - |
| `geometry/coordinates` | 3 | 176 | `active_content_width`, `sidescroll`, `horizontal_scroll_settings`, `cursor_position`, `line_length`, `grapheme_to_char_on_line`, `char_to_grapheme_on_line`, `next_word_search_char_on_line`, `line_display_width`, `length_for_line`, `last_cell_for_line`, `buffer_line`, `viewport_line`, `max_cursor_x_for_line_length`, `position_for_char_idx`, `is_within_viewport` | - |
| `geometry/bounds` | 3 | 124 | `last_navigable_line`, `check_bounds`, `buffer_line_visible_from` | - |
| `scroll/cursor_goal` | 3 | 191 | `current_cursor_display_col`, `refresh_cursor_goal`, `line_goal_limit`, `display_col_for_cursor_goal`, `grapheme_for_cursor_goal`, `apply_cursor_goal_to_current_line`, `recompute_window_cursor_goals`, `should_refresh_cursor_goal_after` | - |
| `scroll/screen_lines` | 3 | 145 | `current_screen_segment`, `wrapped_line_segments_for_width`, `navigable_line_segments`, `buffer_line_has_markdown_image`, `source_text_segments`, `visible_cursor_segment`, `cursor_row_and_margin`, `viewport_cursor_row_bounds` | 8 |
| `scroll/view` | 3 | 243 | `clamp_cursor_to_scrolled_viewport`, `viewport_uses_screen_lines`, `active_has_expanded_markdown`, `half_page_distance`, `half_page_can_scroll_down`, `scroll_half_page`, `scroll_half_page_buffer_lines`, `scroll_half_page_screen_lines`, `keep_half_page_cursor_visible`, `scroll_view_lines` | 7, 8 |
| `scroll/wrapped` | 3 | 302 | `scroll_wrapped_viewport_down_one_screen_line`, `scroll_wrapped_viewport_up_one_screen_line`, `reveal_cursor_destination`, `ensure_wrapped_cursor_segment_visible`, `adjacent_navigable_line`, `reveal_last_wrapped_line` | 8 |
| `scroll/targets` | 3 | 245 | `ScreenLineTarget`, `wrapped_screen_line_target`, `screen_line_target`, `move_to_display_col_on_current_line`, `move_to_screen_line_start`, `move_to_screen_line_end`, `move_to_screen_line_first_non_blank`, `move_screen_line` | 8 |
| `selection` | 3 | 212 | `selected_content`, `visual_selection_end_position`, `selected_text`, `fix_cursor_pos`, `clamp_cursor_to_line`, `ensure_cursor_visible`, `start_selection`, `set_selection`, `update_selection`, `update_selection_end`, `select_text_range` | - |
| `motions/ranges` | 3 | 188 | `cursor_text_position`, `word_motion_range`, `word_motion_target`, `previous_end_word_motion_range`, `end_word_motion_range`, `line_character_len`, `line_end_motion_range`, `line_start_motion_range`, `forward_character_match`, `backward_character_match`, `forward_character_target`, `word_under_cursor`, `linewise_text_object_range` | 9 |
| `motions/move_to` | 3 | 95 | `move_to_text_position`, `move_to_insert_text_position`, `move_to_forward_character`, `move_to_first_non_blank_on_current_line`, `move_to_first_selected_line`, `previous_text_position`, `point_for_text_position`, `position_at_line` | - |
| `motions/matchit` | 3 | 57 | `matchit_motion_range`, `matchit_motion`, `unmatched_matchit_motion`, `matchit_select_around_range`, `move_to_matchit_motion`, `move_to_unmatched_matchit_group` | - |
| `motions/syntax_objects` | 5 | 131 | `syntax_text_object`, `syntax_motion_target`, `syntax_motion_range`, `swap_syntax_objects`, `structural_motion_kind`, `structural_motion_label` | 15 |
| `jumps` | 3 | 311 | `HistoryEntry`, `current_history_entry`, `records_jump`, `active_jump_list`, `active_jump_list_mut`, `current_jump_entry`, `jump_origin_for_action`, `clean_jump_list`, `forget_jumps_for_buffer`, `save_to_history`, `save_jump_after_action`, `records_stationary_jump`, `remember_previous_context`, `push_current_history_entry`, `push_history_entry`, `jump_back_entry`, `jump_forward_entry`, `jump_to_entry`, `execute_deferred_jump_navigation` | - |
| `marks` | 3 | 190 | `PendingMarkAction`, `LastVisualSelection`, `named_mark`, `set_named_mark`, `set_special_mark_at_char`, `capture_last_visual_selection`, `restore_last_visual_selection`, `handle_mark_event`, `invalid_mark` | - |
| `edit/transactions`\* | 3 | 127 | `cursor_snapshot`, `restore_cursor_snapshot`, `begin_transaction`, `begin_transaction_with_origin`, `transaction_active`, `pause_edit_transaction`, `resume_insert_transaction`, `commit_transaction_id`, `commit_transaction`, `cancel_transaction_if_empty`, `replay_transaction` | - |
| `edit/anchors`\* | 3 | 176 | `EditAnchor`, `anchor_at_char`, `cursor_anchor`, `track_views`, `adjust_views`, `update_anchors_for_edit` | 1, 26 |
| `edit/replace_range`\* | 3 | 141 | `replace_scalars`, `replace_range`, `replace_range_tracking`, `delete_text_range`, `replace_with_line_hunks` | 1, 2, 18 |
| `edit/positions` | 3 | 108 | `text_position_for_char_index`, `changed_char_range`, `offset_text_position`, `trim_trailing_horizontal_whitespace`, `insert_at_grapheme_column`, `remove_grapheme_columns`, `transform_text_position_after_edit`, `compare_text_positions` | - |
| `edit/transform` | 3 | 329 | `transformed_text`, `transform_text_range`, `transform_selection`, `join_lines`, `join_line_range`, `current_line_range`, `delete_linewise_range`, `begin_change_range`, `delete_selection`, `change_selection` | 9 |
| `edit/registers` | 3 | 60 | `yank`, `set_register`, `import_macro_register`, `set_default_register`, `yank_current_line`, `yank_text_range` | 9 |
| `edit/system_clipboard` | 3 | 49 | `clipboard_provider_for_config`, `test_set_clipboard`, `write_system_clipboard`, `refresh_default_register_from_system_clipboard` | - |
| `edit/paste` | 3 | 319 | `VisualPastePlan`, `paste_default`, `paste_over_selection`, `visual_paste_plan`, `plan_charwise_visual_paste`, `plan_blockwise_visual_paste`, `paste`, `insert_content`, `insert_linewise`, `insert_blockwise`, `insert_charwise`, `insert_content_as_transaction` | 1, 9 |
| `edit/blocks` | 3 | 244 | `ActionOnSelection`, `execute_block_action`, `execute_block_action_impl`, `batched_block_replay_text`, `can_batch_block_replay`, `execute_on_block` | 9 |
| `edit/tab_settings` | 3 | 16 | `indentation`, `indentation_for_buffer_index`, `configured_indentation_for_buffer_index`, `tab_width_for_buffer_index`, `tab_stops_for_buffer_index`, `active_tab_stops` | - |
| `edit/indent` | 3 | 230 | `GeneratedIndent`, `current_line_contents`, `leading_indentation_text`, `indentation_columns_for_line`, `indentation_decision_for_line`, `indentation_decision`, `apply_indentation_to_line`, `reindent_pasted_lines`, `mark_generated_indent`, `cleanup_generated_indent`, `autoindent_prefix` | 1, 15 |
| `edit/shift_lines` | 3 | 78 | `indent_selection`, `indent_line_range`, `unindent_selection`, `unindent_line_range`, `shift_line_indentation`, `execute_visual_line_shift` | - |
| `edit/comments` | 4 | 239 | `comment_template_for_language`, `configured_comment_syntax`, `comment_syntax`, `configured_comment_text_width`, `comment_text_width`, `comment_continuation_prefix`, `auto_wrap_current_comment_line`, `comment_text_object_range`, `toggle_comment_lines`, `format_text_range` | - |
| `documents/buffers`\* | 3 | 276 | `buffer_text`, `buffer_uri`, `current_buffer`, `current_buffer_mut`, `current_file_name`, `current_uri`, `set_current_buffer`, `select_buffer`, `select_buffer_for_edit`, `add_test_buffer`, `delete_current_buffer`, `modified_buffers`, `file_buffer_index`, `named_buffer_index`, `open_buffer_name_for_path` | 2 |
| `documents/open`\* | 3 | 53 | `expanded_path_string`, `load_or_reuse_file_buffer`, `load_or_reuse_path_buffer`, `replace_reloaded_contents`, `invalidate_workspace_paths` | - |
| `documents/changes`\* | 3 | 85 | `notify_change`, `notify_change_at`, `notify_buffer_change`, `flush_change_notification` | 1, 7 |
| `documents/plugin_edits`\* | 7 | 219 | `PluginDocumentTransaction`, `apply_plugin_document_transaction`, `undo_plugin_document_transaction`, `reconcile_plugin_file_operation`, `plugin_document_index`, `file_workspace_context`, `plugin_document_snapshot` | - |
| `session/quit`\* | 3 | 78 | `DeferredQuit`, `buffer_blocks_quit`, `pending_format_save`, `has_pending_format_save`, `defer_quit_for_pending_save`, `finish_deferred_quit`, `take_deferred_quit` | - |
| `session/restore`\* | 3 | 380 | `buffers_from_session_snapshot`, `restore_session_snapshot`, `restore_session_layout`, `restore_session_mark`, `restore_session_jump` | - |
| `session/snapshot`\* | 3 | 382 | `set_session_store`, `durable_session_snapshot`, `visible_buffer_positions`, `remember_window_positions`, `snapshot_mark`, `snapshot_jump`, `session_buffer_position`, `persist_session_snapshot`, `finish_session_snapshot`, `test_persist_session_snapshot`, `test_session_snapshot_is_backing_off`, `test_finish_session_snapshot` | 4, 28 |
| `session/editor_state`\* | 3 | 254 | `RestoreResult`, `SkippedFile`, `editor_state_snapshot`, `restore_editor_state` | - |
| `themes` | 3 | 55 | `load_theme`, `apply_theme`, `prepare_theme`, `install_theme`, `adjust_color_brightness` | - |
| `prompt/commands`, `prompt/ex_commands` | 3 | 661 | `handle_command` | 11 |
| `prompt/command_line` | 3 | 182 | `ExLineRange`, `handle_command_event`, `split_ex_line_range`, `is_shell_ex_command`, `resolve_ex_line_range`, `resolve_ex_buffer_range`, `prompt_view` | - |
| `prompt/history` | 3 | 98 | `PromptHistoryNavigation`, `reset_command_history_navigation`, `reset_command_completion`, `navigate_command_history`, `navigate_search_history`, `record_command_history`, `flush_command_history`, `record_search_history` | - |
| `prompt/picker_history` | 4 | 27 | `picker_history`, `project_search_filter_slot`, `picker_history_key`, `remove_legacy_agent_picker_history`, `record_picker_history` | - |
| `search/matches` | 3 | 188 | `SearchMatchCache`, `compile_search_regex`, `search_uses_case_insensitive`, `search_matches`, `replace_search_match_cache`, `search_match_in_direction`, `search_match_from_origin`, `search_match_wrapped`, `set_search_wrap_warning`, `pattern_not_found_message`, `active_search_text`, `search_commandline_prefix` | - |
| `search/session` | 3 | 189 | `SearchSession`, `move_to_search_match`, `restore_search_origin`, `begin_search`, `update_search_preview`, `cancel_active_search`, `finish_search_session`, `finish_search_with_error`, `finish_search_without_match`, `execute_search_direction`, `handle_search_event` | - |
| `search/substitute` | 4 | 265 | `PlannedSubstitution`, `SubstituteConfirmation`, `parse_substitute_segment`, `decode_substitute_replacement`, `substitute_replacement_with_line_ending`, `parse_substitute_command`, `plan_substitutions`, `show_substitute_confirmation`, `apply_substitutions`, `handle_substitute_confirmation_event` | - |
| `notices` | 3 | 36 | `notifications`, `publish_notification`, `set_config_diagnostics`, `config_diagnostics_banner` | - |
| `directory/watchers` | 4 | 102 | `DirectoryWatcher`, `poll_directory_watchers`, `directory_watch_snapshot`, `directory_entry_fingerprint`, `directory_snapshot` | - |
| `directory/listing` | 4 | 15 | `directory_listing`, `directory_listing_from`, `normalize_plugin_path` | - |
| `directory/git_status` | 4 | 385 | `CachedGitStatus`, `git_status_listing`, `git_status_error`, `git_status_output`, `git_status_root`, `git_status_payload`, `cached_git_status_listing`, `cache_git_status_listing`, `git_status_fingerprint`, `hash_git_status_metadata`, `git_search_dir`, `parse_git_status_records`, `git_status_index`, `prefer_git_status`, `git_status_rank`, `classify_git_status` | 3 |
| `rendering/types` | 3 | 75 | `RenderCommand`, `StyleCursor`, `Rect` | - |
| `rendering/statusline/git_cache` | 3 | 23 | `StatuslineGitCache`, `StatuslineGitChanges`, `PendingGitStatus` | - |
| `languages/filetype` | 3 | 78 | `language_registry`, `automatic_filetype`, `highlight_language_id_for_buffer_index`, `buffer_language_id`, `filetype_label`, `syntax_picker_status`, `current_language_id` | - |
| `languages/reload` | 5 | 166 | `set_language_reload_source`, `reload_languages` | 6 |
| `languages/highlight_viewport` | 5 | 198 | `ViewportHighlightEntry`, `append_viewport_indentation_key`, `highlight`, `highlight_spans_for_language`, `viewport_highlight_spans`, `markdown_fence_start` | 14 |
| `diagnostics/glyphs` | 6 | 90 | `diagnostic_priority`, `diagnostic_gutter_glyph`, `diagnostic_foreground`, `diagnostic_covers_line`, `sync_diagnostic_gutter_signs` | 18 |
| `diagnostics/line` | 6 | 69 | `draw_line_diagnostics`, `clear_diagnostics`, `draw_diagnostics` | - |
| `diagnostics/update` | 6 | 193 | `add_diagnostics`, `add_diagnostics_from`, `clear_current_buffer_diagnostics`, `update_diagnostics`, `update_diagnostics_from`, `update_diagnostics_versioned`, `diagnostics_for_current_line`, `diagnostic_navigation_target`, `enable_diagnostic_cache`, `restore_cached_diagnostics`, `mark_diagnostic_cache_dirty`, `persist_diagnostic_cache`, `request_diagnostics` | 18 |
| `lsp/documents` | 6 | 197 | `lsp_mut`, `sync_buffer_lsp_change`, `report_lsp_failure`, `ensure_current_buffer_lsp_opened`, `ensure_buffer_lsp_opened`, `sync_lsp_document_identity`, `cursor_lsp_position`, `lsp_character_for_cursor`, `uri_to_file`, `symbol_under_cursor` | 18 |
| `lsp/progress` | 6 | 123 | `process_progress`, `dispatch_lsp_progress`, `publish_lsp_response_error`, `remove_lsp_diagnostics_for_source` | - |
| `lsp/requests` | 6 | 111 | `PendingDocumentSymbols`, `PendingLspEdit`, `take_pending_plugin_request`, `pending_lsp_edit_is_current`, `discard_range_format_request`, `range_formatting_action`, `apply_range_format_response`, `PendingLspFormatSave` | 16 |
| `lsp/code_actions` | 6 | 240 | `code_action_loading_picker`, `finish_code_action_request`, `code_action_picker_is_open`, `clear_pending_code_action_requests`, `code_action_picker`, `finish_code_action_picker`, `execute_lsp_command` | 16 |
| `lsp/workspace_actions` | 6 | 248 | `workspace_edit_action`, `open_buffer_revision_snapshot`, `revisions_for_workspace_operations`, `validate_workspace_edit_origin`, `revisions_for_workspace_response`, `rename_action`, `server_workspace_edit_action` | - |
| `lsp/messages`, `lsp/responses`† | 6 | 464 | `handle_lsp_message` | 16 |
| `lsp/definitions` | 6 | 61 | `go_to_definition`, `hover_document`, `render_marked_string` | 16 |
| `lsp/workspace_edits`\* | 6 | 376 | `lsp_workspace_root_for_edit`, `apply_lsp_workspace_edit`, `apply_prepared_document` | 2 |
| `completion/request` | 6 | 225 | `PendingCompletion`, `ScheduledCompletion`, `ServerCapabilities`, `schedule_automatic_completion`, `is_completion_trigger_char`, `completion_trigger_actions`, `handle_trigger_char`, `completion_prefix`, `buffer_completion_items`, `supersede_pending_completions`, `request_completion` | 16 |
| `completion/snapshot` | 6 | 241 | `CompletionSnapshot`, `completion_snapshot`, `completion_default_range`, `completion_filter_for_response`, `completion_snapshot_is_current`, `snapshot_for_completion_response`, `show_completion_fallback`, `activate_completion_snapshot`, `refresh_completion_snapshot_after_passthrough`, `show_completion_items`, `merge_completion_items` | - |
| `completion/apply` | 6 | 363 | `CompletionEdit`, `apply_completion`, `apply_completion_edits`, `completion_main_edit`, `lsp_position_cmp`, `shift_lsp_position_after_prefix_change`, `rebase_completion_edit`, `rebase_completion_range`, `completion_edit_from_lsp`, `completion_edit`, `compare_text_positions_desc`, `utf16_to_grapheme` | - |
| `plugins/startup` | 7 | 120 | `create_plugin_runtime`, `initialize_plugins`, `notify_pane_restore_intents`, `flush_deferred_plugin_event`, `notify_search_highlighted`, `notify_search_cleared`, `execute_plugin_command` | - |
| `plugins/viewport` | 7 | 202 | `PluginSnapshots`, `plugin_viewport`, `plugin_viewport_layout_payload`, `refresh_plugin_snapshots`, `plugin_cursor`, `plugin_windows_payload`, `plugin_windows_in` | 23 |
| `plugins/storage` | 7 | 75 | `provider_storage_key`, `scoped_plugin_storage_key_for_workspace`, `plugin_storage_value_for_workspace`, `scoped_plugin_storage_key`, `plugin_storage_value`, `delete_plugin_storage_value`, `snake_case_key` | 4 |
| `plugins/info` | 7 | 103 | `EditorInfo`, `EditorSnapshot`, `BufferInfo`, `info` | - |
| `plugins/lsp_payloads` | 7 | 123 | `plugin_lsp_error`, `plugin_inlay_hints_error`, `plugin_json`, `plugin_document_symbols_payload`, `plugin_workspace_symbols_payload`, `plugin_references_payload`, `plugin_inlay_hints_payload`, `response_text_document_uri` | - |
| `plugins/lsp_symbols` | 7 | 224 | `PluginDocumentSymbol`, `PluginLocation`, `normalize_inlay_hints`, `normalize_document_symbols`, `normalize_workspace_symbols`, `normalize_locations`, `push_normalized_symbol`, `normalized_symbol_information`, `normalized_document_symbol`, `required_string`, `required_string_value`, `required_kind`, `required_range` | - |
| `plugin_manager/items` | 7 | 244 | `PluginManagerOperationOutcome`, `apply_plugin_manager_operation`, `plugin_manager_items` | - |
| `plugin_manager/grammars` | 7 | 233 | `plugin_manager_filter_score`, `plugin_manager_field_score`, `language_pack_picker`, `catalog_package_action_status`, `plugin_manager_action_item`, `native_grammar_consent_message`, `installed_grammar_consent_message`, `catalog_package_availability`, `confirmed_catalog_install_action`, `installed_from_catalog` | - |
| `rpc/params` | 7 | 238 | `Rpc…`, `EditorRpcHost`, `default_rpc_text_panel_width`, `default_plugin_edit_label`, `rpc_params`, `rpc_error` | - |
| `rpc/text_panels` | 7 | 288 | `validate_rpc_resource_id`, `validate_rpc_text_panel_action_field`, `validate_optional_rpc_text_panel_action_field`, `validate_rpc_text_panel_action_shortcut`, `validate_rpc_text_panel_actions`, `rpc_text_panel_…`, `finish_rpc_text_panel_change`, `rpc_clipboard_write_request` | 22 |
| `rpc/ui_requests` | 7 | 187 | `rpc_presentation_request`, `rpc_statusline_set_request`, `validate_rpc_single_line_text`, `rpc_message_show_request`, `rpc_issue_request`, `rpc_statusline_clear_request`, `rpc_picker_open_request`, `rpc_config_get_request` | 22 |
| `rpc/storage` | 7 | 88 | `validate_rpc_storage_key`, `validate_rpc_storage_owner`, `rpc_storage_request` | 22 |
| `rpc/documents` | 7 | 378 | `ScratchBufferCommands`, `rpc_document_…`, `rpc_visual_selection_range` | 22 |
| `rpc/host` | 7 | 70 | `rpc_host_request`, `service_rpc_host_requests` | 22 |
| `detached/core`\* | 7 | 271 | `DetachedEditorCore` | - |
| `detached/input`\* | 7 | 118 | `process_input`, `window_action`, `detached_input_to_crossterm` | - |
| `detached/frames`\* | 7 | 159 | `finish_render`, `serialize_changed_rows`, `serialize_full_frame`, `benchmark_incremental_frame`, `render_text_rows`, `render_text_row`, `render_styled_rows`, `render_styled_row` | - |
| `agent/commit_prompt` | 10 | 33 | `bounded_commit_context`, `commit_message_prompt` | - |
| `agent/editor_state` | 10 | 253 | `AgentFilePage`, `agent_file_page`, `agent_disk_revision`, `agent_revision_matches`, `agent_editor_state`, `open_agent_buffer`, `save_current_agent_buffer`, `reset_agent_state`, `restore_agent_plugin_state` | - |
| `agent/context` | 10 | 141 | `agent_context_payload` | - |
| `agent/apply_contents`\* | 10 | 146 | `apply_agent_contents` | - |
| `agent/tool_calls`\* | 10 | 436 | `dispatch_agent_editor_tool`, `run_staged_agent_tool`, `revert_transaction` | 2 |
| `inline/target` | 10 | 216 | `InlineAssistSession`, `inline_assist_target`, `inline_assist_context` | 26 |
| `inline/popup` | 10 | 96 | `close_inline_assist_session`, `inline_assist_popup`, `inline_assist_overlay_layout`, `text_range_overlay_layout`, `inline_assist_result_state` | 26 |
| `inline/apply_result`\* | 10 | 167 | `apply_inline_result` | - |
| `onboarding` | 11 | 261 | `suppress_startup_whats_new`, `open_whats_new_panel`, `prepare_startup_whats_new`, `mark_whats_new_presented`, `enable_first_launch_welcome`, `open_welcome_panel`, `prepare_startup_welcome`, `finish_welcome`, `start_tutorial`, `finish_tutorial`, `persist_tutorial_progress`, `tutorial_shortcut`, `observe_tutorial_action`, `accept_tutorial_proposal` | - |
| `testing/harness` | 3 | 442 | `test_…` | - |
| `testing/benchmark` | 11 | 80 | `benchmark_…` | - |
| `config_problems` | 4 | 127 | `open_config_diagnostics` | - |
| `external_url` | 4 | 25 | `open_external_url` | - |
| `prompt/completion` | 4 | 26 | `complete_command_line` | - |
| `dialogs` | 3 | 29 | `picker_icons`, `release_current_dialog_callbacks` | 12 |

### Text, windows and editing

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `buffer.rs` | 1,703 | `red/text/buffer/` | `buffer`\* 1, `reading`\* 405 and 917, `regex`\* 543, `disk`\* 647 and 1556, `editing`\* 1008 and 1208 and 1536, `positions`\* 1107 and 1599, `words`\* 1250 and 1655 | 3 | 1 |
| `editing/textarea.rs` | 537 | `red/editing/textarea/` | `area` 1, `edit` 252 and 385, `events` 370 | 4 | - |
| `editing/textarea/vim.rs` | 597 | `red/editing/textarea/vim/` | `events` 1, `edits` 372, `search` 488 | 4 | 13 |
| `undo.rs` | 1,000 | `red/text/undo/` | `types`\* 1, `history`\* 273 and 937, `validate`\* 624 and 965, `branches`\* 767 and 862 and 1004, `revert`\* 781 and 1008. Dropped: Helix | 3 | - |
| `window.rs` | 1,935 | `red/editing/window/` | `types` 1, `window` 169, `split` 1057, `manager` 1397 and 1592, `follow_edits` 1407, `resize` 1852 and 2276, `arrange` 2065, `navigate` 2471. Dropped: Helix | 3 | 1 |

### System, config and themes

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `action.rs` | 1,051 | `red/config/action/` | `action` 1 and 852, `motions`, `text_motions`, `scrolling`, `edits`, `lines`, `search`, `files`, `windows` and `app` 60, `multi_cursor`, `pickers` and `messages` 60 (phase 4), `language` and `completion` 60 (phase 6), `plugins` 60 (phase 7), `markdown` 60 (phase 8), `agent` 60 (phase 10), `onboarding` 60 (phase 11) | 3 | 7 |
| `assets.rs` | 801 | `red/assets/` | `kinds` 1, `resolve` 288 and 624, `bundled` 321, `commands` 406 (phase 11) | 3 | - |
| `config.rs` | 2,893 | `red/config/` | `diagnostics` 1, `schema/config` 321 and 2884, `schema/features` 576, `schema/editing` 926, `schema/language` 1243, `load` 1475 and 1732, `write` 1688 and 2718 (phase 4), `user_values` 1871, `schema_paths`† 2049, `keymap` 2224, `merge` 2316, `locate` 2498 | 3 | 4, 10 |
| `notification.rs` | 805 | `red/config/notification/` | `message` 1, `notice` 234, `center` 460 | 3 | - |
| `preferences.rs` | 754 | `red/onboarding/preferences/` | `types` 1, `store` 167 and 585, `plugin_storage` 495 and 602 (phase 7), `files` 691 | 3 | 4 |
| `theme/mod.rs` | 808 | `red/theme/` | `theme` 1, `resolve` 345, `scopes` 544, `style` 613 | 3 | - |
| `theme/vscode.rs` | 781 | `red/theme/vscode/` | `import` 1, `ui_styles` 413, `token_colors` 688 | 3 | - |
| `workspace_paths.rs` | 511 | `red/system/workspace_paths/` | `discover` 1, `search` 355 | 4 | - |

### File types, syntax and exploring

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `red-filetype/src/generated.rs` | 1,876 | `red/filetype/tables/` | `handlers` 1, `filenames` 124, `extensions` and `extensions_more` 336, `patterns` and `patterns_more` 1027, `patterns_late` 1485, `text` 1780 | 2 | - |
| `red-filetype/src/handlers.rs` | 720 | `red/filetype/handlers/` | `dispatch` 1, `a_to_h` 219, `i_to_z` 458 | 2 | - |
| `red-filetype/src/lib.rs` | 541 | `red/filetype/` | `detector` 1, `matching` 256, `document` 463 | 2 | - |
| `explore/analyze.rs` | 794 | `red/syntax/explore/analyze/` | `types` 1, `walk` 199, `names` 557 | 5 | - |
| `explore/index.rs` | 500 | `red/syntax/explore/index/` | `index` 1, `scan` 210, `files` 337 | 5 | - |
| `explore/mod.rs` | 934 | `red/syntax/explore/` | `views` 1, `session` 111, `index_run` 528, `definitions` 657, `spans` 748 | 5 | 15 |
| `highlighter.rs` | 2,816 | `red/syntax/highlighter/` | `types` 1 (phase 3), `registry` 157 (phase 3), `registry_lookup` 431 (phase 3), `grammars`\* 625, `cache`\* 660 and 801 and 880, `queries` 912 and 2964 (phase 3), `prepare`\* 989, `reuse`\*† 1277, `highlight`\* 1461 and 2357 and 2950, `stable_tokens`† 1747 and 2050, `stable_identifiers`† 2129, `injections` 2367, `definitions` 2437 (phase 3), `git_commit` 2672. Dropped: Husk | 5 | 1, 6, 14 |
| `matchit.rs` | 833 | `red/syntax/matchit/` | `brackets` 1, `document` 205, `groups` 431, `tokens` 502, `pairs` 691 | 3 | - |
| `syntax_indent.rs` | 586 | `red/syntax/syntax_indent/` | `indentation` 1, `events` 279 | 5 | 1, 15 |
| `textobjects.rs` | 839 | `red/syntax/textobjects/` | `service` 1, `documents`† 319, `patterns` 592. Dropped: Helix | 5 | 15 |

### Language servers and tools

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `copilot.rs` | 706 | `red/lsp/copilot/` | `bridge` 1, `protocol` 328 | 6 | 3, 5 |
| `language_tools/mod.rs` | 559 | `red/language/language_tools/` | `tools` 1, `reports` 253 | 6 | - |
| `language_tools/store.rs` | 571 | `red/language/language_tools/store/` | `store` 1, `install` 295 | 6 | 3 |
| `lsp/client.rs` | 1,909 | `red/lsp/client/` | `params` 1, `process`\*† 203, `start`\* 324, `reader`\*† 478, `state` 680 and 1034, `changes` 889, `documents` 1009 and 1454, `requests` 1069, `receive`\* 1170, `shutdown`\* 1774, `writer`\*† 1900 | 6 | 3, 5, 17, 18 |
| `lsp/manager.rs` | 1,778 | `red/lsp/manager/` | `methods` 1, `cargo` 182 and 798, `manager` 204, `routing` 419, `documents` 980, `requests` 1228, `receive` 1448, `servers` 1545 | 6 | 16, 17, 18 |
| `lsp/mod.rs` | 931 | `red/lsp/` | `messages` 1, `client_api`† and `client_defaults`† 367 | 6 | 16 |
| `lsp/types.rs` | 1,953 | `red/lsp/types/` | `diagnostics` 1, `server_capabilities`† 305, `client_capabilities/workspace`† 743 and 1556, `client_capabilities/text_document`† 956, `client_capabilities/requests`† 1258, `responses` 1598, `provider_capabilities`† 1787, `registration` 1957 | 6 | 17 |
| `lsp/workspace_edit.rs` | 1,200 | `red/lsp/workspace_edit/` | `types`\* 1, `prepare`\* 137, `apply`\* 506, `secure/files`\* 713, `secure/write`\* 924, `secure/root`\* 1101 | 6 | 4 |

### UI and command palette

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `command_palette.rs` | 1,848 | `red/commands/command_palette/` | `colon_commands`† 1 (phase 3), `entries` 122, `builtin/editing`, `builtin/files`, `builtin/windows` and `builtin/agents` 458, `shortcuts` 1490, `labels`† 1647 | 4 | 11 |
| `ui/action_bar.rs` | 1,050 | `red/ui/action_bar/` | `action` 1, `bar` 287, `pack` 508, `menu` 915 | 3 | - |
| `ui/completion.rs` | 882 | `red/ui/completion/` | `model` 1 and 448, `render` 399 and 480, `events` 698 | 6 | 12, 13 |
| `ui/confirmation.rs` | 655 | `red/ui/confirmation/` | `layout` 1, `dialog` 268 | 3 | 12 |
| `ui/hover_info.rs` | 794 | `red/ui/hover_info/` | `info` 1, `events` 369, `lines` 582 | 6 | 6, 12, 13 |
| `ui/inline_assist.rs` | 913 | `red/ui/inline_assist/` | `popup` 1, `draw` 348, `events` 668 | 10 | 12 |
| `ui/inline_history.rs` | 502 | `red/ui/inline_history/` | `panel` 1, `events` 233 | 10 | 12 |
| `ui/keyboard_shortcuts.rs` | 571 | `red/ui/keyboard_shortcuts/` | `model` 1, `panel` 278 | 4 | 13 |
| `ui/learn.rs` | 926 | `red/ui/learn/` | `hub` 1, `hub_events` 334, `coach` 598 | 11 | 12 |
| `ui/markdown.rs` | 1,664 | `red/ui/markdown/` | `types` 1, `renderer` 200, `lines` 638, `diff` 740, `code` 875, `wrap` 1020, `table` 1251, `spans` 1549 | 6 | 13 |
| `ui/picker.rs` | 4,426 | `red/ui/picker/` | `types` 1, `model` 375, `filter` 761, `update` 971, `input` 1176, `style` 1388, `draw_items` 1729 and 2106, `layout` 1775 and 4112, `prompt` 1969, `columns` 2446, `preview` 2611 and 4131, `preview_syntax` 2964, `icons/files` 3063, `icons/kinds` 3276, `preview_text` 3463, `preview_reader` 3584, `events` 3817, `builder` 4196 | 4 | 6, 12, 13 |
| `ui/picker/themes.rs` | 509 | `red/ui/picker/themes/` | `browser` 1, `settings` 279 | 4 | 12 |
| `ui/prompt_buffer.rs` | 772 | `red/ui/prompt_buffer/` | `buffer` 1, `events` 367, `history_search` 542 | 4 | 13 |
| `ui/render_buffer.rs` | 603 | `red/ui/render_buffer/` | `cells` 1, `text` 325, `diff` 448 | 3 | - |
| `ui/statusline_layout.rs` | 618 | `red/ui/statusline_layout/` | `panel` 1, `events` 395, `styles` 504 (phase 3) | 4 | 12 |
| `ui/welcome.rs` | 749 | `red/ui/welcome/` | `panel` 1, `events` 374, `tutorial_demo` 517 | 11 | 12 |
| `ui/whats_new.rs` | 626 | `red/ui/whats_new/` | `panel` 1, `draw` 346, `events` 477 | 11 | 12, 13 |

### Plugins

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `plugin/filesystem.rs` | 695 | `red/plugin/filesystem/` | `create`\* 1, `remove`\* 248, `paths`\* 364, `braces` 572 | 7 | - |
| `plugin/host.rs` | 757 | `red/plugin/host/` | `request` and `request_names`† 1, `snapshots` 627 and 723, `dispatch` 682 | 7 | 20, 23 |
| `plugin/lua/mod.rs` | 812 | `red/plugin/lua/` | `plugin`\* 1, `callbacks` 389, `startup`\* 702 | 7 | 20, 21 |
| `plugin/package.rs` | 2,183 | `red/plugin/package/` | `manifest` 1, `validate`\* 304, `installation`\* 648, `prepare`\* 866, `activate`\* 1034, `installed`\* 1124, `trust`\* 1256, `update`\* 1319 and 1414, `review`\* 1353, `artifacts`\* 1458 and 1770, `rules` 1570, `archive`\* 1959, `records` 2132 | 5 | - |
| `plugin/panel.rs` | 8,229 | `red/plugin/panel/` | `config` 1, `blocks` 344, `text_panel/types` 549, `text_panel/search` 718, `text_panel/composer` 975, `text_panel/content` 1164, `text_panel/blocks` 1461 and 1598, `text_panel/scroll`† 1539, `text_panel/rendered_lines` 1787, `text_panel/layout` 1967, `text_panel/search_input` 2246, `text_panel/scrollback` 2585, `text_panel/words` 2885, `row_panel` 2979, `sizes` 3195 and 3896 and 4334, `manager` 3271 and 4022 and 4304, `restore` 3471, `updates` 3604, `row_search` 3764 and 3831, `keymap` 4118 and 4457, `keys` 4506, `mouse` 4844, `text_input` 5136, `focus` 5533, `placement` 5954, `render/panel` 6238, `render/text_panel` 6358, `render/picker` 6727, `render/preview` 7093, `render/hints` 7259, `render/composer` 7629, `render/rows` 7909 | 7 | 24, 28 |
| `plugin/process.rs` | 600 | `red/plugin/process/` | `manager`\* 1, `output`\*† 407 | 7 | 3 |
| `plugin/registry.rs` | 2,944 | `red/plugin/registry/` | `types` 1, `status` 335 and 628, `rpc_resources` 393, `startup` 753, `quarantine` 885, `rpc_activation` 1102, `commands` 1448, `events` 1895, `activate` 2156, `reload` 2374, `validate` 2677 | 7 | 21 |
| `plugin/rpc.rs` | 1,086 | `red/plugin/rpc/` | `messages` 1, `state` 175, `connection`\* 513, `reader`\*† 772 | 7 | 3, 5 |
| `plugin/runtime.rs` | 3,674 | `red/plugin/runtime/` | `types` 1, `instances`\* 253 and 3664 and 3874 and 4594, `policy`\* 586, `host`\* 727, `actions/dispatch`, `actions/pickers`, `actions/editor`, `actions/panels`, `actions/text_panels`, `actions/workspaces` and `actions/overlays` 1105, `actions/agent` 1105 (phase 10), `requests`† 2225, `helpers` 2850, `values`† 3405 and 3490, `callbacks` 3948, `commands` 4353 and 4422 and 4498. Dropped: Husk | 7 | 20, 21, 23 |
| `plugin/tree.rs` | 915 | `red/plugin/tree/` | `model` 1, `rows` 396, `style` 720 | 7 | - |
| `plugin/workspace.rs` | 3,137 | `red/plugin/workspace/` | `model` 1, `layout` 241, `rows` 376, `detail` 771, `actions` 1164, `action_list` 1492, `manager` 1674, `highlight` 2102, `render_rows` 2199, `render_detail` 2320, `render_paired` 2583, `render_code` 2850 | 7 | 6, 13 |

### Agents

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `agent_tools.rs` | 891 | `red/agent/agent_tools/` | `input` 1, `calls` 207, `host` 438, `schemas` 624, `edits` 811 | 10 | - |
| `claude/mod.rs` | 542 | `red/providers/claude/` | `backend` 1, `agent` 298 | 10 | 25 |
| `claude/session.rs` | 698 | `red/providers/claude/session/` | `actor`\* 1, `frames` 386 | 10 | 25 |
| `codex/backend.rs` | 703 | `red/providers/codex/backend/` | `state` 1, `agent` 395 | 10 | 25 |
| `codex/mod.rs` | 2,770 | `red/providers/codex/` | `process`\* 1, `events`† 158, `bridge`\* 415, `run`\* 629, `commands` 971, `cleanup` 1287, `messages` 1426, `responses` and `thread_responses` 1663, `failures` 2202, `tool_calls` 2350, `transport`\* 2694 | 10 | 3, 5, 25, 29 |
| `codex/translate.rs` | 534 | `red/providers/codex/translate/` | `sessions` 1, `models` 332 | 10 | - |
| `inline_context.rs` | 506 | `red/agent/inline_context/` | `calls` 1, `snapshot` 204 | 10 | - |
| `inline_history.rs` | 629 | `red/agent/inline_history/` | `turn` 1, `history` 413 | 10 | 26, 28 |

### Sessions, updates and startup

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `headless/mod.rs` | 771 | `red/detach/` | `server`\* 1 and 289, `connection`\* 88, `client`\* 434 | 9 | - |
| `main.rs` | 1,326 | `red/` | `main` 1 and 81 and 1328, `run_editor` 293, `cli/plugins` 349 (phase 5), `cli/language` 613 (phase 6), `detach/owner`\* 762 (phase 9), `detach/attach`\* 842 (phase 9), `detach/paint`\* 1156 (phase 9). Dropped: Husk | 3 | - |
| `session.rs` | 1,025 | `red/session/` | `snapshot`\* 1, `store`\* 311, `write_directory`\* 648, `directories`\* 1669, `disk`\* 1694. Dropped: Windows code | 3 | 4, 28 |
| `update.rs` | 862 | `red/update/` | `install`\* 1, `select` 390, `download`\* 571 | 11 | - |

### Editor files beside `editor.rs`

| Rust file | Lines | Blood folder | Blood files and where each starts | Phase | Improvements |
|---|---|---|---|---|---|
| `editor/agent_continuity.rs` | 509 | `red/editor/agent/continuity/` | `store`\* 1, `conversations` 278 | 10 | 4, 28 |
| `editor/agent_events.rs` | 731 | `red/editor/agent/events/` | `inline` 1, `turns` 377 | 10 | 26, 27 |
| `editor/agent_lsp.rs` | 1,369 | `red/editor/agent/lsp/` | `types` 1, `context` 616, `start` 164, `turn` 679, `apply`\* 925, `problems` 1029, `rename` 1236, `preview`\* 1274 | 10 | 2, 16 |
| `editor/agent_pane.rs` | 896 | `red/editor/agent/pane/` | `types` 1, `lifecycle` 194, `restore` 564 | 10 | 27 |
| `editor/display_layout.rs` | 1,425 | `red/editor/display_layout/` | `inline_comments` 1 (phase 10), `options` 99, `images` 171 and 930, `concealment` 221, `segment` 372, `layout` 678, `lines` 984, `wrap` 1160 | 3 | 8 |
| `editor/explore_ui.rs` | 1,478 | `red/editor/explore_ui/` | `commands` 64, `view` 159 and 637, `sync` 216, `worker`, `index` 399, `paint` 670, 969 and 1249, `palette` 835, `rows` 1077 | 5 | 15 |
| `editor/file_watch.rs` | 553 | `red/editor/file_watch/` | `watcher`\* 1, `conflicts`\* 316 | 3 | 2 |
| `editor/inline_actions.rs` | 755 | `red/editor/inline/actions/` | `dispatch`, `submit` and `review` 1 | 10 | 26 |
| `editor/inline_agent_outcomes.rs` | 615 | `red/editor/inline/agent_outcomes/` | `outcomes` 1, `views` 362 | 10 | 28 |
| `editor/inline_comments.rs` | 1,606 | `red/editor/inline/comments/` | `types` 1, `set` 269, `select` 590, `actions` 923, `overlay` 1258 | 10 | 26 |
| `editor/inline_completion.rs` | 1,047 | `red/editor/inline/completion/` | `state` 1, `coordinated` 292 and 925, `copilot` 390 and 626, `sign_in` 425 and 566 | 6 | 12 |
| `editor/inline_history.rs` | 1,862 | `red/editor/inline/history/` | `rows` 1, `browser` 295, `actions` 671, `annotations` 1056, `turns` 1336, `anchors` 1579 | 10 | 13, 26 |
| `editor/inline_jobs.rs` | 886 | `red/editor/inline/jobs/` | `sessions` 1, `answers` 334, `open` 680 | 10 | 26 |
| `editor/markdown_blocks.rs` | 753 | `red/editor/markdown/blocks/` | `layout` 1, `view` 411 | 8 | 19 |
| `editor/markdown_conceal.rs` | 1,302 | `red/editor/markdown/conceal/` | `types` 1, `parse` 181, `html_map` 519, `html_tags` 724, `view` 994 | 8 | 19 |
| `editor/markdown_images.rs`, and since 0.18 also `editor/image_frame.rs` and `images/` | 2,721 | `red/editor/markdown/images/` and `red/images/` | `parse`, `document` and `view` from `markdown_images.rs`; `commit`, `frame` and `interactive` from `image_frame.rs`; `store` and `fetch` from `images/store.rs`; `grid` from `images/raster.rs`; `kitty`, `iterm`, `sixel` and `text_cells` from `images/encode.rs`; `detection` from `images/terminal/`. `surroundings`, `terminal_names`, `answers`, `probe` and `viewers` are what red uses of its library detty. `red/images` has what the providers and the panels need too: `decode` and `wide_png` from `images/store.rs`, `resample` and `cells` from `images/raster.rs`, and `upload` | 8 | 19 |
| `editor/markdown_links.rs` | 501 | `red/editor/markdown/links/` | `index` 1, `follow` 214 | 8 | 19 |
| `editor/markdown_tables.rs` | 1,129 | `red/editor/markdown/tables/` | `types` 1, `view` 167, `scroll` 344, `parse` 487, `project` 827 | 8 | 8, 19 |
| `editor/mouse.rs` | 660 | `red/editor/mouse/` | `selection` 1 and 585, `gestures` 269 | 4 | 7 |
| `editor/multi_cursor.rs` | 1,211 | `red/editor/multi_cursor/` | `session` 1, `actions` 135 and 1147, `occurrences` 296 and 719, `vertical` 416, `extend` 532, `edit` 766 | 4 | 7 |
| `editor/notifications.rs` | 971 | `red/editor/notifications/` | `types` 1, `publish` 201, `persistent` 519 (phase 4), `browser` 616 (phase 4) | 3 | 13 |
| `editor/pack_tools.rs` | 723 | `red/editor/pack_tools/` | `dialogs` 1, `tools` 344 | 6 | - |
| `editor/package_actions.rs` | 561 | `red/editor/package_actions/` | `dispatch` and `consent` 1 | 7 | - |
| `editor/rendering.rs` | 4,740 | `red/editor/rendering/` | `diagnostics` 1 and 131 and 3791 (phase 6), `commandline` 86 and 4531, `statusline/segment` 155 and 4902, `statusline/draw` 461, `statusline/git` 703 and 4410, `statusline/symbols` 852, `cells` 960, `segment` 1151 and 3046 and 3172, `frame` 1325, `motion` 1732, `gutter` 1885 and 4715 and 4897, `content` 2075 and 2411, `splash` 2251, `agent` 2286 and 3123 and 4517 (phase 10), `inline_prediction` 2612 (phase 6), `window_bar` 2679, `separators` 2791, `plugins` 3011 and 4400 (phase 7), `overlays` 3248, `brackets` 3403, `highlights` 3518 and 3912, `dialog` 3999, `statusline/bar` 4074 and 4489, `cursor` 4736 and 4744. Dropped: Helix | 3 | 3, 7 |
| `editor/save.rs` | 1,016 | `red/editor/save/` | `write`\* 1 and 40 and 321 and 477 and 813 and 845, `format`\* 20 and 70 and 344 and 521 and 997 (phase 6), `external_format`\* 26 and 547 (phase 6), `format_replies`\* 171 (phase 6), `format_on_save`\* 674 and 827 (phase 6) | 3 | 1 |
| `editor/shell_command.rs` | 686 | `red/editor/shell_command/` | `job` 1, `run` 354 | 4 | 2, 3 |
| `editor/snippet.rs` | 476 | `red/editor/snippet/` | `parse` 1, `session` 300. Dropped: Helix | 6 | - |

### Small files

Each keeps its name, except that a shared prefix becomes a folder, a `mod.rs` takes the name of its package, and a few move to the package that uses them.

| Phase | Blood folder | Files |
|---|---|---|
| 2 | `red/filetype/` | `config`, `contents`, `context`, `modeline` |
| 2 | `red/search/` | `index`, `search`, `stamp` |
| 3 | `red/` | `cli`, `startup` |
| 3 | `red/agent/agent_backend/` | `ids` |
| 3 | `red/assets/` | `cli_style`, `plugin_contract` |
| 3 | `red/config/` | `command`, `config_override`, `editing_model` |
| 3 | `red/config/action/` | `keys` |
| 3 | `red/editing/` | `editing`, `keyboard`, `line_hunks`, `motion`, `register`, `window_types` |
| 3 | `red/editor/` | `command_mode`, `edit_batch`\*†, `edit_history`, `file_vim`, `indentation`, `readonly_preview`, `session_manager`\*, `terminal_input`, `workspace_session`\* |
| 3 | `red/editor/buffer/` | `actions`, `do`, `manager` |
| 3 | `red/editor/file_vim/` | `apply`, `bindings`, `number`, `targets` |
| 3 | `red/editor/testing/` | `test_utils` |
| 3 | `red/language/` | `detection`, `language` |
| 3 | `red/lsp/` | `config` |
| 3 | `red/onboarding/` | `splash` |
| 3 | `red/session/` | `generation`\*, `workspace`\* |
| next pin | `red/local_paths/` | `local_paths` (with the Git functions of `utils.rs`), a package of its own, because `red.search` needs it too |
| 3 | `red/system/` | `clipboard`, `file_io`\*, `framing`, `logger`, `perf`, `private_storage`\*, `publication`\*, `utils`, `workspace_access`\* |
| 3 | `red/system/clipboard/` | `transport` |
| 3 | `red/text/` | `indent`, `tab_stops`, `text_layout`, `text_position`, `unicode_utils` |
| 3 | `red/text/buffer/` | `directory`\*, `history`\* |
| 3 | `red/text/unicode_utils/` | `edits` |
| 3 | `red/theme/` | `color`, `layout`, `surface` |
| 3 | `red/ui/` | `dialog`, `geometry`, `icons`, `spinner`, `terminal_output`, `ui`, `view` |
| 4 | `red/assets/plugin_contract/` | `dialogs`, `location` |
| 4 | `red/commands/` | `command_completion` |
| 4 | `red/editing/` | `comment`, `multi_selection`, `reflow` |
| 4 | `red/editor/` | `keyboard_shortcuts`, `theme_browser`, `workspace_search` |
| 4 | `red/ui/` | `file_picker`, `info`, `input_prompt`, `keymap_hints`, `list`, `messages`, `picker_items`, `picker_matching`, `pointer`, `rich_text`, `row`, `selection`, `shortcut_catalog` |
| 4 | `red/ui/file_picker/` | `index`, `search` |
| 5 | `red/assets/` | `plugin_manifest` |
| 5 | `red/assets/plugin_contract/` | `catalog` |
| 5 | `red/lsp/` | `grammar` |
| 5 | `red/plugin/` | `catalog` |
| 5 | `red/syntax/` | `formatter`, `markdown_fence`, `markdown_outline` |
| 5 | `red/syntax/highlighter/` | `configuration`, `markdown_inline`, `markdown_lists`, `query`\* |
| 5 | `red/system/` | `download`\* |
| 6 | `red/cli/` | `language_tools` |
| 6 | `red/editor/` | `completion_resolve`, `completion_words`, `diagnostic_cache`, `diagnostics_picker`, `diagnostics`, `hover`, `lsp_coordinator`, `rust_analyzer_recovery`, `server_setup`, `signature_help` |
| 6 | `red/editor/pack_tools/` | `profiles`, `setup` |
| 6 | `red/language/language_tools/` | `discovery`, `profiles`, `recipe` |
| 6 | `red/language/language_tools/profiles/` | `report`, `routing`, `selection` |
| 6 | `red/lsp/` | `capabilities`, `edit`, `rustup`, `uri` |
| 6 | `red/lsp/workspace/` | `settings`, `watch` |
| 6 | `red/ui/` | `copilot_signin`, `diagnostic_info`, `signature_help`, `text_link` |
| 7 | `red/assets/` | `lua_bundle`, `lua_catalog` |
| 7 | `red/assets/plugin_contract/` | `fixture`, `host_api` |
| 7 | `red/editor/` | `native`, `plugin_fixture`, `plugin_status`, `rpc_commands`, `surfaces` |
| 7 | `red/plugin/` | `author`, `companion`, `decoration`, `dispatcher`, `document_symbols`, `document`, `gutter`, `metadata`, `overlay`, `plugin`, `source`, `timer_stats`, `window_bar` |
| 7 | `red/plugin/author/` | `cli`, `skills`, `templates`, `worker`\* |
| 7 | `red/plugin/lua/` | `agent`\*, `check`, `command`, `fixture`, `resources`, `source`\*, `value`\* |
| 7 | `red/plugin/workspace/` | `diff`, `paired` |
| 7 | `red/session/` | `session_ipc`\* |
| 8 | `red/editor/markdown/` | `fence`, `frontmatter`, `lists`, `math`, `outline` |
| 9 | `red/session/session_ipc/` | `endpoint`\* |
| 10 | `red/agent/` | `agent_backend`, `agent_conversation`, `inline_assist` |
| 10 | `red/agent/agent_backend/` | `backend`, `events`, `ledger`, `types` |
| 10 | `red/agent/agent_tools/` | `dispatch`, `presentation`, `tool_error` |
| 10 | `red/agent/inline_history/` | `agent_outcome`, `comment_context` |
| 10 | `red/editor/agent/` | `annotations`, `callbacks`, `changes`, `commands`, `edit_decision`, `follow`, `manager`, `pane_host`, `payloads`, `plugins`, `trust` |
| 10 | `red/editor/inline/` | `changes`, `comment_followup`, `context`, `expansion`, `notifications` |
| 10 | `red/editor/inline/history/` | `presentation` |
| 10 | `red/providers/` | `agent_check`, `agent_provider` |
| 10 | `red/providers/claude/` | `history`, `launch`\*, `native` |
| 10 | `red/providers/codex/` | `history`, `models`, `native`, `sessions` |
| 10 | `red/ui/` | `agent_composer` |
| 10 | `red/ui/inline_history/` | `detail`, `render_cache` |
| 11 | `red/` | `self_check` |
| 11 | `red/editor/` | `learning`, `update` |
| 11 | `red/onboarding/` | `learn`, `onboarding`, `tutorial`, `whats_new` |
| 11 | `red/onboarding/learn/` | `workspace` |

### What the improvements change

"Replaces" lists the files marked with †. "Also changes" only lists small files, because the tables above show the big ones.

| | New Blood files | Replaces | Also changes | Its own check |
|---|---|---|---|---|
| 1 | `red/text/buffer/`: `edits`\* | - | `red/editor/file_vim/`: `apply` | After random edits, undos and redos, applying the list to the old text gives the new text. |
| 2 | - | - | `red/editor/buffer/`: `do`; `red/editor/`: `rpc_commands` | Changing a file that isn't shown leaves windows, jumps and remembered cursors as in Rust red. |
| 3 | `red/system/children/`: `spec`\*, `service`\*, `output`\*, `run`\*, `programs`, `launch`, `driver`, `deliver`, `streams`, `stopping`, `descriptors` | `red/lsp/client/`: `process`, `writer`; `red/plugin/process/`: `output` | `red/plugin/`: `companion`; `red/providers/claude/`: `launch`; `red/syntax/`: `formatter`; `red/lsp/`: `rustup` | Stand-in programs that crash, hang, flood their output, stop reading, or leave a program of their own behind. |
| 4 | `red/system/save/`: `write`\*, `saver`\* | - | `red/system/`: `file_io`, `private_storage`, `publication`; `red/lsp/`: `grammar` | The program gets stopped at every step of a write. Either the old or the new file is complete. Two programs that save at once both keep their changes. |
| 5 | `red/system/json_rpc/`: `peer`\*, `waiting` | `red/lsp/client/`: `reader`; `red/plugin/rpc/`: `reader` | - | The same streams of messages, cut at every byte, damaged or too large, through Rust's four versions and ours. |
| 6 | `red/syntax/`: `language_store`\* | - | `red/language/`: `language`; `red/editor/`: `theme_browser` | Each language gets compiled once, however many popups show it. |
| 7 | `red/config/action/`: `facts`; `red/editor/events/`: `finish`\* | `red/editor/`: `edit_batch` | - | Paints and bytes sent to the terminal for each key, compared with Rust red. Long macros still show progress and stop on Ctrl-C. |
| 8 | `red/editor/scroll/`: `rows` | - | - | Random text and widths give the same rows as a fresh layout. The rows laid out per key are counted. |
| 9 | `red/editor/file_vim/`: `commands` | - | `red/editor/file_vim/`: `bindings` | Every editing command, started by a key, the palette and a plugin, gives the same text and cursor as in Rust red. |
| 10 | `red/config/schema/`: `names` | `red/config/`: `schema_paths` | `red/config/`: `config_override` | Every setting in red's default config is known, and wrong names get the same hints. |
| 11 | `red/commands/`: `colon` | `red/commands/command_palette/`: `colon_commands`, `labels` | `red/commands/`: `command_completion` | Every `:` command with its short forms, ranges and `!`, in both editors. |
| 12 | `red/ui/`: `dialogs` | - | `red/ui/`: `ui` | Every dialog gets the same keys, clicks and sizes in both editors. |
| 13 | `red/editing/`: `line_field`; `red/ui/parts/`: `list_filter`, `scroll_text` | - | `red/ui/`: `diagnostic_info`, `signature_help`; `red/text/`: `text_layout` | The same keys, pastes and emoji in every field. The same matches and rows for recorded searches, widths and texts. |
| 14 | - | `red/syntax/highlighter/`: `stable_tokens`, `stable_identifiers`, `reuse` | - | Random edits in every language give the same colors as starting from scratch. If typing misses its speed limit, the old code gets ported after all. |
| 15 | `red/syntax/`: `document`\* | `red/syntax/textobjects/`: `documents` | `red/editor/markdown/`: `lists` | After random edits, the updated tree gives the same objects and indentation as a new one. |
| 16 | `red/lsp/`: `waiting`, on top of `red/system/json_rpc/waiting` | `red/lsp/`: `client_api`, `client_defaults`; `red/editor/lsp/`: `responses` | `red/editor/`: `signature_help`, `hover`, `completion_resolve` | Each kind of request with an answer, an empty answer, an error, a timeout, a crash and a reload. |
| 17 | - | `red/lsp/types/`: `server_capabilities`, `provider_capabilities`; `red/lsp/types/client_capabilities/`: `workspace`, `text_document`, `requests` | `red/lsp/`: `capabilities` | The first message is the same as Rust red's. Recorded answers from real servers switch on the same features. |
| 18 | - | - | `red/editor/`: `lsp_coordinator`, `diagnostics` | After random edits, undos and replacements, the server's copy of the text matches, and so do the positions of diagnostics. |
| 19 | `red/editor/markdown/`: `document` | - | - | Files with everything from red's Markdown guide. Copies, parses and disk checks per key are counted. |
| 20 | `red/plugin/calls/`: `table`, `read` | `red/plugin/runtime/`: `requests`, `values`; `red/plugin/host/`: `request_names` | `red/plugin/lua/`: `resources`, `fixture`; `red/assets/`: `lua_catalog` | All 149 calls with missing, empty, wrong and extra arguments give the same results and error texts. |
| 21 | `red/plugin/registry/`: `record` | - | - | Plugins get loaded, reloaded, broken and unloaded in every order. Events and commands are the same, and nothing is left behind. |
| 22 | - | - | - | One test plugin, written in Lua and for JSON-RPC, leads to the same screens. |
| 23 | - | - | - | Plugins see the same values at the same moments. Without a reader, nothing gets built. |
| 24 | `red/plugin/panel/text_panel/`: `view`, `geometry` | `red/plugin/panel/text_panel/`: `scroll` | - | Clicks, drags and links on every row, with and without the session picker. |
| 25 | `red/agent/agent_backend/`: `commands`; `red/providers/shared/`: `tools`\*, `approvals`\* | `red/providers/codex/`: `events` | `red/providers/codex/`: `native`; `red/providers/claude/`: `native`; `red/agent/agent_backend/`: `types`, `events` | Stand-ins for both programs get the same requests, and the editor gets the same events in the same order. |
| 26 | - | - | `red/editor/inline/`: `changes` | After random edits around comments, their places and states are the same as in Rust red. |
| 27 | `red/agent/agent_backend/`: `turn` | - | `red/agent/agent_backend/`: `ledger`; `red/editor/agent/`: `manager`, `payloads`, `pane_host` | The pane and the agent plugin get the same events in the same order. |
| 28 | - | - | `red/editor/agent/`: `annotations`, `manager`; `red/`: `startup` | Without a change, nothing gets written. A conversation looks the same piece by piece as when it's laid out from scratch. |
| 29 | - | - | `red/providers/codex/`: `models`, `sessions`, `history` | As for number 25, plus a stop and an error at every step. |
| 30 | - | - | `vimlet/motion/`: `objects` | 300 random texts give the same answers as in Rust. Reading further than three paragraphs from the cursor ends the test. |
| 31 | - | - | `vimlet/engine/`: `put`; `vimlet/engine/edits/`: `resolve` | 186 pastes, with and without the line break, give the same text and cursor as in Neovim. |
| 32 | - | `red/search/`: `detail` | `pkg/rope/`: `scan`; `vimlet/`: `text`; `vimlet/motion/`: `resolver`; `vimlet/engine/`: `put`; `red/filetype/`: `document` | 417 key sequences in lines with such characters end as in Neovim. |
| 33 | - | - | `red/editor/geometry/`: `bounds`, `coordinates`; `red/editor/scroll/`: `view` | Random keys with margins up to 99 rows and columns give the same as Rust red with the same change. |
| 34 | - | - | `red/text/buffer/`: `regex`; `red/editor/search/`: `matches`; `red/editor/rendering/`: `highlights` | On random texts, the search finds the same as the list of all matches. |
