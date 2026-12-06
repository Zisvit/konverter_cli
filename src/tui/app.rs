use crate::core::job::JobStatus;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Browser,
    Formats,
    Jobs,
}

#[derive(Debug, Clone)]
pub struct JobView {
    pub id: u64,
    pub input: PathBuf,
    pub output: PathBuf,
    pub from: String,
    pub to: String,
    pub status: JobStatus,
    pub cancel: Arc<AtomicBool>,
    pub started_at: std::time::Instant,
    pub finished_at: Option<std::time::Instant>,
}

pub struct App {
    pub cwd: PathBuf,
    pub entries: Vec<PathBuf>,
    pub selected: usize,
    pub marked: Vec<PathBuf>,
    pub formats: Vec<String>,
    pub format_selected: usize,
    pub pane: Pane,
    pub jobs: Vec<JobView>,
    pub job_selected: usize,
    pub next_job_id: u64,
    pub message: String,
    pub show_hidden: bool,
    pub search: String,
    pub search_mode: bool,
    pub show_help: bool,
    pub force_overwrite: bool,
}

impl App {
    pub fn new(cwd: PathBuf, formats: Vec<String>) -> Self {
        Self {
            cwd,
            entries: Vec::new(),
            selected: 0,
            marked: Vec::new(),
            formats,
            format_selected: 0,
            pane: Pane::Browser,
            jobs: Vec::new(),
            job_selected: 0,
            next_job_id: 1,
            message: "q quit | Tab pane | Enter open | Space mark | a all | . hidden | / search | c convert | f force | x cancel | o open | ? help | r refresh".into(),
            show_hidden: false,
            search: String::new(),
            search_mode: false,
            show_help: false,
            force_overwrite: false,
        }
    }

    pub fn current_entry(&self) -> Option<&PathBuf> {
        self.entries.get(self.selected)
    }

    pub fn selected_target_format(&self) -> Option<String> {
        self.formats.get(self.format_selected).cloned()
    }
}
