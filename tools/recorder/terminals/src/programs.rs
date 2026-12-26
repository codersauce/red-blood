//! What happens to real programs in red's terminals: how they start, and who is left when a terminal or red itself ends.
//! Facts instead of times, so that a busy computer gives the same answers. Every case has a thread of its own.
use std::{
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde_json::{json, Value};

use crate::embedded_terminal::{ScreenOptions, SpawnOptions, TerminalColors, TerminalSession};

/// Ignores the hangup, and says so when it's ready. The sleep belongs to its group, and ignores it too.
const STUBBORN: &str = "trap '' HUP; echo pid $$; echo go; while :; do sleep 0.2; done";
/// Red kills after 500 ms what ignores the hangup. Before that, it has to be there.
const TOO_EARLY: Duration = Duration::from_millis(250);
const PATIENCE: Duration = Duration::from_secs(10);

fn options(command: Option<&str>, for_agent: bool) -> SpawnOptions {
    SpawnOptions {
        shell: "/bin/sh".into(),
        command: command.map(String::from),
        cwd: PathBuf::from("/usr"),
        screen: ScreenOptions { cols: 100, rows: 30, scrollback_lines: 1000, colors: TerminalColors::default() },
        for_agent,
    }
}

fn start(command: &str) -> TerminalSession {
    TerminalSession::spawn(options(Some(command), false)).expect("a program")
}

/// Pumps until `done` answers, or returns `None` after a long time.
fn wait<T>(session: &mut TerminalSession, done: impl Fn(&str) -> Option<T>) -> Option<T> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        session.pump();
        if let Some(found) = done(&session.transcript().expect("text").text) {
            return Some(found);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("waited in vain: {}", session.transcript().expect("text").text);
    None
}

/// The number at the end of a line such as "$ pid 123", once "go" follows. A shell also shows the command that will
/// print it, and its prompt can stand before the number.
fn number_after(text: &str, word: &str) -> Option<i32> {
    let mut lines = text.lines().map(str::trim_end);
    let number = lines.find_map(|line| line.rsplit_once(word)?.1.trim().parse().ok())?;
    lines.any(|line| line == "go").then_some(number)
}

fn is_alive(pid: i32) -> bool {
    // SAFETY: kill only takes integers, and signal 0 only asks.
    unsafe { libc::kill(pid, 0) == 0 }
}

fn ends(pid: i32) -> bool {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if !is_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// Whether a program outlives the first moments, and whether it's gone in the end.
fn fate(pid: i32) -> Value {
    std::thread::sleep(TOO_EARLY);
    let stays = is_alive(pid);
    json!({"there after 250 ms": stays, "ends": ends(pid)})
}

fn exit_code(session: &mut TerminalSession) -> Option<u32> {
    let start = Instant::now();
    while start.elapsed() < PATIENCE {
        if let Some(status) = session.pump().exited {
            return Some(status.code);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

fn starting() -> Value {
    let script = "echo $TERM $COLORTERM $TERM_PROGRAM $TERM_PROGRAM_VERSION [$LINES] [$COLUMNS] [$TERMCAP] [$PAGER]; pwd; stty size; \
                  test -t 0 -a -t 1 -a -t 2 && echo three ends; : < /dev/tty && echo controlling; \
                  for fd in 3 4 5 6 7 8 9; do (: <&$fd) 2>/dev/null && echo open $fd; done; echo done";
    let text = |for_agent| {
        let mut session = TerminalSession::spawn(options(Some(script), for_agent)).expect("a program");
        let code = exit_code(&mut session);
        json!([session.transcript().expect("text").text, code])
    };
    json!({"for the user": text(false), "for an agent": text(true)})
}

fn endings() -> Value {
    let code = |command: &str| exit_code(&mut start(command));
    let mut missing = options(None, false);
    missing.shell = "/no/such/shell".into();
    let mut lost = options(Some("pwd"), false);
    lost.cwd = "/no/such/folder".into();
    let mut lost = TerminalSession::spawn(lost).expect("a program");
    exit_code(&mut lost);
    let home = std::env::var("HOME").expect("a home");
    json!({
        "exit 0": code("exit 0"), "exit 7": code("exit 7"), "exit 255": code("exit 255"),
        "ends by a signal": code("kill -TERM $$"), "ends by a kill": code("kill -KILL $$"),
        "a command that isn't there": code("/no/such/program 2>/dev/null"),
        "a shell that isn't there": TerminalSession::spawn(missing).err().map(|error| format!("{error:#}")),
        "a folder that isn't there means the home": lost.transcript().expect("text").text.trim() == home,
    })
}

/// Sizes change while a program prints as fast as it can. In the end it has to know the last one.
fn resizing() -> Value {
    let mut session = start("trap 'stty size; echo seen' WINCH; i=0; while [ $i -lt 20000 ]; do echo line $i; i=$((i+1)); done; echo; echo last $(stty size); exit 3");
    let mut changes = 0;
    wait(&mut session, |text| text.contains("line 10").then_some(()));
    for step in 0..200u16 {
        session.resize(20 + step * 7 % 90, 3 + step * 5 % 40);
        session.pump();
        session.draw(|_, _, _, _| changes += 1);
        std::thread::sleep(Duration::from_millis(1));
    }
    session.resize(77, 21);
    let code = exit_code(&mut session);
    let text = session.transcript().expect("text").text;
    let last = text.lines().rev().find(|line| line.starts_with("last"));
    json!({"exit": code, "last": last, "drawn": changes > 0, "size": [session.size().0, session.size().1]})
}

fn closing() -> Value {
    let close = |command: &str| {
        let mut session = start(command);
        let pid = wait(&mut session, |text| number_after(text, "pid")).expect("a pid");
        drop(session);
        fate(pid)
    };
    let polite = "echo pid $$; echo go; while :; do sleep 0.2; done";
    json!({"a program that ends at the hangup": ends_only(close(polite)), "one that ignores it": close(STUBBORN)})
}

/// Whether it's there after 250 ms depends on the computer when it ends by itself.
fn ends_only(fate: Value) -> Value {
    json!({"ends": fate["ends"]})
}

/// A shell with a program in front, which has a group of its own, and one that the user left in the background.
fn closing_a_shell() -> Value {
    let mut session = TerminalSession::spawn(options(None, false)).expect("a shell");
    let mut enter = |line: &str, wanted: &str| {
        for c in line.chars() {
            session.send_key(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
        }
        session.send_key(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        wait(&mut session, |text| number_after(text, wanted)).expect("a pid")
    };
    let back = enter("sh -c 'trap \"\" HUP; echo back $$; echo go; while :; do sleep 0.2; done' &", "back");
    let front = enter("sh -c 'trap \"\" HUP; echo front $$; echo go; while :; do sleep 0.2; done'", "front");
    let is_busy = session.is_busy();
    drop(session);
    let front = fate(front);
    let stays = is_alive(back);
    // SAFETY: the program was started above. Nobody else would end it.
    unsafe { libc::kill(back, libc::SIGKILL) };
    json!({"busy": is_busy, "in front": front, "in the background, and ignoring the hangup, it stays": stays})
}

/// What an agent's command leaves in the background ends with its terminal.
fn leftovers() -> Value {
    let command = "(trap '' HUP; sleep 100) & echo pid $!; echo go; sleep 0.3; exit 0";
    let mut session = TerminalSession::spawn(options(Some(command), true)).expect("a program");
    let code = exit_code(&mut session);
    let pid = number_after(&session.transcript().expect("text").text, "pid").expect("a pid");
    let stays = is_alive(pid);
    drop(session);
    json!({"exit": code, "there after the command": stays, "after the terminal": fate(pid)})
}

/// Ctrl-C for a program that never reads, whose input is full.
fn stuck() -> Value {
    let mut session = start("stty raw isig; echo ready; exec sleep 100");
    wait(&mut session, |text| text.contains("ready").then_some(()));
    session.paste(&"x".repeat(200_000));
    std::thread::sleep(Duration::from_millis(500));
    session.interrupt();
    json!({"exit": exit_code(&mut session)})
}

/// Another copy of this program holds the terminal, and gets killed.
fn crash() -> Value {
    let hold = |kind: &str| {
        let program = std::env::current_exe().expect("this program");
        let mut holder = Command::new(program).args(["hold", kind]).stdout(Stdio::piped()).spawn().expect("a holder");
        let mut line = String::new();
        std::io::BufRead::read_line(&mut std::io::BufReader::new(holder.stdout.take().expect("output")), &mut line).expect("a line");
        let pid = line.trim().parse().expect("a pid");
        holder.kill().expect("the end");
        holder.wait().expect("the end");
        pid
    };
    let polite = hold("polite");
    let stubborn = hold("stubborn");
    let polite = ends(polite);
    std::thread::sleep(Duration::from_secs(2));
    let stays = is_alive(stubborn);
    // SAFETY: as in closing_a_shell.
    unsafe { libc::kill(stubborn, libc::SIGKILL) };
    json!({"a program that ends at the hangup, ends": polite, "one that ignores it stays": stays})
}

/// The other side of `crash`: says who runs, and waits to be killed.
pub fn hold(kind: &str) {
    let mut session = start(if kind == "stubborn" { STUBBORN } else { "echo pid $$; echo go; while :; do sleep 0.2; done" });
    let pid = wait(&mut session, |text| number_after(text, "pid")).expect("a pid");
    println!("{pid}");
    std::thread::sleep(Duration::from_secs(60));
}

pub fn record() {
    let cases: [(&str, fn() -> Value); 8] = [
        ("starting", starting),
        ("endings", endings),
        ("a resize while a program prints", resizing),
        ("closing a terminal", closing),
        ("closing a shell with programs", closing_a_shell),
        ("what an agent's command leaves behind", leftovers),
        ("Ctrl-C for a program that never reads", stuck),
        ("red itself is killed", crash),
    ];
    let running = cases.map(|(name, case)| (name, std::thread::spawn(case)));
    for (name, case) in running {
        println!("{}", json!({"name": name, "found": case.join().expect("facts")}));
    }
}
