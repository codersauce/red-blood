# Before Flare gets switched on

For the user of the port: what to decide, to know and to try. Flare is only switched on after they've seen this. Started on 2026-12-26, not finished: Flare and red's terminals aren't in `main` together yet, and nothing here has been tried in a finished program with both.

## To decide

**Does `@@shell` get repaired in Rust red first?** `Tab` hands your request to the agent as a draft. What Flare or an earlier question said is quoted there without its `@`, so that it doesn't share a terminal. But only one `@` goes away: `@@shell` becomes `@shell`, and once you send the draft, the agent can read that terminal. You see the draft before you send it. Both versions have this fault.

*Recommended:* repair it in red, and the port follows before the switch.

## To know

1. **The message at the start goes away.** "Not ported yet" only names terminals and Flare today.
2. **`Alt-g` opens Flare,** also from a terminal. `Esc` closes it, and you're back where you were.
3. **It asks your own account:** the current Sonnet with Claude Code, or the current Sol with Codex. `flare_model` under `[agent]` chooses another one, in the port's own settings, `~/.config/red-blood/config.toml`. `disable_ai = true` turns Flare off, and the agent with it.
4. **What it sends:** your question, the layout of the windows, names of files and terminals, the commands with their keys, and a few settings. Never what's in your files or terminals. Names such as `.env` are left out.
5. **It asks before** it saves, deletes, quits or runs a plugin's command. `y` agrees to a save. For anything that throws something away, move to it and press `Enter`.
6. **`u` takes back everything that the last request did.** A terminal in which something still runs is kept, and Flare says so.
7. **After a step that didn't work,** edits and everything that needs your yes are skipped. Moving around and opening another terminal still happen.

## To try, in this order

Use a copy of a file for the first round.

1. "Which key splits the window side by side?" It only answers.
2. "Join the first two lines", then `u`.
3. "Join lines 3 and 4, then save the file." The file on the disk only changes after your `y`.
4. "Go to the function …", with one that's in another file of a project.
5. "Open a terminal next to my file", then `u`. Then again, with `sleep 100` running in it before the `u`.
6. "Put @shell on the right", with a terminal below.
7. Ask why a command in `@shell` failed, and press `Tab`. Read the draft before you send it.
8. Go on typing in your file while Flare is still answering. It waits until you're back.

Questions 1 to 3 already worked with both real programs on 2026-12-26, in a build without terminals. 4 to 8 have only been played from recordings, without a real model.

## Different from Rust red

- **A search that Flare no longer needs** doesn't hang. The port follows red's later repair (#640).
- **"Code actions" without a language server:** Flare's window stays at the bottom. In Rust red it jumps to the top.
- **A terminal whose program doesn't start within two seconds** is closed again. Rust red would wait for it.
- **One more `u` in a rare case:** a macro agrees to a step that changes another file (W34d). Only read in the code.

## Weak spots that Rust red has too

- **A formatter that Flare starts** holds up the editor for as long as it runs, at most 30 seconds.
- **If a terminal can't start,** the other windows get even sizes and a zoom ends.
- **After a request that changed nothing,** `u` takes back the one before it, and also what you did to the windows in between.

`BUGS.md` has the last two, with the places in the code.

## Not tried yet

- Long texts, a limit that's been reached, a lost connection
- Several questions at once with the real programs
- What Claude Code and Codex write into their own folders during a question
- A real shell together with Flare. That comes right after the merge, with `tools/check-editor` and `tools/compare-terminals`.

## What the switch changes in the project

To be written: what becomes of `red/config/later.blood`, `switch_tests`, `without_flare` in `tools/check-editor`, and the sentences in `install/README.md` and `install/NOTES.md`, once nothing is missing any more.
