model: ada
effort: high
kind: review
on: signatures-editor-programs

# Review how the program starts its workers

`red/program_hosts.blood` is new. It starts what serves child programs, pickers, colors in previews and the workspace search, runs the editor, and joins everything again. It also changed `red/program.blood`, `red/editor/state/services.blood` (`lend`, `take_ids`, `restore_ids`), `red/editor/state/children.blood`, `red/editor/state/picker_driver.blood`, `red/editor/shell_command/{run,worker,job}.blood` and `red/startup.blood`. The Rust is `src/main.rs`, and in `src/editor.rs` the start of the run loop and its shutdown. Rust uses Tokio tasks there, so the threads are the port's own design (improvement 3 in `IMPROVEMENTS.md`). `git log -4 -p` shows the changes.

This is the main loop. A mistake here can hang the editor, lose edits or leave the terminal unusable. Look hardest at:

- **Every way out:** a normal quit, an error from the editor before, during and after `run_with_children`, a failed `open_reader_wakes`, `ChildHost.open` that fails, a lost terminal, a trap. Is each thread told to stop, is each one joined, and can a join wait forever? Is the recovery journal finished and the terminal restored before anything can block?
- **Wakes:** the standard library's waker goes through a relay thread to the terminal's. Can a wake get lost, above all one that comes while the relay calls `waker.wake()`, or before it first waits? Can the relay spin?
- **Lent services:** does each loop get every field, and do buffer and window IDs, and the time, survive a loop that fails? Can two buffers ever get the same ID?
- **Closing order:** the picker colors, the search, the pickers and the child host are closed by `Editor.shutdown` and again here. Is every second close harmless?
- **Shared memory:** the languages move to the thread for previews through a slot. Does anything use them at the same time, or free them twice?
- **The settings folder** in `red/startup.blood` is now resolved once when it's a link. Does every session file land in the same place as before, for settings folders that are links, missing, or not UTF-8?

`tools/check-editor` and `tools/crash-red` run the finished editor and passed, but they need a real terminal and the Rust programs, so you may not be able to run them.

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
