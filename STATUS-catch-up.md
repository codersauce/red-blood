# The fifth port session: catching up with red

On the branches `catch-up` and `audit-core-*` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-25.

**Ready to merge:** `audit-core-4`, with `audit-core-7` in it and `main` (410e94ae) merged. `catch-up` isn't ready: N1 needs the new pin at the same time, see "Before the merge".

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

**Left over from B31:** a few motions still count the raw rows in Markdown: `%`, moving by one character across lines, `H`/`M`/`L`, sentences and paragraphs, and `selection.blood`. In a narrow window they may scroll differently than Rust red. I do them on a branch of their own.

**Random keys against Rust red on 2026-12-24** (`tools/compare-keys`, seeds of `random_run`, the same on `main` and here):

| Texts | Runs | Differ on `main` | Differ here |
|---|---|---|---|
| all kinds, `--colors --edit`, from 9000 | 150 | 9 | the same 9 |
| only Markdown, drawn, moving, from 20000 | 120 | 25 | 8 |
| only Markdown, drawn, editing, from 30000 | 100 | 19 | 3 |

- Known: the indentation that goes away after `o` and `Up` (`BUGS.md`), in 9035, 9062, 9107, 9143, and probably in 9096 and 30421 too. 9085 is probably `gv` after changing a word, which `PLAN.md` lists.
- Not looked into, view or cursor in Markdown: 20559, 20923, 20947, 20962, 21062, 21071, 30522, 30769.
- **For Port syntax,** not looked into, only colors: 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit), 20621 and 20822 (Markdown). All five are on `main` too.

**On `audit-core-4`: W20 and W5.** `preferences.json` has the lock of Rust red, and only the saver's thread writes it. Each save carries a copy of the window's preferences and of what the file got last, so a failed one is part of the next. `red/StorageSet` and `red/StorageDelete` get their answer after the write. In a real terminal, a `kill -9` right after the answer lost nothing. As in the newer Rust red, values of other windows that a save finds in the file don't get into this window's copy.

**On `audit-core-8`: W21,** a new client gets the detached editor right after the last one has left. `tools/check-sessions` passes. Ada's review found three cases that I'm repairing: two clients that wait and one of them leaves, a client that comes while the editor quits, and the limit of connections. Then W22, agreed with the first session.

**Merged:** PR 4, PR 6, PR 7 and PR 13.

**Next:** the W rows, as their owners merge, and the new pin.

The pin in `PLAN.md` and the shared recordings stay as they are. They change in one step, together with the first session, and I tell the adviser before that.

## Files I'm changing

Before each area I read the same list in the other four status files.

- `CATCHUP.md` and `STATUS-catch-up.md` (new)
- **For W20 and W5:** `red/preferences_writer.blood`, `red/editor/prompt/{history,picker_history}.blood`, `red/editor/prompt/saves.blood` (new), `red/editor/plugins/{settings,session_data,panel_sizes,programs}.blood`, a few lines in `red/editor/{run_loop,interactive_turns}.blood`, `red/editor/detached/turn.blood`, `red/editor/agent/trust.blood` and `red/program.blood`
- **For W21 and W22:** `red/detach/{server,connection}.blood`, `red/detach/attachment.blood` (new), then `red/startup.blood`, `red/session/` and `red/editor/notifications/publish.blood`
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
- **W23, old recovery folders without a lock.** The newer red deletes folders from before 0.17 once they're 30 days old and hold no unsaved work. The port never deletes them. That's about your files, so I leave it until you decide. My recommendation: do it as the newer red does, but only after the release has run for a while.
