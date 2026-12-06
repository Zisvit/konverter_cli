use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed(String),
    Canceled,
}

#[derive(Debug, Clone)]
pub struct ConversionJob {
    pub id: u64,
    pub input: PathBuf,
    pub output: PathBuf,
    pub from: String,
    pub to: String,
    pub backend: Option<String>,
}

impl ConversionJob {
    pub fn new(id: u64, input: PathBuf, output: PathBuf, from: String, to: String) -> Self {
        Self {
            id,
            input,
            output,
            from,
            to,
            backend: None,
        }
    }
}
