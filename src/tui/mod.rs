mod app;
mod events;
mod file_browser;
mod jobs;
mod ui;

use crate::core::backend::ConvertContext;
use crate::core::detect::detect_format;
use crate::core::job::{ConversionJob, JobStatus};
use crate::core::registry::Registry;
use anyhow::Result;
use app::{App, JobView, Pane};
use crossterm::event::KeyCode;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode()?;
        stdout().execute(EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = stdout().execute(LeaveAlternateScreen);
    }
}

#[derive(Clone)]
struct WorkItem {
    id: u64,
    job: ConversionJob,
    ctx: ConvertContext,
}

fn spawn_workers(
    n: usize,
    rx_work: Arc<std::sync::Mutex<mpsc::Receiver<WorkItem>>>,
    tx: mpsc::Sender<(u64, JobStatus)>,
) {
    for _ in 0..n {
        let rx_work = Arc::clone(&rx_work);
        let tx = tx.clone();
        std::thread::spawn(move || loop {
            let item = {
                let lock = rx_work.lock();
                match lock {
                    Ok(rx) => rx.recv().ok(),
                    Err(_) => None,
                }
            };
            let Some(item) = item else { break };
            let _ = tx.send((item.id, JobStatus::Running));
            let reg = crate::core::registry_builder::build_registry();
            let status = match reg.convert(&item.job, &item.ctx) {
                Ok(_) => {
                    if item.ctx.is_canceled() {
                        JobStatus::Canceled
                    } else {
                        JobStatus::Done
                    }
                }
                Err(e) => {
                    let msg = e.to_string();
                    if item.ctx.is_canceled()
                        || msg.to_lowercase().contains("canceled")
                        || msg.to_lowercase().contains("cancelled")
                    {
                        JobStatus::Canceled
                    } else {
                        JobStatus::Failed(msg)
                    }
                }
            };
            if matches!(status, JobStatus::Failed(_) | JobStatus::Canceled) {
                // The output did not exist when the job was queued (or was
                // explicitly replaced), so a leftover file is a partial write.
                let _ = std::fs::remove_file(&item.job.output);
            }
            let _ = tx.send((item.id, status));
        });
    }
}

fn all_formats(registry: &Registry) -> Vec<String> {
    let mut formats: Vec<String> = registry.routes().iter().map(|r| r.to.clone()).collect();
    formats.sort();
    formats.dedup();
    formats
}

fn formats_for_input(registry: &Registry, input: &std::path::Path) -> Option<Vec<String>> {
    let from = detect_format(input)?.id;
    let mut formats: Vec<String> = registry
        .routes()
        .iter()
        .filter(|r| r.from == from)
        .map(|r| r.to.clone())
        .collect();
    formats.sort();
    formats.dedup();
    if formats.is_empty() {
        None
    } else {
        Some(formats)
    }
}

fn default_output(input: &std::path::Path, to: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let parent = input.parent().unwrap_or_else(|| std::path::Path::new("."));
    parent.join(format!("{stem}.{to}"))
}

fn open_path(path: &PathBuf) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .spawn();
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

pub fn run(start: PathBuf, registry: Registry) -> Result<()> {
    // If a file path was given, start browsing in its directory.
    let mut start = start;
    if start.is_file() {
        if let Some(parent) = start.parent() {
            start = parent.to_path_buf();
        }
    }
    let _guard = TerminalGuard::enter()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let base_formats = all_formats(&registry);
    let mut app = App::new(start.clone(), base_formats.clone());
    app.entries = file_browser::read_dir(&start, app.show_hidden);

    let (tx, rx) = mpsc::channel::<(u64, JobStatus)>();
    let (tx_work, rx_work) = mpsc::channel::<WorkItem>();
    let rx_work = Arc::new(std::sync::Mutex::new(rx_work));
    spawn_workers(2, rx_work, tx);

    let res = (|| -> Result<()> {
        loop {
            // refresh format list based on current selection when possible
            if app.pane == Pane::Formats || app.pane == Pane::Browser {
                if let Some(entry) = app.current_entry() {
                    if !entry.is_dir() {
                        if let Some(fmts) = formats_for_input(&registry, entry) {
                            if app.formats != fmts {
                                // keep the same target format selected when possible
                                let previous = app.formats.get(app.format_selected).cloned();
                                app.formats = fmts;
                                app.format_selected = previous
                                    .and_then(|p| app.formats.iter().position(|f| *f == p))
                                    .unwrap_or(0);
                            }
                        } else if app.formats != base_formats {
                            app.formats = base_formats.clone();
                            if app.format_selected >= app.formats.len() {
                                app.format_selected = app.formats.len().saturating_sub(1);
                            }
                        }
                    }
                }
            }

            terminal.draw(|f| ui::draw(f, &app))?;

            while let Ok((id, status)) = rx.try_recv() {
                if let Some(j) = app.jobs.iter_mut().find(|j| j.id == id) {
                    if j.status != JobStatus::Canceled {
                        let done = matches!(
                            status,
                            JobStatus::Done | JobStatus::Failed(_) | JobStatus::Canceled
                        );
                        j.status = status;
                        if done {
                            j.finished_at = Some(Instant::now());
                        }
                    }
                }
            }

            if let Some(key) = events::next_key(Duration::from_millis(100))? {
                if app.search_mode {
                    match key.code {
                        KeyCode::Esc => {
                            app.search_mode = false;
                            app.search.clear();
                            app.message = "Search cleared".into();
                        }
                        KeyCode::Backspace => {
                            app.search.pop();
                            app.entries = file_browser::read_dir_filtered(
                                &app.cwd,
                                app.show_hidden,
                                &app.search,
                            );
                            app.selected = 0;
                        }
                        KeyCode::Enter => {
                            app.search_mode = false;
                            app.message = if app.search.is_empty() {
                                "Search off".into()
                            } else {
                                format!("Filter: {}", app.search)
                            };
                        }
                        KeyCode::Char(ch) => {
                            app.search.push(ch);
                            app.entries = file_browser::read_dir_filtered(
                                &app.cwd,
                                app.show_hidden,
                                &app.search,
                            );
                            app.selected = 0;
                        }
                        _ => {}
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => break Ok(()),
                    KeyCode::Tab => {
                        app.pane = match app.pane {
                            Pane::Browser => Pane::Formats,
                            Pane::Formats => Pane::Jobs,
                            Pane::Jobs => Pane::Browser,
                        };
                    }
                    KeyCode::Down => match app.pane {
                        Pane::Browser => {
                            if app.selected + 1 < app.entries.len() {
                                app.selected += 1;
                            }
                        }
                        Pane::Formats => {
                            if app.format_selected + 1 < app.formats.len() {
                                app.format_selected += 1;
                            }
                        }
                        Pane::Jobs => {
                            if app.job_selected + 1 < app.jobs.len() {
                                app.job_selected += 1;
                            }
                        }
                    },
                    KeyCode::Up => match app.pane {
                        Pane::Browser => {
                            app.selected = app.selected.saturating_sub(1);
                        }
                        Pane::Formats => {
                            app.format_selected = app.format_selected.saturating_sub(1);
                        }
                        Pane::Jobs => {
                            app.job_selected = app.job_selected.saturating_sub(1);
                        }
                    },
                    KeyCode::Enter => {
                        if app.pane == Pane::Browser {
                            if let Some(entry) = app.current_entry().cloned() {
                                if entry.is_dir() {
                                    app.cwd = if file_browser::is_parent(&app.cwd, &entry) {
                                        app.cwd.parent().unwrap_or(&app.cwd).to_path_buf()
                                    } else {
                                        entry
                                    };
                                    app.entries = file_browser::read_dir_filtered(
                                        &app.cwd,
                                        app.show_hidden,
                                        &app.search,
                                    );
                                    app.selected = 0;
                                }
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        if app.pane == Pane::Browser {
                            if let Some(parent) = app.cwd.parent() {
                                app.cwd = parent.to_path_buf();
                                app.entries = file_browser::read_dir_filtered(
                                    &app.cwd,
                                    app.show_hidden,
                                    &app.search,
                                );
                                app.selected = 0;
                            }
                        }
                    }
                    KeyCode::Char(' ') => {
                        if app.pane == Pane::Browser {
                            if let Some(entry) = app.current_entry().cloned() {
                                if !entry.is_dir() {
                                    if let Some(pos) = app.marked.iter().position(|p| p == &entry) {
                                        app.marked.remove(pos);
                                    } else {
                                        app.marked.push(entry);
                                    }
                                }
                            }
                        }
                    }
                    KeyCode::Char('a') => {
                        if app.pane == Pane::Browser {
                            if app.marked.len()
                                == app.entries.iter().filter(|p| !p.is_dir()).count()
                            {
                                app.marked.clear();
                                app.message = "Cleared marks".into();
                            } else {
                                app.marked = app
                                    .entries
                                    .iter()
                                    .filter(|p| !p.is_dir())
                                    .cloned()
                                    .collect();
                                app.message = format!("Marked {} file(s)", app.marked.len());
                            }
                        }
                    }
                    KeyCode::Char('.') => {
                        app.show_hidden = !app.show_hidden;
                        app.entries =
                            file_browser::read_dir_filtered(&app.cwd, app.show_hidden, &app.search);
                        app.selected = 0;
                        app.message = if app.show_hidden {
                            "Showing hidden files".into()
                        } else {
                            "Hiding hidden files".into()
                        };
                    }
                    KeyCode::Char('/') => {
                        app.search_mode = true;
                        app.message = "Search mode: type to filter, Enter apply, Esc clear".into();
                    }
                    KeyCode::Char('?') => {
                        app.show_help = !app.show_help;
                    }
                    KeyCode::Char('f') => {
                        app.force_overwrite = !app.force_overwrite;
                        app.message = if app.force_overwrite {
                            "Force overwrite: ON (existing outputs may be replaced)".into()
                        } else {
                            "Force overwrite: OFF".into()
                        };
                    }
                    KeyCode::Char('o') => {
                        let path = if let Some(job) = app.jobs.get(app.job_selected) {
                            Some(job.output.clone())
                        } else {
                            app.current_entry().cloned()
                        };
                        if let Some(p) = path {
                            open_path(&p);
                            app.message = format!("Open requested: {}", p.display());
                        }
                    }
                    KeyCode::Char('c') => {
                        let targets: Vec<PathBuf> = if app.marked.is_empty() {
                            app.current_entry().cloned().into_iter().collect()
                        } else {
                            app.marked.clone()
                        };
                        let to = match app.selected_target_format() {
                            Some(t) => t,
                            None => {
                                app.message = "No target format selected".into();
                                continue;
                            }
                        };
                        let mut started = 0usize;
                        let mut last_error: Option<String> = None;
                        for input in targets {
                            if input.is_dir() {
                                continue;
                            }
                            let from = match detect_format(&input) {
                                Some(f) => f.id,
                                None => {
                                    last_error =
                                        Some(format!("Cannot detect format: {}", input.display()));
                                    continue;
                                }
                            };
                            let output = default_output(&input, &to);
                            if output == input {
                                last_error = Some(format!(
                                    "Refusing to overwrite source: {}",
                                    input.display()
                                ));
                                continue;
                            }
                            // ensure route exists / available before touching any output
                            if let Some((_r, available)) = registry.find_route(&from, &to) {
                                if !available {
                                    last_error =
                                        Some(format!("No available backend for {from} -> {to}"));
                                    continue;
                                }
                            } else {
                                last_error = Some(format!("No route for {from} -> {to}"));
                                continue;
                            }
                            if output.exists() {
                                if !app.force_overwrite {
                                    last_error = Some(format!(
                                        "Output exists (press 'f' to enable force, or remove): {}",
                                        output.display()
                                    ));
                                    continue;
                                }
                                if let Err(e) = std::fs::remove_file(&output) {
                                    last_error =
                                        Some(format!("Cannot remove {}: {e}", output.display()));
                                    continue;
                                }
                            }
                            let id = app.next_job_id;
                            app.next_job_id += 1;
                            let cancel = Arc::new(AtomicBool::new(false));
                            let job = ConversionJob::new(
                                id,
                                input.clone(),
                                output.clone(),
                                from.clone(),
                                to.clone(),
                            );
                            app.jobs.push(JobView {
                                id,
                                input: input.clone(),
                                output: output.clone(),
                                from,
                                to: to.clone(),
                                status: JobStatus::Queued,
                                cancel: cancel.clone(),
                                started_at: Instant::now(),
                                finished_at: None,
                            });
                            let ctx = ConvertContext {
                                cancel: cancel.clone(),
                            };
                            match tx_work.send(WorkItem { id, job, ctx }) {
                                Ok(_) => started += 1,
                                Err(e) => {
                                    last_error = Some(format!("Queue error: {e}"));
                                }
                            }
                        }
                        app.marked.clear();
                        app.message = match (started, last_error) {
                            (0, Some(err)) => err,
                            (0, None) => "No jobs started".into(),
                            (n, Some(err)) => format!("Queued {n} job(s); last issue: {err}"),
                            (n, None) => format!("Queued {n} job(s)"),
                        };
                    }
                    KeyCode::Char('r') => {
                        app.entries =
                            file_browser::read_dir_filtered(&app.cwd, app.show_hidden, &app.search);
                        if app.selected >= app.entries.len() {
                            app.selected = app.entries.len().saturating_sub(1);
                        }
                        app.message = "Refreshed".into();
                    }
                    KeyCode::Char('x') => {
                        if let Some(job) = app.jobs.get_mut(app.job_selected) {
                            match &job.status {
                                JobStatus::Running | JobStatus::Queued => {
                                    job.cancel.store(true, Ordering::Relaxed);
                                    job.status = JobStatus::Canceled;
                                    job.finished_at = Some(Instant::now());
                                    app.message = format!("Canceled job #{}", job.id);
                                }
                                _ => {
                                    app.message = format!("Job #{} is not running", job.id);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    })();

    // guard drop restores terminal
    drop(terminal);
    res
}
