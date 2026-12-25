# The fifth port session: catching up with red

On the branch `catch-up` in `~/code/red-port.catch-up`. Port core owns `STATUS.md`, `main` and all merges. Last updated 2026-12-25. What each change of red means for the port is in `CATCHUP.md`, and what's done has its evidence there. Older notes are in this file's history.

**Ready to merge into `next-pin`:** `overwrite-lock` (W30, f019ea95), written and reviewed. `insert-keys` (W32, 97642c8a) is too, but still waits for the comparison of the whole suite. On `catch-up` there's nothing new but notes.

**Needs a review by someone else:** the line endings N26, N28 and N29 (c234e78f), with GPT-Ada now (`catchup-line-endings-review`). W28's last step (6287ebdc) no longer does: N33 replaced it, and Port core has approved that. N30 and W31 are approved, too.

## What runs on the second Mac

1. `tools/next-recorder/compare sessions` on `trial-pin-2`: the port with everything for the new pin, against red 119a2d73e. That branch, `trial-pin` before it and the folder `tools/next-recorder` are for trying things and get deleted afterwards. The first run, on `trial-pin`, finished, but another run emptied `.jobs` before I could look at the differences. Since 4c06ef1b, Git ignores that folder.
2. The editor's tests, those of `red/ui`, `red/config`, `red/onboarding`, `red/editing` and `vimlet`, and all recordings, on `next-pin` 966b1563. They're done on `insert-keys`. The difference is what W32 changes.

## Next

- **For the agents' recordings, asked for by Port agents:** prompts with 0 to 3 pictures (small PNG and JPEG, a name with a space and an accent, a missing file, a text file named `.png`, a folder), Claude's Read tool on pictures with a good, a failed and no result, Codex's `imageView` and `imageGeneration` in all their forms, restored conversations with pictures, and the functions of `src/agent_images.rs` as a recording of their own. Paths need a fixed name.
- **To record again with the pin:** `red/lsp/fixtures/sessions.jsonl` (W38) and the walks of `red/editor/agent/lsp/replay_tests.blood`. What changes because Escape cancels a count (W41) gets a commit of its own.

- **`next-recorder`** (e83b7f26) has the recorder for the new pin, changed directly in `tools/recorder`, without the option `terminal`. It compiles with red 119a2d73e (`tools/recorder/check-red`), but it hasn't recorded anything yet. When the user names the commit, it only has to follow the rest of the way. **To check:** after an arrow key, red may leave a snippet's places open. Our patch closes them, as before.
- **W32** is on `insert-keys`, from `next-pin`. It also repairs a mistake that the port had before: after `$c`, some text and Enter in a block, the other rows got their text in the wrong place.
- **With the new recorder:** N26 to N29, N33, W31 and W32, and the scenes of `record-dialogs` (4c85c8e3). In them, `drawn_block_target` in `file_vim/targets.blood` cuts a block by characters, and red's N2 may have changed that.
- **After the pin:** Flare (W34), see "The finish line" in `PLAN.md`. Port core has read that it uses only two small functions of the terminals. To check when I write the signatures.

**The full comparison so far,** nine sessions that differed before W28 and N22: `CATCHUP.md`, "Done".

## Open points

- **Copilot's grey text over several rows** at the end of a file: Rust red counts those rows when it scrolls. Nobody has checked whether the port does. That's older than W28.
- **Speed:** in a wrapped file, the port looks through the window's rows more often per key when the cursor isn't on the top line. Port speed measures it.
- **Windows files:** eight sessions ran into the player's five seconds and weren't repeated. Edits by agents aren't covered.
- **On Linux,** `:e!` after `red /dev/stdin < notes.txt` could read the file again.
- **For the release:** a recovery folder that stays for good counts towards the 20 that one start may delete, so 20 of those would block the rest (W23).
- **Known, and listed in `PLAN.md`:** `gv` after changing a word (80569, 30522, 50367), and the indentation that goes away after `o` and Down (81003, 61280).
- **Colors in Markdown,** answered by Port syntax: 20621, 20822 and 70776 are repaired (c6fc83cb on `phase-10-markdown-colors`). 50278, 51076, 80284 and 80559 stay, because Rust red's colors there depend on earlier edits or draws. 40061 stays too, one blank cell in a window that's too narrow (`PLAN.md`). **Still open for it:** 9020 (YAML, after `.`), 9056 and 9116 (`main.rs`, in Visual mode after an edit). The seeds are those of `random_run(seed, 40, base, edits, True)` in `tools/compare-keys`, with the settings above.

## Files I'm changing

Before each area I read the same list in the other status files.

- `CATCHUP.md`, `STATUS-catch-up.md`, and `tools/recorder/` on `next-recorder`
- **Changed on `catch-up` since Port core's last merge (80278d15):** `red/editing/window/arrange.blood`, `red/editor/geometry/bounds.blood`, `red/editor/events/finish.blood`, `red/editor/scroll/wrapped_tests.blood`, `red/editor/actions/split_place_tests.blood` (new)
- **For W30, on `overwrite-lock`:** `red/editor/file_watch/`, `red/editor/save/write.blood`, `red/text/buffer/disk.blood`, `red/ui/confirmation/dialog.blood`, `red/editor/input/key_actions.blood`, `red/editor/actions/{files,dispatch}.blood` and `red/editor/state/documents.blood`
- **For W32, on `insert-keys`:** `red/editor/file_vim.blood` and `file_vim/`, `edit/`, `multi_cursor/`, `input/`, `actions/{edits,lines,dispatch}.blood`, `events/runtime.blood`, `mouse/operators.blood`, `snippet/session.blood`, `state/input.blood` and `insert_keys/` (new), all in `red/editor/`. Also `red/ui/completion/`, `red/onboarding/practice.blood`, `red/editing/keyboard.blood`, `default_config.toml` and `red/assets/files.c`.

**Playing recordings quickly:** `blood build red.editor.recordings.play --dev -o FILE` takes 15 seconds, and `FILE [--plugins] --file NAME --all` then plays a file in a few seconds. `blood run` compiles each time and needs up to 9 GB for that, so `tools/limited --gb 8` can stop it before a session starts.

## Before the merge

- **The pin changes together with N1.** The branch `next-recorder` holds everything that changes in `tools/recorder`, and the `next` folders under `fixtures` hold the newer answers. At the change, that branch gets merged, and the files in `next` replace the older ones. `changes_tests.blood` then needs no replacement for `copy_on_select`, if W16 is in.
- **Until then, one test fails here on purpose:** "random sequences agree with the Rust recordings", only for `random 44`. vimlet 0.2.2 gives the port's answer there.
- **Replayed on 2026-12-24, after merging `main`:** `multi_cursor` and `markdown` pass completely. `lib` only fails for Helix mode, Mermaid and inline comments. In `structure` and `editing`, two recordings each expect the older red's cursor after a paste (`paste_over_a_block`, `samples_yaml_yaml`, `rust_paste_rebases_existing_clipboard_indentation`, `rust_whole_file_paste_dedents_code…`). Recorded with the newer red, 81 of the 86 in `structure` pass, both of these among them. The other five wait for W8.
- **W8 is done,** in `red/editor/file_vim/apply.blood`: when red indents pasted lines again, the cursor moves with its letter.
- **The shared recordings that fail here until then** (played on 2026-12-25): 33 with the cursor after a paste (N1, W8), 8 with a line ending in a `\r\n` file (7 in `copilot`, 1 in `server_edits`), 3 that type `"` (`hints_7`, `hints_random_1`, `registers_in_order`), and the ones of `lib` above. `CATCHUP.md`, "Done", says what the newer red answers.
- **Tests that fail here until then:** the ones that play these files, such as "what random keys once found, and commands about registers and undo".

## Decided on the way

- **vimlet 0.2.2 comes from my own clone of the public repository.** `~/code/vimlet` ends before that version, and I didn't want to change the user's folder. The clone holds the tag `v0.2.2`, the version in the newer red's `Cargo.lock`. It's in my `.rust`.
- **The newer red has a whole project root of its own**, `.rust/next/port`, a copy of this project with `next.patch` applied (6dd12f0a). Every recorder works there as usual, and none can overwrite the shared recordings.
- **`vimlet-lines.patch` is no longer needed, and `red-lines.patch` is a lot shorter.** I first thought that the newer red has all of improvement 32. The recordings showed that it still drops a lone `\r` at the end of a file.
- **New answers go into a `next` folder next to the shared ones**, as whole files. A test that asks for changed behavior reads that file, so it still checks every row.

- **One writer for `preferences.json`** (`audit-core-4`). Ada found nine ways to lose a change. Instead of repairing each, I took over red's own way from 5f3015d7f, and only the saver's thread writes.

## For the user

- **`YankCurrentLine` copies like `yy` in the port,** so it also fills register `0`. Rust red only fills the unnamed one. That follows from improvement 9, and no default key uses the action. My recommendation: keep it.
