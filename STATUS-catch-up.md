# The fifth port session: catching up with red

On branch `catch-up` in `~/code/red-port.catch-up`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-24.

**Ready to merge:** nothing yet.

**Now:** the list is done, `CATCHUP.md`. It covers all 41 commits from the pin, `a9af0d1f`, to `77c52609b`. It comes from reading the code. I haven't built, tested or recorded anything yet.

**Next:** the newer red and vimlet as second copies in my own `.rust`, then N1 to N9 of the list, starting with vimlet 0.2.2.

The pin in `PLAN.md` and the shared recordings stay as they are. They change in one step, together with the first session, and I tell the adviser before that.

## Files I'm changing

Before each area I read the same list in the other four status files.

- `CATCHUP.md` and `STATUS-catch-up.md` (new)

Next, and in nobody's list on 2026-12-24:

- `vimlet/engine/`, `vimlet/motion/` and their tests (N1)
- `red/editor/rendering/highlights.blood` and `red/editor/selection.blood` (N2)
- `red/editing/register.blood` (N3) and `red/text/buffer/disk.blood` (N4)
- `red/filetype/tables/{extensions_b,text}.blood` (N5)
- `pkg/tty/flags.blood` and `pkg/tty/parse/replies.blood` (N6)
- `red/theme/color.blood` (N7), `red/editor/directory/git_changes.blood` (N8) and `red/editor/markdown/tables/parse.blood` (N9)

## What I need from the others

The numbers are the rows in `CATCHUP.md`. Nothing here is urgent. Each session can do its rows itself, or tell me when its files are free.

- **First session:** W20 to W23. W20 matters before the release: the port and Rust red lock the shared settings with files of different names, so they don't see each other's lock. W10 and W14 also need lines in `red/ui/dialogs.blood` and the editor's state.
- **Syntax:** W1 to W4, and its half of W9.
- **Plugins:** W5 to W10 and W12 to W17. In W6, a comment in `companions.blood` on `phase-7` says that programs keep running when their plugin loads again, "as in Rust red". The newer red stops them.
- **Agents:** W11 and W16 to W19. Please also confirm R24, the jump targets of inline edits.

## Decided on the way

- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It moves into my `.rust` with the setup.
