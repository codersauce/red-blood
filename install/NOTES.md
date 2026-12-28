# red-blood, beta 1

**The red you know, rewritten in Blood.** It has the same keys, commands, settings and themes, and it installs next to your red without touching it. This is the first beta, so keep your red.

It has everything from red 0.17, except for what's listed under "What's missing", and most of what's new in the coming 0.18.

## New since red 0.17

- **Send pictures to the agent.** Paste one with Ctrl-V, or paste its path. The conversation shows pictures too.
- **Flare.** Press Alt-g and tell red in your own words what to do. It uses your account with Codex or Claude Code.
- **Terminals inside of red.** `:terminal` opens one. Agents can run their commands in terminals that you can watch.
- **Copy in the agent's window.** Drag over text to copy it. Alt-u goes to the start of the answer, Alt-d to its end.
- **More of Vim.** Registers such as `"a` and `"+` work. So do Ctrl-W, Ctrl-U and Ctrl-R in Insert mode.
- **Splits stay where you are.** A new split shows the same place in the file, not line 1.
- **Pictures in Markdown stay in place** in splits, while you scroll, and in tmux.
- **`:LspRestart`** restarts a language server that got stuck.
- **`:blood`** is best tried without an explanation. The same command stops it.

## What's missing

- **Helix mode.** If your settings ask for it, red reports a problem in them and uses the Vim keys. `:config-diagnostics` says what it is.
- **Plugins written in Husk.** red reports them in the same way. Lua plugins work, and all of red's own are written in Lua.
- **Mermaid diagrams.** You see their text instead.
- **Updates.** `:update` finds nothing yet, so install a new beta by hand.
- **Windows and Macs with an Intel processor.**

## What's different on purpose

- **Your red stays as it is.** `red-blood` copies your settings and themes once, into `~/.config/red-blood`. After that, a change in one doesn't show up in the other. Plugin packages and language packs have to be installed again.
- **A stuck language server doesn't freeze red.** You can go on typing, and a message names the server.
- **`red-blood --resume` brings back more:** also what you typed after the last snapshot.
- **A full disk can't cut off your file.** If a save fails, the old file stays whole.
- **Two open windows** no longer overwrite each other's search history and plugin data.
- **`markdown_images = "off"`** really reads and downloads no pictures.
- **Ctrl-O and Ctrl-I** go on working after `gd` in a file without a language server.
- **Scroll margins** take up at most half the window.
- **Joining lines in Visual mode** with a key of your own no longer ends red.

## If something goes wrong

- **red stopped, and you had unsaved work:** run `red-blood --resume`, from any folder. Plain `red --resume` starts your other red, which doesn't know about this work.
- **It doesn't start, or something looks broken:** run `red-blood --self-check`, and `red-blood --check-config` for your settings.
- **You need to get on with your work:** use `red`. It's still there, with its own settings and sessions.
- **You want to tell us:** say what you did, what you expected and what happened. Add the output of `red-blood --version`, and the end of `~/.config/red-blood/red.log`. Look through the log first, because it can have names of your files in it.

`README.md` says how to install and remove it, and which computers it runs on.
