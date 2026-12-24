model: astra
effort: high
kind: fix
write: red/syntax/explore/
check: blood check && blood lint red/syntax && tools/limited --gb 4 --seconds 300 -- blood test red/syntax -k red.syntax.explore

# Read the same files as Rust red when exploring a folder

A review compared `red/syntax/explore/` with `rust/red/src/explore/` and found differences. Fix them. No improvement belongs to this task.

1. **Ignore files.** `red/syntax/recorded/walks_tests.blood` builds 25 folder trees and compares the files that get read with Rust red's answers in `red/syntax/fixtures/walks.jsonl`. 20 of its 75 comparisons fail now, and all pass at the end. Rust uses the `ignore` crate with its standard filters (`index.rs:372`). The rules behind the cases: a `.gitignore`, `info/exclude` and the global excludes only count inside a repository. A folder with `.jj` is a repository too, and starts a new one. A relative `gitdir:` counts from the folder that red runs in, not from the file, and a `.git` file without a `commondir` gives no `info/exclude`. An ignore file has no size limit. A line that isn't UTF-8 ends the reading of that file. If the start is a link to a file, that file gets read, but a link inside the tree doesn't. Derive the rest from the recordings.
2. **Git's answers have no limit** (`index/files.blood`, `git`). Today an answer over the limit counts as no changes, so a review says "0 changed". Use a limit high enough that only a runaway program reaches it, and report an error the reader sees when it's reached, instead of an empty review.
3. **Folders whose names aren't UTF-8.** Rust lists them and gives them to `git -C`. The port gives up at once (`index/files.blood`, `workspace_files`, `visit_directory`, `git`). List them if Blood 0.0.20 offers a way with raw bytes. If it doesn't, leave it and say so in your reply.
4. **A reference on a very long line** copies the whole line for a snippet of 42 characters (`analyze/types.blood:184`, `views.blood:150,162`). Rust doesn't. Copy only the snippet.
5. `index/files.blood` mixes the questions to Git with the walk through the folder. Move the Git part to `index/review.blood`. Remove the unused `span_is_empty` in `analyze/types.blood`.

Add small tests for 2 and 4.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
