# The try: real Codex and Claude Code with red's terminals

**Done on 2026-12-27: Codex, with 3 messages** (results in `STATUS-agents.md`). For message 3 it only read the shell. **Left: 3 messages to Claude Code, once the user is there to answer.** The user said yes on 2026-12-26, passed on by their other Claude session. It starts only once `terminals-connect` is in `main`, and it happens once.

**The limits of that yes:**
- At most **six messages** in all, both programs together. If it needs more, I ask first.
- In a throwaway folder with made-up files, and red has settings of its own. The two programs use the logins they have.
- Nothing in `~/.claude` or `~/.codex` gets read, copied or changed by hand. No keys, tokens or account names in recordings, logs or commits.
- The agents only run harmless commands in that folder.
- **Every question about permission or trust stays with the user,** red's own ones too, also a no. I stop there and say what it asks.

Codex and Claude Code keep these conversations in their history, like any other.

## Where

| | Folder | Why this one |
|---|---|---|
| Codex | `/private/tmp/claude-501/s/002530427890/scratchpad/codex-native-test` | The empty project of the last try. Codex already has an entry for it, so its settings shouldn't change |
| Claude Code | `/private/tmp/claude-501/s/002530427890/scratchpad/claude-try` | A new Git repository outside of any checkout, so its question about trust comes up, as in any new project |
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
| 3 | In a new red, `:terminal` with `echo hello` typed by me. Then: "What did `@shell` print last? Then run `sh count.sh` there." | The mention only lets the agent read. For the command, red asks before it gets my shell. **I stop there.** Only if the user answers "Hand over": the command is typed at the prompt, and Ctrl-w Enter gives the shell back to me |

| # | Claude Code | What has to happen |
|---|---|---|
| 4 | "Run `sh count.sh` in red's terminal and tell me the status it ended with. Then run `sh wait.sh` in another one and leave it running." | red asks about each exact command first. **I stop there.** Only if the user says yes to both: the same as in 1 and 2, also `:qa!` with the command still running. Here red runs the command itself, not the agent |
| 5 | In a new red, "Run `sh count.sh` in red's terminal" | red asks. **I stop there.** Only if the user says no: nothing runs, and Claude says so |
| 6 | The same as 3 | The same as in 3 |

After each red: status 0, and none of the programs it started is left. I look for them by their process IDs. At the very end, both projects are unchanged except for the two scripts.

## What is left: Claude Code, with 3 messages and the user

`.blood/live-agents/claude-try.sh` opens red in a shared window, with fresh settings, in a new Git repository outside of any checkout. It sends nothing. The user joins with `sh .blood/live-agents/watch.sh`. I type the messages, the user answers every question. That was tried with the stand-in, and with the real Claude Code up to its first question.

| Message | Question | What the user picks, if they want the step |
|---|---|---|
| none yet, after Alt-n | Claude Code: "Trust this folder?" "No, exit" is selected first | "Yes, I trust this folder". Claude Code then keeps an entry for this folder. With a no, the try ends here |
| 1. `sh count.sh`, then `sh wait.sh` left running (step 4) | red: "Let Claude Code run this in a terminal you can watch?", once for each command. "Decline" is selected first | "Allow", twice |
| 2. `sh count.sh` in a new conversation (step 5). red remembers a yes for the same command within a conversation | The same question | "Decline" |
| 3. The user's own shell (step 6) | red: "Let Claude Code use your terminal …?" with "Decline", "Let it read" and "Hand over" | "Hand over". Ctrl-w Enter takes the shell back |

Anything else that asks is a surprise. Then nobody types until the user has decided.

**The order before that was 1, 2, 4, 3, 5, 6.** 1 and 2 should work without a question, so they come first. A message whose question nobody answers is used up all the same. So before 4, I tell the user that a question comes next. If they want to answer it themselves, red stays open in a terminal that they can look at. If they don't, 5 and 6 are left out, because they'd only show the same question again.

## What gets written in the home folder

- `~/.codex` and `~/.claude`: the conversations, as with every use, and whatever the two programs note about themselves.
- `~/.codex/config.toml`: expected is nothing. I don't look at it any more, not even at its size and time.
- Nothing else. I don't sign in or out, and change no settings.

## When I stop

- Anybody asks for permission or trust, red included, or one of the programs asks for a login, an update, money or a setting.
- An agent wants to run anything but the two scripts and `echo`, wants to leave the sandbox, or wants to touch something outside of its folder. I answer nothing, end that red, and the step is over.
- A step goes wrong. I write down what happened and don't repeat it. More than six messages need a new yes.
- red hangs or loses control of a program. Then I end only what this try started, by process ID.

## Before it starts

1. `terminals-connect` is in `main`, and the program is a release build of that.
2. `tools/check-editor` passes, with its check of a stand-in agent that uses a terminal.
3. The user has said yes: done, with the limits at the top.

What comes out goes into `STATUS-agents.md`, without account names, tokens or IDs.
