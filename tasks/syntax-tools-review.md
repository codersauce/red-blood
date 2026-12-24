model: ada
effort: high
kind: review

# Review the language tools: finding, choosing and installing

The Rust is `src/language_tools/` (`mod.rs`, `discovery.rs`, `store.rs`, `recipe.rs`, `profiles.rs`, `profiles/`) and `src/rustup.rs`. The Blood is `red/language/language_tools/` and the parts of `red/language/language.blood` that hold its records. Two workers of another model wrote it. Find where it behaves differently from the Rust, and where it can lose a user's choice, leave a half-installed tool selected, or run a file that nobody reviewed.

The recordings in `red/language/fixtures/tool_*` play the public functions with made-up folders and a stand-in installer. So look hardest at what they can't show:

- **Two at once:** two reds that change `language-tools.json` or install the same tool. Which lock is held when, and in which order are they taken? Compare `modify_store`, `prepare` and `finish_prepared` with Rust's `modify`, `prepare` and `Drop`.
- **Between review and installation:** every check that Rust repeats after the user agreed (`unchanged`, the choice, the profile's binding, hashes of the files), and whether the port checks the same bytes that it publishes.
- **A failure in the middle:** the download, one requirement of a profile, writing the file, or a cancelled worker. What stays on disk, and what does the user read? A folder that's published must never be removed.
- **Paths:** links that leave the installation, names that aren't UTF-8, and the private folder's permissions.
- **The installer's answer:** missing, extra or wrong fields, too much output, a timeout, and a program that keeps its output open. The port uses `red.system.children.run_captured` (improvement 3), and there a program also ends with its children.
- **Order:** JSON in `language-tools.json`, notices and reviews have to come in Rust's order.

One known difference is fine: a broken `language-tools.json` may give the place of the mistake in Blood's words. `BUGS.md` lists what Rust red itself gets wrong here, and the port copies that on purpose.

Prove a finding with a small test in the style of `changing_tests.blood` if you can. Reply with the findings, the worst first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
