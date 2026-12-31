# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-31. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history: Flare, the terminals, the branches of the packages 10 to 18.

**In `main`:** the pin on red 881ac1915, and everything of mine up to the eighteenth package (9152f89e, PR 59).

**Ready to merge:** nothing.

## Now, in this order

The user said yes to questions 9 to 14 in `QUESTIONS.md`.

1. **The complete round on the nineteenth package,** 79dac629. It runs on the second Mac in both lanes and comes before everything else there.
   - **Through so far:** the editor's 1,777 tests, the owner's 54, the 29 startup tests, the recordings, crash-red with `--big`, check-recovery, `check-editor`, `check-unsaved`, and the sessions with the first older packages.
   - **One failure,** the expected one: "a step of an agent, seen from two windows" (question 12, 03cc77e0 on `nineteenth-bundle`).
   - **At the very end,** `crash-red --start` runs alone.
2. **Claude Code's rules for Bash** (question 9), a package of its own: `claude-rules-hold` f7e5bfe6, from 79dac629. The code is complete and builds. Notes in `CATCHUP.md` there.
   - **Waits for the user:** the 320 conversations in `claude_sessions.jsonl` need red's new request. Five tests in `red/providers` fail until then. The other 157 pass.
   - **Missing:** the rest of the editor's tests, the finished program with the new check `rules_of_claude`, and the list for the readers (Port core and Port agents). No model outside of Claude has read this part.
3. **The 12 open seeds** of the comparison with Rust red: 8402, 8253, 8369, 8480, 8491, 8232, 8306, 8454, 8323, 8342, 8396, 8457.
4. **The pin to red 0.18.1** (questions 10 and 11): `pin-red-0181` 608780e6, with the plan in its `CATCHUP.md`, "The pin to 0.18.1: what it takes". It waits until Port core has joined `main` and the nineteenth package. No branch gets the new `main` before that.
5. **The complete round on Linux arm64 with Flare,** after the pin.

## Files I'm changing

- **`claude-rules-hold`:** `red/providers/claude/`, `red/providers/shared/{agent_files,commands,tools}.blood` with their tests, `red/providers/{starts,fixtures}_tests.blood`, `red/providers/codex/conversations_tests.blood`, `red/terminal/approval/claude.blood` (moved to `red/providers/claude/terminal.blood`), `red/shared_terminals/mentions.blood`, `red/editor/agent/service.blood`, `red/editor/agent/shared_terminals/`, `tools/check-editor`.
- **`pin-red-0181`:** `tools/recorder/{setup,save-patch,copy-terminals,record-terminals,shared_terminals.rs,red-rules.patch,red-removed.patch}` and two files in `red_parts/`.

**Hands off:** `red/editor/edit`, and everything of Mermaid and Helix.

## To remember

- **`compare-packs` stays as it is:** treating `red-blood` and `red` as the same folder would loosen a comparison, which needs the user's yes.
- **`compare-keys` stops a recording after five seconds.** Seeds 132, 8112 and 8206 only differ because of that.
- **Not tried yet:** whether the programs of language servers and plugins stop when a detached owner is ended with `kill`, the last picture of #637, and a program's last output on a very busy computer (#653).
