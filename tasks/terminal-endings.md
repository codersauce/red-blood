model: ada
effort: high
kind: translate
write: red/editor/terminals/service.blood
write: red/editor/terminals/toggle.blood
check: blood check && blood lint red/editor/terminals && blood test red/editor/terminals/service_tests.blood

# Port the rounds, the endings and the toggle of red's terminals

Two files with `todo.port` in them: `service.blood` brings the output of programs to the screen, and closes what has ended. `toggle.blood` goes to a terminal and back. Port the Rust at the end of this file into them. A mistake here closes the wrong window or loses output that someone is reading, which is why you get it.

The tests in `service_tests.blood` fail now, at those `todo.port`. Helpers are in `helpers_tests.blood`. Other tests in this folder fail until other work is merged, so the check runs only these.

What's there already:

- `state.blood` next to it: `Terminals`, `active_live_terminal`, `window_terminal`, `terminal_area`, `terminal_window`. `editor.terminals.panes` is `red.terminal.windows.Panes` (`red/terminal/windows/panes.blood`), with `find(id)` for the place in `list`, and `Panes.close` as the only way to forget a terminal.
- `place.blood`: `place_terminal`, `show_in_window`, `select_buffer_by_id`, `say_what_is_covered`. `open.blood`: `open_terminal`, `take_back_terminal`, `close_active_window`, `drop_hidden_buffer`, `name_terminal`. `freeze.blood`: `resume_terminal`, `show_transcript`, `thaw`. `keys.blood`: `terminal_prefix`.
- A pane's `session` is a `red.terminal.Session` (`red/terminal/session*.blood`).
- Windows name their buffer by its ID here, not by its index. `red/editor/panes/focus.blood` has `focus_target`, `focus_ring` and `current_focus_target`.

What's different from the Rust:

- **Nothing draws here.** Where Rust calls `render`, set `step.damage = .Everything` if there's a `step`, or else `note_change(mut editor.changes, .Everything)`. `render_editor_windows_frame` also becomes `note_change`. Keep `last_frame` and `frame_owed`, because the 15 ms between two frames stay. Times are `services.now.monotonic`, in nanoseconds.
- **A program starts a moment after it's asked to.** `Pumped.failed` then says why it couldn't. In Rust that's the error of `TerminalSession::spawn` in `open_terminal`, so treat it the same way, with `take_back_terminal`. It has to work for a terminal that isn't the active one any more, too. Add the test that's missing for this to your reply, not to a file.
- `close_terminal` and `service_terminals` have no `ActionStep` in some callers. `red/editor/service_background.blood` and `red/editor/plugins` show how background work runs an action. Keep the signatures that are there.
- `is_typing_in_terminal`, `agent_titles_changed`, `agent_watch`, `guide_can_bring_back`, the glow (`ink`) and `errors` belong to the agent and to Flare. Leave them out.
- `delete_current_buffer` in `red/editor/documents/buffers.blood` takes the `step`.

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

From red 881ac1915. Lines 1183 to 1271:

```rust
    /// Shows the user's next terminal in this window. Hidden ones come first.
    pub(super) fn next_own_terminal(&mut self) {
        let here = self.current_buffer().id();
        let own = self.terminals.panes.iter();
        let mut others: Vec<_> = own
            .filter(|pane| pane.agent.is_none() && pane.buffer_id != here)
            .map(|pane| (self.terminal_window(pane.buffer_id), pane.buffer_id))
            .collect();
        others.sort_by_key(|(window, _)| window.is_some());
        match others.into_iter().next() {
            Some((Some((window, _)), _)) => {
                self.focus_target(&FocusTarget::Window(window.id));
            }
            Some((None, id)) => {
                if let Some(index) = self.preview_buffer_index(id) {
                    self.select_buffer(index);
                }
            }
            None => self.set_legacy_message(Some("There is no other terminal".to_string())),
        }
    }

    /// Jumps to the last used terminal, or back to where the last jump started.
    pub(super) async fn toggle_terminal(
        &mut self,
        screen: &mut RenderBuffer,
        runtime: &mut Runtime,
    ) -> anyhow::Result<()> {
        let in_terminal = self.current_buffer().terminal && !self.panel_manager.has_focused_panel();
        if in_terminal {
            self.leave_terminal();
            self.request_diagnostics().await?;
            return self.render(screen);
        }
        // The agent's output is not something to jump to and type in.
        let own = |pane: &&TerminalPane| pane.agent.is_none();
        let last = self.terminals.panes.iter().rfind(own);
        let Some(id) = last.map(|pane| pane.buffer_id) else {
            return self.open_terminal(None, screen).await;
        };
        let origin = self.current_focus_target();
        self.panel_manager.focus_editor();
        if let Some((window, _)) = self.terminal_window(id) {
            self.focus_target(&FocusTarget::Window(window.id));
        } else if let Some(index) = self.preview_buffer_index(id) {
            if self.place_terminal(index, /*of_agent*/ false, false, None) {
                self.say_what_is_covered(id);
            } else {
                self.set_current_buffer(screen, index).await?;
            }
        }
        self.terminals.return_to = origin;
        // Jumping to a terminal means typing in it, even if it was left frozen.
        self.resume_terminal(screen, runtime).await
    }

    pub(super) fn leave_terminal(&mut self) {
        let is_terminal = |editor: &Self, target: &FocusTarget| match target {
            FocusTarget::Panel(_) => false,
            FocusTarget::Window(id) => editor
                .window_manager
                .window(*id)
                .is_none_or(|window| editor.buffer_manager[window.buffer_index].terminal),
        };
        if let Some(target) = self.terminals.return_to.take() {
            if !is_terminal(self, &target) && self.focus_target(&target) {
                return;
            }
        }
        let other = self
            .focus_ring()
            .into_iter()
            .find(|target| matches!(target, FocusTarget::Window(_)) && !is_terminal(self, target));
        if let Some(target) = other {
            self.focus_target(&target);
            return;
        }
        // Only terminals are on screen: show the last file in this window instead.
        let recent = self
            .buffer_manager
            .recent_buffer_ids()
            .rev()
            .filter_map(|id| self.preview_buffer_index(id))
            .chain(0..self.buffer_manager.len())
            .find(|index| !self.buffer_manager[*index].terminal);
        if let Some(index) = recent {
            self.select_buffer(index);
        }
    }

```

Lines 1447 to 1682:

```rust
    /// Feeds output to every terminal and repaints the visible ones.
    pub(super) async fn service_terminals(
        &mut self,
        screen: &mut RenderBuffer,
    ) -> anyhow::Result<()> {
        if self.terminals.panes.is_empty() {
            return Ok(());
        }
        self.reconcile_terminals();
        let focused = self.focused_terminal().filter(|_| self.is_focused);
        // The most recently focused terminal is the one the toggle returns to.
        if let Some(at) = focused.and_then(|id| {
            self.terminals
                .panes
                .iter()
                .position(|pane| pane.buffer_id == id)
        }) {
            self.terminals.panes[at..].rotate_left(1);
        }

        // Someone who went elsewhere by themselves needs no way back.
        let here = match self.current_focus_target() {
            Some(FocusTarget::Window(_)) => Some(self.current_buffer().id()),
            _ => None,
        };
        let mut clipboard = None;
        let mut names = Vec::new();
        let mut changed = Vec::new();
        let now = Instant::now();
        let still = self.config.agent.reduced_motion;
        for pane in &mut self.terminals.panes {
            pane.answering &= here == Some(pane.buffer_id);
            pane.session
                .set_focused(focused == Some(pane.buffer_id) && pane.frozen.is_none());
            // What the user types is no news to them.
            let shines = pane.owned && !still && pane.frozen.is_none() && !pane.user_has_control();
            let before = shines.then(|| pane.session.position().cursor.0);
            let pumped = pane.session.pump();
            if pumped.title_changed || pumped.exited.is_some() && pane.owned {
                names.push(pane.buffer_id);
            }
            if pumped.changed {
                pane.last_output = Some(now);
                match before {
                    Some(before) => {
                        let cursor = pane.session.position().cursor;
                        let height = pane.session.size().1.into();
                        pane.ink.wet(before, cursor, height, now);
                    }
                    None => pane.ink.clear(),
                }
                if pane.frozen.is_none() {
                    changed.push(pane.buffer_id);
                }
            }
            if let Some(status) = pumped.exited {
                let failed_start = status.code != 0 && pane.started.elapsed() < FAILED_START;
                pane.exit = Some(Exit {
                    status,
                    keep: pane.command.is_some() || failed_start,
                    announced: false,
                });
            }
            // The user's clipboard is not the agent's to write.
            clipboard = pumped.clipboard.filter(|_| pane.may_copy()).or(clipboard);
        }
        if let Some(text) = clipboard {
            self.write_system_clipboard(&text);
        }
        for pane in &mut self.terminals.panes {
            let key = pane.agent.as_ref().filter(|_| pane.owned);
            let ending = key.and_then(|key| self.agent_watch.ending(key, now, still));
            if pane.errors.is_none() && ending.is_some_and(|ending| ending.failed) {
                let rows = pane.session.rows_where(is_error_line);
                pane.errors = Some(rows.unwrap_or_default());
            }
        }
        for id in names {
            self.name_terminal(id);
            self.terminals.frame_owed = true;
        }
        self.terminals.frame_owed |=
            self.agent_titles_changed(Instant::now()) || self.is_typing_in_terminal();
        self.terminals.frame_owed |= changed
            .into_iter()
            .any(|id| self.terminal_window(id).is_some());

        self.settle_exited_terminals(screen).await?;

        let due = self
            .terminals
            .last_frame
            .is_none_or(|at| at.elapsed() >= FRAME_INTERVAL);
        if self.terminals.frame_owed && due {
            self.terminals.frame_owed = false;
            self.render_editor_windows_frame(screen)?;
            self.terminals.last_frame = Some(Instant::now());
        }
        Ok(())
    }

    /// Forgets terminals whose buffer was deleted, and finished ones nobody can see.
    fn reconcile_terminals(&mut self) {
        let ids: Vec<_> = self
            .terminals
            .panes
            .iter()
            .map(|pane| {
                let key = pane.agent.as_ref().filter(|_| pane.owned);
                let kept = key.is_some_and(|key| self.agent_terminals.has(key));
                let finished = pane.exit.is_some_and(|exit| exit.announced);
                (pane.buffer_id, finished && !kept)
            })
            .collect();
        for (id, finished) in ids {
            let gone = self.terminal_window(id).is_none() && !self.guide_can_bring_back(id);
            if finished && gone {
                self.drop_hidden_buffer(id);
            }
            if self.preview_buffer_index(id).is_none() {
                self.terminals.panes.retain(|pane| pane.buffer_id != id);
            }
        }
    }

    async fn settle_exited_terminals(&mut self, screen: &mut RenderBuffer) -> anyhow::Result<()> {
        // Closing the window under a prompt would move what the prompt acts on.
        if self.has_term() || self.current_dialog.is_some() || self.waiting_key_action.is_some() {
            return Ok(());
        }
        let exited: Vec<_> = self
            .terminals
            .panes
            .iter()
            .filter_map(|pane| Some((pane.buffer_id, pane.frozen.is_some(), pane.exit?)))
            .filter(|(_, _, exit)| !exit.announced)
            .collect();
        for (id, frozen, exit) in exited {
            if !exit.keep {
                // Someone is reading the frozen output. Resuming will close it.
                if !frozen {
                    self.close_terminal(id, screen).await?;
                }
                continue;
            }
            self.keep_finished_output(id, frozen, exit.status);
            self.render(screen)?;
        }
        Ok(())
    }

    fn keep_finished_output(&mut self, id: BufferId, frozen: bool, status: ExitStatus) {
        let Some(pane) = self.terminals.pane_mut(id) else {
            return;
        };
        if let Some(exit) = &mut pane.exit {
            exit.announced = true;
        }
        let message = pane.ending.take().unwrap_or_else(|| match status.code {
            0 => format!("{} finished", pane.label),
            code => format!("{} exited with code {code}", pane.label),
        });
        // Another command may follow in the agent's terminals, so those stay live.
        if !frozen && !pane.owned {
            match pane.session.transcript() {
                Ok(transcript) => self.show_transcript(id, transcript),
                Err(error) => log!("could not keep terminal output: {error}"),
            }
        }
        self.set_legacy_message(Some(message));
    }

    /// Removes a terminal, its buffer and the splits that show it.
    async fn close_terminal(
        &mut self,
        id: BufferId,
        screen: &mut RenderBuffer,
    ) -> anyhow::Result<()> {
        let was_active = self.current_buffer().id() == id;
        let active_window = self.window_manager.active_stable_window_id();
        self.terminals.panes.retain(|pane| pane.buffer_id != id);
        let covered = self.terminals.covered.take_if(|(_, by)| *by == id);
        let covered = covered.and_then(|(id, _)| {
            let is_hidden = self.terminals.pane(id).is_some() && self.terminal_window(id).is_none();
            self.preview_buffer_index(id).filter(|_| is_hidden)
        });
        if let (Some(index), Some((_, at))) = (covered, self.terminal_window(id)) {
            self.show_in_window(at, index, !was_active);
        }
        while let Some((_, at)) = self.terminal_window(id) {
            self.set_active_window(at);
            if !self.update_window_layout(WindowManager::close_window) {
                // The last window stays, showing another buffer.
                return self.delete_current_buffer(screen, /*force*/ true).await;
            }
        }
        self.drop_hidden_buffer(id);
        if !was_active {
            if let Some(at) = active_window.and_then(|id| self.window_manager.window_index(id)) {
                self.set_active_window(at);
            }
        } else if let Some(target) = self.terminals.return_to.take() {
            self.focus_target(&target);
        }
        self.render(screen)
    }

    /// Terminals that quitting or deleting would interrupt.
    pub(super) fn busy_terminals(&self) -> Vec<String> {
        self.terminals
            .panes
            .iter()
            .filter_map(|pane| self.busy_terminal_name(pane.buffer_id))
            .chain(self.agent_watch.busy_commands())
            .collect()
    }

    /// What runs in a terminal. `None` at an idle prompt.
    pub(super) fn busy_terminal_name(&self, id: BufferId) -> Option<String> {
        let pane = self.terminals.pane(id)?;
        if !self.terminal_is_busy(id) {
            return None;
        }
        let title = pane.session.title();
        Some(if pane.command.is_some() || title.is_empty() {
            pane.label.clone()
        } else {
            title.to_string()
        })
    }

    pub(super) fn terminal_is_busy(&self, id: BufferId) -> bool {
        self.terminals
            .pane(id)
            .is_some_and(|pane| pane.exit.is_none() && pane.session.is_busy())
    }
```

For the start that fails, lines 836 to 910:

```rust
    /// Opens a terminal in the given place and focuses it.
    pub(super) async fn open_terminal_at(
        &mut self,
        command: Option<String>,
        place: Place,
        screen: &mut RenderBuffer,
    ) -> anyhow::Result<()> {
        let shell = self
            .config
            .terminal
            .shell
            .clone()
            .unwrap_or_else(default_shell);
        let label = command.clone().unwrap_or_else(|| {
            std::path::Path::new(&shell)
                .file_name()
                .map_or(shell.clone(), |name| name.to_string_lossy().into_owned())
        });
        let origin = self.current_focus_target();
        let Some(buffer_id) = self.show_new_terminal(&label, place, command.as_deref()) else {
            return self.render(screen);
        };

        let (_, _, cols, rows) = self.terminal_area(self.window());
        let colors = self.terminal_colors();
        let spawned = TerminalSession::spawn(SpawnOptions {
            shell,
            command: command.clone(),
            cwd: self.statusline_git_cache.working_directory.clone(),
            for_agent: false,
            screen: ScreenOptions {
                cols: u16::try_from(cols).unwrap_or(u16::MAX),
                rows: u16::try_from(rows).unwrap_or(u16::MAX),
                scrollback_lines: self.config.terminal.scrollback_lines,
                colors: colors.clone(),
            },
        });
        match spawned {
            Ok(session) => {
                self.terminals.panes.push(TerminalPane::new(
                    buffer_id, session, command, label, colors,
                ));
                self.terminals.give_handle(buffer_id);
                self.name_terminal(buffer_id);
                self.terminals.return_to = origin;
                self.say_what_is_covered(buffer_id);
                if parse_prefix(&self.config.terminal.prefix).is_none() {
                    self.set_routine_warning(Some(format!(
                        "terminal.prefix {:?} is not usable; using {DEFAULT_PREFIX}",
                        self.config.terminal.prefix
                    )));
                }
            }
            Err(error) => {
                let replaced = self.terminals.replaced.take();
                match replaced.and_then(|id| Some((id, self.preview_buffer_index(id)?))) {
                    Some((id, index)) => {
                        self.select_buffer(index);
                        self.window_mut().wrap |= !self.terminals.is_live(id);
                    }
                    None => {
                        self.update_window_layout(WindowManager::close_window);
                    }
                }
                self.drop_hidden_buffer(buffer_id);
                if let Some(origin) = origin {
                    self.focus_target(&origin);
                }
                self.set_legacy_message(Some(format!("{error:#}")));
            }
        }
        self.render(screen)
    }

    /// Where another terminal goes. Each gets a split while there is room, first beside
    /// other terminals. Then it takes the window of one that has finished, and only then
```
