use crate::core::format::known_formats;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedFormat {
    pub id: String,
}

pub fn detect_format(path: &Path) -> Option<DetectedFormat> {
    if let Some(ext) = path.extension() {
        let ext = ext.to_string_lossy().to_lowercase();
        let formats = known_formats();
        for fmt in formats {
            if fmt.extensions.iter().any(|e| e == &ext) {
                return Some(DetectedFormat { id: fmt.id });
            }
        }
    }
    // fallback: infer magic bytes
    if let Ok(Some(kind)) = infer::get_from_path(path) {
        let ext = kind.extension().to_lowercase();
        let formats = known_formats();
        for fmt in formats {
            if fmt.extensions.iter().any(|e| e == &ext) {
                return Some(DetectedFormat { id: fmt.id });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn detects_by_extension_case_insensitive() {
        let f = detect_format(Path::new("photo.JPG")).unwrap();
        assert_eq!(f.id, "jpg");
    }

    #[test]
    fn detects_data_formats() {
        assert_eq!(detect_format(Path::new("a.json")).unwrap().id, "json");
        assert_eq!(detect_format(Path::new("a.yaml")).unwrap().id, "yaml");
        assert_eq!(detect_format(Path::new("a.yml")).unwrap().id, "yaml");
        assert_eq!(detect_format(Path::new("a.toml")).unwrap().id, "toml");
        assert_eq!(detect_format(Path::new("a.xml")).unwrap().id, "xml");
        assert_eq!(detect_format(Path::new("a.csv")).unwrap().id, "csv");
    }

    #[test]
    fn unknown_extension_returns_none() {
        assert!(detect_format(Path::new("file.unknownextzzz")).is_none());
    }

    #[test]
    fn detects_extensionless_file_by_magic_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("noext");
        // PNG signature
        std::fs::write(&path, [137u8, 80, 78, 71, 13, 10, 26, 10]).unwrap();
        let f = detect_format(&path).unwrap();
        assert_eq!(f.id, "png");
    }
}
