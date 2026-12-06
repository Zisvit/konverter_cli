use std::fs;
use std::path::{Path, PathBuf};

pub fn read_dir(path: &Path, show_hidden: bool) -> Vec<PathBuf> {
    read_dir_filtered(path, show_hidden, "")
}

pub fn read_dir_filtered(path: &Path, show_hidden: bool, query: &str) -> Vec<PathBuf> {
    let q = query.to_lowercase();
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    if !show_hidden && name.starts_with('.') {
                        return false;
                    }
                    if q.is_empty() {
                        return true;
                    }
                    name.to_lowercase().contains(&q)
                })
                .collect()
        })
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
