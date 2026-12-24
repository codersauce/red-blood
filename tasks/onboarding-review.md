model: ada
effort: high
kind: review
on: onboarding-editor

# Review the tutorial, Learn Red, the welcome and the release notes in the editor

The Rust is `src/editor/learning.rs`, and in `src/editor.rs` everything about `learn_session`, `tutorial_controller`, `first_launch_welcome_pending`, `whats_new_*` and the actions `OpenWelcome` to `CreateStarterConfig`. Also `src/main.rs` where it calls `enable_first_launch_welcome` and `suppress_startup_whats_new`. The Blood is `red/editor/onboarding/`, and `git diff 5a6a9798` shows the calls to it in the rest of `red/editor`, in `red/startup.blood` and `red/program_*.blood`. Another model wrote it. The panels themselves (`red/ui/onboarding/`) and `red/onboarding/` aren't part of this review.

A lesson takes the user's windows, registers and settings away for a while and gives them back. Find every difference from Rust red, and above all every way to lose or overwrite the user's own work:

- **Crash recovery.** The port keeps a journal of single edits between two snapshots, which Rust red doesn't have. During a lesson the journal is taken out of the editor (`original_journal`) and no snapshots are written. Follow `checkpoint_session`, `finish_journal_action` and `persist_session_snapshot` before a lesson, during it and after it. Is anything lost if the editor is killed in any of these moments, if another buffer changes meanwhile (a file changed on disk, a language server, a plugin, a shell command that ends), or if the forced snapshot fails?
- **Coming back.** Windows, zoom, repeat, registers, marks, jumps, highlights, the original buffer when it's gone, a mode that wasn't Normal, a pending key, an open dialog, a macro that is being recorded or played.
- **Interception and observation.** Which actions of a lesson reach the user's files, and does every action that Rust red counts as progress count here, also from a key sequence, a macro, a colon command, a dialog or the mouse? Look at the order of the two in `actions/dispatch.blood` and `actions/execute.blood`.
- **Ends in the middle:** quitting with `:qa!`, a detached client that leaves, `--stop`, a crash. Does the lesson's temporary folder get removed when Rust red removes it?
- **The welcome and the notes at the start:** first launch, a resumed session, a detached session whose client comes later, a terminal that's too small, notes that wait for another dialog. When exactly is something marked as seen?
- **The download** (`release_worker.blood`, `interactive_turns.blood`, `program_sessions.blood`): can it delay quitting, keep the editor awake, or reach a panel it doesn't belong to?

Two things are left out on purpose: the focus of docked panels joins with the panels (phase 7), and `agent_work_is_open` joins with the agents (phase 10).

Prove a finding with a small test in the style of `red/editor/onboarding/*_tests.blood` if you can, and say which findings you only read in the code. Reply with the findings, the worst first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
