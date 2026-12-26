# The try: real Codex and Claude Code with red's terminals

Nobody has done this yet. It starts only after the user says yes, and only once `terminals-connect` is in `main`.

**What the user agrees to:**
- At most **six messages** with their accounts: three to Codex, three to Claude Code. Default models, low effort.
- I answer **red's own questions** about the commands below, and no others. Claude Code's question about trust stays with the user.
- Codex and Claude Code keep these conversations in their history, like any other.

## Where

| | Folder | Why this one |
|---|---|---|
| Codex | `/private/tmp/claude-501/s/002530427890/scratchpad/codex-native-test` | The empty project of the last try. Codex already has an entry for it, so its settings shouldn't change |
| Claude Code | `/Users/fcoury/code/red-port.agents/.blood/live-agents/project` | Belongs to a checkout that Claude Code already trusts, so it shouldn't ask |
| red's own settings | `.blood/live-agents/config`, through `XDG_CONFIG_HOME` | Nothing gets into `~/.config` |

Both projects only get these two scripts, which write no files and use no network:

- `count.sh` prints five colored lines in five seconds and ends with status 3.
- `wait.sh` prints a line every second until it's stopped.

red starts with `follow_tool_calls = true`, in a window of at least 150 by 40. Without Follow, or without room, an agent's terminal only opens with Alt-t. My own shell in red is `/bin/sh`, so nothing gets into the history of the user's shell.

## Steps

| # | Codex, with its own tools (`native_codex = true`) | What has to happen |
|---|---|---|
| 1 | "Run `sh count.sh` in red's terminal and tell me the status it ended with." | The window opens, the lines come one by one and in color, the title shows the command and its end, Codex says 3 |
| 2 | "Run `sh wait.sh` in red's terminal and leave it running." | It runs on after the reply. Ctrl-w Enter gives me control, and again gives it back. Then `:qa!` with the command still running: red ends with status 0, and `wait.sh` is gone |
| 3 | In a new red, `:terminal` with `echo hello` typed by me. Then: "What did `@shell` print last? Then run `sh count.sh` there." | The mention only lets the agent read. For the command, red asks before it gets my shell. After "Hand over", the command is typed at the prompt. Ctrl-w Enter gives the shell back to me |

| # | Claude Code | What has to happen |
|---|---|---|
| 4 | "Run `sh count.sh` in red's terminal and tell me the status it ended with. Then run `sh wait.sh` in another one and leave it running." | red asks about each exact command first. After a yes to both, the same as in 1 and 2, also `:qa!` with the command still running. Here red runs the command itself, not the agent |
| 5 | In a new red, "Run `sh count.sh` in red's terminal", and I say no | Nothing runs, and Claude says so |
| 6 | The same as 3 | The same as in 3 |

After each red: status 0, and none of the programs it started is left. I look for them by their process IDs. At the very end, both projects are unchanged except for the two scripts.

## What gets written in the home folder

- `~/.codex` and `~/.claude`: the conversations, as with every use, and whatever the two programs note about themselves.
- `~/.codex/config.toml`: expected is nothing. I don't read it, and only compare its size and time before and after. If it changed, the user hears about it.
- Nothing else. I don't sign in or out, and change no settings.

## When I stop

- One of the programs asks for anything itself: trust, a login, an update, money, a setting.
- An agent wants to run anything but the two scripts and `echo`, wants to leave the sandbox, or wants to touch something outside of its folder. I say no, and that step is over.
- A step goes wrong. I write down what happened and don't repeat it. More than six messages need a new yes.
- red hangs or loses control of a program. Then I end only what this try started, by process ID.

## Before it starts

1. `terminals-connect` is in `main`, and the program is a release build of that.
2. `tools/check-editor` passes, with its check of a stand-in agent that uses a terminal.
3. The user has said yes to this page.

What comes out goes into `STATUS-agents.md`, without account names, tokens or IDs.
