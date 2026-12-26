//! Plays the steps of a case and says what changed after each one. The steps come from the recording itself, so another
//! program needs nothing else to play them.
use std::{cell::RefCell, sync::mpsc, time::Duration};

use crossterm::event::MouseButton;
use serde_json::{json, Map, Value};

use crate::{
    color::{parse_rgb, Color},
    embedded_terminal::{
        ExitStatus, MouseInput, ProcessControl, ProcessOutput, Pumped, RemoteProcess, ScreenOptions, TerminalColors,
        TerminalSession,
    },
    keyboard,
    theme::Style,
};

thread_local!(static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

pub fn note(message: String) {
    NOTES.with_borrow_mut(|notes| notes.push(message));
}

/// The program behind the terminal: what red wants from it, and the way for its output.
struct Program {
    output: ProcessOutput,
    requests: tokio::sync::mpsc::UnboundedReceiver<ProcessControl>,
}

pub struct Player {
    session: TerminalSession,
    program: Option<Program>,
    state: Map<String, Value>,
}

/// Bytes as text with one character for each, because not every program writes UTF-8.
fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| char::from(*byte)).collect()
}

fn bytes_of(text: &str) -> Vec<u8> {
    text.chars().map(|c| u8::try_from(u32::from(c)).expect("one byte for each character")).collect()
}

/// Such as "#ffffff on - bold". A dash means that the theme decides.
pub fn style(style: &Style) -> String {
    let color = |color: Option<Color>| color.map_or("-".to_string(), |color| color.to_string());
    let mut text = format!("{} on {}", color(style.fg), color(style.bg));
    for (name, is_on) in [(" bold", style.bold), (" italic", style.italic), (" underline", style.underline)] {
        text.push_str(if is_on { name } else { "" });
    }
    text
}

fn number(value: &Value) -> usize {
    value.as_u64().expect("a number") as usize
}

fn colors(value: &Value) -> TerminalColors {
    let color = |value: &Value| value.as_str().map(|text| parse_rgb(text).expect("a color"));
    let mut colors = TerminalColors { foreground: color(&value["fg"]), background: color(&value["bg"]), ..Default::default() };
    for (index, ansi) in colors.ansi.iter_mut().enumerate() {
        *ansi = color(&value["ansi"][index.to_string()]);
    }
    colors
}

impl Player {
    pub fn new(case: &Value) -> Self {
        let session = TerminalSession::screen(&ScreenOptions {
            cols: number(&case["cols"]) as u16,
            rows: number(&case["rows"]) as u16,
            scrollback_lines: number(&case["history"]),
            colors: colors(&case["colors"]),
        })
        .expect("a screen");
        Self { session, program: None, state: Map::new() }
    }

    /// Does one thing, and returns what it caused and which parts of the state changed.
    pub fn step(&mut self, step: &Value) -> Map<String, Value> {
        let mut then = Map::new();
        self.act(step, &mut then);
        let pumped = self.session.pump();
        self.note_pumped(pumped, &mut then);
        let asked = self.requests();
        if !asked.is_empty() {
            then.insert("program".into(), asked.into());
        }
        let notes = NOTES.take();
        if !notes.is_empty() {
            then.insert("log".into(), json!(notes));
        }
        let seen = self.look();
        self.state.retain(|name, _| seen.contains_key(name)); // rows that a smaller window no longer has
        for (name, value) in seen {
            if self.state.get(&name) != Some(&value) {
                self.state.insert(name.clone(), value.clone());
                then.insert(name, value);
            }
        }
        then
    }

    fn act(&mut self, step: &Value, then: &mut Map<String, Value>) {
        let text = |at: usize| step[at].as_str().expect("a text");
        let session = &mut self.session;
        let mut done = Ok(());
        match text(0) {
            "attach" => {
                let (remote, output, requests) = RemoteProcess::channel();
                session.attach(remote);
                self.program = Some(Program { output, requests });
            }
            "write" => {
                let program = self.program.as_ref().expect("an attached program");
                program.output.output.try_send(bytes_of(text(1))).expect("room for output");
            }
            // The program ends, and nothing more comes from it.
            "exit" => {
                let program = self.program.take().expect("an attached program");
                program.output.exit.send(ExitStatus { code: number(&step[1]) as u32 }).expect("a listener");
            }
            // Whoever ran the program is gone.
            "lose" => drop(self.program.take()),
            "finish" => session.finish(ExitStatus { code: number(&step[1]) as u32 }),
            "feed" => session.feed(text(1)),
            "key" => session.send_key(&keyboard::event(text(1), text(2), text(3))),
            "paste" => session.paste(text(1)),
            "mouse" => {
                let input = mouse(text(1), text(2));
                let taken = session.mouse(input, keyboard::modifiers(text(3)), number(&step[4]), number(&step[5]));
                then.insert("taken".into(), taken.into());
            }
            "wheel" => session.wheel(step[1].as_i64().expect("lines") as isize),
            "focus" => session.set_focused(step[1] == true),
            "resize" => session.resize(number(&step[1]) as u16, number(&step[2]) as u16),
            "colors" => session.set_colors(&colors(&step[1])),
            "scroll" => session.scroll_to_row(number(&step[1])),
            "read_only" => session.set_read_only(step[1] == true),
            "take_control" => done = session.take_control(),
            "return_control" => session.return_control(),
            "enter" => session.enter_command(text(1)),
            "submit" => done = session.submit_command(),
            "interrupt" => session.interrupt(),
            "begin" => done = session.begin(),
            "close" => done = session.close_chapter(text(1)),
            "stop" => session.stop(),
            "wait" => std::thread::sleep(Duration::from_millis(number(&step[1]) as u64)),
            "ask" => self.ask(then),
            other => panic!("unknown step {other}"),
        }
        if let Err(error) = done {
            then.insert("error".into(), error.to_string().into());
        }
    }

    fn note_pumped(&self, pumped: Pumped, then: &mut Map<String, Value>) {
        for (name, is_so) in [("changed", pumped.changed), ("title_changed", pumped.title_changed)] {
            if is_so {
                then.insert(name.into(), true.into());
            }
        }
        if let Some(text) = pumped.clipboard {
            then.insert("clipboard".into(), text.into());
        }
        if let Some(status) = pumped.exited {
            then.insert("exited".into(), status.code.into());
        }
    }

    fn requests(&mut self) -> Vec<Value> {
        let mut asked = Vec::new();
        while let Some(Ok(request)) = self.program.as_mut().map(|program| program.requests.try_recv()) {
            asked.push(match request {
                ProcessControl::Input(bytes) => json!(["input", text_of(&bytes)]),
                ProcessControl::Resize { cols, rows } => json!(["resize", cols, rows]),
                ProcessControl::Stop => json!(["stop"]),
            });
        }
        asked
    }

    /// All that red can see at once. Rows of the screen are lists of `[column, text, style]`.
    fn look(&mut self) -> Map<String, Value> {
        let rows = usize::from(self.session.size().1);
        let mut frame = vec![Vec::new(); rows];
        let cursor = self.session.draw(|x, y, text, look| frame[y].push(json!([x, text, style(look)])));
        let session = &self.session;
        let position = session.position();
        let mut state = Map::new();
        state.insert("size".into(), json!([session.size().0, session.size().1]));
        state.insert(
            "cursor".into(),
            cursor.map_or(Value::Null, |at| json!([at.x, at.y, format!("{:?}", at.shape)])),
        );
        state.insert("position".into(), json!([position.cursor.0, position.cursor.1, position.top]));
        state.insert("title".into(), session.title().into());
        state.insert("progress".into(), json!(session.progress()));
        state.insert("prompt".into(), json!(session.prompt()));
        let flags = [
            ("read_only", session.is_read_only()),
            ("busy", session.is_busy()),
            ("typed_in", session.was_typed_in()),
            ("brackets_pastes", session.brackets_pastes()),
        ];
        state.extend(flags.map(|(name, is_so)| (name.to_string(), is_so.into())));
        // Rows get names of their own, so that a recording has only those that changed.
        for (y, runs) in frame.into_iter().enumerate() {
            state.insert(format!("row {y}"), runs.into());
        }
        state
    }

    fn ask(&self, then: &mut Map<String, Value>) {
        let session = &self.session;
        let transcript = session.transcript().expect("a transcript");
        let spans: Vec<_> =
            transcript.spans.iter().map(|(range, look)| json!([range.start, range.end, style(look)])).collect();
        then.insert("text".into(), transcript.text.into());
        then.insert("spans".into(), spans.into());
        then.insert("text_cursor".into(), json!([transcript.cursor.0, transcript.cursor.1]));
        then.insert("text_top".into(), json!([transcript.top.0, transcript.top.1]));
        then.insert("output".into(), session.output().expect("the output").into());
        let rows = session.rows_where(|line| line.contains('a')).expect("rows");
        then.insert("rows_with_a".into(), json!(rows));
        then.insert("since_start".into(), session.text_since((0, 0)).expect("text").into());
    }
}

fn mouse(action: &str, button: &str) -> MouseInput {
    let button = match button {
        "Left" | "" => MouseButton::Left,
        "Right" => MouseButton::Right,
        "Middle" => MouseButton::Middle,
        other => panic!("unknown button {other}"),
    };
    match action {
        "Press" => MouseInput::Press(button),
        "Release" => MouseInput::Release(button),
        "Drag" => MouseInput::Drag(button),
        "Move" => MouseInput::Move,
        "WheelUp" => MouseInput::WheelUp,
        "WheelDown" => MouseInput::WheelDown,
        other => panic!("unknown action {other}"),
    }
}

/// A case with its answers. `steps` holds pairs: what to do, and what happened then.
pub fn play(case: &Value) -> Value {
    let mut player = Player::new(case);
    let steps = case["steps"].as_array().expect("steps").iter();
    let steps: Vec<_> = steps.map(|step| json!([step[0], player.step(&step[0])])).collect();
    let mut played = case.clone();
    played["steps"] = steps.into();
    played
}

/// Plays a recording again from its own steps, and fails at the first difference.
pub fn check(file: &str) {
    let recorded = std::fs::read_to_string(file).expect("the recording");
    for line in recorded.lines() {
        let case: Value = serde_json::from_str(line).expect("a case");
        let again = play(&case);
        let steps = |case: &Value| case["steps"].as_array().expect("steps").clone();
        for (at, (old, new)) in steps(&case).iter().zip(steps(&again)).enumerate() {
            if *old != new {
                eprintln!("{} differs at step {at}\n  recorded {old}\n  now      {new}", case["name"]);
                std::process::exit(1);
            }
        }
    }
    println!("{} cases are the same", recorded.lines().count());
}
