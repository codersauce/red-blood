model: ada
effort: high
kind: translate
write: red/lsp/grammar.blood
write: red/lsp/grammar_tests.blood
check: blood check && blood lint red/lsp && blood test red/lsp

# Port the approval of native grammars

Fill in the bodies of `red/lsp/grammar.blood`. The Rust is `rust/red/src/grammar.rs`. A grammar is native code that runs inside the editor, so red loads one only if the user approved exactly these bytes. No improvement belongs to this task.

- The approved bytes are the loaded bytes. The file is read once, its digest compared, and a copy with a name made from the digest is loaded, never the original. Replacing the file or a link at any moment must not change what gets loaded. Say for each step what an attacker who can write to the plugin's folder, but not to red's config folder, could still do.
- `red.system.private_storage` and `red.system.publication` have the lock, the atomic write and the checks of owner and permissions. Use them where they do what the Rust does. If they are stricter or looser, say where.
- Rust red 0.17.0 and the port share `trusted-grammars.json` and the cache. Each has to read what the other wrote, with the same keys, digests, file names and permissions.
- Two processes can approve at the same time. Afterwards both approvals are there.

**Tests.** Translate all 7 tests of `grammar.rs`, with a sentence as name and the same inputs and expected values. Add tests for a link that gets replaced between the check and the load, a cached copy with wrong bytes, a damaged approval file, unknown fields, and two stores that write at once.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
