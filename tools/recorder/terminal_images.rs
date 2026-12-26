//! Asks red which pictures it shows in a terminal. Part of `tools/recorder`, not of red. `setup` puts it at
//! `src/images/terminal/asked/recorder.rs`, next to the private parts that decide it.
use detty::{system::FakeSystem, Detector, Probe, Report};
use serde_json::{json, Value};

use super::super::choose_presentation;
use super::{can, Detection};
use crate::config::MarkdownImagesMode;

const ENVIRONMENTS: [&[(&str, &str)]; 24] = [
    &[], &[("TERM", "xterm-256color")], &[("TERM", "xterm-kitty")], &[("KITTY_WINDOW_ID", "1")], &[("TERM_PROGRAM", "Kitty")],
    &[("WEZTERM_EXECUTABLE", "x")], &[("TERM_PROGRAM", "WezTerm")], &[("GHOSTTY_RESOURCES_DIR", "x")], &[("KONSOLE_VERSION", "1")],
    &[("TERM_PROGRAM", "iTerm.app")], &[("LC_TERMINAL", "iTerm2")], &[("TERM_PROGRAM", "vscode")], &[("TERM", "foot")],
    &[("TERM", "foot-direct")], &[("TERM", "mlterm-256color")], &[("WT_SESSION", "x")], &[("COLORTERM", "TrueColor")], &[("COLORTERM", "24bit")],
    &[("TERM", "a-truecolor")], &[("TMUX", "x"), ("KITTY_WINDOW_ID", "1")], &[("HERDR_ENV", "1"), ("GHOSTTY_RESOURCES_DIR", "x")],
    &[("ZELLIJ", "0"), ("COLORTERM", "truecolor")], &[("STY", "x"), ("TERM_PROGRAM", "iterm2")], &[("TERM", "screen.xterm-256color"), ("COLORTERM", "truecolor")],
];

/// The number of the Kitty question is detty's, and 31 was the number that red used before.
const ANSWERS: [&str; 18] = [
    "", "\u{1b}_Gi=4207;OK\u{1b}\\\u{1b}[?62;4;22c\u{1b}[6;20;10t", "\u{1b}[?62;4c", "\u{1b}[?4;62c", "\u{1b}[?62;44c\u{1b}[6;0;0t", "\u{1b}[?1;2c\u{1b}[6;17;8t",
    "\u{1b}_Gi=4207;ENOTSUP\u{1b}\\\u{1b}[?62;c", "\u{1b}[4;1;2t\u{1b}[6;33;15t", "\u{1b}[6;99999;3t", "\u{1b}[?62;x4c\u{1b}[?4c", "abc\u{1b}[", "\u{1b}[6;20t", "\u{1b}[?4",
    "\u{1b}[6;18;9;1t", "\u{1b}[A\u{1b}[6;18;9t", "\u{1b}_Gi=31;OK\u{1b}\\\u{1b}[?62;c", "\u{1b}P>|mintty 3.8.3\u{1b}\\\u{1b}[?62;c", "\u{1b}[6;22;10t\u{1b}[?62;c",
];

const MODES: [MarkdownImagesMode; 6] = [
    MarkdownImagesMode::Auto, MarkdownImagesMode::Off, MarkdownImagesMode::Halfblocks, MarkdownImagesMode::Kitty, MarkdownImagesMode::Iterm2,
    MarkdownImagesMode::Sixel,
];

/// What red takes a terminal for, from its environment and from its answers. `presentation` has one answer for each mode,
/// and in tmux those with rounded and with exact colors.
pub(crate) fn terminals() -> Vec<Value> {
    let mut asked = Vec::new();
    for answer in ANSWERS {
        let (report, typed) = answered(&[], answer);
        let cell = Detection::with_report(report.clone()).cell();
        let has = &report.capabilities;
        asked.push(json!(["probe", answer, [json!(can(&has.kitty_graphics)), json!(can(&has.iterm2_images)), json!(can(&has.sixel)), json!(cell), json!(typed)]]));
    }
    for environment in ENVIRONMENTS {
        for answer in ANSWERS {
            asked.push(json!(["presentation", [json!(environment), json!(answer)], shown(Detection::with_report(answered(environment, answer).0))]));
        }
        let questions = Probe::new(&Detector::with_system(machine(environment)).detect_quickly()).questions();
        asked.push(json!(["query", environment, String::from_utf8(questions).unwrap()]));
    }
    for terminal in ["xterm-kitty||kitty(0.42.0)", "xterm-ghostty||ghostty 1.2.0", "xterm-256color||", "xterm-256color||iTerm2 3.5.0", "foot||foot(1.20.0)"] {
        for exact_colors in [false, true] {
            let pane = format!("pane|1|%1|{}|$0|3.7c|on|external", FakeSystem::PROCESS_ID);
            let answer = format!("{pane}\nclient|50|$0|/dev/pts/1|{terminal}\n");
            let system = machine(&[("TMUX", "/tmp/tmux,1,0"), ("TMUX_PANE", "%1")]).command(&["tmux", "list-panes"], Ok(&answer));
            let mut detection = Detection::with_report(Detector::with_system(system).detect());
            detection.exact_colors = exact_colors;
            asked.push(json!(["tmux", [json!(terminal), json!(exact_colors)], shown(detection)]));
        }
    }
    asked
}

fn shown(detection: Detection) -> Vec<String> {
    MODES.iter().map(|mode| format!("{:?}", choose_presentation(*mode, &detection))).collect()
}

fn machine(variables: &[(&str, &str)]) -> FakeSystem {
    variables.iter().fold(FakeSystem::linux(), |system, (name, value)| system.variable(name, value))
}

/// The report of a terminal that sends `answer`, and what of it counts as typed.
fn answered(variables: &[(&str, &str)], answer: &str) -> (Report, String) {
    let mut report = Detector::with_system(machine(variables)).detect_quickly();
    if answer.is_empty() {
        return (report, String::new());
    }
    let mut probe = Probe::new(&report);
    let mut typed = probe.feed(answer.as_bytes());
    typed.extend(probe.finish(&mut report).typed);
    (report, String::from_utf8_lossy(&typed).into_owned())
}
