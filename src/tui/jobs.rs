use crate::core::job::JobStatus;
use std::time::Instant;

pub fn status_label(status: &JobStatus) -> String {
    match status {
        JobStatus::Queued => "QUEUED".into(),
        JobStatus::Running => "RUNNING".into(),
        JobStatus::Done => "DONE".into(),
        JobStatus::Failed(e) => format!("FAILED: {e}"),
        JobStatus::Canceled => "CANCELED".into(),
    }
}

pub fn status_label_with_time(
    status: &JobStatus,
    started_at: Instant,
    finished_at: Option<Instant>,
) -> String {
    let end = finished_at.unwrap_or_else(Instant::now);
    let secs = end.saturating_duration_since(started_at).as_secs();
    let base = status_label(status);
    match status {
        JobStatus::Running | JobStatus::Queued => format!("{base} ({secs}s)"),
        JobStatus::Done | JobStatus::Canceled | JobStatus::Failed(_) => format!("{base} ({secs}s)"),
    }
}
