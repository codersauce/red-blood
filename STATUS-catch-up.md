# The fifth port session: catching up with red

Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-26. What each change of red means for the port is in `CATCHUP.md`. Older notes are in this file's history.

**The pin is in `main`** (62c2b3f3, PR 34): red 881ac1915 and vimlet 0.2.2, with all recordings. Nothing of mine waits for a merge.

## Now: Flare (W34)

On the branch `flare`. It comes after the beta and stays off until its last step: `Guide.available` in `red/editor/guide/state.blood` is false, so Alt-g does nothing. The plan has Port core's yes.

| Step | State |
|---|---|
| 1. Recordings | The parts are done. The whole sessions wait for their turn in `big`: 153 scenes, 40 random sessions, and one for each of 66 commands. |
| 2. Foundation | done |
| 3. The six parts without the editor | Done and reviewed by GPT-Ada, all but the voice. That's a job for Ada, after `main` with PR 35 is merged into `flare`. |
| 4. The editor's side | Written, `check` and `lint` are clean. **No editor test has run on it yet.** The replay understands Flare's sessions (`red/editor/flare_recordings/`). |
| 5. Switching it on | Alt-g, the palette's entry, `flare_model`, `guide_greeted`, and the three Copilot sessions leave `later.tsv` |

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

- **Mine alone:** `red/editor/guide/`, `red/editor/flare_recordings/`, `red/guide/`, `red/ui/guide/`, `tools/recorder/{record-flare,flare.rs}`
- **In `red/editor/`:** `package.blood`, `construct.blood`, `state/editor.blood`, `events/{runtime,process}.blood`, `plugins/background.blood`, `service_background.blood`, `session/quit.blood`, `rendering/{motion,cursor,frame}.blood`, `markdown/images/frame.blood`, `markdown/links/follow.blood`, `actions/dispatch.blood`, `explore_ui/{worker,definitions}.blood`, `save/format.blood`, `recordings/{read,play,servers,suite,choose}.blood`, `plugin_recordings/player.blood`
- **Elsewhere:** `red/ui/confirmation/{dialog,layout}.blood` (Port agents knows), `red/onboarding/preferences/{store,saving,types}.blood`, `red/plugin/panel/{manager,placement}.blood`, `red/syntax/live.blood`, `red/syntax/explore/index/defining.blood`

**Playing recordings quickly:** `blood build red.editor.recordings.play --dev -o FILE` takes 15 seconds, and `FILE [--plugins] --file NAME --all` then plays a file in a few seconds.

## Decided on the way

- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.
