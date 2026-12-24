model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "detached" && blood test red/editor --timeout 120 -k "loop"

# The editor without a terminal

Fill in the bodies of `red/editor/detached/core.blood`, `input.blood` and `frames.blood` from `rust/red/src/editor.rs` 2150 to 2780. This is the editor that keeps running after its terminal has gone, with somebody's unsaved work in it.

- **One loop, not two.** `run_loop.blood` has the order in which a turn handles input, workers, plugins, saving, recovery and a deferred quit. Move what both need into functions that both call, and keep that order for the terminal. No behavior of the normal editor may change, also not when nothing happens: an idle editor uses no processor time.
- **Nothing gets lost.** The recovery journal keeps its claim until the last text is written. A client that leaves, also in the middle of a paste or a clipboard question, never shuts the editor down and never waits. `shutdown` does what the end of `run_interactive` does, in the same order, and joins every worker.
- A paste in pieces is applied once, with its last piece. Its total stays under `MAX_PENDING_PASTE_BYTES`, checked before the piece is added.
- `frames.blood`: only changed rows go out, as text and as runs of one style. Rust red's revisions and generations decide when a full frame is needed. The recorded frames in `red/detach/fixtures/attached.jsonl` show what a delta looks like.
- `tick` runs every 10 ms in Rust red, also when nothing is due. **Improvement 7:** offer the owner the time of the next deadline and a waker, so that it can sleep until then. `red/detach/server.blood` is written and sleeps until that deadline: `core.next_deadline(now)` at the end of `core.blood` is only a placeholder that says "at once". Replace its body, or tell me if the owner has to call it another way.
- **A bug in the Rust, confirmed by reading,** `src/headless/mod.rs:198`: a redraw in the background, then a piece of a paste that isn't the last, then a heartbeat, and the client never gets the changed rows. The background turn updates the cached rows and the revision, the piece of the paste returns that revision without rows, and the owner records it as seen. Keep such changes until a client got them. Write a test for it, and tell me the shortest sequence.
- Pictures were connected in another job, which isn't merged yet. It adds a few lines to `run_loop.blood`, `service_background.blood`, `rendering/frame.blood` and `state/services.blood`. Keep your changes there small, and put new functions into files of their own.

**An earlier try got nearly to the end and was lost with the jail.** What it found:

- The terminal's loop and the detached one can share a turn. Keep the terminal's size check between the replies of the workers and the background work, and leave the timer for the size out of the detached one.
- Rust's fixture for these tests loads the default key bindings. A bare test config here doesn't know `i`, so use the bundled bindings.
- A cold build of a large test can reach your folder's 4 GB of memory. Smaller tests first warm it up.
- The editor borrows its worker hosts. So `shutdown` has to finish the recovery write and close the queues before the owner joins the workers and releases the claim. `red/program_sessions.blood` has the owner's side: read `own_session`, `own_pickers` and `serve_session` there. If `DetachedEditorCore.new` fails, it has to end the editor as `Editor.shutdown` does, or these joins wait forever.

**Commit your work now and then** with `git commit` in your folder, so that a lost connection costs less.

**Tests:** port those of the Rust by name that use `DetachedEditorCore` (`src/headless/mod.rs` from 964, `src/editor.rs`), with the core driven directly, without a socket. Add: leaving during a paste, quitting with unsaved text, a save that's still running when the quit comes, and a shutdown with a changed buffer, after which the journal has its text.

**Rules**

- Follow `PORTING.md`. Rust red decides. If you see a likely bug, name the file, line and shortest input in your reply.
- Two other sessions work in `red/editor` too. Don't reorder or rename anything that you don't need to move.
- **Never change a recording, a skip list or a comparison.**
- Tests use a temporary folder, never `~/.config/red`, and never the real clipboard.
- Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, which functions you moved out of the loop and in which order they run, and anything that you could not express or test.
