# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-26. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history.

**The pin is in `main`** (62c2b3f3, PR 34): red 881ac1915 and vimlet 0.2.2, with all recordings. 

**`macro-quit` is in `main`** (PR 38). A macro and `.` could end the port after a plugin's command or a suspend.

## Now: Flare (W34)

On the branch `flare`. It comes after the beta. Since 7b2d0aa3 it's switched off in a normal build (`red/config/later.blood`), and only recordings and tests switch it on. `main` and `macro-quit` are merged in. The plan has Port core's yes.

| Step | State |
|---|---|
| 1. Recordings | 192 sessions in `flare.jsonl` and 64 in `flare_commands.jsonl` |
| 2. Foundation | done |
| 3. The six parts without the editor | Done. GPT-Ada wrote the program behind Flare, and I reviewed it. |
| 4. The editor's side | 246 of the 256 sessions pass. Ada reviewed it in two parts, and its findings are repaired in dd2677f3, except those below. |
| 5. Switching it on | Ready, but off: Alt-g, the palette's entry, `flare_model`, `guide_greeted`. The three Copilot sessions that waited for it pass and left `later.tsv`. |
| 6. Trying it | The real editor with a stand-in for Claude Code works. The real models wait for the user. |

**Before its PR:** the steps under "Next". At a9eae4f3, 385 tests and eight terminal checks passed on m3pro, and the one test that failed passes since 194bfdde. Port plugins has read everything up to 194bfdde. `main` with PR 39 is merged in (d0bc86c7).

**The ten sessions that differ:** nine show 120 commands in the palette instead of 122, until the terminals are in. In `lsp_code_action`, without a language server, Rust red draws a "loading" list in the middle of the action, so Flare's window jumps to the top and stays there. In the port it stays at the bottom. `red/editor/flare_recordings/recordings_tests.blood` counts on rows for these ten in `later.tsv`, which need the user's yes, so it isn't committed yet.

**For the merge with `terminals`:** the lists of missing commands and settings get empty, `palette.jsonl` is recorded again, and the 15 `terminals` rows leave `later.tsv`. Whoever is second does it.

**From Ada's reviews, still open:** an external formatter that Flare starts holds up the editor for up to 30 seconds, as in Rust red, although nothing should wait (improvement 3). And before every step Flare copies the text of all open files, which Rust red shares. After a step it doesn't any more.

**To check with the recordings:** an arrow at a menu's row looks at the last painted frame, so a menu that opens in the same step isn't there yet.

**Decided for the tests:** instead of porting red's own Flare tests by hand, I recorded what they do as sessions. That compares every screen with Rust red, and not only what the test asks for. Not covered that way: tests with a terminal (W26) and with Helix keys.

## Open points

- **Copilot's grey text over several rows** at the end of a file: Rust red counts those rows when it scrolls. Nobody has checked whether the port does. That's older than W28.
- **Speed:** in a wrapped file, the port looks through the window's rows more often per key when the cursor isn't on the top line. Port speed measures it.
- **Windows files:** eight sessions ran into the player's five seconds and weren't repeated. Edits by agents aren't covered.
- **On Linux,** `:e!` after `red /dev/stdin < notes.txt` could read the file again.
- **For the release:** a recovery folder that stays for good counts towards the 20 that one start may delete, so 20 of those would block the rest (W23).
- **Known, and listed in `PLAN.md`:** `gv` after changing a word (80569, 30522, 50367), and the indentation that goes away after `o` and Down (81003, 61280).
- **Colors in Markdown,** answered by Port syntax: 20621, 20822 and 70776 are repaired (c6fc83cb on `phase-10-markdown-colors`). 50278, 51076, 80284 and 80559 stay, because Rust red's colors there depend on earlier edits or draws. 40061 stays too, one blank cell in a window that's too narrow (`PLAN.md`). **Still open for it:** 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit). The seeds are those of `random_run(seed, 40, base, edits, True)` in `tools/compare-keys`, with the settings above.

## Files I'm changing

On `flare`, none of it for `main` before the beta:

- **Also there:** `red/config/later.blood`, `red/assets/files.c`, `red/editor/actions/pickers.blood`, `red/editor/plugins/{waiting,lifecycle}.blood`, `tools/recorder/{editor_plugins,replay}.rs`
- **Mine alone:** `red/editor/guide/`, `red/editor/flare_recordings/`, `red/guide/`, `red/ui/guide/`, `tools/recorder/{record-flare,flare.rs}`
- **In `red/editor/`:** `package.blood`, `construct.blood`, `state/editor.blood`, `events/{runtime,process}.blood`, `plugins/background.blood`, `service_background.blood`, `session/quit.blood`, `rendering/{motion,cursor,frame}.blood`, `markdown/images/frame.blood`, `markdown/links/follow.blood`, `actions/dispatch.blood`, `explore_ui/{worker,definitions}.blood`, `save/format.blood`, `recordings/{read,play,servers,suite,choose}.blood`, `plugin_recordings/player.blood`
- **Elsewhere:** `red/ui/confirmation/{dialog,layout}.blood` (Port agents knows), `red/onboarding/preferences/{store,saving,types}.blood`, `red/plugin/panel/{manager,placement}.blood`, `red/syntax/live.blood`, `red/syntax/explore/index/defining.blood`

**Playing recordings quickly:** `blood build red.editor.recordings.play --dev -o FILE` takes 15 seconds, and `FILE [--plugins] --file NAME --all` then plays a file in a few seconds.

## Decided on the way

- **Flare doesn't repeat Rust red's endless search** (dd2677f3). A command that ended without looking at what the search found drops the result. Rust red hangs there (`BUGS.md`), so there's no recording of it. `red/editor/detached/guide_tests.blood` checks it.
- **Scenes left out of Flare's recordings:** joining lines in Visual mode, which ends Rust red, and the two commands that name Husk and Mermaid.
- **Flare's program isn't a linear value.** It lives in the editor's loop beside the agent's programs, and `end_agents` stops it.
- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **Trying Flare with the real Claude Code and Codex** needs your yes, because it uses your accounts.
- **Rows in `later.tsv`** for the ten sessions of Flare that differ. Nine of them go away with the terminals. The tenth is `lsp_code_action`, where I'd keep the port's way: Flare's window stays at the bottom.

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.

## Second Mac

Port core cleaned up there on 2026-12-26. The first run builds everything anew, and `tools/recorder/on-main` makes its copy again when it's needed.

## Rows for `later.tsv`

They wait for the user's answer in my tab. When the terminals (PR 40) are merged into `flare`, the nine rows for the palette's number of commands shouldn't be needed, and the 15 older `terminals` rows and `a_dialog_over_a_terminal` should pass. The recordings have to show it. Then only `lsp_code_action` is left. The user's yes to it has reached Port core, which adds the row itself if it's still missing by then.

## Next

1. Merge `main` with PR 40 into `flare`. A trial with 2b0639d6 had conflicts in ten files, mostly additions on both sides.
2. Record the palette again (`RED_ONLY=palette tools/recorder/record-parts`), after `tools/recorder/setup`.
3. All of Flare's groups on m3pro (`.jobs/flare-groups.sh`), then the commit and `.jobs/flare-pr.md` to Port core.
4. The real models, only after the user's yes in my tab. Port core has the plan and agrees with it.
