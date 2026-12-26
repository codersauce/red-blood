//! The scenes for `recorder.rs`. Most follow red's own tests in `agent_terminals_tests.rs`.
use super::*;

type Scene = (&'static str, Runner, Vec<Do>);

fn call(name: &'static str, arguments: Value) -> Do {
    Do::Call(SESSION, name, arguments)
}

fn run(command: &str) -> Do {
    call("run_in_terminal", json!({"command": command}))
}

fn run_in(terminal: &str, command: &str) -> Do {
    call("run_in_terminal", json!({"command": command, "terminal": terminal}))
}

/// Its call doesn't wait for it.
fn start_in(terminal: &str, command: &str) -> Do {
    call("run_in_terminal", json!({"command": command, "terminal": terminal, "wait_seconds": 0}))
}

fn read(terminal: &str) -> Do {
    call("read_terminal", json!({"terminal": terminal}))
}

fn read_later(terminal: &str, seconds: u64, lines: usize) -> Do {
    call("read_terminal", json!({"terminal": terminal, "wait_seconds": seconds, "lines": lines}))
}

fn stop(terminal: &str) -> Do {
    call("stop_terminal", json!({"terminal": terminal}))
}

fn print(number: usize, text: &str) -> Do {
    Do::Print(number, text.to_string())
}

/// All of a program's end.
fn end(number: usize, code: u32) -> Vec<Do> {
    vec![Do::Exit(number, code), Do::Close(number)]
}

fn rows(count: usize) -> String {
    (0..count).map(|row| format!("row {row}\r\n")).collect()
}

pub(super) fn scenes() -> Vec<Scene> {
    let one = |steps: Vec<Do>| vec![steps];
    let scenes: Vec<(&'static str, Vec<Vec<Do>>)> = vec![
        ("a_command_ends_and_can_still_be_read", vec![
            vec![run("cargo test"), Do::Wait(100), print(1, "\x1b[32mok\x1b[0m 1\r\n50%\r100%\r\n"), Do::Wait(1000)], end(1, 101),
            vec![Do::Wait(100), read("main"), Do::Wait(1), read_later("main", 60, 1)],
        ]),
        ("a_long_command_goes_on_after_its_call", vec![
            vec![run("npm run dev"), print(1, "ready\r\n"), Do::Wait(29_000), Do::Wait(999), Do::Wait(1), Do::Wait(1),
                read_later("main", 60, 200), Do::Wait(1), stop("main"), print(1, "bye\r\n")], end(1, 1), vec![Do::Wait(1)],
        ]),
        ("stopping_takes_five_seconds_at_most", one(vec![run("trap"), Do::Wait(30_000), stop("main"), Do::Wait(4999), Do::Wait(1), read("main")])),
        ("stopping_the_turn_ends_what_the_agent_waits_for", vec![
            vec![run("npm run dev"), print(1, "ready\r\n"), Do::Wait(30_000), run("cargo test"), Do::Wait(100), Do::StopTurn, Do::Wait(1)],
            end(2, 1), vec![Do::Wait(1), Do::Forget, Do::Wait(1)],
        ]),
        ("a_question_answers_early", vec![
            vec![run("npm init"), print(1, "resolving packages (3/7) "), Do::Wait(1), Do::Wait(1999), Do::Wait(100),
                print(1, "\r\npackage name: (red) "), Do::Wait(1), Do::Wait(1998), Do::Wait(1), Do::Wait(1), read("main"),
                read_later("main", 10, 5), print(1, "\r\nmore"), Do::Wait(3000)], end(1, 0),
        ]),
        ("only_its_own_terminals", one(vec![run("npm run dev"), Do::Call("other", "read_terminal", json!({"terminal": "main"})),
            Do::Call("other", "stop_terminal", json!({"terminal": "main"})), Do::Call("other", "run_in_terminal", json!({"command": "ls"})),
            read("mian"), read("a \"b\""), run_in("no spaces", "ls"), run_in("", "ls"), run_in(" padded ", "ls"), run_in(&"x".repeat(40), "ls")])),
        ("a_name_is_used_again", vec![
            vec![run_in("tests", "cargo test"), print(1, "one failed\r\n"), Do::Wait(1), run_in("tests", "ls"), run("npm run dev")],
            end(1, 101), vec![Do::Wait(1), run_in("tests", "cargo test"), print(3, "all passed\r\n"), Do::Wait(1)], end(3, 0),
            vec![Do::Wait(1), read("tests")],
        ]),
        ("the_one_idle_longest_gets_another_name", vec![
            ["a", "b", "c", "d"].map(|name| run_in(name, "sleep 60")).to_vec(), vec![run_in("e", "ls"), run("ls")],
            end(3, 0), vec![Do::Wait(5)], end(2, 0), vec![Do::Wait(5), run_in("e", "ls"), read("c"), print(5, "listed\r\n")], end(5, 0),
            vec![read("e"), read("b"), run("pwd"), run("pwd")],
        ]),
        ("eight_at_once", vec![
            (0..4).map(|at| run_in(&format!("t{at}"), "sleep 60")).collect(),
            (0..5).map(|at| Do::Call("other", "run_in_terminal", json!({"command": "sleep 60", "terminal": format!("o{at}")}))).collect(),
            vec![run("ls"), Do::Lose, Do::Wait(1), Do::Wait(1)], end(1, 1), end(6, 0), vec![Do::Wait(1), Do::Wait(1)],
        ]),
        ("names_without_a_wish", vec![vec![run("a"), run("b"), run("c")], end(2, 0), vec![run("d")], end(1, 0), vec![run("e")]]),
        ("a_waiting_call_hears_about_the_last_command", vec![
            vec![run("make"), print(1, "made\r\n")], end(1, 0), vec![read_later("main", 30, 200), run("make"), print(2, "again\r\n")], end(2, 2),
        ]),
        ("a_window_takes_the_command_over", vec![
            vec![run("cargo test"), print(1, "one\r\n"), Do::Wait(10), Do::Show("main"), print(1, "two\r\n")], end(1, 0),
            vec![Do::Wait(10), run("cargo test"), print(2, "three\r\n"), Do::Wait(1), Do::Hide("main"), print(2, "four\r\n"), Do::Wait(1)], end(2, 1),
            vec![Do::Wait(1), run("cargo test"), print(3, "five\r\n"), Do::Wait(1), read("main"), Do::Show("main"), Do::Wait(1)],
        ]),
        ("a_deleted_terminal_was_stopped", vec![
            vec![run("sleep 60"), print(1, "zzz\r\n"), Do::Show("main"), Do::Wait(1), Do::Delete("main"), Do::Wait(1), read("main"),
                run("ls"), print(2, "listed\r\n")], end(2, 0), vec![Do::Show("main"), Do::Delete("main"), run("ls"), Do::Wait(1)],
        ]),
        ("control_changes_hands", vec![
            vec![run("npm init"), print(1, "name? "), Do::Wait(10), Do::Show("main"), Do::Type("main", "no"), Do::Take("main"),
                Do::Wait(10), Do::Type("main", "red\n"), print(1, "red\r\nversion? "), Do::Wait(10_000), read("main"), stop("main"),
                read_later("main", 60, 200), Do::Wait(1), Do::StopTurn, Do::Wait(1), read_later("main", 60, 200), Do::Wait(1),
                Do::Return("main"), Do::Wait(1), read("main"), Do::Wait(2000), Do::Take("main"), Do::Wait(1)], end(1, 0),
            vec![Do::Wait(1), read("main"), Do::Take("main")],
        ]),
        ("returned_without_a_reader", one(vec![start_in("main", "npm init"), Do::Show("main"), Do::Take("main"), Do::Wait(1), Do::Return("main"),
            Do::Wait(1), Do::Wait(1), read("main"), read("main"), Do::Take("main"), Do::Return("main"), read("main")])),
        ("the_users_shell_in_an_idle_terminal", vec![
            vec![run("make"), Do::Show("main"), print(1, "made it\r\n")], end(1, 4),
            vec![Do::Wait(1), read_later("main", 3, 200), Do::Shell("main"), print(2, "$ "), Do::Type("main", "echo mine\n"),
                print(2, "echo mine\r\nmine\r\n$ "), read("main"), Do::Wait(1), run_in("main", "ls"), stop("main"), read_later("main", 60, 200),
                Do::Wait(3000), Do::Return("main"), Do::Exit(2, 129), Do::Wait(1), read("main"), run("make"), Do::Wait(1)],
        ]),
        ("the_users_shell_outlives_the_conversation", vec![
            vec![run("make"), Do::Show("main")], end(1, 0), vec![Do::Wait(1), Do::Shell("main"), print(2, "$ "), Do::Wait(1), Do::Lose, Do::Wait(1),
                Do::Wait(1)],
        ]),
        ("the_users_shell_when_red_forgets_the_agent", vec![
            vec![run("make"), Do::Show("main"), run_in("server", "serve"), run_in("done", "ls")], end(1, 0), end(3, 0),
            vec![Do::Wait(1), Do::Shell("main"), Do::Forget, Do::Wait(1), Do::Wait(1)],
        ]),
        ("the_address_of_a_server", vec![
            vec![run("npm run dev"), print(1, "  Local:   http://127.0.0.1:5173/app.\r\n"), Do::Wait(1), Do::Wait(298), Do::Wait(1), Do::Wait(300),
                print(1, "http://localhost:80/\r\n"), Do::Wait(400)], end(1, 0),
            vec![Do::Wait(1), run("npm run dev"), print(2, "nowhere\r\n"), Do::Wait(400), print(2, "on http://0.0.0.0:8000.\r\n"), Do::Wait(299), Do::Wait(2)],
        ]),
        ("long_output_keeps_its_start", vec![
            vec![run("seq"), print(1, &rows(1500)), Do::Wait(1)], end(1, 0), vec![Do::Wait(1), read("main"), read_later("main", 0, 1), read_later("main", 0, 5000),
                run("seq"), print(2, &rows(2500)), read_later("main", 0, 3), Do::Wait(1)], end(2, 3), vec![Do::Wait(1), read_later("main", 0, 5000)],
        ]),
        ("long_lines_and_names", vec![
            vec![run("printf 'a rather long command line that does not fit into a title or a message' | sort"), print(1, &"wide ".repeat(300))],
            end(1, 7), vec![Do::Wait(1), run("first\nsecond"), Do::Wait(2)], end(2, 0),
        ]),
        ("output_can_come_after_the_exit", one(vec![run("tail"), print(1, "early\r\n"), Do::Exit(1, 0), print(1, "late\r\n"), Do::Wait(10), Do::Close(1),
            Do::Wait(300), read("main")])),
        ("a_program_lost_without_an_exit", one(vec![run("tail"), print(1, "early\r\n"), Do::Wait(1), Do::Close(1), Do::Wait(300), read("main")])),
        ("a_program_that_redraws_the_screen", vec![
            vec![run("top"), print(1, "\x1b[2J\x1b[Hframe 1\r\n\x1b[Hframe 2\r\n"), Do::Wait(1), read("main"), print(1, "\x1b[?1049hfull"), Do::Wait(1), read("main")],
            end(1, 0), vec![Do::Wait(1), run("ls"), print(2, "listed\r\n")], end(2, 0),
        ]),
    ];
    let mut all = Vec::new();
    for (name, steps) in scenes {
        let steps: Vec<Do> = steps.into_iter().flatten().collect();
        all.push((name, Runner::Provider, steps.clone()));
        all.push((name, Runner::Red, steps));
    }
    all
}

fn pick<T: Clone>(random: &mut Random, all: &[T]) -> T {
    all[random.below(all.len())].clone()
}

/// `waits` says whether a call has no answer yet, and `programs` how many have started.
pub(super) fn random_step(random: &mut Random, waits: bool, programs: usize) -> Do {
    const NAMES: [&str; 6] = ["main", "main", "main-2", "a", "b", "c"];
    const COMMANDS: [&str; 6] = ["ls", "cargo test", "npm run dev", "npm init", "sleep 60", "a command with so many words that a title has to leave some of them out"];
    const TEXTS: [&str; 9] = ["text\r\n", "Proceed? ", "http://localhost:3000/x\r\n", "\x1b[31merror: no luck\x1b[0m\r\n", "50%\r100%", "Password: ", "\r\n",
        "\x1b[2J\x1b[Hframe", "some more words than fit into a narrow window, so that they have to wrap somewhere in the middle of the line\r\n"];
    let name = pick(random, &NAMES);
    let session = if random.below(12) == 0 { "other" } else { SESSION };
    // Mostly one of the last.
    let program = programs.saturating_sub(random.below(3)).max(1);
    match random.below(100) {
        0..=22 => Do::Wait(pick(random, &[1, 10, 100, 250, 299, 300, 1000, 1999, 2000, 2001, 5000, 31_000])),
        23..=38 => {
            let mut arguments = json!({"command": pick(random, &COMMANDS), "wait_seconds": pick(random, &[0, 1, 30])});
            if random.below(3) > 0 {
                arguments["terminal"] = json!(name);
            }
            Do::Call(session, "run_in_terminal", arguments)
        }
        39..=46 => Do::Call(session, "read_terminal", json!({"terminal": name, "wait_seconds": pick(random, &[0, 0, 2, 10]), "lines": pick(random, &[1, 5, 200])})),
        47..=49 => Do::Call(session, "stop_terminal", json!({"terminal": name})),
        50..=64 => Do::Print(program, pick(random, &TEXTS).to_string()),
        65..=73 => Do::Exit(program, pick(random, &[0, 0, 1, 101, 130])),
        74..=78 => Do::Close(program),
        79..=83 => Do::Show(name),
        84 => Do::Hide(name),
        85 if random.below(2) == 0 => Do::Delete(name),
        85..=88 => Do::Take(name),
        89..=90 => Do::Return(name),
        91..=93 => Do::Shell(name),
        94..=97 => Do::Type(name, pick(random, &["x", "yes\n", "\n"])),
        98 if waits => Do::StopTurn,
        99 if random.below(8) == 0 => pick(random, &[Do::Lose, Do::Forget]),
        _ => Do::Wait(1),
    }
}
