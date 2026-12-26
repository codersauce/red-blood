//! Stand-ins for the programs in red's terminals. This isn't part of red: `tools/recorder/copy-terminals` puts it at
//! `src/embedded_terminal/session/recorder.rs` and calls it from the five places where a session starts, asks or ends a
//! program. A recording says what the programs do, so it's the same every time, and nothing runs.
use std::cell::RefCell;

use serde_json::{json, Value};

use super::super::input::Writer;
use super::*;
use crate::editor::recorder::terminals::Program;

/// Above every number that a system gives to a process, so no signal could reach one.
const FIRST_PROCESS: i32 = 1 << 30;

struct StandIn {
    output: Option<SyncSender<Vec<u8>>>,
    exit: Option<mpsc::Sender<ExitStatus>>,
    typed: Writer,
    /// The program of the terminal's first process.
    name: OsString,
    folder: PathBuf,
    /// Another program is in front of the first one.
    is_covered: bool,
    edits_line: bool,
}

#[derive(Default)]
struct StandIns {
    programs: Vec<StandIn>,
    /// What red did with each of them, with their numbers from 1.
    asked: Vec<(usize, Value)>,
}

thread_local! {
    static STAND_INS: RefCell<Option<StandIns>> = const { RefCell::new(None) };
}

/// From now on, this thread's terminals get stand-ins.
pub fn enable() {
    STAND_INS.set(Some(StandIns::default()));
}

impl StandIns {
    /// Input first, so that the order stays right.
    fn note(&mut self, program: usize, what: Value) {
        self.collect_input();
        self.asked.push((program, what));
    }

    fn collect_input(&mut self) {
        for (index, program) in self.programs.iter().enumerate() {
            let typed = program.typed.take();
            if !typed.is_empty() {
                // One character for each byte.
                let text: String = typed.into_iter().map(char::from).collect();
                self.asked.push((index + 1, json!({ "input": text })));
            }
        }
    }
}

/// The number of a stand-in, from the number of its process or its group.
fn number_of(process: i64) -> Option<usize> {
    let number = usize::try_from(process - i64::from(FIRST_PROCESS)).ok()? / 2;
    STAND_INS.with_borrow(|all| all.as_ref().is_some_and(|all| number < all.programs.len()).then_some(number + 1))
}

/// Starts a stand-in, unless real programs run in this thread.
pub(super) fn start(options: &SpawnOptions, (cols, rows): (u16, u16)) -> Option<Process> {
    STAND_INS.with_borrow_mut(|all| {
        let all = all.as_mut()?;
        let (input, typed) = Input::new();
        // Everything a step prints has to fit, because nobody reads until its end.
        let (output_tx, output) = mpsc::sync_channel(1024);
        let (exit_tx, exit) = mpsc::channel();
        let shell = std::path::Path::new(&options.shell);
        all.programs.push(StandIn {
            output: Some(output_tx),
            exit: Some(exit_tx),
            typed,
            name: shell.file_name().unwrap_or_default().to_owned(),
            folder: options.cwd.clone(),
            is_covered: false,
            edits_line: false,
        });
        let number = all.programs.len();
        let (shell, command, folder) = (&options.shell, &options.command, options.cwd.to_string_lossy());
        all.note(number, json!({"run": {"shell": shell, "command": command, "folder": folder, "size": [cols, rows],
            "history": options.screen.scrollback_lines, "for_agent": options.for_agent}}));
        Some(Process {
            output: Output::Pty(output),
            exit,
            host: Host::Pty {
                master: Box::new(Master { number }),
                input,
                killer: Box::new(Killer),
                pid: Some((FIRST_PROCESS + 2 * (number as i32 - 1)) as u32),
                interactive: options.command.is_none(),
                for_agent: options.for_agent,
            },
        })
    })
}

/// Lets a program do something. `number` 0 is the one that started last.
pub fn act(number: usize, does: Program) -> anyhow::Result<()> {
    STAND_INS.with_borrow_mut(|all| {
        let programs = &mut all.as_mut().context("no stand-ins in this thread")?.programs;
        let number = if number == 0 { programs.len() } else { number };
        let program = number.checked_sub(1).and_then(|at| programs.get_mut(at)).context("no such program")?;
        match does {
            Program::Prints(text) => {
                if let Some(output) = &program.output {
                    // Red has closed the terminal if this fails.
                    let _ = output.try_send(text.into_bytes());
                }
            }
            Program::Ends(code) => {
                if let Some(exit) = program.exit.take() {
                    let _ = exit.send(ExitStatus { code });
                }
                program.output = None;
            }
            Program::Starts => program.is_covered = true,
            Program::Returns => program.is_covered = false,
            Program::Becomes(name) => program.name = name.into(),
            Program::EditsLine(edits) => program.edits_line = edits,
            Program::MovesTo(folder) => program.folder = folder.into(),
        }
        Ok(())
    })
}

/// What red did with the programs since the last call.
pub fn asked() -> Vec<(usize, Value)> {
    STAND_INS.with_borrow_mut(|all| {
        let Some(all) = all else {
            return Vec::new();
        };
        all.collect_input();
        std::mem::take(&mut all.asked)
    })
}

/// Whether it was a stand-in, which only takes note.
pub(super) fn hang_up(process: Option<u32>) -> bool {
    let number = process.and_then(|process| number_of(process.into()));
    if let Some(number) = number {
        STAND_INS.with_borrow_mut(|all| all.as_mut().unwrap().note(number, json!("stop")));
    }
    number.is_some()
}

pub(super) fn program_name(process: u32) -> Option<OsString> {
    match number_of(process.into()) {
        Some(number) => Some(with(number, |program| program.name.clone())),
        None => super::program_name(process),
    }
}

pub(super) fn working_directory(process: u32) -> Option<PathBuf> {
    match number_of(process.into()) {
        Some(number) => Some(with(number, |program| program.folder.clone())),
        None => super::working_directory(process),
    }
}

fn with<T>(number: usize, ask: impl FnOnce(&StandIn) -> T) -> T {
    STAND_INS.with_borrow(|all| ask(&all.as_ref().unwrap().programs[number - 1]))
}

struct Master {
    number: usize,
}

impl MasterPty for Master {
    fn resize(&self, size: PtySize) -> anyhow::Result<()> {
        let what = json!({"resize": [size.cols, size.rows]});
        STAND_INS.with_borrow_mut(|all| all.as_mut().unwrap().note(self.number, what));
        Ok(())
    }

    fn process_group_leader(&self) -> Option<libc::pid_t> {
        let first = FIRST_PROCESS + 2 * (self.number as i32 - 1);
        Some(first + i32::from(with(self.number, |program| program.is_covered)))
    }

    fn get_termios(&self) -> Option<nix::sys::termios::Termios> {
        // SAFETY: all-zero bytes are a valid value of this plain C struct.
        let mut modes: libc::termios = unsafe { std::mem::zeroed() };
        if !with(self.number, |program| program.edits_line) {
            modes.c_lflag |= libc::ICANON;
        }
        Some(modes.into())
    }

    fn get_size(&self) -> anyhow::Result<PtySize> {
        anyhow::bail!("a stand-in has no size")
    }

    fn try_clone_reader(&self) -> anyhow::Result<Box<dyn Read + Send>> {
        anyhow::bail!("a stand-in has no reader")
    }

    fn take_writer(&self) -> anyhow::Result<Box<dyn std::io::Write + Send>> {
        anyhow::bail!("a stand-in has no writer")
    }

    fn as_raw_fd(&self) -> Option<std::os::fd::RawFd> {
        None
    }

    fn tty_name(&self) -> Option<PathBuf> {
        None
    }
}

/// Red ends programs through their groups, and this only fills the place.
#[derive(Debug)]
struct Killer;

impl ChildKiller for Killer {
    fn kill(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        Box::new(Killer)
    }
}
