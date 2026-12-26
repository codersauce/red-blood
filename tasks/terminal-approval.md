model: ada
effort: high
kind: translate
write: red/terminal/approval/
check: blood check && blood lint red/terminal && blood test red/terminal/approval

# Port what decides whether an agent's command may run

Fill in the bodies in `red/terminal/approval/`: `checks.blood`, `words.blood`, `decision.blood`, `rules.blood` and `claude.blood`. This code decides what an agent may run on the user's computer. **Where it is unsure it has to ask or refuse, exactly where Rust red does.** Something it allows too much is the worst mistake here.

The signatures and the tests are final (don't change any `*_tests.blood`). Private helpers are yours. If a signature can't work, say so in your reply and leave that body as `todo.port`.

- **The Rust is at the end of this file,** because `rust/red` is still at an older commit without terminals. Work from it, and from nothing else in `rust/`. `Terminals`, `Gate.call` and what follows them in `codex/terminal.rs` come later, with the Codex session. Only the text of the question in `Gate.call` belongs to this job, as `codex_question`.
- **The recordings** in `red/terminal/fixtures/approvals.jsonl` come from the Rust functions: 4,098 command lines and 720 decisions. They can't be changed.
- **Rust's words for characters matter:** `char::is_control`, `char::is_whitespace` and `str::trim` (all Unicode white space, which isn't what shlex takes for a space), `str::lines` (a `\r` before `\n` belongs to the end of the line), `is_ascii_alphanumeric`, and `{:?}` of a text, which `red/text/buffer/names.blood` may have already.
- **`rules.blood`:** run the program with `Programs.run` or `run_captured` from `red/system/children/programs.blood`. Bound its output: more than 1 MiB counts as an error, and so as `Unknown`. The program gets nothing on its input. Its answer has to be JSON as a whole. A `decision` that isn't one of the three words is `Unknown`, also if it's `null` or a number, and only a missing one is `Clear`. Look closely at `files`: which errors skip a folder, and which make the whole check fail. `ancestors()` starts with the folder itself. Rust looks at `CODEX_HOME` in `environment` first, then in Red's own environment, and an empty value counts as none, without looking further. The error in the log has the Rust's wording.
- **`claude.blood`:** `next_step` and `remember` are `call` without its waiting: the caller asks the question and calls `remember` after a yes. `next_step` checks the command first, and fails with `Refused`.

Improvements: none.

If the Rust does something you think is a mistake, port it as it is and say so in your reply. Say also which cases the tests don't cover.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## src/agent_tools/terminal.rs

```rust
//! Tools that run the agent's commands in a terminal the user can watch.
//!
//! Only a provider that can apply its own rules to a command offers them, so they are
//! kept apart from the tools every provider gets.

use std::{ffi::OsStr, path::Path, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// What the user lets an agent do with a terminal of their own.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TerminalAccess {
    Read,
    Run,
}

/// Starts the names of the user's own terminals, which an agent cannot choose.
pub(crate) const OWN: char = '@';

/// How long a command may keep the agent waiting before it goes on in the background.
pub(crate) const RUN_WAIT: Duration = Duration::from_secs(30);
pub(crate) const MAX_WAIT: Duration = Duration::from_secs(300);
/// Lines `read_terminal` returns unless asked for more.
pub(crate) const READ_LINES: usize = 200;
pub(crate) const MAX_READ_LINES: usize = 2000;
const MAX_COMMAND_BYTES: usize = 16 * 1024;
/// Names share a title with everything else it says.
const MAX_NAME: usize = 20;
/// More of them in a row would push the rest of a command out of sight.
const MAX_EMPTY_LINES: usize = 2;

pub(crate) fn is_tool(name: &str) -> bool {
    matches!(
        name,
        "run_in_terminal"
            | "read_terminal"
            | "stop_terminal"
            | "list_terminals"
            | "request_terminal"
    )
}

pub(crate) fn wait(seconds: Option<u64>, default: Duration) -> Duration {
    seconds.map_or(default, Duration::from_secs).min(MAX_WAIT)
}

/// Refuses what an approval dialog could not show for what it is.
pub(crate) fn check_command(command: &str) -> anyhow::Result<()> {
    anyhow::ensure!(!command.trim().is_empty(), "the command is empty");
    anyhow::ensure!(
        command.len() <= MAX_COMMAND_BYTES,
        "the command is too long; put it in a script file instead"
    );
    anyhow::ensure!(
        !command.chars().any(|c| {
            (c.is_control() && !matches!(c, '\n' | '\t'))
                || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        }),
        "the command has control or text-direction characters"
    );
    let mut empty = 0;
    for line in command.lines() {
        empty = if line.trim().is_empty() { empty + 1 } else { 0 };
        anyhow::ensure!(
            empty <= MAX_EMPTY_LINES,
            "the command has more than {MAX_EMPTY_LINES} empty lines in a row; leave them out"
        );
    }
    Ok(())
}

/// A terminal name as it can appear in a title.
pub(crate) fn check_name(name: &str) -> anyhow::Result<&str> {
    let name = name.trim();
    anyhow::ensure!(
        (1..=MAX_NAME).contains(&name.len())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')),
        "a terminal name has up to {MAX_NAME} letters, digits and dashes"
    );
    Ok(name)
}

/// Refuses what a shell with a user at it could take for something else.
pub(crate) fn check_typed_command(command: &str) -> anyhow::Result<()> {
    check_command(command)?;
    anyhow::ensure!(
        !command.contains(['\n', '\t']),
        "the user's shell takes one line without tabs at a time"
    );
    anyhow::ensure!(
        !command.trim_start().starts_with('^'),
        "`^` at the start stands for an earlier command in the user's shell; \
         write the command in full"
    );
    // Many shells replace these with an earlier command, even inside double quotes.
    let mut characters = command.chars().peekable();
    while let Some(c) = characters.next() {
        let recalls = c == '!'
            && characters.peek().is_some_and(|next| {
                !next.is_whitespace() && !matches!(next, '=' | '(' | '"' | '\'')
            });
        anyhow::ensure!(
            !recalls,
            "`!` can stand for an earlier command in the user's shell; write it another way"
        );
    }
    Ok(())
}

/// Whether to ask before a command that can delete files or run as another user. This
/// errs on the side of asking.
pub(crate) fn looks_destructive(script: &str) -> bool {
    let words: Vec<_> = script
        .split(|c: char| c.is_whitespace() || ";&|(){}<>$`\"'\\".contains(c))
        .filter(|word| !word.is_empty())
        .map(|word| word.rsplit('/').next().unwrap_or(word))
        .collect();
    words.iter().enumerate().any(|(at, word)| match *word {
        "sudo" | "doas" => true,
        "rm" => words[at + 1..]
            .iter()
            .any(|flag| *flag == "--force" || flag.starts_with('-') && flag.contains(['f', 'F'])),
        _ => false,
    })
}

/// Where a command runs, for the user. The directory comes from the agent, so it is quoted.
pub(crate) fn place(directory: Option<&str>) -> String {
    match directory {
        None | Some("." | "") => "in the project folder".to_string(),
        Some(directory) => format!("in {directory:?}"),
    }
}

/// The result of a command the user did not allow.
pub(crate) fn declined() -> Value {
    json!({
        "ok": false,
        "declined": true,
        "error": "The user declined this command. Do not retry it or run it another way."
    })
}

/// The shell for the agent's commands: the user's, if agents know its syntax.
pub(crate) fn shell() -> String {
    let own = std::env::var("SHELL").ok().filter(|shell| {
        let name = Path::new(shell).file_name().and_then(OsStr::to_str);
        matches!(name, Some("zsh" | "bash" | "sh")) && Path::new(shell).is_file()
    });
    own.unwrap_or_else(|| {
        let common: &[&str] = if cfg!(target_os = "macos") {
            &["/bin/zsh", "/bin/bash"]
        } else {
            &["/bin/bash", "/usr/bin/bash"]
        };
        let found = common.iter().find(|shell| Path::new(shell).is_file());
        found.copied().unwrap_or("/bin/sh").to_string()
    })
}
```

## src/codex/terminal.rs

```rust
//! Commands the agent runs in Red's terminals, through Codex's `command/exec`.
//!
//! That request applies the thread's sandbox but neither its approval setting nor the
//! user's command rules, so Red applies those first. It never allows more than Codex
//! would: a doubt becomes a question, or a refusal where Codex may not ask. The agent's
//! own shell stays available for whatever Red refuses.

use super::*;
use crate::{
    agent_backend::types::TerminalCommand,
    agent_tools::terminal as tools,
    embedded_terminal::{ExitStatus, ProcessControl, ProcessOutput},
};
use base64::{engine::general_purpose::STANDARD, Engine as _};

const RULE_CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const OWN_SHELL: &str =
    "Run it with your own shell instead, which applies Codex's approval settings.";

/// What it takes to evaluate the user's rules with the Codex in use.
#[derive(Debug, Clone)]
pub(super) struct RuleChecker {
    command: PathBuf,
    environment: HashMap<OsString, OsString>,
    /// Codex anchors the sandbox here, whatever directory a command starts in.
    root: PathBuf,
}

impl RuleChecker {
    /// `None` where Codex cannot stream a terminal or Red cannot draw one.
    pub(super) fn new(spec: &CodexProcessSpec) -> Option<Self> {
        (spec.policy.native_execution
            && crate::embedded_terminal::AVAILABLE
            // Its sandbox there does not support terminals.
            && !cfg!(windows))
        .then(|| Self {
            command: spec.command.clone(),
            environment: spec.environment.clone(),
            root: spec.current_dir.clone(),
        })
    }

    /// Every rules file that could apply. Codex skips some of them, such as those of a
    /// project it does not trust, so this can only be stricter.
    fn files(&self) -> std::io::Result<Vec<PathBuf>> {
        let codex_home = self
            .environment
            .get(OsStr::new("CODEX_HOME"))
            .cloned()
            .or_else(|| std::env::var_os("CODEX_HOME"))
            .filter(|home| !home.is_empty())
            .map(PathBuf::from)
            .or_else(|| Some(std::env::home_dir()?.join(".codex")));
        let projects = self.root.ancestors().map(|folder| folder.join(".codex"));
        let mut files = Vec::new();
        for folder in projects
            .chain(codex_home)
            .chain([PathBuf::from("/etc/codex")])
        {
            let entries = match std::fs::read_dir(folder.join("rules")) {
                Ok(entries) => entries,
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    ) =>
                {
                    continue
                }
                Err(error) => return Err(error),
            };
            for entry in entries {
                let path = entry?.path();
                if path.extension() == Some(OsStr::new("rules")) && path.is_file() {
                    files.push(path);
                }
            }
        }
        files.sort_unstable();
        files.dedup();
        Ok(files)
    }

    async fn check(&self, script: &str) -> Verdict {
        match self.try_check(script).await {
            Ok(verdict) => verdict,
            Err(error) => {
                crate::log!("Could not check Codex's command rules: {error:#}");
                Verdict::Unknown
            }
        }
    }

    async fn try_check(&self, script: &str) -> Result<Verdict> {
        let files = self.files()?;
        if files.is_empty() {
            return Ok(Verdict::Clear);
        }
        let mut verdict = Verdict::Clear;
        let commands = plain_commands(script).unwrap_or_else(|| {
            // Rules match the words of a command, which a real shell script can hide.
            let blocks = |path: &PathBuf| {
                std::fs::read_to_string(path).map_or(true, |text| {
                    text.contains("prompt") || text.contains("forbid")
                })
            };
            if files.iter().any(blocks) {
                verdict = Verdict::Unknown;
            }
            vec![shell_command(script)]
        });
        for command in commands {
            let mut check = Command::new(&self.command);
            check.args(["execpolicy", "check", "--resolve-host-executables"]);
            for file in &files {
                check.arg("--rules").arg(file);
            }
            let output = timeout(
                RULE_CHECK_TIMEOUT,
                check
                    .arg("--")
                    .args(command)
                    .envs(&self.environment)
                    .current_dir(&self.root)
                    .stdin(Stdio::null())
                    .kill_on_drop(true)
                    .output(),
            )
            .await
            .context("the check took too long")??;
            anyhow::ensure!(output.status.success(), "it failed with {}", output.status);
            let answer: Value = serde_json::from_slice(&output.stdout)?;
            verdict = verdict.max(match answer.get("decision").map(Value::as_str) {
                None | Some(Some("allow")) => Verdict::Clear,
                Some(Some("prompt")) => Verdict::Prompt,
                Some(Some("forbidden")) => Verdict::Forbidden,
                Some(_) => Verdict::Unknown,
            });
        }
        Ok(verdict)
    }
}

/// What the user's rules say, mildest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    Clear,
    /// Red could not tell.
    Unknown,
    Prompt,
    Forbidden,
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    Run,
    /// With the reason to give the user.
    Ask(&'static str),
    /// With the reason to give the agent.
    Refuse(String),
}

/// The settings Codex reports for a thread.
#[derive(Debug, Clone, PartialEq)]
struct Settings {
    approval: Value,
    sandbox: Value,
    /// A profile of the user's own, which `sandbox` only approximates.
    custom_profile: bool,
}

impl Settings {
    fn is_unconfined(&self) -> bool {
        self.sandbox["type"] == "dangerFullAccess"
    }

    fn decide(&self, script: &str, verdict: Verdict) -> Decision {
        let refuse = |reason: &str| Decision::Refuse(format!("{reason} {OWN_SHELL}"));
        if verdict == Verdict::Forbidden {
            return Decision::Refuse(
                "One of the user's Codex rules forbids this command. Do not run it another way."
                    .to_string(),
            );
        }
        if self.custom_profile || !self.sandbox["type"].is_string() {
            return refuse("Red cannot apply this conversation's permission profile.");
        }
        let approval = self.approval.as_str();
        let reason = if verdict == Verdict::Prompt {
            "One of your Codex rules asks before this command."
        } else if verdict == Verdict::Unknown {
            "Red could not check it against your Codex rules."
        } else if approval == Some("untrusted") {
            "Codex is set to ask before commands."
        } else if tools::looks_destructive(script)
            && !(approval == Some("never") && self.is_unconfined())
        {
            "It can delete files or run as another user."
        } else {
            return match approval {
                Some("never" | "on-request" | "on-failure") => Decision::Run,
                _ if self.approval["granular"].is_object() => Decision::Run,
                _ => refuse("Red does not know this conversation's approval setting."),
            };
        };
        match approval {
            Some("on-request" | "on-failure" | "untrusted") => Decision::Ask(reason),
            Some("never") => refuse("It needs an approval, and Codex is set to never ask."),
            // Parts of a granular setting reject what others would ask.
            _ => refuse("It needs an approval that Red cannot give here."),
        }
    }
}

/// Words of sh, bash, zsh and fish that another command can follow.
const KEYWORDS: [&str; 27] = [
    "if",
    "then",
    "elif",
    "else",
    "fi",
    "for",
    "foreach",
    "while",
    "until",
    "do",
    "done",
    "case",
    "esac",
    "select",
    "repeat",
    "function",
    "time",
    "coproc",
    "nocorrect",
    "noglob",
    "begin",
    "end",
    "switch",
    "and",
    "or",
    "not",
    "in",
];

/// The commands of a line made only of plain words and `&&`, `||`, `;` or `|`.
/// `None` when it takes a shell to tell what runs.
fn plain_commands(script: &str) -> Option<Vec<Vec<String>>> {
    let mut parts = vec![String::new()];
    let mut quote = None;
    let mut characters = script.trim().chars().peekable();
    while let Some(c) = characters.next() {
        match quote {
            Some(open) => {
                if c == open {
                    quote = None;
                } else if open == '"' && matches!(c, '$' | '`' | '\\' | '!') {
                    return None;
                }
            }
            None => match c {
                '\'' | '"' => quote = Some(c),
                ';' => {
                    parts.push(String::new());
                    continue;
                }
                '|' | '&' => {
                    let doubled = characters.next_if_eq(&c).is_some();
                    if (c == '&' && !doubled) || characters.peek() == Some(&'&') {
                        return None;
                    }
                    parts.push(String::new());
                    continue;
                }
                '$' | '`' | '\\' | '(' | ')' | '{' | '}' | '<' | '>' | '*' | '?' | '[' | ']'
                | '~' | '#' | '!' | '\n' => return None,
                _ => {}
            },
        }
        parts.last_mut()?.push(c);
    }
    if quote.is_some() {
        return None;
    }
    parts
        .iter()
        .map(|part| {
            // Neither a leading assignment nor a word such as `then` is the command.
            shlex::split(part).filter(|words| {
                words
                    .first()
                    .is_some_and(|word| !word.contains('=') && !KEYWORDS.contains(&word.as_str()))
            })
        })
        .collect()
}

fn shell_command(script: &str) -> Vec<String> {
    vec![tools::shell(), "-lc".to_string(), script.to_string()]
}

/// The terminals of one conversation.
#[derive(Debug)]
pub(super) struct Terminals {
    rules: Arc<RuleChecker>,
    settings: Settings,
    running: HashMap<String, ProcessOutput>,
}

impl Terminals {
    /// `thread` is the response that started the conversation.
    pub(super) fn new(rules: &Arc<RuleChecker>, thread: &Value) -> Self {
        Self {
            rules: Arc::clone(rules),
            settings: settings(thread, &thread["sandbox"]),
            running: HashMap::new(),
        }
    }

    pub(super) fn gate(&self) -> Gate {
        Gate {
            rules: Arc::clone(&self.rules),
            settings: self.settings.clone(),
        }
    }
}

fn settings(from: &Value, sandbox: &Value) -> Settings {
    // Profiles that come with Codex start with a colon and match a sandbox policy.
    let profile = from.pointer("/activePermissionProfile/id");
    Settings {
        approval: from["approvalPolicy"].clone(),
        sandbox: sandbox.clone(),
        custom_profile: profile
            .is_some_and(|id| !id.as_str().is_some_and(|id| id.starts_with(':'))),
    }
}

/// Settings can change while a conversation runs.
pub(super) fn settings_updated(params: &Value, sessions: &mut HashMap<String, Session>) {
    let changed = &params["threadSettings"];
    let terminals = params["threadId"]
        .as_str()
        .and_then(|id| sessions.get_mut(id))
        .and_then(|session| session.terminals.as_mut());
    if let Some(terminals) = terminals.filter(|_| changed.is_object()) {
        terminals.settings = settings(changed, &changed["sandboxPolicy"]);
    }
}

/// Decides about one command, away from the protocol loop.
pub(super) struct Gate {
    rules: Arc<RuleChecker>,
    settings: Settings,
}

impl Gate {
    pub(super) async fn call<H: CodexToolHost>(
        self,
        context: ToolContext<'_>,
        host: &Mutex<H>,
        tool: &str,
        arguments: Value,
    ) -> Result<Value> {
        let call = EditorToolCall::parse(tool, arguments)?;
        let dispatch = |call| {
            dispatch_turn_tool(
                host,
                &context.cancelled,
                context.session_id,
                context.turn,
                call,
            )
        };
        if let EditorToolCall::RunInTerminal {
            command,
            terminal,
            directory,
            ..
        } = &call
        {
            tools::check_command(command)?;
            anyhow::ensure!(
                context.cwd == self.rules.root,
                "This conversation has another workspace root. {OWN_SHELL}"
            );
            let verdict = self.rules.check(command).await;
            match self.settings.decide(command, verdict) {
                Decision::Run => {}
                Decision::Refuse(reason) => anyhow::bail!(reason),
                Decision::Ask(reason) => {
                    let own = terminal
                        .as_deref()
                        .filter(|name| name.starts_with(tools::OWN));
                    let sandbox = if own.is_some() || self.settings.is_unconfined() {
                        "without a sandbox"
                    } else {
                        "in Codex's sandbox"
                    };
                    let place = match own {
                        Some(name) => format!("in your terminal {name:?}"),
                        None => tools::place(directory.as_deref()),
                    };
                    let message = format!(
                        "Let Codex run this once in a terminal you can watch?\n{reason} It runs {place}, {sandbox}."
                    );
                    let answer = dispatch(EditorToolCall::ApproveNative {
                        message,
                        command: Some(command.clone()),
                        lasting: false,
                    })
                    .await?;
                    if answer["approved"] != true {
                        return Ok(tools::declined());
                    }
                }
            }
        }
        dispatch(call).await
    }
}
```

## src/claude/terminal.rs

```rust
//! Commands Claude runs in Red's terminals.
//!
//! Claude Code cannot stream a terminal, so Red runs these itself, outside any sandbox.
//! Nothing starts before the user has agreed to that exact command in that directory.

use crate::agent_tools::{
    dispatch::{dispatch_turn_tool, ToolContext},
    terminal::{check_command, declined, looks_destructive, place, OWN},
    EditorToolCall, EditorToolHost,
};
use anyhow::Result;
use serde_json::Value;
use std::{
    collections::HashSet,
    sync::{Arc, Mutex as StdMutex},
};
use tokio::sync::Mutex;

pub(super) const AVAILABLE: bool = crate::embedded_terminal::AVAILABLE && !cfg!(windows);
pub(super) const GUIDANCE: &str = " Run builds, tests, linters, scripts and dev servers with run_in_terminal: the user watches it live. Name the terminal after its job and use it again. Red asks them once for each exact command line and directory, so repeat the same line instead of varying it, and use Bash for quick lookups. When the user refers to a terminal of their own, as in @shell or \"my shell\", use list_terminals and request_terminal.";
const DIRECTORIES_AND_COMMANDS: usize = 1024;

/// Commands the user agreed to in one conversation, with their directory.
#[derive(Clone, Default)]
pub(super) struct Approved(Arc<StdMutex<HashSet<(String, String)>>>);

impl Approved {
    fn contains(&self, entry: &(String, String)) -> bool {
        self.0.lock().is_ok_and(|approved| approved.contains(entry))
    }

    fn insert(&self, entry: (String, String)) {
        if let Ok(mut approved) = self.0.lock() {
            if approved.len() < DIRECTORIES_AND_COMMANDS {
                approved.insert(entry);
            }
        }
    }
}

pub(super) async fn call(
    context: ToolContext<'_>,
    host: &Mutex<EditorToolHost>,
    approved: &Approved,
    tool: &str,
    arguments: Value,
) -> Result<Value> {
    let call = EditorToolCall::parse(tool, arguments)?;
    let dispatch = |call| {
        dispatch_turn_tool(
            host,
            &context.cancelled,
            context.session_id,
            context.turn,
            call,
        )
    };
    if let EditorToolCall::RunInTerminal {
        command,
        terminal: Some(name),
        ..
    } = &call
    {
        // The user handed this shell over, which covers all but what can do harm.
        if name.starts_with(OWN) {
            check_command(command)?;
            if looks_destructive(command) {
                let question = EditorToolCall::ApproveNative {
                    message: format!(
                        "Let Claude Code run this once?\nIt can delete files or run as another user. It runs in your terminal {name:?}, without a sandbox."
                    ),
                    command: Some(command.clone()),
                    lasting: false,
                };
                if dispatch(question).await?["approved"] != true {
                    return Ok(declined());
                }
            }
            return dispatch(call).await;
        }
    }
    if let EditorToolCall::RunInTerminal {
        command, directory, ..
    } = &call
    {
        check_command(command)?;
        let directory = directory.as_deref().unwrap_or(".");
        let entry = (directory.to_string(), command.clone());
        if !approved.contains(&entry) {
            let message = format!(
                "Let Claude Code run this in a terminal you can watch?\nIt runs {}, without a sandbox. Red will not ask again for exactly this command in this conversation.",
                place(Some(directory))
            );
            let question = EditorToolCall::ApproveNative {
                message,
                command: Some(command.clone()),
                lasting: true,
            };
            if dispatch(question).await?["approved"] != true {
                return Ok(declined());
            }
            approved.insert(entry);
        }
    }
    dispatch(call).await
}
```

## shlex 1.3.0, src/bytes.rs

```rust
pub struct Shlex<'a> {
    in_iter: core::slice::Iter<'a, u8>,
    /// The number of newlines read so far, plus one.
    pub line_no: usize,
    /// An input string is erroneous if it ends while inside a quotation or right after an
    /// unescaped backslash.  Since Iterator does not have a mechanism to return an error, if that
    /// happens, Shlex just throws out the last token, ends the iteration, and sets 'had_error' to
    /// true; best to check it after you're done iterating.
    pub had_error: bool,
}

impl<'a> Shlex<'a> {
    pub fn new(in_bytes: &'a [u8]) -> Self {
        Shlex {
            in_iter: in_bytes.iter(),
            line_no: 1,
            had_error: false,
        }
    }

    fn parse_word(&mut self, mut ch: u8) -> Option<Vec<u8>> {
        let mut result: Vec<u8> = Vec::new();
        loop {
            match ch as char {
                '"' => if let Err(()) = self.parse_double(&mut result) {
                    self.had_error = true;
                    return None;
                },
                '\'' => if let Err(()) = self.parse_single(&mut result) {
                    self.had_error = true;
                    return None;
                },
                '\\' => if let Some(ch2) = self.next_char() {
                    if ch2 != '\n' as u8 { result.push(ch2); }
                } else {
                    self.had_error = true;
                    return None;
                },
                ' ' | '\t' | '\n' => { break; },
                _ => { result.push(ch as u8); },
            }
            if let Some(ch2) = self.next_char() { ch = ch2; } else { break; }
        }
        Some(result)
    }

    fn parse_double(&mut self, result: &mut Vec<u8>) -> Result<(), ()> {
        loop {
            if let Some(ch2) = self.next_char() {
                match ch2 as char {
                    '\\' => {
                        if let Some(ch3) = self.next_char() {
                            match ch3 as char {
                                // \$ => $
                                '$' | '`' | '"' | '\\' => { result.push(ch3); },
                                // \<newline> => nothing
                                '\n' => {},
                                // \x => =x
                                _ => { result.push('\\' as u8); result.push(ch3); }
                            }
                        } else {
                            return Err(());
                        }
                    },
                    '"' => { return Ok(()); },
                    _ => { result.push(ch2); },
                }
            } else {
                return Err(());
            }
        }
    }

    fn parse_single(&mut self, result: &mut Vec<u8>) -> Result<(), ()> {
        loop {
            if let Some(ch2) = self.next_char() {
                match ch2 as char {
                    '\'' => { return Ok(()); },
                    _ => { result.push(ch2); },
                }
            } else {
                return Err(());
            }
        }
    }

    fn next_char(&mut self) -> Option<u8> {
        let res = self.in_iter.next().copied();
        if res == Some(b'\n') { self.line_no += 1; }
        res
    }
}

impl<'a> Iterator for Shlex<'a> {
    type Item = Vec<u8>;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(mut ch) = self.next_char() {
            // skip initial whitespace
            loop {
                match ch as char {
                    ' ' | '\t' | '\n' => {},
                    '#' => {
                        while let Some(ch2) = self.next_char() {
                            if ch2 as char == '\n' { break; }
                        }
                    },
                    _ => { break; }
                }
                if let Some(ch2) = self.next_char() { ch = ch2; } else { return None; }
            }
            self.parse_word(ch)
        } else { // no initial character
            None
        }
    }

}

/// Convenience function that consumes the whole byte string at once.  Returns None if the input was
/// erroneous.
pub fn split(in_bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut shl = Shlex::new(in_bytes);
    let res = shl.by_ref().collect();
    if shl.had_error { None } else { Some(res) }
}
```
