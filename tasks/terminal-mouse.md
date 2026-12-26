model: astra
effort: high
kind: translate
write: red/editor/terminals/mouse.blood
check: blood check && blood lint red/editor/terminals && blood test red/editor/terminals/mouse_tests.blood

# Port the mouse of red's terminals

`red/editor/terminals/mouse.blood` routes the pointer to the program in a terminal, scrolls its history, and turns a drag into a selection. Port the Rust at the end of this file into it, in place of the `todo.port` in `terminal_mouse_event`. The tests in `mouse_tests.blood` fail now, all at that `todo.port`. Helpers are in `helpers_tests.blood`. Other tests in this folder fail until other work is merged, so the check runs only these.

What's there already:

- `state.blood` next to it: `Terminals`, `active_live_terminal`, `window_terminal`, `terminal_area`, `terminal_window`. `editor.terminals.panes` is `red.terminal.windows.Panes` (`red/terminal/windows/panes.blood`), with `find(id)` for the place in `list`, and `Panes.close` as the only way to forget a terminal.
- `place.blood`: `place_terminal`, `show_in_window`, `select_buffer_by_id`, `say_what_is_covered`. `open.blood`: `open_terminal`, `take_back_terminal`, `close_active_window`, `drop_hidden_buffer`, `name_terminal`. `freeze.blood`: `resume_terminal`, `show_transcript`, `thaw`. `keys.blood`: `terminal_prefix`.
- A pane's `session` is a `red.terminal.Session` (`red/terminal/session*.blood`).
- Windows name their buffer by its ID here, not by its index. `red/editor/panes/focus.blood` has `focus_target`, `focus_ring` and `current_focus_target`.
- The click that focuses a terminal returns `Refresh`. `red/editor/mouse/gestures.blood` shows how other gestures return their actions.
- `agent_title_mouse` belongs to the agent's terminals.

**The agent's terminals come later.** No pane has `owned` or `agent` set yet. Leave out what only concerns those, and don't invent a stand-in. Where a function would do something else for such a pane, call `todo.port("src/editor/terminal_windows.rs:LINE name")` in that branch, so that it can't be forgotten.

Follow `PORTING.md`. No improvement from `IMPROVEMENTS.md` applies. Don't change any test. If one contradicts the Rust, say so instead.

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

Lines 700 to 803, from red 881ac1915.

```rust
    /// Routes the pointer. `None` leaves the event to the rest of the editor.
    pub(super) fn terminal_mouse_event(&mut self, mouse: &MouseEvent) -> Option<Option<KeyAction>> {
        let released = matches!(mouse.kind, MouseEventKind::Up(_));
        let moving = matches!(mouse.kind, MouseEventKind::Drag(_)) || released;
        // A gesture belongs to the terminal it started in, even outside its window.
        if moving {
            if let Some(owner) = self.terminals.mouse_owner {
                if released {
                    self.terminals.mouse_owner = None;
                }
                if let Some((window, _)) = self.terminal_window(owner) {
                    self.forward_mouse(owner, &window, mouse);
                }
                return Some(None);
            }
            if let Some(start) = self.terminals.selection_start.take() {
                if released {
                    return Some(None);
                }
                return Some(Some(KeyAction::Multiple(vec![
                    Action::FreezeTerminal,
                    Action::MousePress {
                        column: start.column,
                        row: start.row,
                        modifiers: KeyModifiers::NONE,
                    },
                    Action::MouseDrag {
                        column: mouse.column,
                        row: mouse.row,
                        finish: false,
                    },
                ])));
            }
            return None;
        }

        let (x, y) = (usize::from(mouse.column), usize::from(mouse.row));
        let window = self.window_manager.window_at_position(x, y)?.1.clone();
        if let Some(handled) = self.agent_title_mouse(&window, mouse) {
            return Some(handled);
        }
        let id = self
            .window_terminal(&window)
            .filter(|id| self.terminals.is_live(*id))?;
        let (left, top, width, height) = self.terminal_area(&window);
        if !(left..left + width).contains(&x) || !(top..top + height).contains(&y) {
            return None;
        }
        // Shift reaches past a program that captures the mouse, as in other terminals.
        let bypass = mouse.modifiers.contains(KeyModifiers::SHIFT);
        match mouse.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                if bypass || !self.forward_mouse(id, &window, mouse) {
                    let lines = isize::try_from(self.config.mouse_scroll_lines.unwrap_or(3))
                        .unwrap_or(isize::MAX);
                    let up = mouse.kind == MouseEventKind::ScrollUp;
                    let session = &mut self.terminals.pane_mut(id)?.session;
                    session.wheel(if up { -lines } else { lines });
                }
                Some(None)
            }
            MouseEventKind::Down(button) => {
                // The click that focuses a terminal is not also a click in its program.
                let refocused = self.focus_target(&FocusTarget::Window(window.id));
                if !refocused && !bypass && self.forward_mouse(id, &window, mouse) {
                    self.terminals.mouse_owner = Some(id);
                } else if button == crossterm::event::MouseButton::Left {
                    self.terminals.selection_start = Some(*mouse);
                }
                Some(refocused.then_some(KeyAction::Single(Action::Refresh)))
            }
            MouseEventKind::Moved => {
                self.forward_mouse(id, &window, mouse);
                Some(None)
            }
            _ => None,
        }
    }

    /// Returns false if the program did not ask for the mouse.
    fn forward_mouse(&mut self, id: BufferId, window: &Window, mouse: &MouseEvent) -> bool {
        let (left, top, width, height) = self.terminal_area(window);
        let input = match mouse.kind {
            MouseEventKind::Down(button) => MouseInput::Press(button),
            MouseEventKind::Up(button) => MouseInput::Release(button),
            MouseEventKind::Drag(button) => MouseInput::Drag(button),
            MouseEventKind::Moved => MouseInput::Move,
            MouseEventKind::ScrollUp => MouseInput::WheelUp,
            MouseEventKind::ScrollDown => MouseInput::WheelDown,
            _ => return false,
        };
        let within = |at: u16, start: usize, length: usize| {
            usize::from(at)
                .saturating_sub(start)
                .min(length.saturating_sub(1))
        };
        let x = within(mouse.column, left, width);
        let y = within(mouse.row, top, height);
        self.terminals
            .pane_mut(id)
            .is_some_and(|pane| pane.session.mouse(input, mouse.modifiers, x, y))
    }

    /// Cells of a terminal window as `(left, top, width, height)`. Frozen output uses
```
