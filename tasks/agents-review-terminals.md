model: ada
effort: high
kind: review

# Find bugs in the gate for commands of agents

This is a review. Don't change any files. Your answer is the list of findings.

This project ports the terminal editor "red" from Rust (in rust/red) to Blood. Agents (Codex and Claude Code) can ask
red to run a command in a terminal that the user watches. The code under review decides whether such a command may run.
A mistake here could run a command on the user's computer that they never allowed, so please try hard to break it.

Read the Rust first: rust/red/src/codex/terminal.rs, rust/red/src/claude/terminal.rs,
rust/red/src/agent_tools/terminal.rs, and what of rust/red/src/codex/mod.rs, rust/red/src/claude/session.rs,
rust/red/src/claude/requests.rs (if there), rust/red/src/agent_tools/dispatch.rs they use. Then read the Blood:

- red/providers/shared/commands.blood and red/providers/shared/tools.blood
- red/providers/codex/terminals.blood, tool_calls.blood, threads.blood, turns.blood, state.blood, responses.blood,
  models.blood, process/launch.blood, process/state.blood, backend/agent.blood
- red/providers/claude/requests.blood, wire.blood, state.blood, process/launch.blood, process/state.blood
- red/providers/shared/agent_files.blood, red/providers/agent_provider/commands.blood
- red/agent/agent_tools/terminals.blood, calls.blood, dispatch.blood, presentation.blood
- red/terminal/approval/*.blood

Look for:
1. A way for a command to get to the editor (`next_request` giving `.RunInTerminal`), or to `command/exec`, without the
   decision that the Rust would have made. Think of late, repeated or malformed answers, revoked turns, timeouts, other
   workspaces, changed settings, resumed threads, inline requests, commit messages, and Claude's own permission question.
2. A difference in behavior from the Rust: messages, order, what's an error for the agent, what's sent to Codex.
3. Something that hangs, never wakes up, grows without a limit, or loses output or the end of a program.
4. Tests in red/providers/shared/commands_tests.blood, red/providers/codex/terminals_tests.blood and
   red/providers/claude/terminals_tests.blood that would pass although the code is wrong.

Known and on purpose, so don't report these:
- red/terminal/approval/rules.blood follows a newer version of the Rust than rust/red.
- The terminals are switched off (`terminals: bool = false`) until the editor has windows for them, and the editor
  refuses the terminal calls. Nothing calls `run_in_terminal`, `control_program` or `next_program_news` yet.
- One runner for both providers instead of two (improvement 25 in IMPROVEMENTS.md).

Use only this project and rust/red as sources. Never open, search or list other projects.

For each finding: the file and line, the exact sequence of events that shows it, what the Rust does, and how sure you
are. Say "confirmed" only if you wrote a test that shows it. Leave out matters of style. If you find nothing for one of
the four points, say so.
