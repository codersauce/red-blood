model: ada
effort: high
kind: review

# Review the keys of red's terminals

`red/emulator/keys.blood` turns a key press into what Ghostty's encoder needs. It's a port of the Rust below, and its author can't review it. Look for differences in what a program in the terminal receives. Don't change any file.

The test in `red/emulator/keys_tests.blood` compares it with 46,800 encodings recorded from Rust red (`red/terminal/fixtures/keys.jsonl`, described in the README there). You can't run it, because the jail has no Ghostty library. `pkg/ghostty` has the declarations, and `red/tui` or the package `tty` the key types.

1. **Compare each branch** with the Rust: every key code and modifier, repeats and releases, characters outside ASCII, F keys above 25, media and modifier keys, text for keys without any.
2. **Check the constants** in `pkg/ghostty` that this file uses, for order and gaps.
3. **What does the test miss?** Name inputs that aren't in the recording, or that it couldn't tell apart, and say what each side does with them.
4. **Is anything harder to read than it needs to be?**

For each finding, give the input, what Rust red does, what the port does and how sure you are. Say so if there are none. Don't pad the list.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## The Rust: src/embedded_terminal/keys.rs

```rust
//! Maps Crossterm keys to the physical keys Ghostty encodes.
//!
//! Crossterm reports the produced character, so the physical key is inferred from a US
//! layout. It only matters to programs that ask for the Kitty protocol; the text and
//! modifiers are exact either way.

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ghostty_vt::key::{Action, Event, Key, Mods};

/// Fills `event` from `key`. Returns false for input a terminal has no bytes for.
pub(super) fn fill(event: &mut Event, key: &KeyEvent) -> bool {
    let action = match key.kind {
        KeyEventKind::Press => Action::Press,
        KeyEventKind::Repeat => Action::Repeat,
        KeyEventKind::Release => return false,
    };
    let mut mods = modifiers(key.modifiers);
    let mut text = None;
    let mut unshifted = None;
    let physical = match key.code {
        KeyCode::Char(c) => {
            let (physical, base) = character(c);
            text = Some(c);
            unshifted = Some(base);
            physical
        }
        KeyCode::Null => {
            mods |= Mods::CTRL;
            text = Some(' ');
            unshifted = Some(' ');
            Key::Space
        }
        KeyCode::BackTab => {
            mods |= Mods::SHIFT;
            Key::Tab
        }
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Enter => Key::Enter,
        KeyCode::Left => Key::ArrowLeft,
        KeyCode::Right => Key::ArrowRight,
        KeyCode::Up => Key::ArrowUp,
        KeyCode::Down => Key::ArrowDown,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Tab => Key::Tab,
        KeyCode::Delete => Key::Delete,
        KeyCode::Insert => Key::Insert,
        KeyCode::Esc => Key::Escape,
        KeyCode::Menu => Key::ContextMenu,
        KeyCode::F(number @ 1..=25) => offset(Key::F1, i32::from(number) - 1),
        _ => return false,
    };
    // Shift already did its work when it selected another character.
    let consumed = if text.is_some() && text != unshifted {
        Mods::SHIFT
    } else {
        Mods::empty()
    };
    event
        .set_action(action)
        .set_key(physical)
        .set_mods(mods)
        .set_consumed_mods(consumed)
        .set_utf8(text.map(String::from))
        .set_unshifted_codepoint(unshifted.unwrap_or('\0'));
    true
}

/// Control keys that share a byte with Escape, Tab or Enter.
pub(super) fn control_byte(key: &KeyEvent) -> Option<u8> {
    match (key.code, key.modifiers) {
        (KeyCode::Char('['), KeyModifiers::CONTROL) => Some(0x1b),
        (KeyCode::Char('i'), KeyModifiers::CONTROL) => Some(b'\t'),
        (KeyCode::Char('m'), KeyModifiers::CONTROL) => Some(b'\r'),
        _ => None,
    }
}

pub(super) fn modifiers(modifiers: KeyModifiers) -> Mods {
    [
        (KeyModifiers::SHIFT, Mods::SHIFT),
        (KeyModifiers::CONTROL, Mods::CTRL),
        (KeyModifiers::ALT | KeyModifiers::META, Mods::ALT),
        (KeyModifiers::SUPER, Mods::SUPER),
    ]
    .into_iter()
    .filter(|(from, _)| modifiers.intersects(*from))
    .fold(Mods::empty(), |mods, (_, to)| mods | to)
}

fn offset(first: Key, by: i32) -> Key {
    Key::try_from(first as i32 + by).unwrap_or(Key::Unidentified)
}

/// The key that types `c`, and the character that key types without Shift.
fn character(c: char) -> (Key, char) {
    const SHIFTED: &str = "~|{}<>)!@#$%^&*(+_:\"?";
    const PLAIN: &str = "`\\[],.0123456789=-;'/";
    let base = SHIFTED
        .chars()
        .position(|shifted| shifted == c)
        .and_then(|at| PLAIN.chars().nth(at))
        .unwrap_or(c)
        .to_ascii_lowercase();
    let key = match base {
        'a'..='z' => offset(Key::A, base as i32 - 'a' as i32),
        '0'..='9' => offset(Key::Digit0, base as i32 - '0' as i32),
        '`' => Key::Backquote,
        '\\' => Key::Backslash,
        '[' => Key::BracketLeft,
        ']' => Key::BracketRight,
        ',' => Key::Comma,
        '.' => Key::Period,
        '=' => Key::Equal,
        '-' => Key::Minus,
        ';' => Key::Semicolon,
        '\'' => Key::Quote,
        '/' => Key::Slash,
        ' ' => Key::Space,
        _ => Key::Unidentified,
    };
    (key, base)
}
```

## The Rust: `send_key` in src/embedded_terminal/session.rs, which calls it

```rust
    pub fn send_key(&mut self, key: &KeyEvent) {
        let engine = self.engine.get_mut();
        if !keys::fill(&mut engine.key_event, key) {
            return;
        }
        // Ghostty reports these unambiguously even to programs that never asked.
        let plain = engine
            .terminal
            .kitty_keyboard_flags()
            .is_ok_and(|flags| flags.is_empty());
        if let Some(byte) = keys::control_byte(key).filter(|_| plain) {
            self.type_bytes(vec![byte]);
            return;
        }
        let mut bytes = Vec::new();
        engine
            .key_encoder
            .set_options_from_terminal(&engine.terminal);
        // Crossterm has already told Alt apart from an Option-typed character.
        engine
            .key_encoder
            .set_macos_option_as_alt(key::OptionAsAlt::True);
        match engine
            .key_encoder
            .encode_to_vec(&engine.key_event, &mut bytes)
        {
            Ok(()) => self.type_bytes(bytes),
            Err(error) => crate::log!("terminal key encoding failed: {error}"),
        }
    }
```
