model: ada
effort: high
kind: review

# Review how plugins get their data back after a crash

A session's snapshot now holds what plugins have stored, and `red --resume` brings it back if the preferences lost it (B28 of the audit). Packages can also take over fields that red itself had in old sessions. The port is in `red/editor/plugins/session_data.blood`, `red/onboarding/preferences/storage.blood`, and a few lines in `red/editor/session/{revisions,restore}.blood`, `red/editor/state/sessions.blood` and `red/startup.blood`. `git log -p main.. -- red ':!red/fixtures'` shows all of it.

It ports `rust/red/src/editor.rs`: 27553 to 27604 and 27951, and `rust/red/src/preferences.rs`: 555 to 590.

Two differences are known, please don't report them: the port counts changes instead of copying all values for every snapshot (improvement 28), and the direct writes of `storage.blood` and the saver's thread can lose each other's changes. Another session repairs that.

This is crash recovery, so a mistake can lose someone's data. Look hardest at:

- **Every way to change stored values.** Does each one raise the counter, so that the next snapshot has it? Setting, deleting, the writes at the end, a merge, values that arrive from another red or from the disk, `PreferencesStore` being replaced as a whole.
- **The order at the start.** `set_session_store`, `restore_session_snapshot`, `bring_back_plugin_data`, `set_workspace_session` and the first snapshot after them. Can the first snapshot replace the only good copy before the preferences are on the disk again? What if red ends in between, a second time?
- **A start without a session folder** (`red/editor/session/late_start.blood`), a folder without permission, a full disk, a `preferences.json` that's damaged or can't be written.
- **Which value wins,** if both the preferences and the snapshot have one, also for `null` and for values that a plugin has deleted since.
- **Old fields that a package takes over:** a package that's disabled, damaged or missing, two packages that want the same field, and whether the field stays in the session.
- **Detached sessions** that start again after a crash, and a plain start that shows a saved workspace.
- **Plugins that are already running** or start in the same turn: do they see the data that came back?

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
