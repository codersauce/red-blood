model: ada
effort: high
kind: translate
write: red/plugin/package/
check: blood check && blood lint red/plugin && tools/limited --gb 4 --seconds 300 -- blood test red/plugin

# Port installing, updating and removing plugin packages

Fill in the remaining bodies in `red/plugin/package/`. The Rust is `rust/red/src/plugin/package.rs`. No improvement belongs to this task, and Husk isn't ported.

This code writes into the user's config folder and approves native code that later runs inside the editor. So the order of the steps is the point of this task:

- Nothing gets published before everything was downloaded, unpacked and checked. A failure at any step leaves the installed version, its record and its approvals as they were, and removes what was staged.
- The digests that the user saw in the review are the ones that get approved. A file that changed since then makes the installation fail.
- Names and paths come from strangers: from an archive, a manifest, a repository. None may lead out of the staging folder, also not through a link that's already there.
- `git` gets its arguments without a shell. A repository or a version that starts with `-` must not be read as an option. Improvement 3 replaces the call in phase 4, so it stays in one private function, like `curl` in `red/system/download.blood`.
- `red.system.publication` has the transaction, `red.system.private_storage` the lock and `red.lsp.grammar` the approvals. Use them, and don't write a second version of any.
- Rust red 0.17.0 and the port use the same folders, records and approvals. Each must be able to update and remove what the other installed.

- `trust.blood` was written before `red.lsp.grammar` had its code. Drop its own copy of the size limit and use that module's.
- `Approving` in `installation.blood` is what a step needs that writes approvals.
- Lua packages need the Lua runtime for `validate_script_package`, which comes in phase 8. Leave `todo.port` there for Lua only. A package without a script returns before that.
- Archives: `tests/archives_tests.blood` holds the answers of Rust's own function. Some may surprise you. `tar.Reader` hides a global header, but Rust refuses it. Rust stops reading at the first empty block, so nobody checks gzip's checksum or what follows. If the `tar` package can't give those answers, read the headers yourself with the same strictness.

The tests are in `red/plugin/package/tests/`. All pass at the end. Don't change them. If one is wrong, stop there and say why.

In your reply, list the steps of an installation in order, with what's on disk after each if the machine stops there.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
