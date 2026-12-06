use std::fs;
use std::path::{Path, PathBuf};

pub fn read_dir(path: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort_by(|a, b| {
        let da = a.is_dir();
        let db = b.is_dir();
        db.cmp(&da).then(a.file_name().cmp(&b.file_name()))
    });
    if let Some(parent) = path.parent() {
        entries.insert(0, parent.to_path_buf());
    }
    entries
}

pub fn is_parent(current: &Path, entry: &Path) -> bool {
    current.parent().map(|p| p == entry).unwrap_or(false)
}
