model: ada
effort: high
kind: review

# Review how red ends when its window closes or a signal asks for it

When the user closes the terminal's window, the system sends red SIGHUP. A plain `kill` sends SIGTERM. Until now both ended red at once. Now red leaves in order: it saves the recoverable session, puts the terminal back and stops its child processes (language servers, agents, programs of plugins). This is about not losing the user's unsaved text, so please look hard.

**Read:**

- `red/program_signals.blood` (all of it) and `run_editor`, `run_until_asked`, `run_in_terminal` and `Terminal.Live` in `red/program.blood`
- what follows an error of the main loop: `red/editor/run_loop.blood` (`run_with_plugins`, `finish_with_plugins`, `save_on_shutdown`), `red/editor/session/snapshot.blood` (`finish_session_writes`) and `red/editor/session/journal.blood`
- the check `ended_from_outside` in `tools/check-editor`

**How it should behave:**

1. A signal sets a flag and wakes the main loop. The next look at the terminal's size fails, so the main loop ends as if the terminal had closed.
2. If red hasn't ended five seconds after the signal, for example because its main thread is stuck, the signal ends it as it always did.
3. In both cases `red --resume` brings unsaved text back, also what was typed last. The session never counts as ended by the user.
4. A shell sees the usual status of the signal: red ends by the same signal in the end.
5. A detached session's owner and the client of `--attach` behave as before.

**Look hardest at:**

- Races: a signal before the terminal is entered, during the start, while red is suspended with Ctrl-Z, while it's quitting already, twice in a row, or in the moment between closing the watcher and the end.
- Threads: can the watcher's thread, its channel or its poller block a normal end, make it slower, or leave something open? What if opening them fails?
- Files being saved at that moment, the update of the session's files while the time limit strikes, locks and temporary files that stay.
- Whether a signal that red's child processes should get normally is now blocked or ignored in them (`red/system/children/launch.blood`).
- Loops that don't look at the terminal's size for long: a long macro, a big paste, a shell command that runs in front, a dialog, waiting for a plugin's command.

Prove a finding with a small test in your own folder if you can. Reply with the findings, the worst first, each with file and line, what a user would notice and the repair. Then name in one short list what you looked at and found in order. Leave out matters of taste, and don't change any files of the project.
