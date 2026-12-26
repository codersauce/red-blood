//! Keys by name: modifiers such as "CS", then a character or a name such as "PageUp" or "F5".
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MediaKeyCode};

pub const NAMED: [(&str, KeyCode); 21] = [
    ("Null", KeyCode::Null),
    ("BackTab", KeyCode::BackTab),
    ("Backspace", KeyCode::Backspace),
    ("Enter", KeyCode::Enter),
    ("Left", KeyCode::Left),
    ("Right", KeyCode::Right),
    ("Up", KeyCode::Up),
    ("Down", KeyCode::Down),
    ("Home", KeyCode::Home),
    ("End", KeyCode::End),
    ("PageUp", KeyCode::PageUp),
    ("PageDown", KeyCode::PageDown),
    ("Tab", KeyCode::Tab),
    ("Delete", KeyCode::Delete),
    ("Insert", KeyCode::Insert),
    ("Esc", KeyCode::Esc),
    ("Menu", KeyCode::Menu),
    ("CapsLock", KeyCode::CapsLock),
    ("PrintScreen", KeyCode::PrintScreen),
    ("KeypadBegin", KeyCode::KeypadBegin),
    ("MediaPlay", KeyCode::Media(MediaKeyCode::Play)),
];

pub fn event(modifiers: &str, name: &str, kind: &str) -> KeyEvent {
    let mut chars = name.chars();
    let code = match (chars.next(), chars.next()) {
        (Some(only), None) => KeyCode::Char(only),
        _ => match NAMED.iter().find(|(known, _)| *known == name) {
            Some((_, code)) => *code,
            None => KeyCode::F(name[1..].parse().expect("a key")),
        },
    };
    let kind = match kind {
        "press" => KeyEventKind::Press,
        "repeat" => KeyEventKind::Repeat,
        "release" => KeyEventKind::Release,
        other => panic!("unknown kind {other}"),
    };
    KeyEvent::new_with_kind(code, self::modifiers(modifiers), kind)
}

pub fn modifiers(letters: &str) -> KeyModifiers {
    letters.chars().fold(KeyModifiers::NONE, |all, letter| {
        all | match letter {
            'S' => KeyModifiers::SHIFT,
            'C' => KeyModifiers::CONTROL,
            'A' => KeyModifiers::ALT,
            'W' => KeyModifiers::SUPER,
            'H' => KeyModifiers::HYPER,
            'M' => KeyModifiers::META,
            other => panic!("unknown modifier {other}"),
        }
    })
}
