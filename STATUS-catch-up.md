# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-30. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history.

**The pin is in `main`** (62c2b3f3, PR 34): red 881ac1915 and vimlet 0.2.2, with all recordings. 

**`macro-quit` is in `main`** (PR 38). A macro and `.` could end the port after a plugin's command or a suspend.

## Now: the pin to red 0.18.1 is planned, and waits for Port core

**Red 0.18.1 is out** (2026-12-30, tag `v0.18.1`, 624916cf), and it's the next pin, separate from any Blood change. Port core decides when it goes to `main`, after PR 56 and the selections.

- **The plan:** `CATCHUP.md` on `next-pin-018` (0915dfc8), "The pin to 0.18.1: what it takes". It has the 40 commits, the recordings that change with the reason for each, the way without D and E, what goes with the pin, and what the user has to decide.
- **The recorder:** `pin-red-0181`, tried in a copy. No recording in the project has changed.
- **Read by Port core on `pin-red-0181` (up to 4a44e7a3), no mistake found:** the tools read the version from one place, the recorders name their own configuration, the reason after "No definition found" (#649), and both points of #662.
- **Waits for the user's yes (questions in `QUESTIONS.md`):** the recordings, and with them the color rule of #649 and Ctrl-w Tab. The text of "What's new" too.
- **The round on Blood 0.0.28 is through** (`pin-red-0181` at 08b3ac91): all 13 owner tests, the 11 in `before_stop`, `definition` and `stderr_watch`, the release build, and 20 of 21 checks in `check-sessions`. Against the old code, the new tests fail, as they should.
- **The one failure there was the check itself:** it left the disk full for the next session. `pin-red-0181` at 0f04f71b makes room first, as Port core decided. It passes with Rust red and the port, so the first three pieces for the pin are tested. The pin now only waits for questions 10 and 11.
- **`after-selections`** (c75d0c6d) is the bundle for the eighteenth package: b29ddfb5 with `no-browser`, `detach-without-room` and `macro-limits` (Port plugins). `blood check`, lint and the 19 startup tests pass. The round on the second Mac waits for Port core's word and for the end of Port plugins' list. If `main` gets something else, it's merged in first.
  - **Tests in the round:** all of the editor's with `test-parts`, the owner tests in `red/detach`, and all recordings with `--all` and `--plugins` on exactly the commit that gets merged.
  - **compare-keys:** `--edit` and `--more` from 0, 7000, 7300 and 7600 beside Port plugins' lines for b29ddfb5 (`.jobs/final/s16-keys-*` in the big lane), where only seed 7327 may differ, by going away. Also from 9000, which nobody has used. A difference there runs again with b29ddfb5.
  - **Scripts:** `.jobs/after-selections/.jobs/round/` (not in git): `start.sh COMMIT big|side m3|source PART`, in the background. `m3.sh` has the parts with the finished program (first `build`, then tell Port syntax the path and both sums), `source.sh` those that compile. Not run yet.
  - **Finished program:** check-editor, check-sessions, check-older, check-flare, check-preferences, check-recovery, check-escape, check-unsaved, crash-red, crash-files.
  - **Tools with `no_browser`:** `tools/package` builds the program for the whole round, with its SHA-256 at the start and end of each part. Then compare-packs once, compare-purge, `record-author --check` (no network, no login) and time-plugins. The recorders run with the pin.
  - **Linux:** Port syntax, both halves on the same commit.
  - **Start:** only when Port core writes after the seventeenth's merge.
- **`detach-without-room`** (2644c9bc, ready for the bundle with `no-browser`, from `main` 89119c76, by me): a detached session starts on a full disk too, with the warning in each window. Port core has read 3100c75f, and Ada has reviewed it. Passed at 3100c75f on the second Mac: the release build, all 21 checks in `check-sessions` and two of `check-editor`. The stricter check from Ada's third finding passed twice with the same program, and fails with 82cb54f2. For a later package. Files: `red/startup.blood`, `red/startup_tests.blood`, `tools/check-sessions`, one line in `PLAN.md`.
- **`no-browser` (bb289960) is ready for the pull request after the selections:** no tool of ours can open the browser any more. Mine did on 2026-12-30, with red's release page.
- **Until Port core writes,** no recording into the project (questions 10 and 11 are open). The big lane only after asking Port plugins.
- **Not to build:** D and E, until the user's yes (question 9).
- **Files I'm changing on `pin-red-0181`:** `tools/recorder/{setup,save-patch,copy-terminals,record-terminals,shared_terminals.rs,red-rules.patch,red-removed.patch}` and two files in `red_parts/`.

**Everything before that is in `main`,** `resume-goes-on` and `newer-bash-rules` with the twelfth package (PR 53).

## Claude Code's rules for Bash (red #650), and the next pin

- **Parts A to C are being reviewed:** Port core has read them, a separate Claude has, and no model outside of Claude has (OpenAI's filter refused, and it isn't sent again). All findings are handled. `claude-bash-rules` e26d4132, from 0eef93c0, all by me. It finds the commands in a line and says what the user's rules say about them. **Nothing in red calls it yet.** Checked here: Rust red's 4,943 lines, 7,380 verdicts and 3,000 patterns, red's 13 own tests, `blood check` and lint.
- **Asking and refusing in terminals (D and E) come with the pin,** because all recordings with Claude Code change.
- **The next pin is red 0.18.1,** planned for 2026-12-29, once it's out and Port core says so. `CATCHUP.md` on `next-pin-018` (e52eaecd) has every commit up to ac77eb881, which is the code of the release's open pull request (#659). Two pieces came ahead of it: `destructive-capitals` d7c3456c (red also asks before `RM -rf` and `SUDO`, for the tenth package, tried with `RM -f` in the finished program with both stand-ins) and `newer-bash-rules` a01d9639 (#660 and #661 for the rules check, which nothing calls yet. Read by Port core, and waits behind `resume-goes-on` for the bundle after the tenth package).
- **Blood on this Mac:** somebody made 0.0.25 the default on 2026-12-28 at 00:00:59. My commands set `BLOOD_TOOLCHAIN=0.0.22`.
- **Files I'm changing there:** only new ones, `red/providers/claude/rules/` and `tools/recorder/{claude_rules,record-claude-rules}`, and two lines in `red/providers/package.blood`.

## Now: three branches, in the order in which they're to be merged

**1. `unsaved-after-crash`** (red #648), eb78262b, in Port core's bundle. Port core, Ada and Port speed have read 969b5c48. None found a way to lose text, and what they asked for is in since then:
- `--resume` starts in the current folder if the session's own is gone, and says so.
- The hint doesn't come for a text without a name that the next start in its folder shows anyway.
- The search never touches the files and folders of old sessions, which could be on a drive that doesn't answer.
- `missed` is cleared for a text that the workspace keeps, `trim_text`, and the queue is asked once more when it closes.
- Two existing checks change, each in a commit of its own (fccf8271, 75028f1c). **They wait for the user's yes** (Port core asks): one test in `red/startup_tests.blood`, and how `tools/crash-red` causes its ordinary error.
- **Tried** at b0e6813c and 480218d1 on the second Mac: 238 tests, 200 runs that ended by signals, 60 crashes, and the change between versions, without lost text. After 480218d1 only two tools changed. Linux comes with the bundle.

**2. `stop-waits`** (red #652), 780dc649, with the first branch merged in, ready for the bundle. At 1d363c8d on the second Mac: 393 tests, `check-unsaved`, and `check-sessions` alone and beside the eighth package and Rust red 0.17.0. After that only a check, a test that could wait forever, and a note changed. New: after `--stop` with unsaved text the next start tells of it, after `:qa!` it doesn't. Waits for Linux with the bundle, and for the user's yes to the new expectation of `taken_over`.

**3. `stop-keeps-text`,** 98675b94 (cf4d3415 and the split of two slow tests), on top of `stop-waits`. **`red --stop` on a full disk ended the session and lost unsaved text, in Rust red 0.18.0 and in the port** (tried with both finished programs, top of `BUGS.md` in `main`). Now it refuses and says why, unless the journal has everything. Its test passes, and the new checks in `check-sessions` (a text without a name, too, and a really full disk that gets room again) fail with the eighth package, as they should. Tests, build and checks pass on the second Mac (at c2e5ed22, the same program), also on a really full disk. Not tried: a disk that's full before red starts. Ada has read 6c442e5f, and Port core the repairs up to ac73827f: after the yes nothing changes the text any more, a snapshot that's still being written is waited for, and the client waits up to 10 seconds. The complete run at cf4d3415 passed: owner tests 77 of 77, session tests 80 of 80, `check-sessions` alone and in four pairings, `check-unsaved` 15 of 15. In Port core's bundle.

**4. `resume-goes-on`,** f1c4b2f6, on top of `stop-keeps-text` 98675b94: finished, waits until the tenth package is out. `--resume` goes on with the next unsaved work if it can never open a session, and names every one it leaves alone. Both reviews by Ada and Port core are worked in, each repair with a test that failed before. At this commit: 333 of 333 tests, `check-unsaved` 16 of 16. From the complete run at 2be60cea: owner tests 77 of 77, `check-sessions` alone and in four pairings, `crash-files`, `crash-red` and `check-older` without a failure. Not tried on Linux.

**Files I'm changing there:** `red/session/{abandoned,kept_texts,old_sessions,store,workspace_session,snapshot}.blood`, `red/session_{writer,chores}.blood`, `red/editor/session/{snapshot,revisions,workspace_session,before_stop}.blood`, `red/editor/state/sessions.blood`, `red/editor/notifications/publish.blood`, `red/editor/detached/core.blood`, `red/{startup,program,program_sessions}.blood`, `red/detach/{server,client,connection,ending,owner}.blood`, `red/session/session_ipc/endpoint.blood`, `tools/{check-unsaved,check-older,crash-files,crash-red,check-sessions}` with their parts.

What red's commits for 0.18.1 mean is at the end of `CATCHUP.md` on `next-pin-018`.

## The next pin: what was tried with 0.18.0 (2026-12-27)

`next-pin-018` (`CATCHUP.md`, and `edit-red` sorts the keys of one test). The recorder compiles with 0.18.0 in `.jobs/pin-018`. The port plays 92 of the 93 new sessions with `J`, `gJ` and `.` without a difference (`joins-trial`, never to be merged). The last one is still missing a recording. M8 is on `flare-terminals`, and M9 (`handed-over-rules`) is in `next-bundle`.

## Now (2026-12-27): Port terminals finishes `flare-terminals`

Port core gave the branch to Port terminals. Nothing of mine is running, and I read what they send me. The terminals are in `main` (PR 46), and Flare follows from `flare-off`, still switched off.

- **Read on 2026-12-27:** `flare-terminals-trial` 9f571c94, my 42de0d26 with `flare-off`. Five of the six places are as I meant them.
- **The sixth is a fault of my a372b2ca:** `DetachedClipboard` in `plugin_recordings/player.blood` also stands in for the terminals' two services. So Flare's recordings with terminals can't open one. Port terminals has the repair. Only found by reading.
- **`BEFORE-FLARE.md`:** 1824f0db on `flare-list`, on top of Port terminals' version. It asks the user one question: may Flare be switched on, with red's repair #643 in it and after a try with a real shell.
- **Red's #643 (56f619ef7), newer than the pin:** Flare's half is 1fc48dd5 on `flare-terminals`, by Port terminals. I read it on 2026-12-27, and it's right. So is 94100daf, the repair for the player. Port agents repairs the agent's half (`.AgentSubmit`) for `main`.
- **4ed5de4f is read too:** the test that `@fish` becomes `@shell`, and `BEFORE-FLARE.md`, which now names the palette's changed recording. I have nothing left to change there.
- **794b97b8 is read:** the repairs of the handoff and the greeting are right. `check-flare` has eight expectations that are too weak, `time-flare` can report too little, and `BEFORE-FLARE.md` has one wrong sentence (Flare copies all open files before a step, not only those in windows) and three marks "(tried)" that no check covers. Port terminals has the list. No fault in Flare itself.
- **Still open before the switch:** the stricter checks, a round of all 12 with the final script, and the user's yes to the list. By Port terminals' report, all 258 recordings with terminals passed at 995ce8e1, and Flare has been tried with real shells and a stand-in for the model.
- **Next for me:** failures in Flare itself, from the complete round or from the 258 recordings with terminals.

## Flare (W34)

**Ready to merge: 67f182b5** on the branch `flare`, for a PR of its own. The number 43 went to the fixes for renamed files. Port core builds the PR on `flare-pr`. It stays switched off in a normal build (`red/config/later.blood`), and only recordings and tests switch it on. `main` with PR 42 is merged in (dade5118).

| Step | State |
|---|---|
| Recordings | 255 of the 256 sessions in `flare.jsonl` and `flare_commands.jsonl` pass |
| Reviews | Ada in several rounds. Port plugins up to dade5118, Port core 69acc688 (red's fix #640). |
| Linux container | At db3ab2ec: Flare's recordings take 17.4 GB, `red/editor/recordings` 19.6 GB, both without `--release` |
| Second Mac | The full run at a5c22c7f, with `check-loops`, and the groups that PR 42 and #640 touch at 67f182b5. All pass except `lsp_code_action`. `red/editor/agent` takes 36.1 GB there (macOS, `--release`). |
| The real models | Tried on 2026-12-26 with Claude Code and Codex, four questions each, all right. What that didn't cover is in the PR's text. |

**The one that differs:** in `lsp_code_action`, without a language server, Rust red draws a "loading" list in the middle of the action, so Flare's window jumps to the top and stays there. In the port it stays at the bottom. Port core adds its row to `later.tsv` on the PR's branch.

### Less memory for Flare's PR

**On the branch `flare-one-player` (8a9d2635),** two commits on top of 67f182b5 that change only tests. Port core can merge it into the PR once Port syntax has measured the groups in the container. The limit in the CI is 24 GB per group.

- **What Flare costs:** about 1.2 GB in the same main-loop test (`frames_tests.blood`, this Mac, `--release`, three runs each): 15.6 to 15.8 GB on `main` 888d003b, 16.9 to 17.0 with Flare. Its steps are only 0.2 GB of that. On Linux it's the same: 15.7 to 15.8 GB on `main` 0e4edb64 and 16.9 to 17.0 with Flare, without `--release` (Port syntax, `main`'s light run). Where the rest comes from isn't known. Port syntax's lead is the notes that Blood keeps about every type a function can reach.
- **What the tests cost on top:** Blood compiles the whole main loop once per different set of stand-ins, and Flare's tests had more sets than they needed.
- **a372b2ca:** recordings with plugins and with Flare share one set. Flare's 256 sessions and the 454 with plugins come out as before.
- **8a9d2635:** Flare's 11 main-loop tests share one set. In a run of their own they take 19.9 GB in the Linux container (Port syntax). Together with the main loop's other tests it would be 24.6, so the split keeps them apart.

## Flare and terminals together (W34e)

On `flare-terminals` (59eaf0e0), as the PR after Flare's and the one for `terminals-connect`. Turning Flare on is its last commit, and the user sees the list of what to know and try before that. The 113 sessions in `flare_terminals.jsonl` and the 145 in `terminal_windows` pass at 59eaf0e0, and the recordings with plugins and for the rest of the editor come out as before. Its tests are in two groups that build with 18.5 GB (`--release`).

**GPT-Ada reviewed it.** Flare counted a terminal as open while its program was still starting, so after a failed start the next steps ran anyway. The step now waits for the start where the terminal is opened, for at most two seconds, and a failed one leaves nothing behind (081ee647, the third version, with three tests). GPT-Ada's review of that led to 493bcb99: plugins hear of changed rules for wrapping also if a frame comes first, which is wrong on `main` too, and the wait looks at the clock. Two findings in the terminals' own code are fixed on `terminals-connect` (47889fe6). Four faults that Rust red has too are in `BUGS.md` on `flare-terminals`.

Still to do:

- Merge Flare's PR and `terminals-connect` once both are in `main`. A trial shows three conflicts, in `CATCHUP.md`, `later.blood` and `terminals/service.blood`.
- Checks with a real shell: `tools/compare-terminals` and `tools/check-editor`.
- Memory in the Linux container, and the time that its recordings take in the CI.
- Merge `flare-one-player`, which changes the recordings' player there too.

**The list for the user** before Flare is switched on is started: `BEFORE-FLARE.md` on `flare-terminals`.

**The user decides:** whether red gets a repair for `@@shell` in Flare's draft for the agent (`BUGS.md`) before Flare is switched on.

**Decided there:** between Flare's steps the port now draws a frame in memory, because Rust red's frame there can move the layer. And 22 sessions were recorded again with a step that waits for the project search, because five of them had left its time to chance.

**From Ada's reviews, still open:** an external formatter that Flare starts holds up the editor for up to 30 seconds, as in Rust red, although nothing should wait (improvement 3). And before every step Flare copies the text of all open files, which Rust red shares. After a step it doesn't any more.

**To check with the recordings:** an arrow at a menu's row looks at the last painted frame, so a menu that opens in the same step isn't there yet.

**Decided for the tests:** instead of porting red's own Flare tests by hand, I recorded what they do as sessions. That compares every screen with Rust red, and not only what the test asks for. Not covered that way: tests with a terminal (W26) and with Helix keys.

## Open points

- **Copilot's grey text over several rows** at the end of a file: Rust red counts those rows when it scrolls. Nobody has checked whether the port does. That's older than W28.
- **Speed:** in a wrapped file, the port looks through the window's rows more often per key when the cursor isn't on the top line. Port speed measures it.
- **Windows files:** eight sessions ran into the player's five seconds and weren't repeated. Edits by agents aren't covered.
- **On Linux,** `:e!` after `red /dev/stdin < notes.txt` could read the file again.
- **For the release:** a recovery folder that stays for good counts towards the 20 that one start may delete, so 20 of those would block the rest (W23).
- **Known, and listed in `PLAN.md`:** `gv` after changing a word (80569, 30522, 50367), and the indentation that goes away after `o` and Down (81003, 61280).
- **Colors in Markdown,** answered by Port syntax: 20621, 20822 and 70776 are repaired (c6fc83cb on `phase-10-markdown-colors`). 50278, 51076, 80284 and 80559 stay, because Rust red's colors there depend on earlier edits or draws. 40061 stays too, one blank cell in a window that's too narrow (`PLAN.md`). **Still open for it:** 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit). The seeds are those of `random_run(seed, 40, base, edits, True)` in `tools/compare-keys`, with the settings above.

## Files I'm changing

On `flare`, none of it for `main` before the beta:

- **Also there:** `red/config/later.blood`, `red/assets/files.c`, `red/editor/actions/pickers.blood`, `red/editor/plugins/{waiting,lifecycle}.blood`, `tools/recorder/{editor_plugins,replay}.rs`
- **Mine alone:** `red/editor/guide/`, `red/editor/flare_recordings/`, `red/guide/`, `red/ui/guide/`, `tools/recorder/{record-flare,flare.rs}`
- **In `red/editor/`:** `package.blood`, `construct.blood`, `state/editor.blood`, `events/{runtime,process}.blood`, `plugins/background.blood`, `service_background.blood`, `session/quit.blood`, `rendering/{motion,cursor,frame}.blood`, `markdown/images/frame.blood`, `markdown/links/follow.blood`, `actions/dispatch.blood`, `explore_ui/{worker,definitions}.blood`, `save/format.blood`, `recordings/{read,play,servers,suite,choose}.blood`, `plugin_recordings/player.blood`
- **Elsewhere:** `red/ui/confirmation/{dialog,layout}.blood` (Port agents knows), `red/onboarding/preferences/{store,saving,types}.blood`, `red/plugin/panel/{manager,placement}.blood`, `red/syntax/live.blood`, `red/syntax/explore/index/defining.blood`

**Playing recordings quickly:** `blood build red.editor.recordings.play --dev -o FILE` takes 15 seconds, and `FILE [--plugins] --file NAME --all` then plays a file in a few seconds.

## Decided on the way

- **Flare doesn't repeat Rust red's endless search** (dd2677f3). A command that ended without looking at what the search found drops the result. Rust red hangs there (`BUGS.md`), so there's no recording of it. `red/editor/detached/guide_tests.blood` checks it.
- **Scenes left out of Flare's recordings:** joining lines in Visual mode, which ends Rust red, and the two commands that name Husk and Mermaid.
- **Flare's program isn't a linear value.** It lives in the editor's loop beside the agent's programs, and `end_agents` stops it.
- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **Trying Flare with the real Claude Code and Codex** needs your yes, because it uses your accounts.
- **Rows in `later.tsv`** for the ten sessions of Flare that differ. Nine of them go away with the terminals. The tenth is `lsp_code_action`, where I'd keep the port's way: Flare's window stays at the bottom.

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.

## Second Mac

Port core cleaned up there on 2026-12-26. The first run builds everything anew, and `tools/recorder/on-main` makes its copy again when it's needed.

## Rows for `later.tsv`

They wait for the user's answer in my tab. When the terminals (PR 40) are merged into `flare`, the nine rows for the palette's number of commands shouldn't be needed, and the 15 older `terminals` rows and `a_dialog_over_a_terminal` should pass. The recordings have to show it. Then only `lsp_code_action` is left. The user's yes to it has reached Port core, which adds the row itself if it's still missing by then.

## Next

1. Merge `main` with PR 40 into `flare`. A trial with 2b0639d6 had conflicts in ten files, mostly additions on both sides.
2. Record the palette again (`RED_ONLY=palette tools/recorder/record-parts`), after `tools/recorder/setup`.
3. All of Flare's groups on m3pro (`.jobs/flare-groups.sh`), then the commit and `.jobs/flare-pr.md` to Port core.
4. The real models, only after the user's yes in my tab. Port core has the plan and agrees with it.
