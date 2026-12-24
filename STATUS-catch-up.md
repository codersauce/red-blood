# The fifth port session: catching up with red

On branch `catch-up` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-24.

**Ready to merge:** nothing yet. N1 needs the new pin at the same time, see "Before the merge".

**Now:** N1 to N9 of `CATCHUP.md` are done. The audit's points for the core come first, agreed with the adviser, on branches of their own from `main`. **PR 4** (`audit-core`) has B4 and A3. The next branch gets `:w ~bob/x`, B12, B13 and the completions for PowerShell and Elvish, then come B14, B2, A4, B15, B16 and B17.

**Next:** the W rows, as their owners merge, and the new pin.

The pin in `PLAN.md` and the shared recordings stay as they are. They change in one step, together with the first session, and I tell the adviser before that.

## Files I'm changing

Before each area I read the same list in the other four status files.

- `CATCHUP.md` and `STATUS-catch-up.md` (new)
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

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.

## Differences found while recording Markdown under a window's bar

Neither depends on the bar. `bars.jsonl` leaves them out, and nobody has decided about them yet.

- After `G` onto a last line that wraps, red tells plugins `viewport_top` from before its last scroll, the port the final one.
- With hidden markup, five rows of text and `scrolloff` 3, red keeps `skipcol` 55 after `}` in one session, the port 0. The screen is the same.
