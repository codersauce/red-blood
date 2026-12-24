model: ada
effort: high
kind: review

# Review how the editor loads, serves and stops its plugins

The last commit on this branch that changes `red/editor/run_loop.blood` connects the plugin host to the main loop (`git log -1 -p -- red/editor/run_loop.blood`). It also changed `events/batches.blood`, `input/key_actions.blood`, `plugins/lifecycle.blood`, `state/{picker_driver,children,plugins}.blood` and `tools/check-editor`. The Rust is `rust/red/src/editor.rs`: `run`, `initialize_plugins`, `run_interactive` (9400 to 9615), `finish_interactive` and `shutdown_services` (9615 to 9690), `process_editor_event` (11930 to 12080), the batches (12140 to 12340), and `rust/red/src/editor/edit_batch.rs` from 200.

In Rust an action calls the plugins directly. Here the editor notes in `editor.plugins` what they should hear, and the owner of the plugin host delivers it afterwards (`deliver_plugin_notes`), so that the linear host stays outside `Editor` (improvement 7 in `IMPROVEMENTS.md`). That difference is intended. So is one drawing per turn. No other improvement is part of this.

This is the main loop. A mistake here can hang the editor, lose edits or leave the terminal unusable. Look hardest at:

- **Every way out:** a normal quit, `:wq`, an error before, during and after `run_interactive`, a plugin host that can't be created, a plugin that fails while loading. Is the terminal restored first, the session written, and the host closed exactly once? Can anything after that wait forever, such as a plugin's program that ignores being stopped?
- **Order at the end:** `finish_with_plugins` against `shutdown_services`. Can the plugins' last writes to their storage and the writer thread for preferences overwrite each other?
- **Lost or late events:** after each key, a macro's keys, a yield in a macro, the end of a macro, `Suspend` and what follows it, a resize that only the size check noticed, a quit. Is there a path where notes stay undelivered until some later key, or are delivered in another order than in Rust?
- **Held events:** `defer_events` and `batches_motions`. Can either stay switched on after an error or an early return, so that plugins hear nothing any more? Compare counted motions, held keys, the wheel and a mapping that starts with a motion.
- **Waking up:** `plugin_deadline` together with `next_deadline`. Does a timer of a plugin fire on time in an idle editor? Can the loop spin without rest, for example when one turn doesn't empty the queue of requests, or with a deadline that lies in the past?
- **Background work in the middle of something:** `publish_plugin_replay_slice` and `settle_plugin_input`. Can a plugin change text while an insertion or a pending key sequence isn't finished, where Rust doesn't allow it?

`tools/check-editor` runs the finished editor in a terminal and passed. You may not be able to run it.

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
