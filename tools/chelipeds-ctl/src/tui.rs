use crate::catalog::{Catalog, CommandSpec};
use crate::exec;
use crate::keys::{self, KeyBind};
use crate::theme::ThemePalette;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{Frame, Terminal};
use std::collections::HashMap;
use std::io;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Filter,
    ArgInput {
        arg_index: usize,
        values: Vec<String>,
        buffer: String,
    },
    KeysOverlay,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusPane {
    Groups,
    Commands,
}

pub struct AppState {
    pub catalog: Catalog,
    pub theme: ThemePalette,
    pub group_index: usize,
    pub cmd_index: usize,
    pub focus: FocusPane,
    pub mode: Mode,
    pub filter: String,
    pub last_output: Option<(String, bool)>,
    pub keybinds: Vec<KeyBind>,
    pub should_quit: bool,
}

impl AppState {
    pub fn new(catalog: Catalog, initial_group: Option<&str>) -> Self {
        let mut group_index = 0;
        if let Some(target) = initial_group {
            if let Some(pos) = catalog
                .groups
                .iter()
                .position(|g| g.id.eq_ignore_ascii_case(target))
            {
                group_index = pos + 1;
            }
        }
        Self {
            catalog,
            theme: ThemePalette::load(),
            group_index,
            cmd_index: 0,
            focus: FocusPane::Commands,
            mode: Mode::Normal,
            filter: String::new(),
            last_output: None,
            keybinds: keys::load_keybinds(),
            should_quit: false,
        }
    }

    pub fn group_labels(&self) -> Vec<String> {
        let mut labels = vec!["All / Favorites".to_string()];
        for g in &self.catalog.groups {
            labels.push(g.label.clone());
        }
        labels
    }

    pub fn visible_commands(&self) -> Vec<&CommandSpec> {
        let q = self.filter.trim().to_lowercase();
        let mut cmds: Vec<&CommandSpec> = if self.group_index == 0 {
            self.catalog.commands.iter().collect()
        } else {
            let group_id = &self.catalog.groups[self.group_index - 1].id;
            self.catalog
                .commands
                .iter()
                .filter(|c| &c.group == group_id)
                .collect()
        };

        if !q.is_empty() {
            cmds.retain(|c| {
                c.id.to_lowercase().contains(&q)
                    || c.summary.to_lowercase().contains(&q)
                    || c.group.to_lowercase().contains(&q)
                    || c.name.to_lowercase().contains(&q)
            });
        }

        if self.group_index == 0 && q.is_empty() {
            cmds.sort_by_key(|c| (!c.favorite, c.group.as_str(), c.name.as_str()));
        }

        cmds
    }

    pub fn selected_command(&self) -> Option<&CommandSpec> {
        let cmds = self.visible_commands();
        cmds.get(self.cmd_index).copied()
    }

    pub fn clamp_selection(&mut self) {
        let len = self.visible_commands().len();
        if len == 0 {
            self.cmd_index = 0;
        } else if self.cmd_index >= len {
            self.cmd_index = len - 1;
        }
    }

    pub fn move_down(&mut self) {
        match self.focus {
            FocusPane::Groups => {
                let total = self.catalog.groups.len() + 1;
                if self.group_index + 1 < total {
                    self.group_index += 1;
                    self.cmd_index = 0;
                }
            }
            FocusPane::Commands => {
                let len = self.visible_commands().len();
                if len > 0 && self.cmd_index + 1 < len {
                    self.cmd_index += 1;
                }
            }
        }
    }

    pub fn move_up(&mut self) {
        match self.focus {
            FocusPane::Groups => {
                if self.group_index > 0 {
                    self.group_index -= 1;
                    self.cmd_index = 0;
                }
            }
            FocusPane::Commands => {
                if self.cmd_index > 0 {
                    self.cmd_index -= 1;
                }
            }
        }
    }
}

pub fn run_tui(catalog: Catalog, initial_group: Option<&str>) -> Result<i32, String> {
    enable_raw_mode().map_err(|e| format!("Failed to enable raw mode: {}", e))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)
        .map_err(|e| format!("Failed to enter alternate screen: {}", e))?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal =
        Terminal::new(backend).map_err(|e| format!("Failed to initialize terminal: {}", e))?;

    let mut app = AppState::new(catalog, initial_group);

    let res = run_event_loop(&mut terminal, &mut app);

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();

    res?;
    Ok(0)
}

fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut AppState,
) -> Result<(), String> {
    while !app.should_quit {
        terminal
            .draw(|f| draw_ui(f, app))
            .map_err(|e| format!("Draw error: {}", e))?;

        if event::poll(Duration::from_millis(200)).map_err(|e| format!("Poll error: {}", e))? {
            if let Event::Key(key) = event::read().map_err(|e| format!("Read error: {}", e))? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    app.should_quit = true;
                    continue;
                }

                let action = handle_key(app, key.code);
                if let Some((cmd, values)) = action {
                    execute_in_tui(terminal, app, &cmd, &values)?;
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn handle_key(app: &mut AppState, code: KeyCode) -> Option<(CommandSpec, HashMap<String, String>)> {
    let current_cmd = app.selected_command().cloned();
    match &mut app.mode {
        Mode::KeysOverlay => {
            if matches!(code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?')) {
                app.mode = Mode::Normal;
            }
            None
        }
        Mode::Filter => {
            match code {
                KeyCode::Esc | KeyCode::Enter => {
                    app.mode = Mode::Normal;
                }
                KeyCode::Backspace => {
                    app.filter.pop();
                    app.clamp_selection();
                }
                KeyCode::Char(c) => {
                    app.filter.push(c);
                    app.clamp_selection();
                }
                _ => {}
            }
            None
        }
        Mode::ArgInput {
            arg_index,
            values,
            buffer,
        } => {
            let cmd = current_cmd?;
            match code {
                KeyCode::Esc => {
                    app.mode = Mode::Normal;
                    None
                }
                KeyCode::Backspace => {
                    buffer.pop();
                    None
                }
                KeyCode::Char(c) => {
                    buffer.push(c);
                    None
                }
                KeyCode::Enter => {
                    values.push(buffer.clone());
                    let next_idx = *arg_index + 1;
                    if next_idx < cmd.args.len() {
                        let next_default = cmd.args[next_idx].default.clone().unwrap_or_default();
                        *arg_index = next_idx;
                        *buffer = next_default;
                        None
                    } else {
                        let mut map = HashMap::new();
                        for (i, a) in cmd.args.iter().enumerate() {
                            map.insert(a.name.clone(), values.get(i).cloned().unwrap_or_default());
                        }
                        app.mode = Mode::Normal;
                        Some((cmd, map))
                    }
                }
                _ => None,
            }
        }
        Mode::Normal => match code {
            KeyCode::Char('q') | KeyCode::Esc => {
                app.should_quit = true;
                None
            }
            KeyCode::Char('j') | KeyCode::Down => {
                app.move_down();
                None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                app.move_up();
                None
            }
            KeyCode::Char('h') | KeyCode::Left => {
                app.focus = FocusPane::Groups;
                None
            }
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Tab => {
                app.focus = match app.focus {
                    FocusPane::Groups => FocusPane::Commands,
                    FocusPane::Commands => FocusPane::Groups,
                };
                None
            }
            KeyCode::Char('/') => {
                app.mode = Mode::Filter;
                app.focus = FocusPane::Commands;
                None
            }
            KeyCode::Char('?') => {
                app.mode = Mode::KeysOverlay;
                None
            }
            KeyCode::Char('e') => {
                if let Some(cmd) = app.selected_command().cloned() {
                    if !cmd.args.is_empty() {
                        let first_default = cmd.args[0].default.clone().unwrap_or_default();
                        app.mode = Mode::ArgInput {
                            arg_index: 0,
                            values: Vec::new(),
                            buffer: first_default,
                        };
                    }
                }
                None
            }
            KeyCode::Enter => {
                if app.focus == FocusPane::Groups {
                    app.focus = FocusPane::Commands;
                    return None;
                }
                let cmd = app.selected_command()?.clone();
                if cmd.args.iter().any(|a| a.required && a.default.is_none()) {
                    let first_default = cmd.args[0].default.clone().unwrap_or_default();
                    app.mode = Mode::ArgInput {
                        arg_index: 0,
                        values: Vec::new(),
                        buffer: first_default,
                    };
                    None
                } else {
                    let map = Catalog::resolve_args(&cmd, &[]).unwrap_or_default();
                    Some((cmd, map))
                }
            }
            _ => None,
        },
    }
}

fn execute_in_tui(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut AppState,
    cmd: &CommandSpec,
    values: &HashMap<String, String>,
) -> Result<(), String> {
    if cmd.interactive || cmd.needs_sudo {
        disable_raw_mode().map_err(|e| format!("Failed to disable raw mode: {}", e))?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)
            .map_err(|e| format!("Failed to leave alternate screen: {}", e))?;
        let _ = terminal.show_cursor();

        let code = exec::run_inherited(cmd, values).unwrap_or(1);

        enable_raw_mode().map_err(|e| format!("Failed to re-enable raw mode: {}", e))?;
        execute!(terminal.backend_mut(), EnterAlternateScreen)
            .map_err(|e| format!("Failed to re-enter alternate screen: {}", e))?;
        terminal
            .clear()
            .map_err(|e| format!("Failed to clear terminal: {}", e))?;

        app.last_output = Some((
            format!("Interactive command `{}` exited with status {}", cmd.id, code),
            code == 0,
        ));
    } else {
        match exec::run_captured(cmd, values) {
            Ok(out) => {
                let mut combined = out.stdout.trim().to_string();
                if !out.stderr.trim().is_empty() {
                    if !combined.is_empty() {
                        combined.push('\n');
                    }
                    combined.push_str(out.stderr.trim());
                }
                if combined.is_empty() {
                    combined = format!("Ran `{}` (exit {})", cmd.id, out.exit_code);
                }
                app.last_output = Some((combined, out.success));
            }
            Err(e) => {
                app.last_output = Some((e, false));
            }
        }
    }
    Ok(())
}

pub(crate) fn draw_ui(f: &mut Frame, app: &AppState) {
    let area = f.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    // Header
    let dnd_state = if exec::toggle_is_on("dnd") {
        "on"
    } else {
        "off"
    };
    let header_text = Line::from(vec![
        Span::styled(
            " CHELIPEDS COMMAND CENTER ",
            Style::default()
                .fg(app.theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!("[Theme: {}]", app.theme.name),
            Style::default().fg(app.theme.highlight),
        ),
        Span::raw("  "),
        Span::styled(
            format!("[DND: {}]", dnd_state),
            Style::default().fg(if dnd_state == "on" {
                app.theme.warn
            } else {
                app.theme.ok
            }),
        ),
    ]);
    let header = Paragraph::new(header_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(app.theme.accent)),
    );
    f.render_widget(header, chunks[0]);

    // Main body: left groups, right commands + details
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(26), Constraint::Min(40)])
        .split(chunks[1]);

    // Groups list
    let group_items: Vec<ListItem> = app
        .group_labels()
        .into_iter()
        .map(ListItem::new)
        .collect();
    let groups_border = if app.focus == FocusPane::Groups {
        app.theme.highlight
    } else {
        app.theme.muted
    };
    let groups_list = List::new(group_items)
        .block(
            Block::default()
                .title(" GROUPS ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(groups_border)),
        )
        .highlight_style(
            Style::default()
                .fg(app.theme.bg)
                .bg(app.theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    let mut g_state = ListState::default();
    g_state.select(Some(app.group_index));
    f.render_stateful_widget(groups_list, body[0], &mut g_state);

    // Right side: commands list + details/output
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(body[1]);

    let visible = app.visible_commands();
    let cmd_items: Vec<ListItem> = visible
        .iter()
        .map(|c| {
            let star = if c.favorite { "*" } else { " " };
            let badge = if let Some(flag) = &c.toggle_flag {
                if exec::toggle_is_on(flag) {
                    " [ON] "
                } else {
                    " [OFF]"
                }
            } else {
                ""
            };
            let line = format!("{} {:<22}{} {}", star, format!("{} {}", c.group, c.name), badge, c.summary);
            ListItem::new(line)
        })
        .collect();

    let cmd_title = if app.mode == Mode::Filter {
        format!(" COMMANDS (Filter: {}_) ", app.filter)
    } else if !app.filter.is_empty() {
        format!(" COMMANDS (Filter: {}) ", app.filter)
    } else {
        " COMMANDS (Filter: /) ".to_string()
    };
    let cmd_border = if app.focus == FocusPane::Commands {
        app.theme.highlight
    } else {
        app.theme.muted
    };
    let cmd_list = List::new(cmd_items)
        .block(
            Block::default()
                .title(cmd_title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(cmd_border)),
        )
        .highlight_style(
            Style::default()
                .fg(app.theme.bg)
                .bg(app.theme.highlight)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    let mut c_state = ListState::default();
    if !visible.is_empty() {
        c_state.select(Some(app.cmd_index));
    }
    f.render_stateful_widget(cmd_list, right[0], &mut c_state);

    // Details & Output
    let mut detail_lines = Vec::new();
    if let Some(cmd) = app.selected_command() {
        detail_lines.push(Line::from(vec![
            Span::styled("Command: ", Style::default().fg(app.theme.accent)),
            Span::raw(format!("chelipeds {} {}", cmd.group, cmd.name)),
        ]));
        if let Some(flag) = &cmd.toggle_flag {
            let st = if exec::toggle_is_on(flag) {
                "Active (ON)"
            } else {
                "Inactive (OFF)"
            };
            detail_lines.push(Line::from(vec![
                Span::styled("Status:  ", Style::default().fg(app.theme.accent)),
                Span::raw(st),
            ]));
        }
        if let Some(bind) = &cmd.bind {
            detail_lines.push(Line::from(vec![
                Span::styled("Bind:    ", Style::default().fg(app.theme.accent)),
                Span::raw(bind.clone()),
            ]));
        }
        let args_desc = if cmd.args.is_empty() {
            "none (press Enter to run)".to_string()
        } else {
            let names: Vec<String> = cmd.args.iter().map(|a| format!("<{}>", a.name)).collect();
            format!("{} (press Enter to run, e to edit args)", names.join(" "))
        };
        detail_lines.push(Line::from(vec![
            Span::styled("Args:    ", Style::default().fg(app.theme.accent)),
            Span::raw(args_desc),
        ]));
    }
    if let Some((out, ok)) = &app.last_output {
        detail_lines.push(Line::raw(""));
        detail_lines.push(Line::from(Span::styled(
            format!("Output: {}", out),
            Style::default().fg(if *ok { app.theme.ok } else { app.theme.err }),
        )));
    }

    let details = Paragraph::new(detail_lines)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" DETAILS / LIVE PREVIEW ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(app.theme.muted)),
        );
    f.render_widget(details, right[1]);

    // Footer
    let footer = Paragraph::new(
        " [j/k] Move  [h/l] Pane  [/] Search  [Enter] Run  [e] Args  [?] Keys  [q] Quit",
    )
    .style(Style::default().fg(app.theme.fg))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(app.theme.muted)),
    );
    f.render_widget(footer, chunks[2]);

    // Modals
    if let Mode::ArgInput {
        arg_index, buffer, ..
    } = &app.mode
    {
        if let Some(cmd) = app.selected_command() {
            if let Some(arg) = cmd.args.get(*arg_index) {
                let popup = centered_rect(60, 25, area);
                f.render_widget(Clear, popup);
                let prompt = if arg.prompt.is_empty() {
                    arg.name.clone()
                } else {
                    arg.prompt.clone()
                };
                let mut text = vec![
                    Line::from(format!("{}: {}_", prompt, buffer)),
                    Line::raw(""),
                ];
                if !arg.choices.is_empty() {
                    text.push(Line::from(format!("Choices: {}", arg.choices.join(", "))));
                }
                text.push(Line::from("[Enter] Confirm  [Esc] Cancel"));
                let widget = Paragraph::new(text).block(
                    Block::default()
                        .title(format!(" ARGS: {} {} ", cmd.group, cmd.name))
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(app.theme.accent)),
                );
                f.render_widget(widget, popup);
            }
        }
    } else if app.mode == Mode::KeysOverlay {
        let popup = centered_rect(80, 75, area);
        f.render_widget(Clear, popup);
        let lines: Vec<Line> = if app.keybinds.is_empty() {
            vec![Line::raw("No Niri keybindings found.")]
        } else {
            app.keybinds
                .iter()
                .map(|b| Line::raw(format!("{:<22} {}", b.chord, b.description)))
                .collect()
        };
        let widget = Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" HOTKEY CHEATSHEET (Esc / ? to close) ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(app.theme.highlight)),
            );
        f.render_widget(widget, popup);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    fn test_app(initial_group: Option<&str>) -> AppState {
        let cat = Catalog::load().expect("catalog should load");
        AppState::new(cat, initial_group)
    }

    #[test]
    fn initial_group_focuses_matching_group() {
        let app = test_app(Some("toggle"));
        assert!(app.group_index > 0);
        let cmds = app.visible_commands();
        assert!(!cmds.is_empty());
        assert!(cmds.iter().all(|c| c.group == "toggle"));
    }

    #[test]
    fn unknown_initial_group_defaults_to_all() {
        let app = test_app(Some("nonexistent-group"));
        assert_eq!(app.group_index, 0);
    }

    #[test]
    fn navigation_between_panes_and_items() {
        let mut app = test_app(None);
        assert_eq!(app.focus, FocusPane::Commands);
        assert_eq!(app.cmd_index, 0);

        handle_key(&mut app, KeyCode::Char('j'));
        assert_eq!(app.cmd_index, 1);
        handle_key(&mut app, KeyCode::Char('k'));
        assert_eq!(app.cmd_index, 0);
        // Moving up at 0 stays at 0
        handle_key(&mut app, KeyCode::Up);
        assert_eq!(app.cmd_index, 0);

        // Switch to Groups pane and move down
        handle_key(&mut app, KeyCode::Char('h'));
        assert_eq!(app.focus, FocusPane::Groups);
        assert_eq!(app.group_index, 0);
        handle_key(&mut app, KeyCode::Down);
        assert_eq!(app.group_index, 1);
        assert_eq!(app.cmd_index, 0);

        // Enter on Groups pane focuses Commands pane
        assert!(handle_key(&mut app, KeyCode::Enter).is_none());
        assert_eq!(app.focus, FocusPane::Commands);

        // Tab toggles pane focus
        handle_key(&mut app, KeyCode::Tab);
        assert_eq!(app.focus, FocusPane::Groups);
        handle_key(&mut app, KeyCode::Char('l'));
        assert_eq!(app.focus, FocusPane::Commands);
    }

    #[test]
    fn filter_mode_typing_backspace_and_exit() {
        let mut app = test_app(None);
        handle_key(&mut app, KeyCode::Char('/'));
        assert_eq!(app.mode, Mode::Filter);

        for ch in "dnd".chars() {
            handle_key(&mut app, KeyCode::Char(ch));
        }
        assert_eq!(app.filter, "dnd");
        let cmds = app.visible_commands();
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0].id, "toggle.dnd");

        handle_key(&mut app, KeyCode::Backspace);
        assert_eq!(app.filter, "dn");

        handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.mode, Mode::Normal);
    }

    #[test]
    fn arg_input_modal_multi_arg_flow_and_cancel() {
        let mut app = test_app(Some("reminder"));
        // Select `reminder add` (which has 2 args: minutes, message)
        let idx = app
            .visible_commands()
            .iter()
            .position(|c| c.name == "add")
            .expect("reminder add should exist");
        app.cmd_index = idx;

        // Open arg modal with 'e'
        assert!(handle_key(&mut app, KeyCode::Char('e')).is_none());
        assert!(matches!(app.mode, Mode::ArgInput { arg_index: 0, .. }));

        // Cancel with Esc
        handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.mode, Mode::Normal);

        // Re-open and confirm both args
        handle_key(&mut app, KeyCode::Char('e'));
        // Clear default "10" and type "5"
        handle_key(&mut app, KeyCode::Backspace);
        handle_key(&mut app, KeyCode::Backspace);
        handle_key(&mut app, KeyCode::Char('5'));
        assert!(handle_key(&mut app, KeyCode::Enter).is_none());
        assert!(matches!(app.mode, Mode::ArgInput { arg_index: 1, .. }));

        // Accept default message for second arg
        let res = handle_key(&mut app, KeyCode::Enter);
        assert_eq!(app.mode, Mode::Normal);
        let (cmd, vals) = res.expect("completing args should return command to execute");
        assert_eq!(cmd.id, "reminder.add");
        assert_eq!(vals.get("minutes").map(String::as_str), Some("5"));
        assert_eq!(vals.get("message").map(String::as_str), Some("Time is up!"));
    }

    #[test]
    fn keys_overlay_and_quit_keys() {
        let mut app = test_app(None);
        handle_key(&mut app, KeyCode::Char('?'));
        assert_eq!(app.mode, Mode::KeysOverlay);
        handle_key(&mut app, KeyCode::Esc);
        assert_eq!(app.mode, Mode::Normal);

        assert!(!app.should_quit);
        handle_key(&mut app, KeyCode::Char('q'));
        assert!(app.should_quit);
    }

    #[test]
    fn render_tui_all_modes_with_test_backend() {
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = test_app(Some("reminder"));
        app.last_output = Some(("Sample command output".to_string(), true));

        // Normal mode
        terminal.draw(|f| draw_ui(f, &app)).unwrap();
        let buf = terminal.backend().buffer().clone();
        let screen: String = buf.content().iter().map(|c| c.symbol()).collect();
        assert!(screen.contains("CHELIPEDS COMMAND CENTER"));
        assert!(screen.contains("Sample command output"));

        // Filter mode
        app.mode = Mode::Filter;
        app.filter = "add".to_string();
        terminal.draw(|f| draw_ui(f, &app)).unwrap();

        // ArgInput modal
        app.mode = Mode::ArgInput {
            arg_index: 0,
            values: vec![],
            buffer: "15".to_string(),
        };
        terminal.draw(|f| draw_ui(f, &app)).unwrap();

        // KeysOverlay modal
        app.mode = Mode::KeysOverlay;
        terminal.draw(|f| draw_ui(f, &app)).unwrap();
    }
}
