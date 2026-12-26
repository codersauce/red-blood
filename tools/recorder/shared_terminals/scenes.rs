//! The scenes for `recorder.rs`. Most follow red's own tests in `shared_terminals_tests.rs`, which wait for a real shell.
use super::*;

type Scene = (&'static str, Setting, Vec<Do>);

const MARKS: Kind = Kind { marks: true, ..PLAIN };
const SILENT: Kind = Kind { echoes: false, ..PLAIN };

fn typed(text: &str) -> Do {
    Do::Type("shell", text.to_string())
}

fn call(name: &'static str, arguments: Value) -> Do {
    Do::Call(SESSION, name, arguments)
}

fn run(command: &str) -> Do {
    call("run_in_terminal", json!({"command": command, "terminal": "@shell"}))
}

fn read() -> Do {
    call("read_terminal", json!({"terminal": "@shell"}))
}

fn read_later(seconds: u64, lines: usize) -> Do {
    call("read_terminal", json!({"terminal": "@shell", "wait_seconds": seconds, "lines": lines}))
}

fn stop() -> Do {
    call("stop_terminal", json!({"terminal": "@shell"}))
}

fn list() -> Do {
    call("list_terminals", json!({}))
}

fn request(access: &str) -> Do {
    call("request_terminal", json!({"terminal": "@shell", "access": access}))
}

fn of(kind: Kind) -> Setting {
    Setting { kinds: vec![kind], ..Setting::default() }
}

/// Long enough for a line to be typed and for a short command to end.
fn done() -> Vec<Do> {
    [20, 180, 400, 40, 300, 300, 600].map(Do::Wait).to_vec()
}

fn scene(parts: Vec<Vec<Do>>) -> Vec<Do> {
    std::iter::once(Do::Open(None)).chain(parts.into_iter().flatten()).collect()
}

pub(super) fn scenes() -> Vec<Scene> {
    let usual = Setting::default;
    let hand_over = || Do::HandOver("shell");
    let back = || Do::TakeBack("shell");
    let mut all: Vec<Scene> = vec![
        ("sees_a_name_and_a_folder_until_the_user_agrees", usual(), scene(vec![
            vec![typed("echo sesame\n"), list(), read(), run("ls"), request("run"), Do::Answer(None), read(), request("read"),
                Do::Mention("go on".into()), request("read"), Do::Answer(Some(TerminalAccess::Read)), read(), run("ls"), request("read")],
        ])),
        ("a_question_can_hand_it_over", usual(), scene(vec![
            vec![request("run"), Do::Answer(Some(TerminalAccess::Run)), run("ls")], done(), vec![list(), request("read")],
        ])),
        ("a_mention_lets_the_agent_read_and_no_more", usual(), scene(vec![
            vec![typed("echo look\n"), Do::Mention("what went wrong in @shell?".into()), Do::Send(SESSION), Do::Send(SESSION), read(),
                run("ls"), typed("echo mine\n"), back(), read()],
        ])),
        ("mentions_are_forgotten_and_found", usual(), scene(vec![
            vec![Do::Mention("@SHELL".into()), Do::Forget, Do::Send(SESSION), Do::Open(None), Do::Open(Some("npm run dev")),
                Do::Mention("@terminal and @shell-2, @nothing, @npm".into()), Do::Send(SESSION), Do::Mention("@shell".into()), Do::Send("other"),
                Do::Mention("@shell @npm".into()), Do::Send(SESSION), list()],
        ])),
        ("runs_whole_lines_until_it_is_taken_back", usual(), scene(vec![
            vec![typed("half a tho"), hand_over(), typed("ught\n"), run("cd /")], done(),
            vec![run("ask")], done(), vec![run("ls"), back(), typed("on\n"), run("ls"), read()], done(), vec![read()],
        ])),
        ("nothing_runs_if_the_prompt_does_not_show_the_line", of(SILENT), scene(vec![
            vec![hand_over(), run("echo unseen")], done(), vec![Do::Wait(1000), Do::Wait(1000), Do::Wait(1000), run("a\nb"), run("echo !!")],
        ])),
        ("sharing_ends_with_the_conversation", usual(), scene(vec![
            vec![hand_over(), Do::Mention("@shell".into()), Do::Send("other"), run("serve"), Do::Wait(500), Do::Lose, typed("echo free\n")],
        ])),
        ("the_conversation_ends_while_a_line_is_typed", usual(), scene(vec![
            vec![hand_over(), run("ls"), Do::Wait(10), Do::Lose, Do::Wait(600), typed("echo free\n")],
        ])),
        ("a_question_of_the_shell_itself_is_for_the_user", usual(), scene(vec![
            vec![hand_over(), run("read Which color? ")], done(), vec![Do::Wait(1000), Do::Wait(1000), run("echo sneaky"), back(), typed("teal\n")], done(),
        ])),
        ("never_starts_once_taken_back", usual(), scene(vec![
            vec![hand_over(), run("echo misplaced"), back(), typed("echo mine\n"), Do::Wait(600), Do::Wait(600), back(), hand_over(), typed("x")],
            vec![typed("d"), run("echo misplaced"), Do::Wait(200), Do::Wait(200), back(), typed("echo mine\n")], done(),
        ])),
        ("never_starts_once_the_turn_is_stopped", usual(), scene(vec![
            vec![typed("draft"), hand_over(), run("echo misplaced"), Do::StopTurn], done(),
            vec![run("echo misplaced"), Do::Wait(200), Do::Wait(100), Do::StopTurn], done(), vec![run("echo fine")], done(),
        ])),
        ("never_starts_once_the_agent_stops_it", usual(), scene(vec![
            vec![typed("draft"), hand_over(), run("echo misplaced"), stop()], done(),
            vec![run("echo misplaced"), Do::Wait(20), stop()], done(), vec![stop()],
        ])),
        ("the_turn_stops_while_a_command_runs", usual(), scene(vec![
            vec![hand_over(), run("serve")], done(), vec![Do::StopTurn], done(), vec![run("serve")], done(), vec![read_later(30, 5), back(), Do::StopTurn, Do::Wait(10), typed("\x03")], done(),
        ])),
        ("waits_for_a_slow_prompt", of(Kind { slow: 300, ..PLAIN }), scene(vec![
            vec![typed("draft"), hand_over(), run("echo fine")], done(), done(),
        ])),
        ("waits_for_a_very_slow_prompt", of(Kind { slow: 1400, ..PLAIN }), scene(vec![
            vec![typed("draft"), hand_over(), run("echo fine")], done(), done(),
        ])),
        ("hears_that_it_runs_only_once_it_does", usual(), scene(vec![
            vec![hand_over(), call("run_in_terminal", json!({"command": "serve", "terminal": "@shell", "wait_seconds": 0})), Do::Wait(100), Do::Wait(400), Do::Wait(10)],
        ])),
        ("text_before_a_read_is_no_prompt", usual(), scene(vec![
            vec![hand_over(), run("read Enter a value ")], done(), vec![Do::Wait(1000), run("echo sneaky"), back(), typed("teal\n")], done(),
            vec![typed("read\n"), hand_over(), run("echo y")], done(),
        ])),
        ("a_prompt_that_changes_still_says_it_is_back", of(Kind { folder_in_prompt: true, ..PLAIN }), scene(vec![
            vec![hand_over(), run("cd /")], done(), vec![run("cd home")], done(),
        ])),
        ("a_shell_that_ends_answers_the_agent", usual(), scene(vec![vec![hand_over(), Do::Wait(1500), run("exit")], done(), vec![list()]])),
        ("a_shell_that_ends_early_answers_too", usual(), scene(vec![vec![hand_over(), run("ls"), Do::Act(1, Program::Ends(3))], done(), vec![list(), read()]])),
        ("closing_the_terminal_answers_the_agent", usual(), scene(vec![
            vec![hand_over(), run("serve")], done(), vec![read_later(30, 5), Do::Close("shell"), list(), run("ls")],
        ])),
        ("output_cannot_pose_as_marks", usual(), scene(vec![vec![hand_over(), run("forge")], done(), vec![run("forge")], done(), vec![run("echo two")], done()])),
        ("output_cannot_pose_as_the_marks_of_a_shell_that_has_them", of(MARKS), scene(vec![
            vec![hand_over(), run("forge")], done(), vec![run("false")], done(), vec![run("ask")], done(), vec![Do::Wait(2000), stop()], done(),
        ])),
        ("exit_codes_come_from_marks", of(MARKS), scene(vec![
            vec![typed("false\n"), hand_over(), run("echo one")], done(), vec![run("false")], done(), vec![run("read Name: ")], done(),
            vec![Do::Wait(2000), read(), back(), read(), typed("x\n")], done(), vec![read()],
        ])),
        ("another_program_right_after_the_end", of(MARKS), scene(vec![
            vec![hand_over(), run("ask")], done(), vec![Do::Act(1, Program::Returns), Do::Act(1, Program::Prints("n\r\n\x1b]133;D;0\x07\x1b]133;A\x07$ ".into())),
                Do::Act(1, Program::Starts), Do::Wait(100), run("ls"), Do::Act(1, Program::Returns), Do::Wait(10), run("ls")], done(),
        ])),
        ("a_question_that_looks_like_the_prompt", of(MARKS), scene(vec![
            vec![hand_over(), run("read")], done(), vec![Do::Act(1, Program::Prints("$ ".into())), Do::Wait(1000), run("echo sneaky"), back(), typed("x\n")], done(),
        ])),
        ("another_program_never_gets_the_line", usual(), scene(vec![vec![typed("exec cat\n"), hand_over(), run("echo agent"), read()]])),
        ("a_command_is_no_shell", usual(), vec![
            Do::Open(Some("npm run dev")), Do::HandOver("npm"), Do::Call(SESSION, "run_in_terminal", json!({"command": "ls", "terminal": "@npm"})),
            Do::Call(SESSION, "stop_terminal", json!({"terminal": "@npm"})), Do::Call(SESSION, "read_terminal", json!({"terminal": "@NPM", "wait_seconds": 5})),
        ]),
        ("the_clipboard_stays_the_users", usual(), scene(vec![
            vec![hand_over(), run("ls")], done(), vec![run("ask")], done(), vec![back(), typed("one\n")], done(), vec![typed("echo two\n")], done(),
            vec![hand_over(), run("ask")], done(), vec![back(), back(), typed("y\n")], done(), vec![typed("echo\n")], done(),
        ])),
        ("calls_that_cannot_be", usual(), scene(vec![
            vec![hand_over(), call("run_in_terminal", json!({"command": "ls", "terminal": "@shell", "directory": "sub"})), run("^a^b"), run("   "),
                call("run_in_terminal", json!({"command": "ls", "terminal": "@none"})), Do::Call("other", "request_terminal", json!({"terminal": "shell", "access": "read"})),
                Do::Call("other", "read_terminal", json!({"terminal": "@shell"})), stop(), run("  ls  ")], done(),
        ])),
        ("long_output_is_clipped", usual(), scene(vec![
            vec![hand_over(), run("many")], done(), vec![read(), read_later(0, 3), read_later(0, 100_000)],
        ])),
        ("several_calls_wait", usual(), scene(vec![
            vec![hand_over(), run("serve")], done(), vec![read_later(1, 5), read_later(3, 5), read(), Do::Wait(1000), Do::Wait(2000), stop()], done(),
        ])),
        ("a_shell_with_bracketed_pastes", of(Kind { brackets: true, ..MARKS }), scene(vec![vec![typed("dr"), hand_over(), run("echo it's $HOME")], done()])),
        ("a_line_that_wraps", Setting { size: (44, 24), ..usual() }, scene(vec![vec![hand_over(), run(&format!("echo {}", "long words ".repeat(12)))], done(), vec![read()]])),
        ("without_motion", Setting { still: true, ..usual() }, scene(vec![vec![typed("x"), hand_over(), run("ls")], done(), vec![run("read Go on? ")], done(), vec![Do::Wait(2000), back()]])),
        ("a_question_that_changes", of(Kind { ..PLAIN }), scene(vec![
            vec![hand_over(), run("ask")], done(), vec![read_later(20, 9), Do::Wait(1000), Do::Act(1, Program::Prints("\r\nPassword: ".into())), Do::Wait(300), Do::Wait(2100)],
        ])),
    ];
    // Nothing that a shell prints by itself may count as the line.
    all.push(("text_between_the_prompt_and_the_line", usual(), scene(vec![
        vec![hand_over(), run("ls"), Do::Act(1, Program::Prints(" [done]".into()))], done(), vec![Do::Wait(1000), Do::Wait(1000)],
    ])));
    all
}

fn pick<T: Clone>(random: &mut Random, all: &[T]) -> T {
    all[random.below(all.len())].clone()
}

pub(super) fn random_setting(random: &mut Random) -> Setting {
    let kind = |random: &mut Random| Kind {
        marks: random.below(2) == 0,
        echoes: random.below(8) > 0,
        folder_in_prompt: random.below(3) == 0,
        slow: pick(random, &[0, 0, 0, 100, 400, 1500]),
        brackets: random.below(3) == 0,
    };
    Setting {
        size: pick(random, &[(130, 24), (60, 24), (44, 18)]),
        still: random.below(4) == 0,
        kinds: vec![kind(random), kind(random)],
    }
}

/// `waits` says whether a call has no answer yet, and `asked` whether the user has a question to answer.
pub(super) fn random_step(random: &mut Random, waits: bool, asked: bool, shells: usize) -> Do {
    const COMMANDS: [&str; 14] = ["ls", "echo hello there", "false", "ask", "serve", "read Name: ", "read Enter it ", "cd /", "cd home", "forge", "quiet", "many", "exit",
        "echo some more words than fit into a small window, so that they wrap"];
    let name = if shells > 1 { pick(random, &["shell", "shell-2"]) } else { "shell" };
    let at = format!("@{name}");
    let session = if random.below(12) == 0 { "other" } else { SESSION };
    if asked && random.below(3) > 0 {
        return Do::Answer(pick(random, &[None, Some(TerminalAccess::Read), Some(TerminalAccess::Run)]));
    }
    match random.below(100) {
        0..=33 => Do::Wait(pick(random, &[1, 10, 29, 30, 100, 150, 200, 399, 400, 500, 1000, 1999, 2000, 5000, 31_000])),
        34..=52 => {
            let mut command = pick(random, &COMMANDS);
            if command == "exit" && random.below(4) > 0 {
                command = "ls";
            }
            Do::Call(session, "run_in_terminal", json!({"command": command, "terminal": at, "wait_seconds": pick(random, &[0, 1, 30])}))
        }
        53..=58 => Do::Call(session, "read_terminal", json!({"terminal": at, "wait_seconds": pick(random, &[0, 0, 2, 10]), "lines": pick(random, &[1, 5, 200])})),
        59..=62 => Do::Call(session, "stop_terminal", json!({"terminal": at})),
        63 => Do::Call(session, "list_terminals", json!({})),
        64..=67 if !asked => Do::Call(session, "request_terminal", json!({"terminal": at, "access": pick(random, &["read", "run"])})),
        64..=75 => Do::HandOver(name),
        76..=78 => Do::TakeBack(name),
        79..=80 => Do::Mention(format!("look at {at}")),
        81 => Do::Send(session),
        82 if waits => Do::StopTurn,
        83 => Do::Forget,
        84 if shells < 3 => Do::Open(None),
        85 => Do::Act(1 + random.below(shells), Program::Prints(pick(random, &["late\r\n", "Sure? ", "$ ", "\x1b]133;D;0\x07"]).into())),
        86 if random.below(4) == 0 => Do::Close(name),
        _ => Do::Type(name, pick(random, &["x", "\n", "echo mine\n", "y\n", "\x03", "draft"]).to_string()),
    }
}
