**I’d block the merge.** A successful save can omit a plugin value, a failed write can produce a success reply, and a detached editor can go to sleep before its final flush.

Blood paths below are relative to `red/`. For the supplied newer `src/preferences.rs`, line numbers start at the named function’s declaration. Other Rust references use the checkout’s line numbers. The failure sequences below come from tracing the code, not from live reproductions.

## Findings, most serious first

1. **Deleting and re-adding a value can permanently lose it.** Start with a valid file without `k`. In one turn, set `k=1`, delete it, then set `k=1` again. Deletion inserts `1` into the saved base. The merge now sees equal values and omits `k`. Publication succeeds, so later saves also omit it. The same sequence works during an unrelated save, whether it succeeds or fails, because deletion modifies both possible bases. Keep explicit sets and deletions separate from the acknowledged snapshot. A later set must cancel the deletion and remain pending until published.  
   Blood `onboarding/preferences/storage.blood:46–65,80–94`, `saving.blood:42–47,108–115`. Rust `set_plugin_storage:16–18`, `remove_plugin_storage:7–18`, `merge_map:6–15`.

2. **A repeated request can report success after the write it depends on failed.** Submit a set, repeat it while the first job runs, then fail that job. The first request gets the error. The repeat gets success because `preferences_ended` ignores `behind` when draining remaining reasons. For Lua, that success can immediately dismiss the failure notice. Retrying a failed delete also returns success without writing because the key is already absent locally. Attach dependent requests to the outstanding result or schedule a retry. Only acknowledge a no-op when no unpublished change is needed.  
   Blood `editor/prompt/saves.blood:79–87,103–107`, `editor/plugins/programs.blood:49–53`, `onboarding/preferences/storage.blood:46–50,60`. Rust `set_plugin_storage:8–18`, `remove_plugin_storage:9–18`, `src/editor.rs:24865–24876`.

3. **A detached editor can wait indefinitely before shutdown.** If a background tick completes a deferred quit after the client disconnects, the owner has already checked `stopped`. It then suppresses the stopped core’s immediate deadline and can sleep with only the listener open. Without another wake, the owner never reaches the final save. Recheck `stopped` immediately after `tick`, before sleeping.  
   Blood `detach/server.blood:44–46,86–92,159–172`, `editor/detached/turn.blood:55`, `core.blood:172–174`. Rust `src/headless/mod.rs:74–79` checks immediately after the tick.

4. **The last save can be skipped, or fail without a final diagnostic.** A repeated set changes the merge base without requesting a write. Close the terminal, or quit with `q` already the newest history entry, and the final flush can do nothing. Another window’s value remains. A missing or damaged file likewise stays unrepaired on a clean exit. Separately, a retry submitted directly by `take_last_job` has no waiting reason. Its error is consumed before `Saver.finish` can log it. Track deferred changes through shutdown, perform the final locked flush, and report its result independently of earlier callers.  
   Blood `editor/run_loop.blood:319–324`, `editor/prompt/saves.blood:57–62,79–87,155–161`, `onboarding/preferences/saving.blood:23–38`, `preferences_writer.blood:85–92`. Rust `src/editor.rs:9671–9673`, `flush_plugin_storage:5–11`, `save:15–32`.

5. **Shutdown drops replies to still-running plugins.** The final wait puts answers in `preferences.answers`, then deactivates the programs without sending them. A plugin can lose confirmation even when its data reached disk. Drain the answers before deactivation. The existing generation and serial checks correctly prevent delivery to a restarted plugin.  
   Blood `editor/turn.blood:47–51`, `editor/prompt/saves.blood:97–101`, `editor/plugins/programs.blood:22,56–63`, `plugin/registry/rpc_events.blood:41–48`. Rust `src/editor.rs:3196–3213,24865–24876,9679–9682`.

6. **An unchanged exit-hook value can overwrite another window’s newer value.** The shutdown batch uses the ordinary setter, which removes an equal value from the base. If another exit-hook key also changes, the resulting save writes both, including the stale value. Give batch updates Rust’s ordinary base comparison. Reserve the repeated-set exception for explicit individual calls.  
   Blood `editor/plugins/settings.blood:121–127`, `onboarding/preferences/storage.blood:46–53`. Rust `flush_plugin_storage:5–11`, `merge_map:6–10`.

7. **Failed picker writes lose the pending value.** Reads correctly see the newest queued filter, but the last completion evicts it even on failure. Reopening the picker reverts to the old file, and quitting cannot retry. Keep the newest failed value pending and associate its result with the slot. Rust also logs and drops a failed slot write.  
   Blood `editor/prompt/saves.blood:72–77`, `onboarding/preferences/files.blood:81–85,96–108`. Rust `src/preferences.rs:72–84,102–105`.

## Earlier findings and remaining limits

- **Fixed** — #2 syncs the staged file, #4 uses one ordered writer, and #5 retries validation conflicts from a fresh read. A directory-sync error after publication correctly avoids replay, though `preferences_writer.blood:72–76` discards the durability warning.
- **Partly fixed** — #1, #3, #6, #7 and #9 have the exceptions above. Panel resets preserve unseen panels. Ordinary history saves include pending plugin changes. Session snapshots check vacancy against the file, but legacy session imports bypass that protection at `editor/plugins/session_data.blood:47–51` (Rust `src/editor.rs:27543–27546`).
- **#8 remains best-effort without locks.** Both windows can validate the same file before either renames it. Blood also silently proceeds on non-contention lock errors, including interruption. Retry interruptions and log fallback as Rust does. Busy-lock retries are bounded, but filesystem calls, the reply wait and worker join have no overall deadline. Blood `system/save/settings.blood:49–68,155–169`, `write.blood:200–217`, `saver.blood:207–214`. Rust `save:10–14`, `src/private_storage.rs:39–44`.
- **Idle delivery works on the normal path.** The worker queues the result before waking either loop, with no preferences polling timer. A failed submission queues an error without waking the loop. Nonblocking `take_ended` also treats a closed reply channel like an empty one. Wake on submission failure and distinguish closure from an empty queue. Blood `preferences_writer.blood:20–26,43–48`, `system/save/saver.blood:128–133,191–195`. Rust handles the result synchronously at `src/editor.rs:24865–24876`.

## Tests and verification

**Yes, the replacement tests prove less.** This checkout has no `main` ref, so I compared against `9cafb11`, the commit named in the earlier review.

- Old `storage_tests.blood:170–184` failed a write, deleted an unknown key, and verified that the pending write reached disk without erasing the other window’s key. New `:111–135` omits the failure and adds a panel reset that independently triggers a write. This hides finding 2.
- Old `:7–29,32–72` checked an empty exit flush and same-value retries after single, batch and recovery failures. New `:15–59` adds other edits. `editor/prompt/saves_tests.blood:41–63` simulates results without reloading the file. Restore those sequences through the real writer and shutdown path. Rust `src/preferences.rs:1182–1307`.

**54 tests passed** across storage, files and the saver. Targeted check and lint passed. The editor save tests exceeded the 4 GB limit, including a single-test attempt. I changed no files.