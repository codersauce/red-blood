model: ada
effort: xhigh
kind: signatures
write: red/terminal/programs/
write: red/terminal/package.blood
check: blood check && blood lint red/terminal

# Design how red starts, feeds and ends the programs in its terminals

red gets terminals: a window with a shell or a program in it. This task is the half that deals with processes. Declare `red/terminal/programs/` (namespace `red.terminal.programs`) with all types and functions, their doc comments, and the tests. The bodies come in the next job, which will be yours too, so they call `todo.port("src/embedded_terminal/session.rs:LINE NAME")`. The other half, the screen, needs Ghostty's library and lives in `red/emulator` later. It sits on top of what you design, and is the only caller besides the tests.

**What there is**

- The Rust at the end of this file. `rust/red` is still at an older commit without terminals, so don't look for them there. Rust red uses the crate `portable-pty`, whose relevant parts are there as well.
- `red/system/children/` runs all other programs of the port, with one worker for all of them: `README.md`, then `service.blood`, `driver.blood`, `launch.blood`, `descriptors.blood`, `stopping.blood`. Terminals get a small worker of their own, because they need other things: a new session, one descriptor for both directions, sizes, signals to the group in front. Take over its patterns and helpers where they fit. Where a private helper there would be useful, say so in your reply, and don't change that folder.
- `probes/ptyprobe/main.blood` works on macOS: it opens a terminal, starts a shell with `posix_spawn` in a new session, waits with Blood's poller, resizes, and shows Ctrl-C.
- `red/terminal/input.blood` is the queue of what waits for a program, done and tested. `red/terminal/terminal.blood` has `SpawnOptions` and `ExitStatus`.
- `red/terminal/fixtures/programs.jsonl` says what Rust red does with real programs. The recorder is `tools/recorder/terminals/src/programs.rs`.

**What the screen needs from you**

- Start a program with `SpawnOptions` at a size. A failure has the Rust's wording.
- Take output in chunks, without waiting. Told apart: nothing yet, and nothing any more. The most that can wait is 16 chunks of 64 KiB, and then the program has to wait, not red's memory grow. The caller stops after 6 ms by itself.
- Input from the user (16 MiB may wait) and answers (64 KiB), and Ctrl-C, Ctrl-\ and Ctrl-Z for a program that never reads.
- Resize. Exit status. Which program is in front, whether it's the first one, what the first one is called, its folder, and whether it edits its line itself.
- Hang up: SIGHUP to the groups, SIGKILL after 500 ms to those still there. What an agent's command leaves behind. `end_programs` when red quits.
- A wake-up for the editor, as the children's service has it. The editor's thread must never wait for a program: no blocking read, write or `waitpid`.

**Where this usually goes wrong.** Say in your reply for each how your design deals with it, and declare a test:

1. **A resize while a program prints.** The program knows the last size, and its exit status arrives.
2. **Closing a window whose program ignores the hangup,** also when the window is closed, the worker is busy and red quits at the same moment. No process of a closed terminal outlives red's end.
3. **red itself crashes.** Then only the system hangs up, and only if no other process holds red's side of the terminal. On macOS there's a moment between opening a descriptor and marking it close-on-exec, in which another program that red starts could inherit it. The children's service holds `std.sys.WatchedSpawn` for that. Rust red doesn't, and we can do better at no cost.
4. **The output of a program that ends at once.** macOS drops it if nobody reads while the program's side is still open. In Rust a thread already waits in `read` before the program starts. How does a poller do that? Try it out: run `echo x` a few thousand times, on a busy machine too, and lose nothing.
5. **A group's number used again.** Nobody may signal a group whose leader was already reaped, unless `is_leftover` says that it still exists. When does the worker reap?
6. **Linux reports EIO** where macOS reports the end. A background job can keep the terminal open after the shell ended (the caller waits 500 ms then, or 2 s).
7. **A write that takes only part,** and one that fails.

**Rules**

- Behavior is Rust red's, including what `portable-pty` does: the signals it resets, the program search and its errors, the home folder when the folder isn't there, argv[0], the sorted environment with `SHELL`, and the line feed and end-of-file character it sends when the input closes. If you'd leave one out, say why.
- Improvement 3 of `IMPROVEMENTS.md` applies: one worker, no thread for each program. Time comes from `std.sys.Clock` in the worker.
- A terminal is owned by a linear value or an ID that can't be mixed up, as you find better. Its descriptors are closed exactly once.
- macOS and Linux only.
- One topic per file. Doc comments on everything public, a `README.md` like the children's, and a short example.
- **Tests:** translate the Rust tests at the end that need no screen, into a form without one. Add one test for each fact in `programs.jsonl`, and one for each of the seven points above. Tests wait for a condition with a generous limit, never for a fixed time, and end every process they started, also when they fail. A stand-in program is a shell script in the test.

**Reply with** the design decisions and what you rejected, what you tried out with which result, and what's open. If your sandbox doesn't allow terminals, say so. Then I try those things here.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## The Rust

`src/embedded_terminal/session.rs`, in parts:

```rust
/// Output parsed per editor tick. The rest waits, and the bounded channel makes a
/// program that prints faster than this block instead of growing memory.
const PUMP_BUDGET: Duration = Duration::from_millis(6);
const READ_CHUNK: usize = 64 * 1024;
const QUEUED_CHUNKS: usize = 16;
/// Answers and input that may wait for a program that does not read. Far more than one
/// needs, and little enough for one that asks forever.
const MAX_ANSWERS: usize = 64 * 1024;
const MAX_INPUT: usize = 16 * 1024 * 1024;
/// Answers a second to a program elsewhere, because Red cannot tell whether it reads.
const MAX_REMOTE_ANSWERS: usize = 16 * 1024;
/// A program that starts a synchronized frame and stalls must not freeze the window.
const MAX_RENDER_HOLD: Duration = Duration::from_millis(200);
/// A background job can keep the PTY open after the shell exits. On a busy computer the
/// last output of the program itself can also take a while.
const EXIT_DRAIN: Duration = Duration::from_millis(500);
/// The same for a background job that never stops printing.
const MAX_EXIT_DRAIN: Duration = Duration::from_secs(2);
#[cfg(unix)]
const HANGUP_GRACE: Duration = Duration::from_millis(500);


// ...

/// The program behind a terminal.
struct Process {
    output: Output,
    exit: Receiver<ExitStatus>,
    host: Host,
}

enum Output {
    Pty(Receiver<Vec<u8>>),
    Remote(tokio::sync::mpsc::Receiver<Vec<u8>>),
}

/// Where the program runs, and so how to reach it.
enum Host {
    /// Red's own child, with threads that carry its bytes.
    Pty {
        master: Box<dyn MasterPty + Send>,
        input: Input,
        killer: Box<dyn ChildKiller + Send + Sync>,
        /// The child leads its own session, so this is also its process group.
        pid: Option<u32>,
        /// An interactive shell, which waits at a prompt between programs.
        interactive: bool,
        for_agent: bool,
    },
    Remote(tokio::sync::mpsc::UnboundedSender<ProcessControl>),
}

impl Output {
    fn try_recv(&mut self) -> Result<Vec<u8>, TryRecvError> {
        use tokio::sync::mpsc::error::TryRecvError as Remote;
        match self {
            Self::Pty(output) => output.try_recv(),
            Self::Remote(output) => output.try_recv().map_err(|error| match error {
                Remote::Empty => TryRecvError::Empty,
                Remote::Disconnected => TryRecvError::Disconnected,
            }),
        }
    }
}

impl Process {
    /// Sends input to the program, if there is one.
    fn send(process: Option<&Self>, bytes: Vec<u8>) {
        match process.map(|process| &process.host) {
            Some(Host::Pty { input, master, .. }) => {
                // The system turns Ctrl-C into a signal once it reads it, which is never
                // if the program leaves no room for more input.
                #[cfg(unix)]
                if input.is_stuck() {
                    if let Some(signal) = signal_of(&bytes, &**master) {
                        input.clear();
                        interrupt(signal, &**master);
                        return;
                    }
                }
                #[cfg(not(unix))]
                let _ = master;
                input.push(bytes, MAX_INPUT);
            }
            Some(Host::Remote(control)) => {
                let _ = control.send(ProcessControl::Input(bytes));
            }
            None => {}
        }
    }

    /// Answers a question of the program about the terminal.
    fn answer(process: Option<&Self>, bytes: Vec<u8>, sent: &mut (Instant, usize)) {
        match process.map(|process| &process.host) {
            Some(Host::Pty { input, .. }) => input.push(bytes, MAX_ANSWERS),
            Some(Host::Remote(control)) => {
                if sent.0.elapsed() >= Duration::from_secs(1) {
                    *sent = (Instant::now(), 0);
                }
                sent.1 += bytes.len();
                if sent.1 <= MAX_REMOTE_ANSWERS {
                    let _ = control.send(ProcessControl::Input(bytes));
                }
            }
            None => {}
        }
    }

    fn stop(&mut self) {
        match &mut self.host {
            Host::Pty {
                master,
                killer,
                pid,
                ..
            } => hang_up(*pid, &**master, killer.as_mut()),
            Host::Remote(control) => {
                let _ = control.send(ProcessControl::Stop);
            }
        }
    }
}


// ...

    /// Runs a program on this screen, at its current size. After another one, call
    /// [`Self::begin`] first.
    pub fn run(&mut self, options: &SpawnOptions) -> anyhow::Result<()> {
        let size = self.size;
        let pair = native_pty_system()
            .openpty(pty_size(size))
            .context("Could not open a terminal")?;
        let mut command = CommandBuilder::new(&options.shell);
        if let Some(line) = &options.command {
            command.arg(if cfg!(windows) { "/C" } else { "-c" });
            command.arg(line);
        }
        command.cwd(&options.cwd);
        for (name, value) in [
            ("TERM", "xterm-256color"),
            ("COLORTERM", "truecolor"),
            ("TERM_PROGRAM", "red"),
            ("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION")),
        ] {
            command.env(name, value);
        }
        if options.for_agent {
            for (name, value) in super::PAGERS {
                command.env(name, value);
            }
        }
        // These describe the terminal Red runs in, not this one.
        for name in ["LINES", "COLUMNS", "TERMCAP"] {
            command.env_remove(name);
        }
        // First, because macOS drops the output of a program that ends before anyone reads
        // it, while this side of the terminal is still open here.
        let reader = pair.master.try_clone_reader()?;
        let (output_tx, output) = mpsc::sync_channel(QUEUED_CHUNKS);
        spawn_thread("terminal-read", move || read_output(reader, &output_tx))?;
        let mut child = pair
            .slave
            .spawn_command(command)
            .with_context(|| format!("Could not start {}", options.shell))?;
        drop(pair.slave);

        let pid = child.process_id();
        let killer = child.clone_killer();
        let writer = pair.master.take_writer()?;
        let (input, input_writer) = Input::new();
        let (exit_tx, exit) = mpsc::channel();
        spawn_thread("terminal-write", move || input_writer.run(writer))?;
        spawn_thread("terminal-wait", move || {
            let code = child.wait().map_or(1, |status| status.exit_code());
            let _ = exit_tx.send(ExitStatus { code });
        })?;

        self.process = Some(Process {
            output: Output::Pty(output),
            exit,
            host: Host::Pty {
                master: pair.master,
                input,
                killer,
                pid,
                interactive: options.command.is_none(),
                for_agent: options.for_agent,
            },
        });
        self.read_only = options.for_agent;
        Ok(())
    }

    /// Connects the screen to a program that runs elsewhere. It stays read-only.
    pub fn attach(&mut self, remote: RemoteProcess) {
        self.process = Some(Process {
            output: Output::Remote(remote.output),
            exit: remote.exit,
            host: Host::Remote(remote.control),
        });
    }

    /// Ends the program. Its last output and exit still arrive.
    pub fn stop(&mut self) {
        if let Some(process) = self.process.as_mut().filter(|_| self.exited.is_none()) {
            process.stop();
        }
    }

    /// What an agent's command leaves in the background may go on, but not after its
    /// terminal, because nobody would see it any more. The user's own is left alone.
    #[cfg(unix)]
    fn note_leftovers(&mut self) {
        if let Some(Host::Pty {
            pid: Some(pid),
            for_agent: true,
            ..
        }) = self.process.as_ref().map(|process| &process.host)
        {
            self.leftovers
                .extend(i32::try_from(*pid).ok().filter(|group| is_leftover(*group)));
        }
    }


// ...

    /// Name of the program that runs in the first process of the terminal, where the
    /// system tells.
    fn program(&self) -> Option<OsString> {
        match &self.process.as_ref()?.host {
            Host::Pty { pid, .. } => program_name((*pid)?),
            Host::Remote(_) => None,
        }
    }


// ...

    /// Whether the program edits its line itself, as a shell does at its prompt. While a
    /// plain `read` waits, the system does that.
    pub fn edits_line(&self) -> bool {
        #[cfg(unix)]
        if let Some(Host::Pty { master, .. }) = self.process.as_ref().map(|process| &process.host) {
            use nix::sys::termios::LocalFlags;
            let modes = master.get_termios();
            return modes.is_some_and(|modes| !modes.local_flags.contains(LocalFlags::ICANON));
        }
        false
    }


// ...

    /// Folder the program is in now, where the system tells.
    pub fn directory(&self) -> Option<PathBuf> {
        match &self.process.as_ref()?.host {
            Host::Pty { pid, .. } => working_directory((*pid)?),
            Host::Remote(_) => None,
        }
    }


// ...

    /// Feeds pending output to the emulator, within a time budget.
    pub fn pump(&mut self) -> Pumped {
        let mut pumped = Pumped::default();
        let started = Instant::now();
        let mut drained = self.process.is_none();
        let mut waits_for_more = false;
        while let Some(process) = &mut self.process {
            match process.output.try_recv() {
                Ok(bytes) => {
                    let is_shell = matches!(
                        process.host,
                        Host::Pty {
                            interactive: true,
                            ..
                        }
                    );
                    if is_shell {
                        // Asked after the read, when a program that just ended is gone.
                        let is_in_front = !self.is_busy();
                        self.marks.read(&bytes, is_in_front);
                    }
                    self.engine.get_mut().terminal.vt_write(&bytes);
                    self.dirty = true;
                    self.apply_events(&mut pumped);
                }
                Err(TryRecvError::Empty) => {
                    waits_for_more = true;
                    break;
                }
                Err(TryRecvError::Disconnected) => {
                    drained = true;
                    break;
                }
            }
            if started.elapsed() >= PUMP_BUDGET {
                break;
            }
        }
        if self.shell == Shell::TypedAhead && self.edits_line() {
            self.shell = Shell::Known(self.program());
        }
        if self.exited.is_none() {
            let status = self.process.as_ref().map(|process| process.exit.try_recv());
            match status {
                Some(Ok(status)) => {
                    self.exited = Some((status, Instant::now()));
                    #[cfg(unix)]
                    self.note_leftovers();
                }
                // Whoever ran it is gone, and the program with it.
                Some(Err(TryRecvError::Disconnected)) => {
                    self.exited = Some((ExitStatus { code: 1 }, Instant::now()));
                }
                _ => {}
            }
        }
        if let Some((status, at)) = self.exited {
            let patience = if waits_for_more {
                EXIT_DRAIN
            } else {
                MAX_EXIT_DRAIN
            };
            if !self.exit_reported && (drained || at.elapsed() >= patience) {
                self.exit_reported = true;
                pumped.exited = Some(status);
            }
        }
        let held = self
            .hold_started
            .is_some_and(|at| at.elapsed() < MAX_RENDER_HOLD);
        if !held && self.hold_started.take().is_some() {
            let _ = self
                .engine
                .get_mut()
                .terminal
                .set_mode(Mode::SYNC_OUTPUT, false);
        }
        pumped.changed = !held && std::mem::take(&mut self.dirty);
        pumped
    }


// ...

    /// Whether closing would interrupt something other than an idle shell prompt.
    /// Platforms that cannot tell report true while the child runs.
    pub fn is_busy(&self) -> bool {
        let Some(process) = self.process.as_ref().filter(|_| self.exited.is_none()) else {
            return false;
        };
        // A shell can replace itself with the command it runs, in the same process.
        let Host::Pty {
            interactive: true,
            master,
            pid,
            ..
        } = &process.host
        else {
            return true;
        };
        #[cfg(unix)]
        if let (Some(foreground), Some(pid)) = (master.process_group_leader(), *pid) {
            let is_replaced = || match &self.shell {
                Shell::Known(Some(shell)) => program_name(pid).is_some_and(|name| name != *shell),
                _ => false,
            };
            return i64::from(foreground) != i64::from(pid) || is_replaced();
        }
        #[cfg(not(unix))]
        let _ = (master, pid);
        true
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        let size = (cols.max(1), rows.max(1));
        if size == self.size {
            return;
        }
        self.size = size;
        if let Err(error) = self.engine.get_mut().terminal.resize(size.0, size.1, 1, 1) {
            crate::log!("terminal resize failed: {error}");
        }
        match self.process.as_ref().map(|process| &process.host) {
            Some(Host::Pty { master, .. }) => {
                if let Err(error) = master.resize(pty_size(size)) {
                    crate::log!("PTY resize failed: {error}");
                }
            }
            Some(Host::Remote(control)) => {
                let (cols, rows) = size;
                let _ = control.send(ProcessControl::Resize { cols, rows });
            }
            None => {}
        }
        self.dirty = true;
        // An in-band size report is queued like any other reply.
        self.apply_events(&mut Pumped::default());
    }


// ...

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.stop();
        #[cfg(unix)]
        {
            self.leftovers.retain(|group| is_leftover(*group));
            end_groups(&self.leftovers);
        }
    }
}

#[cfg(target_os = "macos")]
fn working_directory(pid: u32) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: all-zero bytes are a valid value of this plain C struct.
    let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of_val(&info);
    // SAFETY: the pointer and the size describe `info`, which outlives the call.
    let read = unsafe {
        libc::proc_pidinfo(
            i32::try_from(pid).ok()?,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            (&raw mut info).cast(),
            size as i32,
        )
    };
    if usize::try_from(read).ok()? != size {
        return None;
    }
    let path = info.pvi_cdir.vip_path.as_flattened();
    let bytes: Vec<u8> = path
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as u8)
        .collect();
    (!bytes.is_empty()).then(|| PathBuf::from(std::ffi::OsStr::from_bytes(&bytes)))
}

#[cfg(target_os = "linux")]
fn working_directory(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn working_directory(_: u32) -> Option<PathBuf> {
    None
}

/// Name of the program a process runs. A shell can `exec` another one in its place.
#[cfg(target_os = "macos")]
fn program_name(pid: u32) -> Option<OsString> {
    use std::os::unix::ffi::OsStringExt;
    let mut path = vec![0; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the pointer and the size describe `path`, which outlives the call.
    let length = unsafe {
        libc::proc_pidpath(
            i32::try_from(pid).ok()?,
            path.as_mut_ptr().cast(),
            path.len() as u32,
        )
    };
    path.truncate(usize::try_from(length).ok().filter(|length| *length > 0)?);
    let path = PathBuf::from(OsString::from_vec(path));
    path.file_name().map(OsString::from)
}

#[cfg(target_os = "linux")]
fn program_name(pid: u32) -> Option<OsString> {
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    let name = path.file_name()?;
    // An upgrade can replace the file of a shell that runs.
    let name = name
        .to_str()
        .map(|name| name.trim_end_matches(" (deleted)"));
    name.map(OsString::from)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn program_name(_: u32) -> Option<OsString> {
    None
}

/// The signal the system would make of a key, such as Ctrl-C.
#[cfg(unix)]
fn signal_of(bytes: &[u8], master: &dyn MasterPty) -> Option<i32> {
    use nix::sys::termios::{LocalFlags, SpecialCharacterIndices as Key};
    let [byte] = bytes else {
        return None;
    };
    let modes = master.get_termios()?;
    if !modes.local_flags.contains(LocalFlags::ISIG) {
        return None;
    }
    [
        (Key::VINTR, libc::SIGINT),
        (Key::VQUIT, libc::SIGQUIT),
        (Key::VSUSP, libc::SIGTSTP),
    ]
    .into_iter()
    .find_map(|(key, signal)| (modes.control_chars[key as usize] == *byte).then_some(signal))
}

/// Does what the system does for such a key: signals the program in front, and drops the
/// input it has not read, which the shell would take for its own.
#[cfg(unix)]
fn interrupt(signal: i32, master: &dyn MasterPty) {
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    if let Some(group) = master.process_group_leader().filter(|group| *group > 1) {
        // SAFETY: killpg only takes integers, and the group belongs to this PTY.
        unsafe { libc::killpg(group, signal) };
    }
    let Some(name) = master.tty_name() else {
        return;
    };
    let terminal = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
        .open(name);
    if let Ok(terminal) = terminal {
        // SAFETY: the descriptor stays open for the call.
        unsafe { libc::tcflush(terminal.as_raw_fd(), libc::TCIFLUSH) };
    }
}

/// Process groups that were told to end, and when.
#[cfg(unix)]
static ENDING: std::sync::Mutex<Vec<(i32, Instant)>> = std::sync::Mutex::new(Vec::new());

/// Kills the programs that were told to end [`HANGUP_GRACE`] ago and did not. Returns
/// whether there are others left.
#[cfg(unix)]
fn kill_the_rest() -> bool {
    let mut ending = ENDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    ending.retain(|(group, since)| {
        let is_due = since.elapsed() >= HANGUP_GRACE;
        // SAFETY: killpg only takes integers. Signal 0 only asks whether the group exists.
        let is_there = unsafe { libc::killpg(*group, if is_due { libc::SIGKILL } else { 0 }) == 0 };
        is_there && !is_due
    });
    !ending.is_empty()
}

/// Waits, no longer than programs get to end by themselves, until those of closed
/// terminals are gone. For when Red ends, and its threads with it.
pub fn end_programs() {
    #[cfg(unix)]
    while kill_the_rest() {
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Ends the child the way closing a terminal does, then insists.
#[cfg(unix)]
fn hang_up(pid: Option<u32>, master: &dyn MasterPty, _: &mut (dyn ChildKiller + Send + Sync)) {
    let foreground = master.process_group_leader();
    let mut groups: Vec<i32> = pid
        .and_then(|pid| i32::try_from(pid).ok())
        .into_iter()
        .chain(foreground)
        // 0 and 1 would address Red's own group or everything.
        .filter(|group| *group > 1)
        .collect();
    groups.dedup();
    end_groups(&groups);
}

/// Whether a group outlived its leader. The system gives the number of a group to no
/// other process while the group exists, so a leader that is there is a stranger.
#[cfg(unix)]
fn is_leftover(group: i32) -> bool {
    // SAFETY: both only take integers, and signal 0 only asks.
    group > 1 && unsafe { libc::kill(group, 0) != 0 && libc::killpg(group, 0) == 0 }
}

#[cfg(unix)]
fn end_groups(groups: &[i32]) {
    if groups.is_empty() {
        return;
    }
    for group in groups {
        // SAFETY: killpg only takes integers, and each group belongs to a terminal of Red.
        unsafe { libc::killpg(*group, libc::SIGHUP) };
    }
    let now = Instant::now();
    ENDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .extend(groups.iter().map(|group| (*group, now)));
    let _ = spawn_thread("terminal-kill", || {
        std::thread::sleep(HANGUP_GRACE);
        kill_the_rest();
    });
}

#[cfg(not(unix))]
fn hang_up(_: Option<u32>, _: &dyn MasterPty, killer: &mut (dyn ChildKiller + Send + Sync)) {
    let _ = killer.kill();
}


// ...

fn pty_size((cols, rows): (u16, u16)) -> PtySize {
    PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }
}


// ...

fn spawn_thread(name: &str, body: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name(name.to_string())
        .spawn(body)
        .map(|_| ())
}

fn read_output(mut reader: Box<dyn Read + Send>, output: &SyncSender<Vec<u8>>) {
    let mut buffer = vec![0; READ_CHUNK];
    loop {
        match reader.read(&mut buffer) {
            // Linux reports EIO, not end of file, once the child side closes.
            Ok(0) => return,
            Ok(length) => {
                if output.send(buffer[..length].to_vec()).is_err() {
                    return;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}
```

## src/embedded_terminal/session_tests.rs, those with real programs

```rust
fn a_command_runs_in_a_terminal_and_reports_its_exit() {
    let mut session = spawn("test -t 0 && stty size; exit 3", 33, 7);
    assert_eq!(wait_exit(&mut session), ExitStatus { code: 3 });
    assert_eq!(screen(&mut session)[0], "7 33");
    assert!(!session.is_busy());
}

fn queries_are_answered_so_programs_do_not_wait() {
    // Raw mode, ask for the cursor position, then print the reply without its ESC.
    let mut session = spawn(
        "stty raw -echo; printf '\\033[6n'; r=$(dd bs=1 count=6 2>/dev/null); \
         stty sane; printf '%s' \"$r\" | tr -d '\\033'",
        40,
        5,
    );
    wait(&mut session, |session| {
        screen(session).iter().any(|row| row.contains("[1;1R"))
    });
}

fn an_idle_shell_is_not_busy_and_dropping_it_ends_the_child() {
    let mut session = TerminalSession::spawn(SpawnOptions {
        shell: "/bin/sh".into(),
        command: None,
        cwd: std::env::temp_dir(),
        for_agent: false,
        screen: ScreenOptions {
            cols: 40,
            rows: 5,
            scrollback_lines: 100,
            colors: TerminalColors::default(),
        },
    })
    .unwrap();
    wait(&mut session, |session| {
        !session.is_busy() && screen(session).iter().any(|row| !row.is_empty())
    });
    for c in "sleep 60".chars() {
        session.send_key(&press(KeyCode::Char(c), KeyModifiers::NONE));
    }
    session.send_key(&press(KeyCode::Enter, KeyModifiers::NONE));
    wait(&mut session, |session| session.is_busy());

    let Host::Pty { master, .. } = &session.process.as_ref().unwrap().host else {
        unreachable!("tests spawn their own programs");
    };
    let group = master.process_group_leader().unwrap();
    drop(session);
    let deadline = Instant::now() + Duration::from_secs(5);
    // SAFETY: signal 0 only checks that the group still exists.
    while unsafe { libc::killpg(group, 0) } == 0 {
        assert!(Instant::now() < deadline, "sleep outlived its terminal");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn a_silent_background_job_does_not_hide_the_exit() {
    let mut session = TerminalSession::spawn(SpawnOptions {
        shell: "/bin/sh".into(),
        command: Some("sleep 5 & exit 3".into()),
        cwd: std::env::temp_dir(),
        for_agent: false,
        screen: ScreenOptions {
            cols: 20,
            rows: 4,
            scrollback_lines: 10,
            colors: TerminalColors::default(),
        },
    })
    .unwrap();
    let started = Instant::now();
    let status = loop {
        if let Some(status) = session.pump().exited {
            break status;
        }
        assert!(started.elapsed() < Duration::from_secs(4), "still waits");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(status.code, 3);
}

fn ctrl_c_reaches_a_program_that_never_reads() {
    // It asks where the cursor is, again and again, and its answers pile up.
    let mut session = spawn(
        "stty -icanon -echo; while :; do printf '\\033[6n'; done",
        20,
        4,
    );
    let started = Instant::now();
    wait(&mut session, |_| started.elapsed() > Duration::from_secs(1));
    session.send_key(&press(KeyCode::Char('c'), KeyModifiers::CONTROL));
    wait_exit(&mut session);
}

fn programs_that_ignore_the_hangup_do_not_outlive_red() {
    let mut session = spawn("trap '' HUP; echo $$; while :; do sleep 1; done", 20, 4);
    wait(&mut session, |session| !screen(session)[0].is_empty());
    let pid: i32 = screen(&mut session)[0].parse().unwrap();
    // SAFETY: signal 0 only asks whether the process exists.
    let is_there = || unsafe { libc::kill(pid, 0) == 0 };
    drop(session);
    std::thread::sleep(Duration::from_millis(50));
    assert!(is_there(), "it ignored the hangup");
    end_programs();
    let deadline = Instant::now() + Duration::from_secs(5);
    while is_there() {
        assert!(Instant::now() < deadline, "still running");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn typing_before_the_prompt_does_not_hide_the_shell() {
    // On macOS, sh becomes bash a moment after it starts. On Linux it is often dash.
    for shell in ["/bin/sh", "/bin/dash"] {
        if !std::path::Path::new(shell).exists() {
            continue;
        }
        let mut session = TerminalSession::spawn(SpawnOptions {
            shell: shell.into(),
            command: None,
            cwd: std::env::temp_dir(),
            for_agent: false,
            screen: ScreenOptions {
                cols: 40,
                rows: 6,
                scrollback_lines: 100,
                colors: TerminalColors::default(),
            },
        })
        .unwrap();
        assert_eq!(session.shell, Shell::Starting);
        session.paste("echo early\n");
        assert_eq!(session.shell, Shell::TypedAhead);
        // The prompt can come before or after the line that was typed.
        wait(&mut session, |session| {
            session.output().unwrap().matches("early").count() > 1 && !session.is_busy()
        });
        // Only a shell that edits its line can be told apart after typing ahead.
        if session.edits_line() {
            session.paste("exec cat\n");
            wait(&mut session, |session| {
                session.is_busy() && !session.edits_line()
            });
        }
    }
}

fn what_an_agents_command_leaves_behind_ends_with_its_terminal() {
    // SAFETY: signal 0 only asks whether the process exists.
    let is_there = |pid: i32| unsafe { libc::kill(pid, 0) == 0 };
    for for_agent in [true, false] {
        let mut session = TerminalSession::spawn(SpawnOptions {
            shell: "/bin/sh".into(),
            command: Some("trap '' HUP; sleep 600 & echo $!".into()),
            cwd: std::env::temp_dir(),
            for_agent,
            screen: ScreenOptions {
                cols: 20,
                rows: 4,
                scrollback_lines: 100,
                colors: TerminalColors::default(),
            },
        })
        .unwrap();
        wait_exit(&mut session);
        let pid: i32 = screen(&mut session)[0].parse().unwrap();
        // The next command in the same terminal leaves it alone.
        session.begin().unwrap();
        assert!(is_there(pid));
        drop(session);
        end_programs();
        let deadline = Instant::now() + Duration::from_secs(5);
        while for_agent && is_there(pid) {
            assert!(Instant::now() < deadline, "still running");
            std::thread::sleep(Duration::from_millis(5));
        }
        if !for_agent {
            assert!(is_there(pid), "the user's own may go on");
            // SAFETY: the process was started above and still runs.
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}
```

## portable-pty 0.9.0, src/unix.rs, in parts

```rust
fn openpty(size: PtySize) -> anyhow::Result<(UnixMasterPty, UnixSlavePty)> {
    let mut master: RawFd = -1;
    let mut slave: RawFd = -1;

    let mut size = winsize {
        ws_row: size.rows,
        ws_col: size.cols,
        ws_xpixel: size.pixel_width,
        ws_ypixel: size.pixel_height,
    };

    let result = unsafe {
        // BSDish systems may require mut pointers to some args
        #[allow(clippy::unnecessary_mut_passed)]
        libc::openpty(
            &mut master,
            &mut slave,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size,
        )
    };

    if result != 0 {
        bail!("failed to openpty: {:?}", io::Error::last_os_error());
    }

    let tty_name = tty_name(slave);

    let master = UnixMasterPty {
        fd: PtyFd(unsafe { FileDescriptor::from_raw_fd(master) }),
        took_writer: RefCell::new(false),
        tty_name,
    };
    let slave = UnixSlavePty {
        fd: PtyFd(unsafe { FileDescriptor::from_raw_fd(slave) }),
    };

    // Ensure that these descriptors will get closed when we execute
    // the child process.  This is done after constructing the Pty
    // instances so that we ensure that the Ptys get drop()'d if
    // the cloexec() functions fail (unlikely!).
    cloexec(master.fd.as_raw_fd())?;
    cloexec(slave.fd.as_raw_fd())?;

    Ok((master, slave))
}

    fn spawn_command(&self, builder: CommandBuilder) -> anyhow::Result<std::process::Child> {
        let configured_umask = builder.umask;

        let mut cmd = builder.as_command()?;
        let controlling_tty = builder.get_controlling_tty();

        unsafe {
            cmd.stdin(self.as_stdio()?)
                .stdout(self.as_stdio()?)
                .stderr(self.as_stdio()?)
                .pre_exec(move || {
                    // Clean up a few things before we exec the program
                    // Clear out any potentially problematic signal
                    // dispositions that we might have inherited
                    for signo in &[
                        libc::SIGCHLD,
                        libc::SIGHUP,
                        libc::SIGINT,
                        libc::SIGQUIT,
                        libc::SIGTERM,
                        libc::SIGALRM,
                    ] {
                        libc::signal(*signo, libc::SIG_DFL);
                    }

                    let empty_set: libc::sigset_t = std::mem::zeroed();
                    libc::sigprocmask(libc::SIG_SETMASK, &empty_set, std::ptr::null_mut());

                    // Establish ourselves as a session leader.
                    if libc::setsid() == -1 {
                        return Err(io::Error::last_os_error());
                    }

                    // Clippy wants us to explicitly cast TIOCSCTTY using
                    // type::from(), but the size and potentially signedness
                    // are system dependent, which is why we're using `as _`.
                    // Suppress this lint for this section of code.
                    #[allow(clippy::cast_lossless)]
                    if controlling_tty {
                        // Set the pty as the controlling terminal.
                        // Failure to do this means that delivery of
                        // SIGWINCH won't happen when we resize the
                        // terminal, among other undesirable effects.
                        if libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
                            return Err(io::Error::last_os_error());
                        }
                    }

                    close_random_fds();

                    if let Some(mask) = configured_umask {
                        libc::umask(mask);
                    }

                    Ok(())
                })
        };

        let mut child = cmd.spawn()?;

        // Ensure that we close out the slave fds that Child retains;
        // they are not what we need (we need the master side to reference
        // them) and won't work in the usual way anyway.
        // In practice these are None, but it seems best to be move them
        // out in case the behavior of Command changes in the future.
        child.stdin.take();
        child.stdout.take();
        child.stderr.take();

        Ok(child)
    }
}

struct UnixMasterWriter {
    fd: PtyFd,
}

impl Drop for UnixMasterWriter {
    fn drop(&mut self) {
        let mut t: libc::termios = unsafe { std::mem::MaybeUninit::zeroed().assume_init() };
        if unsafe { libc::tcgetattr(self.fd.0.as_raw_fd(), &mut t) } == 0 {
            // EOF is only interpreted after a newline, so if it is set,
            // we send a newline followed by EOF.
            let eot = t.c_cc[libc::VEOF];
            if eot != 0 {
                let _ = self.fd.0.write_all(&[b'\n', eot]);
            }
        }
    }
}
```

## portable-pty 0.9.0, src/cmdbuilder.rs, in parts

```rust
fn get_shell() -> String {
    use nix::unistd::{access, AccessFlags};
    use std::ffi::CStr;
    use std::str;

    let ent = unsafe { libc::getpwuid(libc::getuid()) };
    if !ent.is_null() {
        let shell = unsafe { CStr::from_ptr((*ent).pw_shell) };
        match shell.to_str().map(str::to_owned) {
            Err(err) => {
                log::warn!(
                    "passwd database shell could not be \
                     represented as utf-8: {err:#}, \
                     falling back to /bin/sh"
                );
            }
            Ok(shell) => {
                if let Err(err) = access(Path::new(&shell), AccessFlags::X_OK) {
                    log::warn!(
                        "passwd database shell={shell:?} which is \
                         not executable ({err:#}), falling back to /bin/sh"
                    );
                } else {
                    return shell;
                }
            }
        }
    }
    "/bin/sh".into()
}

    fn resolve_path(&self) -> Option<&OsStr> {
        self.get_env("PATH")
    }

    fn search_path(&self, exe: &OsStr, cwd: &OsStr) -> anyhow::Result<OsString> {
        use nix::unistd::{access, AccessFlags};

        let exe_path: &Path = exe.as_ref();
        if exe_path.is_relative() {
            let cwd: &Path = cwd.as_ref();
            let mut errors = vec![];

            // If the requested executable is explicitly relative to cwd,
            // then check only there.
            if is_cwd_relative_path(exe_path) {
                let abs_path = cwd.join(exe_path);

                if abs_path.is_dir() {
                    anyhow::bail!(
                        "Unable to spawn {} because it is a directory",
                        abs_path.display()
                    );
                } else if access(&abs_path, AccessFlags::X_OK).is_ok() {
                    return Ok(abs_path.into_os_string());
                } else if access(&abs_path, AccessFlags::F_OK).is_ok() {
                    anyhow::bail!(
                        "Unable to spawn {} because it is not executable",
                        abs_path.display()
                    );
                }

                anyhow::bail!(
                    "Unable to spawn {} because it does not exist",
                    abs_path.display()
                );
            }

            if let Some(path) = self.resolve_path() {
                for path in std::env::split_paths(&path) {
                    let candidate = cwd.join(&path).join(&exe);

                    if candidate.is_dir() {
                        errors.push(format!("{} exists but is a directory", candidate.display()));
                    } else if access(&candidate, AccessFlags::X_OK).is_ok() {
                        return Ok(candidate.into_os_string());
                    } else if access(&candidate, AccessFlags::F_OK).is_ok() {
                        errors.push(format!(
                            "{} exists but is not executable",
                            candidate.display()
                        ));
                    }
                }
                errors.push(format!("No viable candidates found in PATH {path:?}"));
            } else {
                errors.push("Unable to resolve the PATH".to_string());
            }
            anyhow::bail!(
                "Unable to spawn {} because:\n{}",
                exe_path.display(),
                errors.join(".\n")
            );
        } else if exe_path.is_dir() {
            anyhow::bail!(
                "Unable to spawn {} because it is a directory",
                exe_path.display()
            );
        } else {
            if let Err(err) = access(exe_path, AccessFlags::X_OK) {
                if access(exe_path, AccessFlags::F_OK).is_ok() {
                    anyhow::bail!(
                        "Unable to spawn {} because it is not executable ({err:#})",
                        exe_path.display()
                    );
                } else {
                    anyhow::bail!(
                        "Unable to spawn {} because it doesn't exist on the filesystem ({err:#})",
                        exe_path.display()
                    );
                }
            }

            Ok(exe.to_owned())
        }
    }

    /// Convert the CommandBuilder to a `std::process::Command` instance.
    pub(crate) fn as_command(&self) -> anyhow::Result<std::process::Command> {
        use std::os::unix::process::CommandExt;

        let home = self.get_home_dir()?;
        let dir: &OsStr = self
            .cwd
            .as_ref()
            .map(|dir| dir.as_os_str())
            .filter(|dir| std::path::Path::new(dir).is_dir())
            .unwrap_or(home.as_ref());
        let shell = self.get_shell();

        let mut cmd = if self.is_default_prog() {
            let mut cmd = std::process::Command::new(&shell);

            // Run the shell as a login shell by prefixing the shell's
            // basename with `-` and setting that as argv0
            let basename = shell.rsplit('/').next().unwrap_or(&shell);
            cmd.arg0(&format!("-{}", basename));
            cmd
        } else {
            let resolved = self.search_path(&self.args[0], dir)?;
            let mut cmd = std::process::Command::new(&resolved);
            cmd.arg0(&self.args[0]);
            cmd.args(&self.args[1..]);
            cmd
        };

        cmd.current_dir(dir);

        cmd.env_clear();
        cmd.env("SHELL", shell);
        cmd.envs(self.envs.values().map(
            |EnvEntry {
                 is_from_base_env: _,
                 preferred_key,
                 value,
             }| (preferred_key.as_os_str(), value.as_os_str()),
        ));

        Ok(cmd)
    }

    /// Determine which shell to run.
    /// We take the contents of the $SHELL env var first, then
    /// fall back to looking it up from the password database.
    pub fn get_shell(&self) -> String {
        use nix::unistd::{access, AccessFlags};

        if let Some(shell) = self.get_env("SHELL").and_then(OsStr::to_str) {
            match access(shell, AccessFlags::X_OK) {
                Ok(()) => return shell.into(),
                Err(err) => log::warn!(
                    "$SHELL -> {shell:?} which is \
                     not executable ({err:#}), falling back to password db lookup"
                ),
            }
        }

        get_shell().into()
    }

    fn get_home_dir(&self) -> anyhow::Result<String> {
        if let Some(home_dir) = self.get_env("HOME").and_then(OsStr::to_str) {
            return Ok(home_dir.into());
        }

        let ent = unsafe { libc::getpwuid(libc::getuid()) };
        if ent.is_null() {
            Ok("/".into())
        } else {
            use std::ffi::CStr;
            use std::str;
            let home = unsafe { CStr::from_ptr((*ent).pw_dir) };
            home.to_str()
                .map(str::to_owned)
                .context("failed to resolve home dir")
        }
    }
}
```
