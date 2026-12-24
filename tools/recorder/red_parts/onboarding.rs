//! Asks red's tutorial, lessons and release notes, for `red/onboarding/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/onboarding.rs`, where it can ask private code.
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::action::{Action, KeyAction};
use crate::editing::Mode;
use crate::learn::{practice_action_allowed, Lesson, PracticeStep, PracticeView, EDIT_RESULT, TRACKS};
use crate::tutorial::{TutorialController, TutorialLesson, TutorialProgress, TutorialTrack, PRACTICE_CONTENTS};
use crate::window::{SplitSnapshot, WindowManagerSnapshot};

pub(super) const STEPS: [PracticeStep; 17] = [
    PracticeStep::Insert, PracticeStep::Type, PracticeStep::Normal, PracticeStep::Undo, PracticeStep::EditMove, PracticeStep::EditDelete,
    PracticeStep::EditUndo, PracticeStep::EditRedo, PracticeStep::CommandOpen, PracticeStep::CommandRun, PracticeStep::CommandHelp,
    PracticeStep::CommandReturn, PracticeStep::SaveEdit, PracticeStep::SaveWrite, PracticeStep::SaveEditAgain, PracticeStep::SaveWriteAgain,
    PracticeStep::Complete,
];
const MODES: [Mode; 6] = [Mode::Normal, Mode::Insert, Mode::Command, Mode::Search, Mode::Visual, Mode::VisualLine];

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/onboarding/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("tutorial.jsonl"), lines(tutorial_texts().into_iter().chain((0..100).map(tutorial_runs))))?;
    std::fs::write(folder.join("lessons.jsonl"), lines(lessons().into_iter().chain((0..200).map(practice_runs))))?;
    super::welcome::run(&root.join("red/ui/fixtures"))?;
    crate::whats_new::recorder::run(&folder)
}

/// Everything the lessons look at, and a few actions that they have to ignore.
fn actions() -> Vec<Action> {
    let mut found: Vec<Action> = MODES.into_iter().map(Action::EnterMode).collect();
    let plugin = |name: &str| Action::PluginCommand(name.into());
    found.extend([
        Action::Undo, Action::Redo, Action::InsertCharAtCursorPos('é'), Action::InsertString("a".into()), Action::InsertPastedText("b\n".into()),
        Action::InsertNewLine, Action::InsertTab, Action::InsertLineBelowCursor, Action::InsertLineAtCursor, Action::DeletePreviousChar,
        Action::DeleteCharAtCursorPos, Action::MoveUp, Action::MoveDown, Action::MoveLeft, Action::MoveRight, Action::MoveToLineEnd,
        Action::MoveToLineStart, Action::MoveToFirstLineChar, Action::MoveToNextWord, Action::MoveToPreviousWord, Action::MoveToNextWordEnd,
        Action::MoveToTop, Action::MoveToBottom, Action::GoToLine(3), Action::PageDown, Action::PageUp, Action::HalfPageDown(2),
        Action::HalfPageUp(0), Action::CommandPalette, Action::KeyboardShortcuts, Action::ToggleWrap, Action::FilePicker, Action::Save,
        Action::SaveAs("outside.rs".into()), Action::OpenFile("outside.rs".into()), Action::NextBuffer, Action::InlineAssist, Action::Refresh,
        Action::CloseDialog, Action::Quit(true), Action::Command("learn quit".into()), Action::Print("x".into()), Action::PrintWarning("y".into()),
        Action::SetWaitingKey(Box::new(KeyAction::Single(Action::Undo))), Action::RequestCompletion, Action::RequestCompletionWithTrigger('.'),
        Action::SetTheme("mocha.json".into()), Action::OpenLearn, Action::StartLearnLesson, Action::StartLearnLessonAt("1".into()),
        Action::ExitLearnLesson, Action::RestartLearnLesson, Action::FinishLearnLesson, Action::OpenWelcome, Action::DismissTutorialDemo,
        Action::AcceptTutorialProposal, Action::RejectTutorialProposal, Action::AdvanceTutorial, Action::ScrollDown, Action::DeleteWord,
        plugin("ProjectSearch"), plugin("GitDashboard"), plugin("Agent"), plugin("AgentOpen"), plugin("AgentNew"), plugin("ThemeBrowser"),
    ]);
    found
}

pub(super) fn controller(progress: TutorialProgress) -> TutorialController {
    let window = json!({"active_window_id": 0, "root": {"kind": "window"}});
    let layout = serde_json::from_value(window).unwrap_or_else(|_| WindowManagerSnapshot {
        active_window_id: 0,
        root: crate::window::WindowManager::new(0, (80, 24)).snapshot().root,
    });
    let _: &SplitSnapshot = &layout.root;
    TutorialController::new(progress, crate::buffer::Buffer::new(None, String::new()).id(), 0, layout)
}

fn tutorial_texts() -> Vec<Value> {
    let mut found = vec![json!({"contents": PRACTICE_CONTENTS})];
    for track in [TutorialTrack::Guided, TutorialTrack::Quick] {
        found.push(json!({"track": track, "duration": track.duration(), "lessons": track.lessons()}));
    }
    for lesson in TutorialTrack::Guided.lessons() {
        for phase in 0..6 {
            found.push(json!({"lesson": lesson, "phase": phase, "title": lesson.title(), "explanation": lesson.explanation(),
                "action": lesson.suggested_action(phase), "instructions": [lesson.instruction(phase, None), lesson.instruction(phase, Some("⌘ x"))]}));
        }
    }
    found
}

/// Mostly what the lesson waits for, so that a run gets somewhere.
fn tutorial_runs(seed: usize) -> Value {
    let mut random = Random(seed as u64 * 77 + 5);
    let actions = actions();
    let track = [TutorialTrack::Guided, TutorialTrack::Quick][random.below(2)];
    let start = TutorialProgress {
        curriculum_version: [1, 1, 1, 1, 0, 2][random.below(6)],
        lesson_index: [0, 0, 1, 2, 3, 4, 5, 6, 7, 100][random.below(10)],
        phase: [0, 0, 0, 1, 2, 3, 255][random.below(7)],
        completed: random.below(12) == 0,
        track,
    };
    let mut tutorial = controller(start.clone());
    let first = json!({"progress": tutorial.progress(), "lesson": tutorial.lesson()});
    let mut steps = Vec::new();
    for _ in 0..24 {
        let kind = random.below(12);
        let (action, observed) = if kind == 0 {
            (Value::Null, tutorial.advance())
        } else {
            let wanted = tutorial.lesson().and_then(|lesson: TutorialLesson| lesson.suggested_action(tutorial.progress().phase));
            let action = match wanted {
                Some(action) if kind < 7 => action,
                _ => actions[random.below(actions.len())].clone(),
            };
            (json!(action), tutorial.observe(&action))
        };
        steps.push(json!({"action": action, "observed": format!("{observed:?}"), "progress": tutorial.progress(), "lesson": tutorial.lesson()}));
    }
    json!({"start": start, "first": first, "steps": steps})
}

fn lessons() -> Vec<Value> {
    let mut found = Vec::new();
    for track in &TRACKS {
        found.push(json!({"track": track.id, "title": track.title, "category": track.category, "duration": track.duration,
            "description": track.description, "outcome": track.outcome, "lessons": track.lessons}));
    }
    for lesson in Lesson::AVAILABLE {
        let name = |lesson: Lesson| format!("{lesson:?}");
        let allowed: Vec<Value> = actions().iter().map(|action| json!([action, practice_action_allowed(lesson, action)])).collect();
        found.push(json!({"lesson": name(lesson), "index": lesson.index(), "id": lesson.id(), "title": lesson.title(), "contents": lesson.contents(),
            "first": format!("{:?}", lesson.first_step()), "next": lesson.next().map(name), "checkpoints": lesson.checkpoints(),
            "from_id": Lesson::from_id(lesson.id()).map(name), "allowed": allowed}));
        for step in STEPS {
            found.push(json!({"at": name(lesson), "step": format!("{step:?}"), "done": step.completed_steps(), "action": step.suggested_action(),
                "instructions": [step.instruction(lesson, None), step.instruction(lesson, Some("⌘ x"))]}));
        }
    }
    found.push(json!({"numbers": (0..7).map(|number| Lesson::from_number(number).map(|lesson| format!("{lesson:?}"))).collect::<Vec<_>>(),
        "unknown": Lesson::from_id("essentials").is_some()}));
    found
}

fn practice_runs(seed: usize) -> Value {
    let mut random = Random(seed as u64 * 131 + 11);
    let actions = actions();
    let lesson = Lesson::AVAILABLE[seed % 4];
    let mut step = lesson.first_step();
    let mut steps = Vec::new();
    for _ in 0..30 {
        let action = match step.suggested_action() {
            Some(action) if random.below(3) > 0 => action,
            _ if step == PracticeStep::CommandRun && random.below(2) == 0 => Action::ToggleWrap,
            _ => actions[random.below(actions.len())].clone(),
        };
        let mode = match &action {
            Action::EnterMode(mode) if random.below(4) > 0 => *mode,
            _ => MODES[[0, 0, 0, 1, 1, 2, 3][random.below(7)]],
        };
        let (kind, contents) = [("same", lesson.contents()), ("same", lesson.contents()), ("fixed", EDIT_RESULT), ("changed", "changed")][random.below(4)];
        let cursor = [(15, 0), (15, 0), (14, 0), (15, 1), (0, 0)][random.below(5)];
        let mut one = || random.below(2) == 0;
        let view = PracticeView { command_palette_open: one(), wrapping: one(), shortcuts_open: one(), file_matches_buffer: one(), dirty: one() };
        let observed = step.observe(lesson, &action, mode, contents, cursor);
        let between = format!("{step:?}");
        let seen = step.observe_view(&action, view);
        steps.push(json!({"action": action, "mode": mode, "contents": kind, "cursor": cursor,
            "view": [view.command_palette_open, view.wrapping, view.shortcuts_open, view.file_matches_buffer, view.dirty],
            "observed": observed, "between": between, "seen": seen, "step": format!("{step:?}")}));
    }
    json!({"run": format!("{lesson:?}"), "steps": steps})
}
