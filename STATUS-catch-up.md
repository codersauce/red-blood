# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-31. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history: Flare, the terminals, the branches of the packages 10 to 18.

**In `main`:** the pin on red 881ac1915, and everything of mine up to the eighteenth package (9152f89e, PR 59).

**Ready to merge:** nothing.

## Now, in this order

The user said yes to questions 9 to 14 and 16 in `QUESTIONS.md`.

1. **The complete round on the nineteenth package is through,** 79dac629. One failure, the expected one: "a step of an agent, seen from two windows" (question 12, repaired by 03cc77e0). Everything else is as on the eighteenth or better. Port core has the table.
   - **The 750 ms of one check in `crash-red --start`** didn't come back: repeated alone, 278 checks, at most 203 ms, 79 in the middle.
2. **Claude Code's rules for Bash** (question 9), a package of its own: `claude-rules-hold` 35a9a746, with `with-helix` merged. Notes in `CATCHUP.md` there.
   - **Passed:** all 164 tests in `red/providers`, with the 320 conversations that have red's new request (question 16), and most of the editor's tests with agents.
   - **Reviewed** by Port core and Port agents. One mistake was found on the way and is repaired: a broken entry in the list of terminals hid the folder of the others.
   - **Missing:** the finished program with the new check `rules_of_claude`, and all of the editor's tests with agents after the merge. They run on the second Mac after Port speed's measurements.
3. **The 12 open seeds** of the comparison with Rust red: 8402, 8253, 8369, 8480, 8491, 8232, 8306, 8454, 8323, 8342, 8396, 8457.
4. **The pin to red 0.18.1** (questions 10 and 11): `pin-red-0181`, on top of `claude-rules-hold`. The plan is in its `CATCHUP.md`, "The pin to 0.18.1: what it takes".
   - **In:** the version, manuals, change log, stories, and all changed recordings, one commit per reason. New ones, too: 91 sessions in `editing`, 20 in `lib`, 13 in `found`, 10 with Flare, and 320 conversations with Claude Code.
   - **Passed:** every package outside the editor, and the recordings of `found` and `editing`.
   - **For the user:** 6 of red's own new sessions end with `gv` after a join, where the port differs on purpose, as Neovim (`PLAN.md`). They're left out until there's a yes to 6 rows in `later.tsv`.
   - **The format of detached sessions changes:** the last picture has a new field, `stopped`, as in red (#637). Old and new packages understand each other. `check-sessions` has a new check for that, a running session with unsaved text across an update.
   - **Missing:** the rest of the editor's tests, the complete round, and `with-helix` once the twentieth package is through.
5. **The complete round on Linux arm64 with Flare,** after the pin.

## Files I'm changing

- **`claude-rules-hold`:** `tools/recorder/check-rules-request`, `red/providers/claude/`, `red/providers/shared/{agent_files,commands,tools}.blood` with their tests, `red/providers/{starts,fixtures}_tests.blood`, `red/providers/codex/conversations_tests.blood`, `red/terminal/approval/claude.blood` (moved to `red/providers/claude/terminal.blood`), `red/shared_terminals/mentions.blood`, `red/editor/agent/service.blood`, `red/editor/agent/shared_terminals/`, `tools/check-editor`.
- **`pin-red-0181`:** all recordings in `red/**/fixtures`, `tools/recorder/`, `tools/{compare-keys,compare-terminals,check-sessions}`, `red/assets/bundled`, `red/detach/`, `red/session/{session_ipc,messages}.blood`, `red/editor/recordings/`, and one place each in `red/editor/{selection,terminals/keys}.blood`

**Hands off:** `red/editor/edit`, and everything of Mermaid and Helix.

## To remember

- **`compare-packs` stays as it is:** treating `red-blood` and `red` as the same folder would loosen a comparison, which needs the user's yes.
- **`compare-keys` stops a recording after five seconds.** Seeds 132, 8112 and 8206 only differ because of that.
- **Not tried yet:** whether the programs of language servers and plugins stop when a detached owner is ended with `kill`, the last picture of #637, and a program's last output on a very busy computer (#653).
