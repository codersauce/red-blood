# Taking keys while the first snapshot is written: the order of steps

**Nothing here is built.** The user approved the change on 2026-12-26, for after the beta (`IDEAS.md`, "Take keys while the first snapshot is written"). This is the second version. Ada reviewed the first one and asked for changes, and Port core suggested taking only plain keys in this moment. All of it was read in the code of e034e5da, and the times were measured on the M3 Max on 2026-12-26.

**The proposal:** after the first picture, an ordinary start goes through a short phase of its own before the normal loop begins. It takes only keys that move or edit, shows them, and collects their records in memory. It ends when the snapshot is on disk, the journal is open and the collected records are in it. Everything else waits for that, as today: commands, saving, quitting, plugins, agents and language servers.

**`--resume` stays exactly as it is today.** So does a session without a terminal, and a start that couldn't make its folder. An ordinary start gets a new folder of its own, so nothing here can touch an older session.

## Today

Each start makes a new folder, `sessions/editor-UUID`. "Main" is the thread that takes the keys, and "writer" the one that writes snapshots.

| Step | Thread | What happens | On disk after it |
|---|---|---|---|
| A | main | Make the folder, sync its parent, lock `editor.lock` | An empty session |
| B | main | Open the files, give each an ID for the journal, start the writer, load the plugins | |
| C | main | **Draw the first picture** | |
| D | main | Freeze the text, the undo history and the windows at position 0 of a new stream, and send them to the writer | |
| E | writer | Write the snapshot into a temporary file. **Sync 1** | A temporary file |
| F | writer | Rename it to `latest.json`. **Sync 2**, of the folder | **The text as it was opened** |
| G | writer | Read it back, compare it, and answer | |
| H | main | Sync `latest.json` and the folder once more. **Syncs 3 and 4** | |
| I | main | Write the journal's first record into a temporary file. **Sync 5**. Rename it to `journal`. **Sync 6**, of the folder | An empty journal |
| J | main | Open the journal, read it through. **Sync 7** | |
| K | main | Ask the writer to clean up old sessions | |
| L | main | **Take the first key.** Each action writes its record before the next key counts | Every key |

- **Steps D to J take 28 ms with a small file and 175 ms with 60 MB.** The syncs of the main thread in H to J take about 16 ms of that, with any file.
- **Keys typed during C to K** wait in the terminal. A crash loses them today, too, but red hasn't shown them yet.

## The new order

A to C stay as they are.

| Step | Thread | What happens |
|---|---|---|
| D | main | As today, but only after the check in rule 2. Then it doesn't wait |
| P | main | **The phase:** wait for a key or for the writer's answer. Run a plain key, seal its record, draw |
| E to G | writer | As today, at the same time as P |
| H to K | main | As today, as soon as the answer is there or the phase has to end |
| M | main | Write the collected records into the journal, the oldest first |
| L | main | The normal loop, with its first background turn. A key that ended the phase runs first |

**H to J stay on the main thread.** A key that arrives just then waits about 16 ms, once per start. Moving them would mean handing the lock and the open journal to another thread, where a mistake is most expensive. My estimate for a key that's there at the first picture is 79 instead of 107 ms, and it only needs this version.

## Rules

1. **Only plain keys run in the phase.** It asks twice:
   - **Before red looks at the key:** it's a key and not a paste, the mode is Normal, Insert or Visual, and no dialog, panel, multiple cursors, half-typed mapping or macro is active.
   - **When red knows what the key does, but before it does it:** the action is on a list of moves and edits. Playing a macro, a jump or mark that can open another file, and every command, search, picker and plugin action aren't on it. New actions aren't either, until somebody adds them.
2. **The snapshot and the records have to meet exactly.** Before step D, no edit may be open, no record waiting, and the journal's table has to match the buffers (`journal_is_current`). If it doesn't, red waits as it does today.
3. **The phase has one way out.** Also after an error or a signal, it first waits for the answer and does H to K and M. No other place ever sees an unfinished first snapshot, so quitting, Ctrl-Z, saving and the periodic snapshots stay as they are.
4. **The answer is read in one place,** the one that reads it today, with its handling of every outcome. The phase only asks whether it's there.
5. **"The journal is opening" is a state of its own.** Records are sealed and kept, with no warning and no second attempt. Today, that would count as "journal is not open".
6. **The phase takes no new key** after one second, counted from step D, or once 1 MB of records waits. What's typed later stays in the terminal, and nothing gets lost.
7. **No sync goes away,** and none moves behind something that needs it.

## What it costs

- **Code:** about 150 lines, most of them in a file of their own. Outside of it, three small changes: sending the first snapshot and waiting for it become two steps, the journal gets the state of rule 5, and `process_action_event` keeps an action that isn't plain. It already does that for panels (`HeldInput`).
- **Speed:** nothing for plain keys. If the first key isn't one, such as `:` or a picker, it waits as long as today, and so does everything typed after it.
- **Plugins, agents and language servers** start their work when they do today. They hear of the first keys after the phase.
- **One difference in order:** today, what plugins ask for at the start is done before the first key. In the phase, the key comes first. That's Rust red's order: its loop reads the keys and then services the plugins (`run_interactive` in `src/editor.rs`).

## What Ada found, and where it went

| Finding | Now |
|---|---|
| **1. A record can't be written in step M** | The phase is over by then, so it's the case that exists today: the records stay, red warns and tries again. `:w` still saves, with that warning, because a full journal must not keep anybody from saving. Until the journal works again, a file can be newer than what `--resume` has, as today |
| **2. More places write files than the page said** | None of them can run in the phase, because it has no background turn, and saves and commands aren't plain keys |
| **3. The snapshot and the journal may not meet** | Rule 2. The journal's table stays the same one, and nothing starts over |
| **4. An orderly quit could lose the first keys** | Rule 3. If the disk hangs, a signal still ends red after five seconds, or one second after a second signal. Then they're lost |
| **5. A second place that reads the answer** | Rules 3 and 4 |
| **6. One second doesn't limit everything** | Rule 6, and no macros or pastes in the phase. One slow action can still run past the second |

**On a slow disk, what was typed stays at risk for longer than a second.** After that, red takes no new keys, but the ones that it already shows are only safe after step M. Today they would still be waiting in the terminal.

## What happens when

| Case | Today | New |
|---|---|---|
| **A plain key before the journal is open** | Waits in the terminal | Works at once |
| **Any other key, such as `:w`, `:q` or Ctrl-Z** | Waits in the terminal | Ends the phase, waits for step M, then works as today |
| **A signal, or the terminal is gone** | red waits for the snapshot, then ends | The same, with step M in between |
| **The disk is full, or the text is too large** | red goes on without crash recovery, warns, and tries again later | The same. The collected records are dropped, because the next snapshot that works holds all of the text |
| **The snapshot is there, but the journal can't be opened** | The same | The same. `latest.json` has the text as it was at step D |
| **The writer ends without an answer** | The same | The same |
| **A second red on the same file** | Has a session folder of its own. Only the file is shared, and red notices changes to it | Unchanged |
| **A second red with `--resume` in that moment** | Can't get the lock of the folder, or finds no snapshot in it, and looks for another session with unsaved work | Unchanged |

## A crash at each step

"The text at the start" is the file as it was opened, or the unsaved text of a restored workspace.

| Crash | On disk | `--resume` today | `--resume` new |
|---|---|---|---|
| **A to E** | No snapshot | Finds nothing in this folder, and offers an older session if there is one | The same. **Keys typed until then are gone** |
| **F to H** | `latest.json` | The text at the start | The same. **Keys typed until then are gone** |
| **I and J** | `latest.json`, and perhaps an empty `journal` | The text at the start | The same. **Keys typed until then are gone** |
| **M** | `journal` with some of the records | - | The text after the last whole record |
| **L** | Everything | The text after the last key | The same |

- **An older session with unsaved work** comes before one that has none, and stays as it is in every row. The clean-up only comes after step J, and only takes sessions without unsaved work.
- **These rows are about red crashing.** After a power cut, records without a sync can be missing, as today.
- **A second crash during `--resume`** is as today: if it comes after the marker is set and before the new snapshot is there, the next `--resume` puts the journal aside, shows the snapshot without the later edits, and says so.
- **The crash message** promises to get "your edits" back. For keys typed in the phase that isn't true, so it should say "recorded edits" until step M is done.

**Corrected from the first version:** it said that after a crash behind `:w`, the next `:w` could silently write older text over the newer file. It can't: red compares the file first and refuses. Only `:w!` would do it.

## Questions for the review

1. **Is the list of plain actions right,** and can one of them reach a file, a program or another buffer after all?
2. **Does anything rely on the first background turn having run** before a key is handled or a frame is drawn?
3. **Is rule 3 true for every way out,** including an error while drawing?

## Checks before the change

`tools/crash-red --start` runs them. They have to pass against today's port and show that they hit the moment.

- **A crash at every step from C to L,** with keys typed in that time, also with `:w`, and with an older session that has unsaved work. A copy of the port stops at the step and says so. Then it gets SIGKILL. `--resume` has to show the text after a whole number of actions, or the older session, whose files have to be the same bytes as before.
- **The same steps held up,** then `:w`, `:q`, `:q!`, a crash, a signal, a closed terminal or Ctrl-Z. No key may be missing, and none is taken after the second.
- **The same for `--resume` itself,** which has to come back with the same text as today.
- **A session folder that refuses the snapshot,** with keys typed meanwhile.
- **With the change:** the run fails if the port takes no key in the phase. Today it only prints how many, and all of the checks would also pass with a phase that never works. Also a failing write in step M, a key of every kind that has to end the phase, and a list that fails the test if an action is added without a decision.

## For the release notes

> Right after it starts, red-blood now takes your first keys without waiting for its first recovery copy. If it crashes in that moment, usually a few hundredths of a second, what you just typed is lost. Files and older sessions aren't affected.
