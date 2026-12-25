model: ada
effort: high
kind: review

# Review the screens of the package manager and of the language tools

`red/editor/{plugin_manager,package_actions,pack_tools}/` port `rust/red/src/editor/package_actions.rs`, `rust/red/src/editor/pack_tools.rs`, `pack_tools/{setup,profiles}.rs`, and from `rust/red/src/editor.rs` the lines 284 to 286, 335 to 790, 9813 and the places that call `poll_pack_work`. A few lines connect them: `red/editor/plugins/{work,commands,background,notices}.blood`, `red/editor/actions/dispatch.blood` and `red/editor/prompt/ex_commands.blood`. `git diff main -- red` shows all of it. The package manager below them, in `red/plugin/package/` and `red/language/language_tools/`, was reviewed before.

Rust starts tasks that hold the plugin runtime, and polls their channels. Here the workers of plugins do that work (`package_actions/work.blood`, `tasks.blood`), and the editor collects the results in its turns.

Two differences are known, please don't report them:

- `reload_package_languages` always fails, because another session writes the reload of languages.
- The hint about a missing server isn't there yet (`dismiss_server_setup` is empty).

These screens install programs, change them and approve native code. A mistake can run something that the user didn't agree to, or lose their choice. Look hardest at:

- **What the user agreed to is what happens.** A package that's staged, shown and approved: can another one take its place before it's activated, or can an old dialog's button still act on a newer one? Compare every use of `generation`, `review` and `decide_package_review` with Rust.
- **Cancelling.** Esc while a package loads, a second dialog over the first, quitting red in the middle, and a worker that has just finished when the cancel comes. Does a staged folder stay behind, does a worker wait forever, does a result reach the wrong dialog?
- **Closing.** `stop_package_work`, `close_package_work` and `PluginWork.close`: is each linear value closed exactly once on every way out, also when a worker never started?
- **Threads.** Which locks are held while something slow runs? Can the editor's thread wait for a download or a build?
- **Failures.** A catalog that can't be fetched, a record that can't be read, a folder without write permission. Does the user see Rust's text, and can they go on?
- **The daily check** of tool versions: when it runs, what it skips, and what it does after an error.
- **The queue:** two package actions at once, a tool change while a package is installed, and the order of messages.

The recordings in `red/fixtures/plugins/packages.jsonl` show 47 sessions of the whole Rust editor. All but one match with a trial version of the reload, so look at what no recording can show: timing, threads, errors of the system.

Prove a finding with a small test if you can. Reply with the findings, the worst first, each with file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
