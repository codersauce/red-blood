model: ada
effort: high
kind: translate
write: red/ui/file_picker/
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The file picker and its workers

Fill in the bodies in `red/ui/file_picker/`: `model`, `index`, `search` and `workers`. The Rust is `rust/red/src/ui/file_picker.rs` with `file_picker/index.rs` and `search.rs`. It lists the project's files in the background, ranks them while the user types, and caches the lists. `red.system.workspace_paths.stream_workspace_files` does the walk. Improvements **12** and **13** apply as the comments say, and nothing else from `IMPROVEMENTS.md`.

No recording covers this, so be careful with:

- **The editor's loop never waits.** Attaching, detaching, invalidating and taking results only hold the lock for as long as it takes to move a value. Walks, scoring, dropping large lists and joining happen on the driver.
- **Nothing outlives its picker.** Closing one cancels its scan and search. Closing the editor with a walk still running has to end quickly, also in a folder with a million files.
- **Old answers never reach a newer query or another picker.** Generations and session IDs decide that.
- **No busy loops and no lost wakeups.** Say in your reply why a result that arrives while the editor goes to sleep still wakes it.
- **The final order is the one Rust red ends up with,** whatever order the batches arrive in.

Write tests with real folders and with controlled batches: closing during a scan, a query that changes during scoring, a refresh with the old list still shown, a scan that fails, two pickers after each other with the same root, saving a new file and a `.gitignore`, and shutdown during a walk.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs fill in the files next to yours at the same time and call them. If one can't work, change as little as possible and say so in your reply.
- Functions of other files may still call `todo.port`. A test of yours can't go through them yet. The dialog that the file picker wraps, `Picker`, gets its bodies from other jobs at the same time, so test the index, the search and the workers on their own, and list which tests of `FilePicker` still wait.
- Port the unit tests of the Rust file by name if they only need your files, into a `_tests.blood` file next to the code. List the others by name in your reply, with the file they wait for. Never skip one silently or loosen it.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
