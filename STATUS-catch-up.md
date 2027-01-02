# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2027-01-02. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history: Flare, the terminals, the branches of the packages 10 to 18.

**In `main`:** the pin on red 0.18.1, and everything of mine up to the twenty-second package (f943fc22, PR 63).

**Ready to merge:** `enter-moves-other-window` (0b24b22c), one entry in `BUGS.md`. `after-next-package` (9e5018be) has the repair of red's #627 in Helix mode, which is in `package-23` already, and entries in `BUGS.md`.

## Now, in this order

1. **The complete round of `package-23`,** on 9bbe2f81. Port core released it on 2027-01-02. It waits for room on the second Mac, and Port core writes when there is some.
   - **To start it:** `python3 ~/port/big/.jobs/round24/start.py COMMIT` on the second Mac. Local copies of the scripts are in `.jobs/after-selections/.jobs/round24`. What needs the finished program waits for the package by itself.
   - **New:** every step watches the free space and writes its lowest value into `lowest.tsv`. Also new are `check-early-end`, `compare-starts`, and random Helix keys from seed 9000 on. The tests of the snapshots run alone first, because they needed more than twice as much memory as before.
   - **Small differences in Helix mode** (the cursor one column further right, one row of scrolling): only collect them, and send the seeds to Port terminals.
2. **Waiting for the user:** whether the port repairs `.` after a mouse selection in Insert mode now (`BUGS.md`). Rust red gets its own repair.
3. **The complete round on Linux arm64 with Flare.** Port core says when. The trial for a program's last output (#653) with a held up worker is ready for it.

**The round of the twenty-second package** is through, also against Rust red 0.18.1. All seeds that were open are explained:
- **8306:** `gv` after undos takes one line, as in Neovim (`PLAN.md`). **8369:** the same kind.
- **8454:** Enter moves another window's view in Rust red (`enter-moves-other-window`).
- **8565:** a small mistake in both reds after a far jump in a wrapped line (`BUGS.md` on `after-next-package`). Why the port differs in that one run isn't known.
- **8721:** `.` after a mouse selection, a mistake in both reds (`BUGS.md`).
- **8253** can't be played by the recorder. Not looked at any further.

## Files I'm changing

None of the program's at the moment.

**Hands off:** `red/editor/edit`, and everything of Mermaid and Helix.

## To remember

- **`compare-packs` stays as it is:** treating `red-blood` and `red` as the same folder would loosen a comparison, which needs the user's yes.
- **`compare-keys` stops a recording after five seconds.** Seeds 132, 8112 and 8206 only differ because of that.
- **A finished red has one row more than the recorder,** the file bar on top. Whoever plays a recording's mouse steps in it has to go one row lower.
- **Not tried yet:** whether the programs of language servers and plugins stop when a detached owner is ended with `kill`.
