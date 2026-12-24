model: astra
effort: high
kind: translation
write: red/language/language_tools/
write: red/language/package.blood
check: blood check && blood lint red/language && blood test red/language && blood test red/syntax/recordings_tests.blood

# Language tools: installing, choosing, going back and dropping

Red installs language servers and formatters into folders of its own, and remembers per user or per project which one to use. This task is everything that changes something. The Rust is `rust/red/src/language_tools/store.rs` from line 295, `profiles/selection.rs` from line 220, and `use_candidate` in `discovery.rs`. What only looks is done already.

**Fill in every body in `red/language/language_tools/` that still calls `todo.port`.** The signatures hold the design, above all `Prepared`, which is linear: every way out keeps the new folder or deletes it, and gives the lock back.

**The recordings decide.** `sessions_tests.blood` plays sessions with real folders, where `python3` and `rustup` are small scripts. It compares every answer, the saved choices after every change, what the installer was asked, and what's left on the disk at the end. You can't change the tests. If one seems wrong, say so in your reply.

A user's choice of a server is easy to lose and an installed program is easy to swap, so take special care with these:

- The choice is only saved under the lock of `.language-tools.lock`, after reading the file again and checking that nothing has changed since the user looked: `unchanged`, the same old choice, and `valid` files.
- A new folder only becomes part of the user's setup through the saved choice. After any error, and also when the task gets cancelled, the folder is gone.
- Every path from the installer has to stay inside the new folder, also through links.
- Only the reviewed bytes of a candidate count.
- The lock of an artifact is only tried. "Another installation of this artifact is running" is the answer if somebody else has it.
- If rustup has installed something and a later step fails, the message says so ("Rustup already installed …"), and nothing gets saved.

Programs run through `red.system.children.Programs` (see its README), never directly: the installer with its whole group, at most 420 seconds, and its output limited. `red/lsp/rustup.blood` shows how.

Write tests in a new file `red/language/language_tools/changing_tests.blood` for what the recordings can't show:

- Rust's own tests from `language_tools/tests.rs` that change something, by name.
- Two processes or tasks that change the choices at the same time: both changes survive.
- The artifact's lock is taken.
- The installer hangs: with a scripted `Programs`, check the time limit, the group and the arguments. Its output is too long. The program can't start.
- After each error of an installation, no folder and no lock is left, and the old choice still works.

**Rules**

- `red/lsp/` and `red/language/` have the signatures with doc comments, which hold the design. Read improvements 3 and 17 in `IMPROVEMENTS.md` first, then `PORTING.md`. Rust red decides everything else, also the words of messages.
- Don't change signatures that other files use. If one doesn't fit, say so in your reply. Private helpers are up to you.
- Port the Rust's unit tests of what you fill in, by name, into the test file. Leave out those that need code of others, and list them in your reply.
- Files stay under 500 lines, functions at about 60. Don't touch other files.
- In your reply: what differs from the Rust and why, what you couldn't test, and likely bugs in the Rust with file, line and shortest input. Leave bugs as they are.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
