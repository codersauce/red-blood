# Before Flare gets switched on

For the user of the port: what to decide, to know and to try. Flare is only switched on after they've said yes to this. Checked against the code on 2026-12-27, with red's terminals in it.

**How far it has been tried.** The marks below say which of these holds:

- **(real)** with the real Claude Code and the real Codex, on 2026-12-26. Four questions each about a small file, in a build from before red's terminals were connected.
- **(played)** only with stand-ins: recorded sessions of Rust red, in which a script speaks for the model and for the programs in terminals. The port has to show the same screen after each step.
- **(read)** only read in the code.

Nobody has tried Flare together with a real shell yet.

## To decide

1. **May Flare be switched on?** It then works as in Rust red, except for what's listed under "Different from Rust red".
2. **Does the port take red's repair #643 before that?** It's from 2026-12-26 (56f619ef7), so newer than the red that the port follows. It repairs two ways in which the agent may read a terminal that you didn't name. The port still has both:

   - **In Flare:** `Tab` hands your request to the agent as a draft. What Flare said, or what you asked before, is quoted there without its `@`, so that it doesn't share a terminal. But only one `@` goes away: `@@shell` becomes `@shell`, and once you send the draft, the agent can read that terminal. You see the draft before you send it.
   - **In the agent's window, without Flare too:** you name `@shell` in a message, and red refuses it because the queue is full. The next message that goes out still shares that terminal. This is in `main` since the terminals are. (read)

   *Recommended:* yes, both. It's a few lines, and Flare already has red's repair #640 in the same way.

## To know

1. **The message at the start goes away.** "Not ported yet" only names Flare today.
2. **`Alt-g` opens Flare,** also from a terminal. `Esc` closes it, and you're back where you were. If your settings use `Alt-g` for something else, that stays, and Flare opens from the `Alt-x` menu. (real; from a terminal and with a key of your own only played)
3. **It uses your own account:** the current Sonnet with Claude Code, or the current Sol with Codex. Opening Flare already starts that program, before you ask anything, and it ends ten minutes after you've closed Flare. `flare_model` under `[agent]` chooses another model, in the port's own settings, `~/.config/red-blood/config.toml`. `disable_ai = true` turns Flare off, and the agent with it. (Sonnet and Sol real, the settings played)
4. **What it sends:** your question, the layout of the windows, the names of files, terminals and your shell, all commands with their keys, also those of your plugins, a few settings, and what your last request did. Never what's in your files or terminals. Names such as `.env` are left out, unless you've set `allow_sensitive_paths`. The complete list is in the manual, under "Asking the editor". (played)
5. **It asks before** it saves, deletes, quits, follows a link out of red or runs a plugin's command. `y` agrees to a save or to quitting. For a command that can throw away unsaved work, or one from a plugin, move to it and press `Enter`. (saving real, the rest played)
6. **`u` takes back what the last request did, but not if you agreed to something that lasts.** After a save, for example, Flare doesn't offer `u` any more, not even for the edit before the save. In your file, red's usual undo still works. (taking back real, but asked for in words; the key played)
7. **`u` also closes a terminal that the request opened.** If something still runs in it, it's kept, and Flare says so. (played)
8. **After a step that didn't work,** edits and everything that needs your yes are skipped. Moving around and opening another terminal still happen. (played)

## To try, in this order

Use a copy of a file for the first round.

1. "Which key splits the window side by side?" It only answers. (real)
2. "Join the first two lines", then `u`. (real, with "Take that back, please" instead of `u`)
3. "Join lines 3 and 4, then save the file." The file on the disk only changes after your `y`. (real)
4. "Go to the function …", with one that's in another file of a project. (played)
5. "Open a terminal next to my file", then `u`. Then again, with `sleep 100` running in it before the `u`. (played)
6. "Put @shell on the right", with a terminal below. (played)
7. Ask why a command in `@shell` failed, and press `Tab`. Read the draft before you send it. (played, the agent never got such a draft)
8. Go on typing in your file while Flare is still answering. It waits until you're back. (played)

## Different from Rust red

- **A search that Flare no longer needs** doesn't hang. The port follows red's later repair (#640).
- **"Code actions" without a language server:** Flare's window stays at the bottom. In Rust red it jumps to the top. (played)
- **A terminal whose program doesn't start within two seconds** is closed again. Rust red would wait for it. Until then, red waits too. (tested with stand-ins)
- **One more `u` in a rare case:** a macro agrees to a step that changes another file (W34d). (read)
- **Very large files:** before each step, Flare copies the text of all open files, where Rust red shares it. Nobody has measured how long that takes. (read)

## Weak spots that Rust red has too

- **A formatter that Flare starts** holds up the editor for as long as it runs, at most 30 seconds. (read)
- **If a terminal can't start,** the other windows get even sizes and a zoom ends. (read)
- **After a request that changed nothing,** `u` takes back the one before it, and also what you did to the windows in between. (read)

`BUGS.md` has the last two, with the places in the code.

## Not tried yet

- A real shell together with Flare
- Long texts, a limit that's been reached, a lost connection
- Several questions at once with the real programs
- What Claude Code and Codex write into their own folders during a question
- Flare in the finished program with everything else that `tools/check-editor` checks. Its check today only makes sure that Flare is off.

## What the switch changes in the project

One commit, the last one:

- **`red/config/later.blood`:** the entry `Flare` goes. It's the last one, so the whole file can go, and with it the message at the start (`report_later_features` in `red/startup.blood`), its test in `red/startup_tests.blood`, `UNPORTED` in `tools/compare-terminals` and the rule in `PORTING.md`.
- **`Guide.available`:** goes, with the questions about it in `dispatch.blood`, `pickers.blood` and `guide/keys.blood`. Rust red has no such switch.
- **`red/assets/bundled/default_config.toml`:** `"Alt-g" = "Guide"` and the comment about `flare_model`, as in Rust red, and with them the checksum in `red/assets/files.c`
- **`red/editor/guide/switch_tests.blood`:** goes, and so does the check for a switched-off Flare in `red/config/recordings_tests.blood`.
- **`without_flare` in `tools/check-editor`:** turns into a check that `Alt-g` opens Flare, without a real model.
- **`install/README.md` and `install/NOTES.md`:** "except for Flare" and the entry under "What's missing" go.

**What stays missing is written down elsewhere:** Helix mode, Husk plugins, Mermaid diagrams and updates are in `install/NOTES.md`. The message at the start never named them.
