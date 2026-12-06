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
use std::time::Duration;

pub fn run(start: PathBuf, registry: Registry) -> Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    let mut formats: Vec<String> = registry.routes().iter().map(|r| r.to.clone()).collect();
    formats.sort();
    formats.dedup();

    let mut app = App::new(start.clone(), formats);
    app.entries = file_browser::read_dir(&start);

    let (tx, rx) = mpsc::channel::<(u64, JobStatus)>();

    let res = loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        while let Ok((id, status)) = rx.try_recv() {
            if let Some(j) = app.jobs.iter_mut().find(|j| j.id == id) {
                if j.status != JobStatus::Canceled {
                    j.status = status;
                }
            }
        }

        if let Some(key) = events::next_key(Duration::from_millis(100))? {
            match key.code {
                KeyCode::Char('q') => {
                    break Ok(());
                }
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
                                app.entries = file_browser::read_dir(&app.cwd);
                                app.selected = 0;
                            }
                        }
                    }
                }
                KeyCode::Backspace => {
                    if app.pane == Pane::Browser {
                        if let Some(parent) = app.cwd.parent() {
                            app.cwd = parent.to_path_buf();
                            app.entries = file_browser::read_dir(&app.cwd);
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
                    for input in targets {
                        if input.is_dir() {
                            continue;
                        }
                        let from = match detect_format(&input) {
                            Some(f) => f.id,
                            None => {
                                app.message = format!("Cannot detect format: {}", input.display());
                                continue;
                            }
                        };
                        let stem = input
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("output");
                        let parent = input.parent().unwrap_or(&app.cwd);
                        let output = parent.join(format!("{stem}.{to}"));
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
                            status: JobStatus::Running,
                            cancel: cancel.clone(),
                        });
                        let tx2 = tx.clone();
                        let ctx = ConvertContext {
                            cancel: cancel.clone(),
                        };
                        std::thread::spawn(move || {
                            let reg = crate::core::registry_builder::build_registry();
                            let status = match reg.convert(&job, &ctx) {
                                Ok(_) => {
                                    if ctx.is_canceled() {
                                        JobStatus::Canceled
                                    } else {
                                        JobStatus::Done
                                    }
                                }
                                Err(e) => {
                                    let msg = e.to_string();
                                    if ctx.is_canceled()
                                        || msg.to_lowercase().contains("canceled")
                                        || msg.to_lowercase().contains("cancelled")
                                    {
                                        JobStatus::Canceled
                                    } else {
                                        JobStatus::Failed(msg)
                                    }
                                }
                            };
                            let _ = tx2.send((id, status));
                        });
                        started += 1;
                    }
                    app.marked.clear();
                    app.message = if started == 0 {
                        "No jobs started".into()
                    } else {
                        format!("Started {started} job(s)")
                    };
                }
                KeyCode::Char('r') => {
                    app.entries = file_browser::read_dir(&app.cwd);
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
    };

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    res
}
