# Where the speed work stands

For a session that starts fresh. Branch `speed`, worktree `/Users/fcoury/code/red-port.audit/.jobs/speed/tree`. `SPEED.md` has the goal, the table and what was tried.

**Files I'm changing:** `tools/time-red`, `tools/time_red/`, `SPEED.md`, `red/speed-board.json`, `pkg/rope/scan.blood`, `red/session/`, `red/session_writer.blood`, `red/editor/turn.blood`, `red/editor/run_loop.blood`, `red/editor/perf_trace.blood`, `red/editor/prompt/saves.blood`, `red/onboarding/preferences/saving.blood`, `red/editor/markdown/`, and on a branch of its own, `speed-registry`, on top of Port plugins' work: `red/plugin/registry`, `red/plugin/runtime`, `red/plugin/lua`, `red/editor/display_layout/lines.blood`.

**Needs Ada's review and Port core's reading**, because it touches crash safety: everything in `red/session` and `red/session_writer.blood`, and the order of the saves while quitting in `red/editor/prompt/saves.blood`. The questions for the review:

- `verify_claim` checks the session's folder with one lookup of its path and compares the file id with the folder it holds open, instead of opening every folder on the way.
- While quitting, the new snapshot isn't read back, because nothing trims the journal after it.
- The last snapshots are checked without building their texts. The SHA-256 is still compared.
- The preferences are saved once while quitting, after the plugins' `before_exit`. If that save fails, or something changes after it, they're saved again.
- Open question: could quitting skip the journal's last sync if nothing was added since the one before? I left it in.

**`speed-memory`, a change of its own on top of `speed`, waits for its first review.** Changed: `red/session/{snapshot_json,json_text,snapshot,store,checked_generation,generation,write_directory,workspace_session}.blood`, `red/session/journal/{record,trim}.blood`, `red/session_writer.blood`, `red/editor/session/{snapshot,frozen_parts}.blood`, `red/system/save/write.blood` and `Buffer.is_as_saved` in `red/text/buffer/reading.blood`. The questions for the review:

- The writer's image has no texts after a snapshot. A buffer that changed has to bring them again, or the snapshot fails with "the text of buffer N is gone". Can a text get lost in another way?
- If the saved text is the same as the current one, the editor leaves it out, and the writer puts it into the JSON twice. Can the two get mixed up, for example after a failed write?
- After writing, the file is compared byte by byte with what the writer holds. The JSON is checked where it is: each big text by itself, and the rest with `""` in their places. Is that as strict as decoding the file?
- `write_pieces` writes several parts one after another. The order of the steps, the checkpoints and the syncs are the same as before.

**Not mine:** the first frame of a Rust file (Port syntax, `red/editor/languages/startup_colors.blood`), and until its next PR `red/plugin/runtime/{timing,host,reload,companions}`, `red/plugin/registry/{events,commands}` and `red/editor/plugins/background.blood` (Port plugins).

**Build it:** `BLOOD_PKG_CACHE=$PWD/third_party/blood-packages blood build red.main --release --lto thin -o FILE`. Without the variable it asks for `blood pkg fetch`. `--symbols` adds the function names that `sample` needs.
