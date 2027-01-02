# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2027-01-01. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history: Flare, the terminals, the branches of the packages 10 to 18.

**In `main`:** the pin on red 881ac1915, and everything of mine up to the twenty-first package (b86f8c36, PR 62).

**Ready to merge:** nothing of its own. The pin to red 0.18.1 is part of `next-package`, which Port core prepares.

## Now, in this order

The user said yes to questions 9 to 14, 16 and 18 in `QUESTIONS.md`.

1. **The twenty-second package, `next-package`:** red 0.18.1, Helix's changed files, Mermaid, `crash-helix` and `declare-libc`. The finished program and the round are from 9c9e8eaf. After that, only tests changed.
   - **Passed:** all recordings, all crash tests that don't need Rust red, and every check of the finished program. 620 checks of `check-sessions` with 13 older packages in both directions are among them, and a trial of the new field `stopped` between the twenty-first package and this one.
   - **Repaired, both only in tests:** the count of recordings in `suite_tests.blood` was old (6295190b). The diagrams that should keep the worker busy were above merman's own limit, so they ended at once (7e441772). Both passed afterwards.
   - **One recording with plugins still differs,** the same as before: `indent_guides_dashboard_lua`.
   - **Missing, because the other side has to be Rust red 0.18.1:** `compare-sessions`, `crash-red` with 200 crashes, `compare-keys` from 8500 on, `record-author`, `compare-purge`, `compare-packs` and `time-plugins`. The last three ran against the old pin by mistake, so those results don't count, and `record-author` refused to start with it.
2. **The rounds on the nineteenth to twenty-first package** are through. All three are in `main`.
3. **The 12 open seeds** of the comparison with Rust red. Eight are explained, all of them known differences or known mistakes of Rust red:
   - **8323, 8342, 8457, 8396:** after `gc` or `gJ` over a selection, Rust red loses a `q` or `@` (`BUGS.md`).
   - **8402:** `'>` after two undos goes to the selection from before, as in Neovim (`PLAN.md`).
   - **8232:** the last line is taller than the window (`PLAN.md`).
   - **8480:** an edit that changes nothing leaves the other windows alone (`PLAN.md`).
   - **8491:** `.` after `V j J` is an error in Rust red (`BUGS.md`).
   - **8306, 8454, 8253, 8369** ran out of time while they were shortened. They're running once more, with a `compare-keys` that keeps what it has after each round.
   - **8204, a correction:** only its first difference was shown, the window's first line. What comes after it wasn't looked at.
4. **The pin to red 0.18.1** (questions 10 and 11): `pin-red-0181`, on top of `claude-rules-hold`. The plan is in its `CATCHUP.md`, "The pin to 0.18.1: what it takes".
   - **In:** the version, manuals, change log, stories, and all changed recordings, one commit per reason. New ones, too: 91 sessions in `editing`, 20 in `lib`, 13 in `found`, 10 with Flare, and 320 conversations with Claude Code.
   - **Passed:** every package outside the editor, all recordings of the editor, and Flare's.
   - **A program's last output** (#653) had a small gap in the port, too. Closed at a20738ab.
   - **Question 18, yes on 2026-12-31:** the last step of 6 of red's own sessions, `gv` after a join, is compared with Neovim's selection, and all steps before it with red (868dc2ce). The port plays all six without a difference.
   - **The format of detached sessions changes:** the last picture has a new field, `stopped`, as in red (#637). Old and new packages understand each other. `check-sessions` has a new check for that, a running session with unsaved text across an update.
   - **All of the editor's tests pass:** 912 at cd09ff4f, with two corrected counts in f8a19c6b, and 928 at f8a19c6b.
   - **Only on Linux:** the gap of #653 can't happen on macOS. A trial with a held up worker is ready for the Linux round.
   - **Missing:** only what's listed under 1.
5. **The complete round on Linux arm64 with Flare,** after the pin.

## Files I'm changing

- **`pin-red-0181`, until `next-package` is in `main`:** all recordings in `red/**/fixtures`, `tools/recorder/`, `tools/{compare-keys,compare-terminals,check-sessions}`, `red/assets/bundled`, `red/detach/`, `red/session/{session_ipc,messages}.blood`, `red/editor/recordings/`, `red/terminal/{session,session_output,emulator,layers}.blood`, `red/terminal/programs/{inspection,scripted}.blood`, and one place each in `red/editor/{selection,terminals/keys}.blood`

**Hands off:** `red/editor/edit`, and everything of Mermaid and Helix.

## To remember

- **`compare-packs` stays as it is:** treating `red-blood` and `red` as the same folder would loosen a comparison, which needs the user's yes.
- **`compare-keys` stops a recording after five seconds.** Seeds 132, 8112 and 8206 only differ because of that.
- **Not tried yet:** red's change to Helix between the two pins (#627), and whether the programs of language servers and plugins stop when a detached owner is ended with `kill`.
