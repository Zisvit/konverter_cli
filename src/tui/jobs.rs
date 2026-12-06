use crate::core::job::JobStatus;

pub fn status_label(status: &JobStatus) -> String {
    match status {
        JobStatus::Queued => "QUEUED".into(),
        JobStatus::Running => "RUNNING".into(),
        JobStatus::Done => "DONE".into(),
        JobStatus::Failed(e) => format!("FAILED: {e}"),
        JobStatus::Canceled => "CANCELED".into(),
    }
}
