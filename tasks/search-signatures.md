model: ada
effort: xhigh
kind: signatures
write: red/search/
check: blood check && blood lint red/search

# Design the workspace search

red's search picker looks for a text or a regex in all files of the workspace, while the user types. The Rust is the crate `rust/red/crates/red-workspace-search`, about 500 lines on top of ripgrep's crates. Declare our port, `red.search`: all types and functions, and the tests that compare us with the recordings. Bodies come in the next jobs.

**What there is**

- `red/search/fixtures`: 26 folders with 125 searches and what Rust red finds. The README explains it.
- How red uses it: `rust/red/src/editor/workspace_search.rs`, `src/plugin/host.rs`, `src/plugin/runtime.rs`.
- Blood's `walk` package, made for a clone of ripgrep. I compared `walk.Walk` with the recordings. With `global_ignore` from `resolve_global_ignore_env`, every ignore rule gave the same files. What's left: `.gitignore` counts outside of a repository too (`GitIgnorePolicy.Always`), red never enters `.bare`, and `Walk` doesn't follow links. `par_walk.blood` has the parts for several threads.
- Blood's `regex` package. `pike_unicode` with `find_first_bytes` finds what Rust's `regex` finds. How fast it is on whole files is open.

**Leave out the index.** Rust red keeps a filter over the files' letter pairs. It never changes what's found, and saves 5 ms in red's source and 40 ms in 7,800 files with 60 MB. Whether we port it is for the user to decide. So nothing for it now, neither `index_ready` nor `Stamp`, but say in the README where it would go.

**What to decide**

- **Threads.** Rust uses up to 8. Results get collected under one lock, with a limit of 500 rows, and the first row is reported right away and only once. A new key press cancels the running search, which has to stop soon, also inside a large file. What owns the threads and the token, so that the editor can start a search and forget it?
- **The first row.** Blood can't store a closure. Decide between a parameter, a channel and a service.
- **Finding lines.** A line at a time is simple, but may be slow. ripgrep looks for a literal in the whole buffer, then for the line around it. `$`, `\s`, `[^a]` and `\r` must still never cross a line, as in the recordings. Find out what `regex` offers, measure, and choose.
- **Large and changing files.** A file may be rewritten while we read it, so don't map it into memory. A line can be longer than the buffer. A zero byte ends the search in that file, and the recordings show which rows before it still count.
- **Encodings.** A byte order mark means UTF-8 or UTF-16. Anything else is bytes, and invalid UTF-8 shows up as `�`, one for each piece that Rust's `from_utf8_lossy` replaces.
- **Patterns.** Smart case follows ripgrep: a capital letter anywhere outside of an escape makes it exact. Our messages for an invalid pattern may differ from Rust's, but the same patterns have to be refused.

**Speed.** At most 20% slower than Rust without its index. For `rust/red` on my Mac with 8 threads that was 16 to 18 ms for a word that's rare or missing and for `fn \w+_line\(`, and 2 to 5 ms for one that's everywhere. The jail is another computer, so compare with ripgrep's crates only if you have them there, and otherwise tell me your numbers. Try out what decides this before you settle on a design. If it can't be reached, say so now.

**One bug to keep.** Rust's `ignore` overlooks an `excludesFile` in `.gitconfig` whose path has a space in it, and uses `~/.config/git/ignore` instead. `walk` gets it right. The recordings have such a case, so do as Rust does, in one small function that's easy to delete.

**What to write**

- Files under 500 lines, with doc comments on everything public and an example at the top of the main file. Bodies call `todo.port("FILE:LINE NAME")`.
- `recordings_tests.blood`: creates the folders, runs every search, and shows how many ran and the first five differences.
- Tests of your own, from `tests/freshness.rs` where it doesn't need the index: a file that's rewritten during the search, the first row reported once and also part of the result, cancelling before and during a search, ignore rules that change between two searches.
- `README.md` with what the next jobs need to know: files, Rust lines, and what's easy to get wrong. Say how you'd split the work.
- The recordings can't be changed. If one seems wrong, say so.

**Reply with** the design decisions, what you rejected, and the numbers that you measured.
