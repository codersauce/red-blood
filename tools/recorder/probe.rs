//! Does one thing after the other with a real terminal, and reports it on stderr. `tools/check-tty` runs it in a
//! pseudo-terminal, next to `pkg/tty_check/probe.blood`, which does the same with our package.

use super::recorder::describe;
use crate::event::*;
use crate::{cursor, terminal, ExecutableCommand};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

pub fn run(commands: impl Iterator<Item = String>) {
    for command in commands {
        match command.as_str() {
            "raw" => terminal::enable_raw_mode().unwrap(),
            "cooked" => terminal::disable_raw_mode().unwrap(),
            "kitty" => start_keyboard("\x1b[>1u", "\x1b[<1u"),
            "xterm" => start_keyboard("\x1b[>4;2m", "\x1b[>4m"),
            "plain" => start_keyboard("", ""),
            "size" => match terminal::size() {
                Ok((columns, rows)) => report(format!("size {columns} {rows}")),
                Err(_) => report("size unknown".into()),
            },
            "window" => match terminal::window_size() {
                Ok(size) => report(format!("window {} {} {} {}", size.columns, size.rows, size.width, size.height)),
                Err(_) => report("window unknown".into()),
            },
            "query" => {
                report("querying".into());
                match terminal::supports_keyboard_enhancement() {
                    Ok(supported) => report(format!("keyboard {supported}")),
                    Err(_) => report("keyboard unknown".into()),
                }
            }
            "poll" => {
                report("polling".into());
                let (began, wait) = (Instant::now(), Duration::from_millis(200));
                let found = poll(wait).unwrap();
                report(format!("found {found}, waited {}", began.elapsed() >= wait));
            }
            "wake" => wake(),
            "read" => read_until_q(),
            "pause" => {
                report("pausing".into());
                std::thread::sleep(Duration::from_millis(200));
            }
            "crash" => {
                report("crashing".into());
                panic!("crash");
            }
            _ => panic!("unknown command {command}"),
        }
    }
    report("done".into());
}

fn report(text: String) {
    eprintln!("> {}", text.replace('\n', "\\n"));
}

fn read_until_q() {
    report("reading".into());
    loop {
        let event = read().unwrap();
        let last = matches!(event, Event::Key(KeyEvent { code: KeyCode::Char('q'), .. }));
        report(describe(&InternalEvent::Event(event)));
        if last {
            return;
        }
    }
}

/// Another thread ends a wait of five seconds.
fn wake() {
    let waker = lock_internal_event_reader().waker();
    let waking = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        waker.wake().unwrap();
    });
    let began = Instant::now();
    let found = poll(Duration::from_secs(5)).unwrap();
    report(format!("found {found}, waited {}", began.elapsed() >= Duration::from_secs(5)));
    waking.join().unwrap();
}

/// Starts a keyboard mode. The panic hook is a copy of the one in red's src/main.rs.
fn start_keyboard(start: &'static str, stop: &'static str) {
    std::panic::set_hook(Box::new(move |_| {
        let mut stdout = stdout();
        _ = stdout.execute(terminal::EndSynchronizedUpdate);
        _ = stdout.execute(terminal::EnableLineWrap);
        _ = stdout.write_all(stop.as_bytes());
        _ = stdout.flush();
        _ = write!(stdout, "\x1b]112\x1b\\");
        _ = stdout.execute(DisableBracketedPaste);
        _ = stdout.execute(DisableFocusChange);
        _ = stdout.execute(terminal::LeaveAlternateScreen);
        _ = stdout.execute(cursor::Show);
        _ = terminal::disable_raw_mode();
    }));
    stdout().write_all(start.as_bytes()).unwrap();
    stdout().flush().unwrap();
}
