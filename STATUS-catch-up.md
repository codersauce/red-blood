# The fifth port session: catching up with red

On the branches `catch-up` and `audit-core-*` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-25.

**Ready to merge:** `companion-stops` (its last commit), with N24, N14, W6 and `main` up to 0f7b2275. It contains `markdown-motions`, `pipes` and `current-line`. `catch-up` isn't ready: N1 needs the new pin at the same time, see "Before the merge".

**N21 is done** on `catch-up` (2c66d0b9): accents and skin tones that are typed one by one. It changes one shared recording, so it waits for the pin.

**N24 is on `pipes`,** which starts from `markdown-motions`: pipes and sockets as in the newer red. No shared recording changes. Port plugins and Port agents agreed to the line that went away in `red/editor/plugins/restore.blood` and `red/editor/agent/tool_calls.blood`, and Port agents to `same_file_path` in `red/system/utils.blood`. `tools/check-editor BINARY named_pipes` tries it with the real program.

**N14 is on `current-line`,** which starts from `pipes`: the current line keeps its background while suggestions are open. No shared recording changes. `red/fixtures/next/current_line.jsonl` has 18 sessions of red 9ca8e4c1d, 6 of which failed before.

**W6 is on `companion-stops`,** which starts from `current-line`: a plugin's companion ends with its plugin, and `$cancel` ends a running call at once. The recorded calls all give the same answers. Port plugins left W6 and W10 to me, and compared W6 with the Rust. It found that a plugin's last calls could start the companion again, which is repaired and has a test.

**What was checked on `companion-stops`:** a release build passes `named_pipes`, `watched_files`, `plugins`, `plugin_programs`, `stuck_save`, `no_room_for_recovery`, `last_session`, `filter_lines`, `file_picker`, `ended_from_outside` and `copilot` in `tools/check-editor`. 15 recorded files that it could affect play without a difference, 870 sessions. An independent review of N24 found eight points. Repaired: files that report a huge size, writes above 2 GiB on macOS, a linked file and a saved one that turn into a pipe, a reader that leaves, and three weak spots in the tests. N14 had no review by anyone else. Port core read N24 with its repairs and asked two questions that led to two more, which nobody else has read yet:

- **Text from the shell** (`red <(command)`, `red /dev/stdin`) disappeared after a refused `:w` and an undo. It's also in Rust red, see the top part of `BUGS.md`.
- **`:w! PIPE` could hang** if the reader took a few bytes and then stopped. Both have a test and a live check that fail with the version before. `stuck_save` ran with the build before these two, all other checks with the last one.

**W10 waits for the pin,** because `status/a_command_fails` runs a stopped command. It will be on `catch-up`. Port speed's `speed-registry` goes first in `red/plugin/registry/`.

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
- **For Port syntax,** only colors: 20621, 20822, 40061, 50278, 51076, 70776, 80284 and 80559 in Markdown, 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit). In 40061 and 70776 it's one cell after `Ctrl-W v`, and the keys before that in 70776 are `40% 12k`. The seeds are those of `random_run(seed, 40, base, edits, True)` in `tools/compare-keys`, with the settings above.

**On `main` (PR 16): W20 and W5.** `preferences.json` has the lock of Rust red, and only the saver's thread writes it. Each save carries a copy of the window's preferences and of what the file got last, so a failed one is part of the next. `red/StorageSet` and `red/StorageDelete` get their answer after the write. In a real terminal, a `kill -9` right after the answer lost nothing. As in the newer Rust red, values of other windows that a save finds in the file don't get into this window's copy.

**On `audit-core-8`: W21 and W22,** with `phase-7-programs` merged.

- **W21:** a new client gets the detached editor right after the last one has left. With the owner stopped for a moment, the build before was still refusing the new client 10 times out of 10, and this one never does. An editor that has quit lets nobody in any more.
- **W22:** a detached session says that `red --resume` opens what its last owner left unsaved. `tools/check-sessions` kills an owner to check that.
- **The wheel in Markdown,** broken since PR 14 or 15, and nobody noticed, because no test played `markdown.jsonl`. `suite_tests.blood` plays it now, and also `pictures`, `found`, `prompt` and `dialogs`.
- **Reviewed twice by Ada.** I left three of the last seven points: a client that's attached doesn't always hear it when another one stops the session, and unsure recovery data counts as unsaved. Both are as in Rust red. And a session that's itself called `NAME-UUID` can show the message of `NAME`.

**W23** is on `cleanup-unlocked`, with `main` merged in, and ready for the first session's own review: old recovery folders without a lock go, under the newer red's conditions (`red/session/unlocked_sessions.blood`).

- **Reviewed twice.** OpenAI's filter stopped Ada in the middle, after two findings. A separate Claude that didn't know my reasoning did the rest and found four more. All six are repaired. It found no folder that goes although it should stay.
- **What the second review changed:** a save that's under way while its folder gets deleted brings the folder back, `--resume` skips a folder that another red has just deleted, one start deletes at most 20 folders, and an unclear folder without a lock is only logged.
- **For each kind of folder that has to stay, a test** in `unlocked_sessions_tests.blood`:

| Folder | Test |
|---|---|
| unsaved text, unreadable, a link to elsewhere, running session, ended by 0.17 (has a lock), a snapshot that's being written | "folders without a lock stay if anything about them is unclear" |
| 29 days old | "a folder without a lock stays for a month" |
| one of the 20 newest | "the newest sessions stay, also without a lock" |
| the port's folder is a link to Rust red's, or the other way round | "nothing without a lock goes from a folder that Rust red uses", and "a sessions folder that becomes Rust red's at the last moment stays complete" |
| opened or saved at the last moment | "a folder without a lock stays if a red opens or saves it at the last moment", "a save while the folder gets deleted brings it back" and "a save that is under way while the folder gets deleted still counts" |

- In the real program, `tools/check-recovery` checks 29 days, 31 days and unsaved work, in a folder of the port's own and in Rust red's.
- **For the release:** once the port takes over Rust red's folder, the rule that protects that folder keeps every one of them. The port's own folder never had sessions without a lock, so until then W23 has nothing to do.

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
- **For W23:** `red/session/{old_sessions,unlocked_sessions}.blood` and their tests, `red/assets/own_folder.blood`, `red/session_writer.blood`, `report_session_cleanup` in `red/editor/state/sessions.blood`, one line in `red/program.blood`, `tools/check-recovery`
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
- **W8 belongs to N1.** When red indents pasted lines again, it also has to move the cursor. That's in `red/editor/file_vim/apply.blood`, which the plugin session lists.

## What I need from the others

The numbers are the rows in `CATCHUP.md`. Nothing here is urgent. Each session can do its rows itself, or tell me when its files are free.

- **First session:** W20 to W23. W20 matters before the release: the port and Rust red lock the shared settings with files of different names, so they don't see each other's lock. W10 and W14 also need lines in `red/ui/dialogs.blood` and the editor's state.
- **Syntax:** W1 to W4, and its half of W9.
- **Plugins:** W5 to W10 and W12 to W17. In W6, a comment in `companions.blood` on `phase-7` says that programs keep running when their plugin loads again, "as in Rust red". The newer red stops them.
- **Agents:** W11 and W16 to W19. Please also confirm R24, the jump targets of inline edits.

## Decided on the way

- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.
