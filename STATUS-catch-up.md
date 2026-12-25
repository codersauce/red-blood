# The fifth port session: catching up with red

On the branches `catch-up` and `audit-core-*` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-25.

**Ready to merge:** `companion-stops` (its last commit), with N24, N14, W6 and `main` up to 0f7b2275. It contains `markdown-motions`, `pipes` and `current-line`. `catch-up` isn't ready: N1, N21, W8, W10 and W12 to W14 need the new pin at the same time, see "Before the merge".

**N21 is done** on `catch-up` (2c66d0b9): accents and skin tones that are typed one by one. It changes one shared recording, so it waits for the pin.

**N24 is on `pipes`,** which starts from `markdown-motions`: pipes and sockets as in the newer red. No shared recording changes. Port plugins and Port agents agreed to the line that went away in `red/editor/plugins/restore.blood` and `red/editor/agent/tool_calls.blood`, and Port agents to `same_file_path` in `red/system/utils.blood`. `tools/check-editor BINARY named_pipes` tries it with the real program.

**N14 is on `current-line`,** which starts from `pipes`: the current line keeps its background while suggestions are open. No shared recording changes. `red/fixtures/next/current_line.jsonl` has 18 sessions of red 9ca8e4c1d, 6 of which failed before.

**W6 is on `companion-stops`,** which starts from `current-line`: a plugin's companion ends with its plugin, and `$cancel` ends a running call at once. The recorded calls all give the same answers. Port plugins left W6 and W10 to me, and compared W6 with the Rust. It found that a plugin's last calls could start the companion again, which is repaired and has a test.

**What was checked on `companion-stops`:** a release build passes `named_pipes`, `watched_files`, `plugins`, `plugin_programs`, `stuck_save`, `no_room_for_recovery`, `last_session`, `filter_lines`, `file_picker`, `ended_from_outside` and `copilot` in `tools/check-editor`. 15 recorded files that it could affect play without a difference, 870 sessions. An independent review of N24 found eight points. Repaired: files that report a huge size, writes above 2 GiB on macOS, a linked file and a saved one that turn into a pipe, a reader that leaves, and three weak spots in the tests. N14 had no review by anyone else. Port core read N24 with its repairs and asked two questions that led to two more, which it has read as well:

- **Text from the shell** (`red <(command)`, `red /dev/stdin`) disappeared after a refused `:w` and an undo. It's also in Rust red, see the top part of `BUGS.md`.
- **`:w! PIPE` could hang** if the reader took a few bytes and then stopped. Both have a test and a live check that fail with the version before. `stuck_save` ran with the build before these two, all other checks with the last one.

**W10 is on `catch-up`** and waits for the pin, because `status/a_command_fails` runs a stopped command: a key whose plugin is missing or stopped opens a notice that takes the keys until Escape. Reviewed by Ada (`tasks/catchup-unavailable-review.md`). Two of its points are as in Rust red and stay: the question of `:s///c` gets its keys before an open notice, and a plugin's program that can't be started only leaves a message. Its point about messages that new diagnostics clear is W4. Port speed's `speed-registry` goes first in `red/plugin/registry/`.

**Done on `catch-up` on 2026-12-25:** W8, W12 (panels leave room for the text), W13 (Windows line endings) and W14 (registers). They change what the pin's recordings expect, so they wait here for the pin. The evidence is in `CATCHUP.md`, "Done".

**The theme browser and plugins that listen to pickers:** the guard that I removed from `dispatch.blood` had hidden this path. Six sessions of red 9ca8e4c1d, opened by a plugin and by the action, with keys, a filter, Enter and Escape, give the same in the port. The plugin listened to all `picker:` events with the numbers 1 to 60 and got none in either, only `theme:changed`.

**`syntax-after-pin` fits together with `catch-up`:** a trial merge at 163696a7 had one conflict, the lists of checks in `tools/check-editor`, and `blood check red.main` passes. What to do when the pin moves is in `CATCHUP.md`.

**Reviewed by Port plugins on 2026-12-25, without a mistake found:** W8, W13 and W14 (f584a266), W12 (10c912cb), N21 (2c66d0b9) and N1 (23121bff), read against red 9ca8e4c1d and vimlet 0.2.2. It also played 1,460 random sessions in files with Windows or mixed line endings, and 12 real files gave the same bytes. Not covered: snippets, suggestions with several lines, and edits by plugins and agents in such files.

**`shell-reads` is on `main`** since PR 29, and its test for `red >(command)` passed on Linux. Left for later: after `red /dev/stdin < notes.txt`, `:e!` could read the file again on Linux.

**W28 and N22 are done** on `catch-up` (573470fa) and wait for the pin. Port plugins reviewed them by reading. It found one mistake in N22, repaired in 9b6b3e71: an arrow key revived a block insertion that had ended, and a later snippet became plain text. W28 matches the Rust. Two points are open:

- **Copilot's grey text over several rows** at the end of a file: Rust red counts those rows when it scrolls. Nobody has checked whether the port does. That's older than W28.
- **Speed:** in a wrapped file, `ensure_cursor_visible` now looks through the window's rows more often per key when the cursor isn't on the top line. Not measured yet.

**Windows files compared with red 9ca8e4c1d** on 2026-12-25: about 550 sessions with `\r\n` on disk and in the buffers. One difference depends on the line endings: a mapped `Paste` action keeps `\r\n` in the port and writes `\n` in Rust red (`test_yank_line_key_sequence_pastes_linewise-2`, belongs to improvement 9). Eight sessions ran into the player's five seconds and weren't repeated. Edits by agents aren't covered.

**What you type at the end of a long paragraph** wasn't visible in a small window, in the installed red and in the port. W28 alone wasn't enough, 6287ebdc repairs it (`BUGS.md`). Tried in the real program with plain text and Markdown. The user has been asked whether the rest of it gets repaired in red before the release.

**Big runs go to the second Mac** (`ssh m3pro port/run`). Queued there on 2026-12-25:

1. `tools/next-recorder/compare red` on `trial-pin`: a plain debug build of red's newest `main`, for Port plugins (#574) too. It lands in `~/port/big/.rust/red-latest/target/debug/red`.
2. `tools/next-recorder/compare sessions` on `trial-pin`: the full comparison with red 9ca8e4c1d. The branch and that folder are for trying things and get deleted afterwards.
3. `check-editor` on `catch-up`, and the new case of `ended_from_outside` with the old signal code, where it has to fail (N30).

**Next:** the recorder's patches for the commit that the user names as the pin, built without `terminal`. Then W31 and W32. After the pin, this session has Flare (W34), see "The finish line" in `PLAN.md`.

**The pin** will be the commit of the next red release (the user, through the adviser, on 2026-12-25), so nothing gets prepared for 77c52609b. **W1 to W4 went to Port syntax.**

**The 11 commits of red from 2026-12-25** (#583 to #590, #593, #595, #596) are in `CATCHUP.md`: N10 to N25 can be done before the pin if their recordings allow it, W24 to W28 wait for it, and R25 to R33 are right already. I only read the code for that. #593 is mostly in the port, with three gaps (N10).

**The audit's entries are all done** (`AUDIT.md` in `~/code/red-port.audit`). PR 13 with `audit-core-6` is on `main`. **Now: the rest of `CATCHUP.md`,** where N1 to N9 are done on `catch-up`.

| | Entry | Who | State |
|---|---|---|---|
| 1 | B27, a second window comes up empty | this session | on `audit-core-6`. The title row of the panes was missing there as well, because restoring threw away the bars of plugins |
| 2 | B22, suggestions in Markdown | this session | on `audit-core-6` |
| 3 | B30, false warning about crash recovery | this session, agreed with the first one | on `audit-core-6`, reviewed by Ada |
| 4 | B31, the view jumps in Markdown | this session | on `audit-core-6`, reviewed by Ada. Jumps, `gv`, undo and searches came after that, and had a second review (`tasks/catchup-jumps-review.md`) |
| 5 | A8, server and formatter in the status line | this session | on `audit-core-6` |
| | A8, "agent working" | Port agents write `statusline_agent_activity`, this session shows it | on `audit-core-7` |
| 6 | B25, B26, and B33's line in `PLAN.md` | this session | on `audit-core-6` |
| | B23 | this session, told Port syntax | on `audit-core-6` |
| | B1, B24, rest of B32 | this session, told Port plugins | on `audit-core-7`, with 42 new sessions of Rust red (`plugins/noticed.jsonl`) |
| | B28 | Port plugins, on `phase-7-rest` | written there |
| | B3, B8 to B11, B18 to B21, B29 | the first session | on `main` |

**Playing recordings quickly:** `blood build red.editor.recordings.play --dev -o FILE` takes 15 seconds, and `FILE [--plugins] --file NAME --all` then plays a file in a few seconds. `blood run` compiles each time and needs up to 9 GB for that, so `tools/limited --gb 8` can stop it before a session starts.

**What was left over from B31 is done** on `markdown-motions`:

- Sentences, paragraphs, brackets, words, `f` and `t` as actions, and `H`, `M` and `L` prepare Markdown's rows at each step, like jumps to a line. They and all other ways to move to a place in the text now share `go_to_text_position`.
- `gj` and `gk`, and `j` and `k` on a line with a picture, prepare the rows between the move and the scrolling.
- After `o`, `O`, `gc` and `gq` the bounds are checked before the view follows the cursor, as in Rust red, which draws at the end of the batch. With a table on the screen, the view was one row off.
- The upper margin counts from the first line that's drawn, which isn't `vtop` if that's inside a front matter block.
- If a table row or picture at the top is hidden, the last row stays empty, as in Rust red (`BUGS.md`).

Rust red recorded 62 new sessions with 1,743 steps (`markdown_motions.jsonl`). Before, 11 of them differed.

**N13 was right already:** saving the status line keeps the comments of every spelling. The test has the newer red's spellings now.

**Random keys against Rust red on 2026-12-25,** only Markdown, with tables, conceal, extended marks, front matter and math drawn:

| Keys | Runs with the last build | Differ in text or position | Differ only in color |
|---|---|---|---|
| moving, from 70000 | 200 | 0 | 1 |
| editing, from 80000 | 100 | 2, both known | 2 |

- **Known, and listed in `PLAN.md`:** `gv` after changing a word (80569, 30522, 50367), and the indentation that goes away after `o` and Down (81003, 61280).
- **Colors in Markdown,** answered by Port syntax: 20621, 20822 and 70776 are repaired (c6fc83cb on `phase-10-markdown-colors`). 50278, 51076, 80284 and 80559 stay, because Rust red's colors there depend on earlier edits or draws. 40061 stays too, one blank cell in a window that's too narrow (`PLAN.md`). **Still open for it:** 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit). The seeds are those of `random_run(seed, 40, base, edits, True)` in `tools/compare-keys`, with the settings above.

**On `main` (PR 16): W20 and W5.** `preferences.json` has the lock of Rust red, and only the saver's thread writes it. Each save carries a copy of the window's preferences and of what the file got last, so a failed one is part of the next. `red/StorageSet` and `red/StorageDelete` get their answer after the write. In a real terminal, a `kill -9` right after the answer lost nothing. As in the newer Rust red, values of other windows that a save finds in the file don't get into this window's copy.

**On `audit-core-8`: W21 and W22,** with `phase-7-programs` merged.

- **W21:** a new client gets the detached editor right after the last one has left. With the owner stopped for a moment, the build before was still refusing the new client 10 times out of 10, and this one never does. An editor that has quit lets nobody in any more.
- **W22:** a detached session says that `red --resume` opens what its last owner left unsaved. `tools/check-sessions` kills an owner to check that.
- **The wheel in Markdown,** broken since PR 14 or 15, and nobody noticed, because no test played `markdown.jsonl`. `suite_tests.blood` plays it now, and also `pictures`, `found`, `prompt` and `dialogs`.
- **Reviewed twice by Ada.** I left three of the last seven points: a client that's attached doesn't always hear it when another one stops the session, and unsure recovery data counts as unsaved. Both are as in Rust red. And a session that's itself called `NAME-UUID` can show the message of `NAME`.

**W23** is done, with its notes in the status file on `cleanup-unlocked`. For the release: a candidate that stays for good counts towards the 20 folders that one start may delete, so 20 of those would block the rest.

**Merged:** PR 4, PR 6, PR 7, PR 13 and PR 16.

**Then:** the other W rows, as their owners merge, and the new pin.

The pin in `PLAN.md` and the shared recordings stay as they are. They change in one step, together with the first session, and I tell the adviser before that.

## Files I'm changing

Before each area I read the same list in the other four status files.

- `CATCHUP.md` and `STATUS-catch-up.md` (new)
- **On `pipes`:** `red/system/{file_io,utils}.blood`, `red/text/buffer/{disk,buffer}.blood`, `red/editor/file_watch/dialog.blood`, one line each in `red/editor/{documents/open,plugins/restore,agent/tool_calls}.blood`, `named_pipes` in `tools/check-editor`
- **On `companion-stops`:** `red/system/file_io.blood`, `red/text/buffer/disk.blood`, `red/program.blood` (the SIGPIPE guard), `red/editor/plugins/background.blood`, `red/plugin/companion.blood`, `red/plugin/runtime/{companions,reload}.blood`
- **On `current-line`:** `red/editor/rendering/{content,overlays}.blood`, `red/editor/recordings/changes_tests.blood` (new)
- **On `markdown-motions`:** `red/editor/actions/{dispatch,motions,text_motions}.blood`, `red/editor/motions/{matchit,move_to,viewport}.blood`, `red/editor/{selection,scroll/targets,display_layout/lines,display_layout/edges,markdown/travel,file_vim/apply}.blood`, `tools/recorder/record-markdown`. **Next, for N21 and N24:** `red/editor/actions/edits.blood`, `red/text/buffer/disk.blood` and the callers of `refuse_pipe`
- **For W20 and W5:** `red/preferences_writer.blood`, `red/editor/prompt/{history,picker_history}.blood`, `red/editor/prompt/saves.blood` (new), `red/editor/plugins/{settings,session_data,panel_sizes,programs}.blood`, a few lines in `red/editor/{run_loop,interactive_turns}.blood`, `red/editor/detached/turn.blood`, `red/editor/agent/trust.blood` and `red/program.blood`
- **For W21 and W22:** `red/detach/{server,connection}.blood`, `red/detach/attachment.blood` (new), then `red/startup.blood`, `red/session/`, `red/editor/notifications/publish.blood`, `tools/check-sessions`, `markdown_wheel` in `red/editor/markdown/travel.blood` and `red/editor/recordings/suite_tests.blood`
- **For W12:** `red/plugin/panel/{docking,placement}.blood`, `red/editor/geometry/window_layout.blood`, `red/editor/plugins/{panel_sizes,surface_drawing}.blood`, and tests of panels
- **For W13 and W14:** `red/editor/file_vim.blood` and `file_vim/`, new `file_vim/registers.blood`, `red/editor/edit/{registers,positions,system_clipboard}.blood`, `red/editor/actions/{edits,lines}.blood`, `red/editor/input/{key_to_action,modes,macros}.blood`, `red/editor/state/{input,registers}.blood`
- **On `audit-core-7`:** `red/editor/buffer/actions.blood`, `red/editor/plugins/snapshots.blood`, `red/editor/file_vim/{apply,commands}.blood`, `red/editor/events/finish.blood`, `tools/recorder/record-editor-plugins`
- **For the audit:** `red/plugin/runtime/reload.blood`, `red/editor/completion/request.blood`, `red/editor/rendering/statusline/`, `red/editor/{languages/objects,motions/named_mark,actions/edits,search/substitute,multi_cursor/rendering,diagnostics/draw}.blood`
- `red/onboarding/preferences/`, `red/system/save/`, `red/config/later.blood`
- `vimlet/engine/`, `vimlet/motion/`, `pkg/vimlet_host/` (N1)
- `red/editor/rendering/highlights.blood`, `red/editor/selection.blood`, `red/editor/file_vim/targets.blood`, and the call of `selected_text` in `mouse/operators.blood` and `rendering/statusline/bar.blood` (N2)
- `red/editing/register.blood` (N3) and `red/text/buffer/disk.blood` (N4)
- `red/filetype/tables/{extensions_b,text}.blood` (N5)
- `pkg/tty/flags.blood`, `pkg/tty/parse/replies.blood`, and a line in `red/editor/perf_trace.blood` (N6)
- `red/theme/color.blood` (N7)
- `red/editor/directory/{git_changes,git_status}.blood`, and an argument in `red/editor/state/children.blood` (N8)
- `red/editor/markdown/tables/parse.blood` (N9)
- `tools/recorder/{setup-next,next.patch,record-vimlet}`. The other files of the recorder only change with the pin.

## Before the merge

- **The pin changes together with N1.** `next.patch` holds everything that changes in `tools/recorder`, and the `next` folders under `fixtures` hold the newer answers. At the change, the patch gets applied, the files in `next` replace the older ones, and `setup-next`, `next.patch` and `vimlet-lines.patch` go. The new `red-lines.patch` is in `next.patch`. `changes_tests.blood` then needs no replacement for `copy_on_select`, if W16 is in.
- **Until then, one test fails here on purpose:** "random sequences agree with the Rust recordings", only for `random 44`. vimlet 0.2.2 gives the port's answer there.
- **Replayed on 2026-12-24, after merging `main`:** `multi_cursor` and `markdown` pass completely. `lib` only fails for Helix mode, Mermaid and inline comments. In `structure` and `editing`, two recordings each expect the older red's cursor after a paste (`paste_over_a_block`, `samples_yaml_yaml`, `rust_paste_rebases_existing_clipboard_indentation`, `rust_whole_file_paste_dedents_code…`). Recorded with the newer red, 81 of the 86 in `structure` pass, both of these among them. The other five wait for W8.
- **W8 is done,** in `red/editor/file_vim/apply.blood`: when red indents pasted lines again, the cursor moves with its letter.
- **The shared recordings that fail here until then** (played on 2026-12-25): 33 with the cursor after a paste (N1, W8), 8 with a line ending in a `\r\n` file (7 in `copilot`, 1 in `server_edits`), 3 that type `"` (`hints_7`, `hints_random_1`, `registers_in_order`), and the ones of `lib` above. `CATCHUP.md`, "Done", says what the newer red answers.
- **Tests that fail here until then:** the ones that play these files, such as "what random keys once found, and commands about registers and undo".

## What I need from the others

The numbers are the rows in `CATCHUP.md`. Nothing here is urgent. Each session can do its rows itself, or tell me when its files are free.

- **First session, Syntax and Plugins:** nothing at the moment. They gave me W6, W8, W10, W12 to W14 and W20 to W23.
- **Agents:** W11 and W16 to W19. Please also confirm R24, the jump targets of inline edits.

## Decided on the way

- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.
