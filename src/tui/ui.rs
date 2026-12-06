use crate::tui::app::{App, Pane};
use crate::tui::file_browser::is_parent;
use crate::tui::jobs::status_label_with_time;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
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
        .split(popup_layout[1])[1]
}

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),
            Constraint::Length(8),
            Constraint::Length(3),
        ])
        .split(f.area());
    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[0]);

    let items: Vec<ListItem> = app
        .entries
        .iter()
        .map(|p| {
            let name = if is_parent(&app.cwd, p) {
                "..".to_string()
            } else {
                p.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("?")
                    .to_string()
            };
            let mark = if app.marked.contains(p) {
                "[*] "
            } else {
                "[ ] "
            };
            let prefix = if p.is_dir() { "/" } else { " " };
            ListItem::new(format!("{mark}{prefix}{name}"))
        })
        .collect();
    let mut bstate = ListState::default();
    if !app.entries.is_empty() {
        bstate.select(Some(app.selected.min(app.entries.len() - 1)));
    }
    let browser_title = format!("Files: {}", app.cwd.display());
    let browser = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(browser_title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(browser, top[0], &mut bstate);

    let fmt_items: Vec<ListItem> = app
        .formats
        .iter()
        .map(|fmt| ListItem::new(fmt.clone()))
        .collect();
    let mut fstate = ListState::default();
    if !app.formats.is_empty() {
        fstate.select(Some(app.format_selected.min(app.formats.len() - 1)));
    }
    let formats = List::new(fmt_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Target format"),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(formats, top[1], &mut fstate);

    let job_items: Vec<ListItem> = app
        .jobs
        .iter()
        .map(|j| {
            ListItem::new(format!(
                "#{} {} [{} -> {}] {} => {}",
                j.id,
                j.input.display(),
                j.from,
                j.to,
                j.output.display(),
                status_label_with_time(&j.status, j.started_at, j.finished_at)
            ))
        })
        .collect();
    let mut jstate = ListState::default();
    if !app.jobs.is_empty() {
        jstate.select(Some(app.job_selected.min(app.jobs.len() - 1)));
    }
    let jobs = List::new(job_items)
        .block(Block::default().borders(Borders::ALL).title("Jobs"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(jobs, chunks[1], &mut jstate);

    let pane = match app.pane {
        Pane::Browser => "Browser",
        Pane::Formats => "Formats",
        Pane::Jobs => "Jobs",
    };
    let search = if app.search_mode {
        format!(" | search: {}_", app.search)
    } else if !app.search.is_empty() {
        format!(" | filter: {}", app.search)
    } else {
        String::new()
    };
    let force = if app.force_overwrite { "ON" } else { "OFF" };
    let help = Paragraph::new(Line::from(vec![Span::raw(format!(
        "Pane: {pane}{search} | force:{force} | {}",
        app.message
    ))]))
    .block(Block::default().borders(Borders::ALL).title("Status"))
    .wrap(Wrap { trim: true });
    f.render_widget(help, chunks[2]);

    if app.show_help {
        let area = centered_rect(70, 60, f.area());
        f.render_widget(Clear, area);
        let text = vec![
            Line::from("q: quit"),
            Line::from("Tab: switch pane (Browser/Formats/Jobs)"),
            Line::from("Up/Down: move selection"),
            Line::from("Enter: open directory"),
            Line::from("Backspace: parent directory"),
            Line::from("Space: mark/unmark file"),
            Line::from("a: mark/unmark all files"),
            Line::from(".: toggle hidden files"),
            Line::from("/: search/filter files"),
            Line::from("c: convert marked/current file to selected format"),
            Line::from("f: toggle force overwrite (replace existing outputs)"),
            Line::from("x: cancel selected running/queued job"),
            Line::from("r: refresh directory"),
            Line::from("o: open selected job output / current entry"),
            Line::from("?: toggle this help"),
            Line::from(""),
            Line::from("Notes: refuses overwrite when output exists; uses available backends; external tools need to be installed."),
        ];
        let p = Paragraph::new(text)
            .block(Block::default().borders(Borders::ALL).title("Help"))
            .wrap(Wrap { trim: true });
        f.render_widget(p, area);
    }
}
