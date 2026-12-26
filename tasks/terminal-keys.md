model: astra
effort: high
kind: translate
write: red/editor/terminals/keys.blood
check: blood check && blood lint red/editor/terminals && blood test red/editor/terminals

# Port the keys of red's terminals

`red/editor/terminals/keys.blood` decides which keys and pastes reach the program in a terminal. Port the Rust at the end of this file into it, in place of the `todo.port` in `terminal_key_event`. Follow `PORTING.md`. No improvement from `IMPROVEMENTS.md` applies.

The tests are in `keys_tests.blood`, with helpers in `helpers_tests.blood`. 8 of them fail now, all at that `todo.port`. Don't change any test.

What's there already:

- `state.blood` next to it: `active_live_terminal`, `window_terminal` and the `Terminals` group. `editor.terminals.panes` is `red.terminal.windows.Panes` (`red/terminal/windows/panes.blood`), with `find(id)` for the place in `list`.
- A pane's `session` is a `red.terminal.Session` with `send_key`, `paste`, `is_read_only` and `brackets_pastes`. Look for the other names in `red/terminal`.
- Rust's `Editor` is split into groups here: `editor.input.waiting_key_action`, `editor.input.waiting_command`, `clear_keymap_hints(mut editor.input)`, `editor.screen.pane_resize_mode`, `editor.settings.config.keys.normal`, `is_waiting_for_key_sequence(editor.input, editor.marks)`, `key_string_for_event`. `red/editor/events/runtime.blood` shows how they're used.
- `active_window_has_keyboard` isn't ported yet. Its Rust is in the first part below, and it belongs into this file.

**The agent's terminals come later.** No pane has `owned` or `agent` set yet, and nobody can hand over control. Leave out `active_terminal_control`, `read_only_key`, `explain_read_only`, `chapter_keys`, `go_to_terminal_chapter` and the Enter key of `add_control_keys`. Where Rust would get there with a pane that is `owned` or read-only, call `todo.port("src/editor/terminal_windows.rs:LINE name")`, so that it can't be forgotten. The port has no Helix mode, so `normal_keys` is only `config.keys.normal`.

`Tab` after the prefix belongs to every terminal, so `add_control_keys` keeps that part.

Reply with every place where the Blood does something else than the Rust, and with anything in the Rust that looks like a bug. Port it as it is.

## Sources (the rule of this project, for you too)

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.

## The Rust: src/editor/terminal_windows.rs

Lines 398 to 703, from red 881ac1915.

```rust
    pub(super) fn active_live_terminal(&self) -> Option<BufferId> {
        self.window_terminal(self.window())
            .filter(|id| self.terminals.is_live(*id))
    }

    /// Whether keys reach the active window rather than a prompt, dialog or pane.
    fn active_window_has_keyboard(&self) -> bool {
        #[cfg(feature = "helix")]
        if self.felix_prompt().is_some() {
            return false;
        }
        self.keyboard_shortcuts.is_none()
            && !self.guide_has_keyboard()
            && self.substitute_confirmation.is_none()
            && self.pane_resize_mode.is_none()
            && !self.has_term()
            && !self.workspace_manager.is_active()
            && !self.panel_manager.has_focused_panel()
            && self
                .current_dialog
                .as_ref()
                .is_none_or(|dialog| dialog.allows_event_passthrough())
    }

    /// The live terminal that receives keys right now.
    pub(super) fn focused_terminal(&self) -> Option<BufferId> {
        self.active_live_terminal()
            .filter(|_| self.active_window_has_keyboard())
    }

    /// Routes keys and pastes. `None` leaves the event to the rest of the editor.
    pub(super) fn terminal_key_event(&mut self, event: &Event) -> Option<Option<KeyAction>> {
        if self.waiting_key_action.is_some() {
            // The key after the prefix. A paste cancels it and is typed.
            if !matches!(event, Event::Paste(_)) {
                return None;
            }
        }
        let pressed = matches!(event, Event::Key(key) if key.kind != KeyEventKind::Release);
        if pressed && self.pane_resize_mode.is_some() {
            // The user is resizing this window, not typing into it.
            return None;
        }
        let Some(id) = self.focused_terminal() else {
            return self.frozen_terminal_key(event);
        };
        match event {
            Event::Paste(text) => {
                self.waiting_key_action = None;
                self.waiting_command = None;
                self.clear_keymap_hints();
                let pane = self.terminals.pane_mut(id)?;
                if pane.session.is_read_only() {
                    self.explain_read_only();
                    return Some(Some(KeyAction::Single(Action::Refresh)));
                }
                // Otherwise the shell only puts it into its line.
                if text.contains(['\r', '\n']) && !pane.session.brackets_pastes() {
                    pane.note_enter();
                }
                pane.session.paste(text);
                Some(None)
            }
            Event::Key(key) => {
                if key.kind == KeyEventKind::Release {
                    return Some(None);
                }
                self.clear_keymap_hints();
                let name = Self::key_string_for_event(event);
                let (prefix, _) = self.terminal_prefix();
                if name.as_deref() == Some(prefix.as_str()) {
                    return Some(Some(KeyAction::Nested(self.terminal_prefix_keys(&prefix))));
                }
                if name
                    .as_ref()
                    .is_some_and(|name| self.toggles_terminal(name, key))
                {
                    return Some(Some(KeyAction::Single(Action::ToggleTerminal)));
                }
                if self.active_terminal_control() == Some(Control::Idle) {
                    if let Some(keys) = self.chapter_keys(event) {
                        return Some(Some(KeyAction::Nested(keys)));
                    }
                }
                if self.terminals.pane(id)?.session.is_read_only() {
                    return Some(self.read_only_key(key, &name.unwrap_or_default()));
                }
                let pane = self.terminals.pane_mut(id)?;
                let is_control = key.modifiers == KeyModifiers::CONTROL;
                if key.code == KeyCode::Enter
                    || is_control && matches!(key.code, KeyCode::Char('j' | 'm'))
                {
                    pane.note_enter();
                }
                pane.session.send_key(key);
                Some(None)
            }
            _ => None,
        }
    }

    /// Nothing can be typed into the agent's commands, so keys read the output instead.
    /// Where the user could take control, typing says how.
    fn read_only_key(&mut self, key: &KeyEvent, name: &str) -> Option<KeyAction> {
        let types = matches!(
            key.code,
            KeyCode::Char(_) | KeyCode::Backspace | KeyCode::Tab
        ) && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER);
        if matches!(name, "i" | "a" | "I" | "A" | "Enter")
            || types && self.active_terminal_control() == Some(Control::Agent)
        {
            self.explain_read_only();
            return Some(KeyAction::Single(Action::Refresh));
        }
        let mut actions = vec![Action::FreezeTerminal];
        match self.normal_keys().get(name)? {
            KeyAction::Single(action) => actions.push(action.clone()),
            KeyAction::Multiple(more) => actions.extend(more.iter().cloned()),
            // The rest of a sequence works once the output is frozen.
            _ => {}
        }
        Some(KeyAction::Multiple(actions))
    }

    fn explain_read_only(&mut self) {
        let (prefix, _) = self.terminal_prefix();
        let message = match self.active_terminal_control() {
            Some(Control::Agent) if self.active_shared_terminal().is_some() => {
                format!("The agent has your shell · {prefix} Enter takes it back")
            }
            Some(Control::Idle) => {
                format!("Nothing runs here · {prefix} Enter opens your shell in it")
            }
            Some(_) => {
                format!(
                    "The agent has control · {prefix} Enter takes it · {prefix} [ copies output"
                )
            }
            None => "The agent runs this command · Move, search and yank its output".to_string(),
        };
        self.set_legacy_message(Some(message));
    }

    /// In frozen output, the keys that would start typing return to the program.
    fn frozen_terminal_key(&mut self, event: &Event) -> Option<Option<KeyAction>> {
        if self.active_terminal_control().is_some()
            && self.mode == Mode::Normal
            && self.active_window_has_keyboard()
            && !self.is_waiting_for_key_sequence()
        {
            // Control can change hands while the user reads frozen output.
            let (prefix, _) = self.terminal_prefix();
            if Self::key_string_for_event(event).as_deref() == Some(prefix.as_str()) {
                let mut keys = self.window_keys(&prefix);
                self.add_control_keys(&mut keys);
                return Some(Some(KeyAction::Nested(keys)));
            }
        }
        if let Some(keys) = self.chapter_keys(event) {
            return Some(Some(KeyAction::Nested(keys)));
        }
        let Event::Key(KeyEvent {
            code: KeyCode::Char('i' | 'a' | 'I' | 'A' | 'q') | KeyCode::Enter,
            modifiers: KeyModifiers::NONE | KeyModifiers::SHIFT,
            kind: KeyEventKind::Press,
            ..
        }) = event
        else {
            return None;
        };
        (self.current_buffer().terminal
            && self.mode == Mode::Normal
            && self.active_window_has_keyboard()
            && !self.is_waiting_for_key_sequence())
        .then_some(Some(KeyAction::Single(Action::ResumeTerminal)))
    }

    /// `[[` and `]]` move between the commands of an agent's terminal.
    fn chapter_keys(&self, event: &Event) -> Option<HashMap<String, KeyAction>> {
        let owned = self
            .terminals
            .pane(self.current_buffer().id())
            .is_some_and(|pane| pane.owned);
        if !owned
            || self.mode != Mode::Normal
            || !self.active_window_has_keyboard()
            || self.is_waiting_for_key_sequence()
        {
            return None;
        }
        let name = Self::key_string_for_event(event)?;
        let action = match name.as_str() {
            "[" => Action::TerminalChapter(/*forward*/ false),
            "]" => Action::TerminalChapter(/*forward*/ true),
            _ => return None,
        };
        let mut keys = match self.normal_keys().get(&name) {
            Some(KeyAction::Nested(keys)) => keys.clone(),
            _ => HashMap::new(),
        };
        let action = if self.active_live_terminal().is_some() {
            KeyAction::Multiple(vec![Action::FreezeTerminal, action])
        } else {
            KeyAction::Single(action)
        };
        keys.insert(name, action);
        Some(keys)
    }

    /// Moves to where the previous or next command in frozen output ended.
    pub(super) fn go_to_terminal_chapter(&mut self, forward: bool) {
        let line = self.window().vtop + self.window().cy;
        let text = self.current_buffer().contents();
        let mut ends = text
            .lines()
            .enumerate()
            .filter(|(_, line)| super::agent_terminals::is_chapter_end(line))
            .map(|(at, _)| at);
        let target = if forward {
            ends.find(|at| *at > line)
        } else {
            ends.take_while(|at| *at < line).last()
        };
        match target {
            Some(target) => self.position_at_line(target + 1, GoToLinePosition::Center),
            None => self.set_legacy_message(Some("No more commands here".to_string())),
        }
    }

    /// Normal-mode keys of the editing model in use.
    fn normal_keys(&self) -> &HashMap<String, KeyAction> {
        #[cfg(feature = "helix")]
        if self.config.editing_model == crate::config::EditingModel::Helix {
            return &super::felix::native_keys().normal;
        }
        &self.config.keys.normal
    }

    /// A key bound directly to the toggle works from inside a terminal too, as long
    /// as it is not a character the program needs.
    fn toggles_terminal(&self, name: &str, key: &KeyEvent) -> bool {
        let typed = matches!(key.code, KeyCode::Char(_))
            && !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER);
        !typed
            && matches!(
                self.normal_keys().get(name),
                Some(KeyAction::Single(Action::ToggleTerminal))
            )
    }

    /// The configured prefix, or the default when it would lock the user in.
    pub(super) fn terminal_prefix(&self) -> (String, KeyEvent) {
        parse_prefix(&self.config.terminal.prefix).unwrap_or_else(|| {
            (
                DEFAULT_PREFIX.to_string(),
                KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
            )
        })
    }

    /// Window commands plus the few keys that only make sense in a terminal.
    fn terminal_prefix_keys(&self, prefix: &str) -> HashMap<String, KeyAction> {
        let mut keys = self.window_keys(prefix);
        self.add_control_keys(&mut keys);
        for (key, action) in [
            (prefix, Action::SendTerminalPrefix),
            (".", Action::SendTerminalPrefix),
            ("[", Action::FreezeTerminal),
            (":", Action::EnterMode(Mode::Command)),
        ] {
            keys.insert(key.to_string(), KeyAction::Single(action));
        }
        keys
    }

    fn window_keys(&self, prefix: &str) -> HashMap<String, KeyAction> {
        let normal = self.normal_keys();
        [prefix, DEFAULT_PREFIX]
            .into_iter()
            .find_map(|key| match normal.get(key) {
                Some(KeyAction::Nested(keys)) => Some(keys.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// Keys for terminals, and for one that can change hands.
    fn add_control_keys(&self, keys: &mut HashMap<String, KeyAction>) {
        if self.window_terminal(self.window()).is_some() {
            let action = KeyAction::Single(Action::NextTerminal);
            keys.insert("Tab".to_string(), action);
        }
        if self.active_terminal_control().is_some() {
            let action = KeyAction::Single(Action::ToggleTerminalControl);
            keys.insert("Enter".to_string(), action);
        }
    }

```
