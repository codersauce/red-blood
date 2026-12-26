//! A stand-in for the model behind Flare, for recordings of the whole editor, and what the editor's side of Flare works
//! out by itself. Part of `tools/recorder`, not of red. `setup` puts it at `src/editor/recorder/flare.rs`.
//!
//! A recording with stand-in servers never starts a real session. It says what the model writes, and gets what red tells it.
use std::cell::RefCell;

use ropey::Rope;

use super::*;
use crate::guide::voice::{Choice, Heard, Say, Speaker, Voice};
use crate::recorder::{lines, samples::hash, Random};

/// What Flare's model does.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    /// The session is up, with this model.
    Ready(String),
    /// Text for the last question.
    Says(String),
    /// Text for an earlier one, counted back from the last. Nobody waits for that any more.
    SaysLate(u64, String),
    /// The answer to the last question is complete.
    Done,
    /// The session is over, for this reason.
    Lost(String),
}

#[derive(Default)]
struct Session {
    speaker: Option<Speaker>,
    /// The number of the last question.
    turn: u64,
    /// What red did with its sessions, and said in them, since the last step.
    told: Vec<Value>,
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::default();
}

/// Stands in for `Voice::start`.
pub(crate) fn start(choice: &Choice) -> Option<Voice> {
    if !scripted::enabled() {
        return None;
    }
    listen();
    let (voice, speaker) = Voice::pair();
    SESSION.with_borrow_mut(|session| {
        session.told.push(match choice.model() {
            Ok(model) => json!({"starts": model}),
            Err(error) => json!({"refuses": format!("{error:#}")}),
        });
        session.speaker = Some(speaker);
    });
    Some(voice)
}

/// Takes what red has said in the running session so far. The manual's sections are long, so only their first lines stay.
fn listen() {
    SESSION.with_borrow_mut(|session| {
        while let Some(speaker) = &mut session.speaker {
            match speaker.say.try_recv() {
                Ok(Say::Ask { turn, text }) => {
                    session.turn = turn;
                    session.told.push(json!({"asks": without_manual(&text)}));
                }
                Ok(Say::Stop) => session.told.push(json!("stop")),
                Err(tokio::sync::mpsc::error::TryRecvError::Empty) => break,
                Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                    session.speaker = None;
                    session.told.push(json!("ends"));
                }
            }
        }
    });
}

fn without_manual(text: &str) -> String {
    let mut parts = text.split("<red_docs>\n");
    let mut short = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (section, rest) = part.split_once("\n</red_docs>").unwrap_or((part, ""));
        short.push_str(&format!("<red_docs>{} {}</red_docs>{rest}", section.lines().next().unwrap_or_default(), hash(section)));
    }
    short
}

/// With `quits`, a command that Flare ran in the background ends the editor.
pub(super) fn told(quits: bool) -> Vec<Value> {
    listen();
    let mut told = SESSION.with_borrow_mut(|session| std::mem::take(&mut session.told));
    told.extend(quits.then(|| json!("quits")));
    told
}

pub(super) fn does(what: Model) {
    listen();
    SESSION.with_borrow(|session| {
        let Some(speaker) = &session.speaker else { return };
        let turn = session.turn;
        let _ = speaker.heard.send(match what {
            Model::Ready(model) => Heard::Ready(model),
            Model::Says(text) => Heard::Text { turn, text },
            Model::SaysLate(back, text) => Heard::Text { turn: turn - back, text },
            Model::Done => Heard::Done { turn },
            Model::Lost(why) => Heard::Lost(why),
        });
    });
}

impl Editor {
    /// All rounds count as one input, however long the thread takes that looks through the project.
    pub(super) async fn finish_flare_search(&mut self) -> anyhow::Result<()> {
        let recorded = self.record_before(|| Input::Searched);
        let mut result = Ok(());
        while result.is_ok() && self.guide.search.is_some() {
            std::thread::sleep(Duration::from_millis(1));
            result = self.test_service_background().await;
        }
        self.record_after(recorded, result.as_ref().err().map(|error| error.to_string()));
        result
    }
}

/// Which lines changed, where a line went, and the days that Flare celebrates, for `red/editor/fixtures/flare_lines.jsonl`.
pub(crate) fn run(root: &Path) -> anyhow::Result<()> {
    const LINES: [&str; 8] = ["one\n", "two\n", "one\n", "\n", "  \n", "世界\n", "three four\n", "}\n"];
    let mut random = Random(1);
    let mut rows: Vec<Value> = (0..400).map(|_| {
        let mut before: Vec<&str> = (0..random.below(9)).map(|_| LINES[random.below(8)]).collect();
        let text = |lines: &[&str], end: bool| lines.concat().trim_end_matches(|c| end && c == '\n').to_string();
        let ends = random.below(3) == 0;
        let first = Rope::from_str(&text(&before, ends));
        for _ in 0..random.below(3) {
            let at = random.below(before.len() + 1);
            match random.below(3) {
                0 if at < before.len() => { before.remove(at); }
                1 if at < before.len() => before[at] = LINES[random.below(8)],
                _ => before.insert(at, LINES[random.below(8)]),
            }
        }
        let second = Rope::from_str(&text(&before, ends));
        let changed = super::super::guide::motion::changed_lines(&first, &second);
        let moved: Vec<_> = (0..first.len_lines()).map(|line| super::super::guide::places::line_after_changes(&first, line, &second)).collect();
        json!({"before": first.to_string(), "after": second.to_string(), "changed": [changed.start, changed.end], "moved": moved})
    }).collect();
    let days: Vec<_> = (1..=12).flat_map(|month| (1..=31).map(move |day| (month, day)))
        .filter_map(|(month, day)| Some(json!([month, day, format!("{:?}", super::super::guide::motion::surprise(month, day)?)]))).collect();
    rows.push(json!({"days": days}));
    std::fs::write(root.join("red/editor/fixtures/flare_lines.jsonl"), lines(rows))?;
    Ok(())
}
