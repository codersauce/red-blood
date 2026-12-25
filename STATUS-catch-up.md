# The fifth port session: catching up with red

On the branches `catch-up` and `audit-core-*` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-24.

**Ready to merge:** nothing yet. N1 needs the new pin at the same time, see "Before the merge".

**Now: the audit's open entries** (`AUDIT.md` in `~/code/red-port.audit`), in the user's order. They come before the rest of `CATCHUP.md`, where N1 to N9 are done on `catch-up`.

| | Entry | Who | State |
|---|---|---|---|
| 1 | B27, a second window comes up empty | this session, told Port plugins | now, on `audit-core-5` |
| 2 | B22, suggestions in Markdown | this session, told Port syntax | |
| 3 | B30, false warning about crash recovery | asked the first session, who works on the snapshots | waits for the answer and the push to `main` |
| 4 | B31, the view jumps in Markdown | this session | |
| 5 | A8, server and formatter in the status line | this session, told Port syntax | |
| | A8, "agent working" | asked Port agents which type to read | |
| 6 | B1, B24, B28, rest of B32 | this session, told Port plugins | B1, B24 and B32 after `phase-7-packages` is on `main` |
| | B23, B25 | this session, told Port syntax | |
| | B26, and a line in `PLAN.md` for B33 | this session | |
| | B3, B8 to B11, B18, B20, B21, B29, and B19 in part | the first session, on `audit-small` | written |

**On `audit-core-4`, for the next PR:** the lock of `preferences.json` has Rust red's name (W20), and the start message names what is really missing.

**Together with B28: `preferences.json` can lose changes.** Ada's review of the lock found it, and most of it was there before (`tasks/catchup-preferences-findings.md`). Two writers change the file, the saver's thread and the direct writes for plugins. A failed save drops its changes, direct writes can overtake waiting ones, and after damage only the last changes are written instead of everything the window knows. The plan is one queue for both.

**Merged or waiting for the push to `main`:** PR 4, PR 6 and PR 7.

**Next:** the W rows, as their owners merge, and the new pin.

The pin in `PLAN.md` and the shared recordings stay as they are. They change in one step, together with the first session, and I tell the adviser before that.

## Files I'm changing

Before each area I read the same list in the other four status files.

- `CATCHUP.md` and `STATUS-catch-up.md` (new)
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

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, every save now hands over a copy of the window's preferences and of what the file got last, as in red's own fix 5f3015d7f. Only the saver's thread writes, one save at a time, and a failed one is part of the next.

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.
