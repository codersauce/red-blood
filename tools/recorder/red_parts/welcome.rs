//! Drives red's welcome, the tutorial's demos, Learn Red and the release notes, for `red/ui/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/welcome.rs`, where it can ask private code.
use std::cell::RefCell;
use std::path::Path;

use serde_json::{json, Value};
use tokio::sync::oneshot;

use super::colors::REGISTRY;
use super::dialogs::{session, size, some, Shown};
use super::{lines, Random};
use crate::learn::Lesson;
use crate::theme::Theme;
use crate::tutorial::{TutorialProgress, TutorialTrack};
use crate::ui::*;
use crate::whats_new::ReleaseNotes;

const NOTES: [&str; 6] = [
    "",
    "### Features\n\n- one\n- two with a [link](https://example.com/one) and `code`\n",
    "## v0.5.0 (2026-06-01)\n\n### Features\n\n- **Rename** everything, see [the guide](https://example.com/guide) and [the issue](https://example.com/2)\n- 世界 and 👨‍👩‍👧 in *one* line that is a good deal longer than the narrow panels are, so that it wraps more than once there\n\n> A quote\n\n```rust\nfn main() {\n    let answer = 42; // a comment\n}\n```\n\n### Bug Fixes\n\n1. first\n2. second [again](https://example.com/guide)\n\nA last paragraph.",
    "[only](https://example.com/a) [links](https://example.com/b) [here](https://example.com/c) [and a file](src/main.rs#L3)",
    "- a\n- b\n- c\n- d\n- e\n- f\n- g\n- h\n- i\n- j\n- k\n- l\n- m\n- n\n- o\n- p\n- q\n- r\n- s\n- t\n- u\n- v\n- w\n- [x](https://example.com/x)\n- y\n- z\n",
    "| a | b |\n|---|---|\n| 1 | [2](https://example.com/table) |\n\n---\n\n~~gone~~ **bold** *italic*\n",
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    let themes = [crate::theme::recorder::bundled_theme("red.json")?, crate::theme::recorder::bundled_theme("github-light.json")?];
    std::fs::write(folder.join("welcomes.jsonl"), lines((0..200).map(|seed| screen(seed, &themes))))?;
    std::fs::write(folder.join("coaches.jsonl"), lines((0..160).map(|seed| coach(seed, &themes))))?;
    Ok(())
}

fn notes(random: &mut Random) -> ReleaseNotes {
    let version = ["0.5.0", "0.18.1", "0.6.0"][random.below(3)];
    ReleaseNotes {
        version: version.into(), markdown: NOTES[random.below(NOTES.len())].into(),
        release_url: format!("https://example.com/releases/v{version}"), published_at: some(random, 2, |_| "June 1, 2026".to_string()),
    }
}

/// The highlights come from the bundled campaign, which the port hands to the panel.
fn described(notes: &ReleaseNotes) -> Value {
    json!({"version": notes.version, "markdown": notes.markdown, "highlights": notes.highlights_markdown(), "url": notes.release_url, "date": notes.published_at})
}

fn screen(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed * 31 + 7);
    let size = size(random);
    let view = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let nothing = |_: &mut Random, _: &mut dyn Component| None;
    let (kind, with, played) = match seed % 4 {
        0 => {
            let resume = random.below(2) == 0;
            let mut panel = WelcomePanel::new(&view, resume);
            let letters = ['t', 'i', 'r', 'c', 'v', 'v', 'v', 'j', 'k', 'g', 'G', 'q', 'o', 'x'];
            ("welcome", json!({"resume": resume}), session(random, &mut panel, size, themes, &letters, nothing))
        }
        1 => {
            let git = random.below(2) == 0;
            let mut panel = TutorialDemoPanel::new(&view, if git { TutorialDemoKind::Git } else { TutorialDemoKind::Agent });
            ("demo", json!({"git": git}), session(random, &mut panel, size, themes, &['a', 'r', 'q', 'x'], nothing))
        }
        2 => {
            let completed = match random.below(4) {
                0 => [true; 4],
                1 => [false; 4],
                _ => [0; 4].map(|_| random.below(2) == 0),
            };
            let mut hub = LearnHub::for_view(view, completed);
            let letters = ['j', 'j', 'k', 'g', 'G', '1', '2', '4', '6', '7', 'q', 'x'];
            ("learn", json!({"completed": completed}), session(random, &mut hub, size, themes, &letters, nothing))
        }
        _ => {
            let first = notes(random);
            let with = described(&first);
            let (sender, receiver) = oneshot::channel();
            let sender = RefCell::new(Some(sender));
            let mut panel = WhatsNewPanel::for_view(view, REGISTRY.clone(), first, Some(receiver));
            // The answer from GitHub arrives once.
            let refresh = |random: &mut Random, dialog: &mut dyn Component| {
                let sender = sender.borrow_mut().take()?;
                let found = notes(random);
                let shown = described(&found);
                let _ = sender.send(Ok(found));
                dialog.tick().unwrap();
                Some(json!(["notes", shown]))
            };
            let letters = ['o', 'j', 'k', 'g', 'G', ']', ']', '[', 'q', 'x'];
            ("whats_new", with, session(random, &mut panel, size, themes, &letters, refresh))
        }
    };
    json!({"kind": kind, "with": with, "size": [size.0, size.1], "played": played})
}

/// The cards beside or below the practice text.
fn coach(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed * 17 + 3);
    let size = match random.below(4) {
        0 => (100 + random.below(12), 14 + random.below(20)),
        _ => size(random),
    };
    let light = random.below(2);
    let shortcut = [None, Some("⌘ x"), Some("Space f")][random.below(3)];
    let mut shown = Shown::default();
    let theme = &themes[light];
    let (with, screen) = if seed % 2 == 0 {
        let lesson = Lesson::AVAILABLE[random.below(4)];
        let steps = super::onboarding::STEPS;
        let step = steps[[random.below(steps.len()), steps.len() - 1][random.below(5) / 4]];
        let layout = CoachLayout::new(size.0, size.1);
        (
            json!({"lesson": format!("{lesson:?}"), "step": format!("{step:?}"), "layout": [layout.top, layout.right, layout.bottom]}),
            shown.paint(size, theme, |buffer| { draw_learn_coach(buffer, theme, lesson, step, shortcut); Ok(()) }),
        )
    } else {
        let progress = TutorialProgress {
            curriculum_version: 1, track: [TutorialTrack::Guided, TutorialTrack::Quick][random.below(2)],
            lesson_index: random.below(8), phase: random.below(5) as _, completed: random.below(12) == 0,
        };
        let tutorial = super::onboarding::controller(progress);
        (
            json!({"tutorial": tutorial.progress()}),
            shown.paint(size, theme, |buffer| { draw_tutorial_coach(buffer, theme, &tutorial, shortcut); Ok(()) }),
        )
    };
    json!({"with": with, "size": [size.0, size.1], "theme": light, "shortcut": shortcut, "screen": screen})
}
