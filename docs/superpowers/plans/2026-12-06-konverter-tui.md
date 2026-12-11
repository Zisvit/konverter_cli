# Konverter TUI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a cross-platform Rust TUI/CLI file converter (`konverter`) with a miniature file browser, job queue, and hybrid backend registry covering image/audio/video/document/archive/data/ebook/subtitle/font formats.

**Architecture:** A central `Registry` maps formats and `(from,to)` routes to `Backend` adapters. Built-in Rust handlers convert data formats; external tools (ffmpeg, ImageMagick, LibreOffice, pandoc, 7z, calibre, fontforge) are invoked via `std::process::Command` with argv (no shell). The TUI (ratatui+crossterm) runs a small file browser and a tokio-backed job queue; the CLI (clap) exposes non-interactive convert/list/backends/detect commands.

**Tech Stack:** Rust stable, ratatui, crossterm, clap, tokio, serde/serde_json/serde_yaml/toml/csv/quick-xml, infer, mime_guess, walkdir, which, dirs, thiserror.

---

### Task 1: Initialize Cargo project and git

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `.gitignore`

- [ ] **Step 1: Create the Rust binary project**

Run:
```bash
cd /home/deb/Projects/konverter_cli && cargo init --name konverter --vcs none
```
Expected: `Created binary (application) package`

- [ ] **Step 2: Write Cargo.toml with dependencies**

```toml
[package]
name = "konverter"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
crossterm = "0.28"
csv = "1"
dirs = "5"
infer = "0.16"
mime_guess = "2"
quick-xml = { version = "0.37", features = ["serialize"] }
ratatui = "0.29"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_yaml = "0.9"
thiserror = "2"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "process", "sync", "time"] }
toml = "0.8"
walkdir = "2"
which = "7"

[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 3: Write .gitignore**

```gitignore
/target
.DS_Store
```

- [ ] **Step 4: Write minimal src/main.rs**

```rust
fn main() {
    println!("konverter");
}
```

- [ ] **Step 5: Build to verify dependencies resolve**

Run: `cd /home/deb/Projects/konverter_cli && cargo build`
Expected: build finishes successfully.

- [ ] **Step 6: Initialize git and commit**

Run:
```bash
cd /home/deb/Projects/konverter_cli && git init && git add Cargo.toml Cargo.lock src/main.rs .gitignore && git commit -m "chore: initialize konverter rust project"
```
Expected: initial commit created.

### Task 2: Core types (format, detect, error)

**Files:**
- Create: `src/core/mod.rs`
- Create: `src/core/format.rs`
- Create: `src/core/error.rs`
- Create: `src/core/detect.rs`
- Modify: `src/main.rs`
- Test: `src/core/detect.rs` (unit tests)

- [ ] **Step 1: Write failing detect test**

Create `src/core/detect.rs`:
```rust
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedFormat {
    pub id: String,
}

pub fn detect_format(path: &Path) -> Option<DetectedFormat> {
    let _ = path;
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
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/konverter_cli && cargo test detect -- --nocapture`
Expected: FAIL (returns None).

- [ ] **Step 3: Implement format/error/detect**

`src/core/format.rs`:
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Image,
    Audio,
    Video,
    Document,
    Spreadsheet,
    Presentation,
    Archive,
    Data,
    Ebook,
    Subtitle,
    Font,
    Model3D,
    Other,
}

impl Category {
    pub fn label(&self) -> &'static str {
        match self {
            Category::Image => "Image",
            Category::Audio => "Audio",
            Category::Video => "Video",
            Category::Document => "Document",
            Category::Spreadsheet => "Spreadsheet",
            Category::Presentation => "Presentation",
            Category::Archive => "Archive",
            Category::Data => "Data",
            Category::Ebook => "Ebook",
            Category::Subtitle => "Subtitle",
            Category::Font => "Font",
            Category::Model3D => "3D",
            Category::Other => "Other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    pub id: String,
    pub extensions: Vec<String>,
    pub category: Category,
}

impl Format {
    pub fn new(id: &str, extensions: &[&str], category: Category) -> Self {
        Self {
            id: id.to_string(),
            extensions: extensions.iter().map(|s| s.to_string()).collect(),
            category,
        }
    }
}

pub fn known_formats() -> Vec<Format> {
    vec![
        Format::new("png", &["png"], Category::Image),
        Format::new("jpg", &["jpg", "jpeg"], Category::Image),
        Format::new("webp", &["webp"], Category::Image),
        Format::new("gif", &["gif"], Category::Image),
        Format::new("bmp", &["bmp"], Category::Image),
        Format::new("tiff", &["tiff", "tif"], Category::Image),
        Format::new("ico", &["ico"], Category::Image),
        Format::new("svg", &["svg"], Category::Image),
        Format::new("avif", &["avif"], Category::Image),
        Format::new("heic", &["heic", "heif"], Category::Image),
        Format::new("pdf", &["pdf"], Category::Document),
        Format::new("mp3", &["mp3"], Category::Audio),
        Format::new("wav", &["wav"], Category::Audio),
        Format::new("flac", &["flac"], Category::Audio),
        Format::new("ogg", &["ogg"], Category::Audio),
        Format::new("aac", &["aac"], Category::Audio),
        Format::new("m4a", &["m4a"], Category::Audio),
        Format::new("opus", &["opus"], Category::Audio),
        Format::new("mp4", &["mp4"], Category::Video),
        Format::new("mkv", &["mkv"], Category::Video),
        Format::new("webm", &["webm"], Category::Video),
        Format::new("avi", &["avi"], Category::Video),
        Format::new("mov", &["mov"], Category::Video),
        Format::new("docx", &["docx"], Category::Document),
        Format::new("odt", &["odt"], Category::Document),
        Format::new("rtf", &["rtf"], Category::Document),
        Format::new("txt", &["txt"], Category::Document),
        Format::new("md", &["md"], Category::Document),
        Format::new("html", &["html", "htm"], Category::Document),
        Format::new("epub", &["epub"], Category::Ebook),
        Format::new("xlsx", &["xlsx"], Category::Spreadsheet),
        Format::new("ods", &["ods"], Category::Spreadsheet),
        Format::new("pptx", &["pptx"], Category::Presentation),
        Format::new("odp", &["odp"], Category::Presentation),
        Format::new("zip", &["zip"], Category::Archive),
        Format::new("7z", &["7z"], Category::Archive),
        Format::new("tar", &["tar"], Category::Archive),
        Format::new("gz", &["gz", "tgz"], Category::Archive),
        Format::new("bz2", &["bz2"], Category::Archive),
        Format::new("xz", &["xz"], Category::Archive),
        Format::new("zst", &["zst"], Category::Archive),
        Format::new("json", &["json"], Category::Data),
        Format::new("yaml", &["yaml", "yml"], Category::Data),
        Format::new("toml", &["toml"], Category::Data),
        Format::new("xml", &["xml"], Category::Data),
        Format::new("csv", &["csv"], Category::Data),
        Format::new("srt", &["srt"], Category::Subtitle),
        Format::new("vtt", &["vtt"], Category::Subtitle),
        Format::new("ass", &["ass"], Category::Subtitle),
        Format::new("ssa", &["ssa"], Category::Subtitle),
        Format::new("ttf", &["ttf"], Category::Font),
        Format::new("otf", &["otf"], Category::Font),
        Format::new("woff", &["woff"], Category::Font),
        Format::new("woff2", &["woff2"], Category::Font),
        Format::new("mobi", &["mobi"], Category::Ebook),
        Format::new("azw3", &["azw3"], Category::Ebook),
        Format::new("fb2", &["fb2"], Category::Ebook),
        Format::new("obj", &["obj"], Category::Model3D),
        Format::new("stl", &["stl"], Category::Model3D),
        Format::new("ply", &["ply"], Category::Model3D),
        Format::new("gltf", &["gltf"], Category::Model3D),
        Format::new("glb", &["glb"], Category::Model3D),
    ]
}
```

`src/core/error.rs`:
```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KonverterError {
    #[error("input not found: {0}")]
    InputNotFound(String),
    #[error("unknown format: {0}")]
    UnknownFormat(String),
    #[error("no conversion route from {from} to {to}")]
    NoRoute { from: String, to: String },
    #[error("backend '{backend}' is not available: {hint}")]
    BackendUnavailable { backend: String, hint: String },
    #[error("conversion failed: {0}")]
    ConversionFailed(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KonverterError>;
```

Replace `src/core/detect.rs` with full implementation:
```rust
use std::path::Path;
use crate::core::format::known_formats;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedFormat {
    pub id: String,
}

pub fn detect_format(path: &Path) -> Option<DetectedFormat> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let formats = known_formats();
    for fmt in formats {
        if fmt.extensions.iter().any(|e| e == &ext) {
            return Some(DetectedFormat { id: fmt.id });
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
}
```

`src/core/mod.rs`:
```rust
pub mod detect;
pub mod error;
pub mod format;
```

Update `src/main.rs`:
```rust
mod core;

fn main() {
    println!("konverter");
}
```

- [ ] **Step 4: Run tests to verify pass**

Run: `cd /home/deb/Projects/konverter_cli && cargo test detect -- --nocapture`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/core src/main.rs && git commit -m "feat: add core format detection and error types"
```

### Task 3: Backend trait, job model, registry

**Files:**
- Create: `src/core/backend.rs`
- Create: `src/core/job.rs`
- Create: `src/core/registry.rs`
- Modify: `src/core/mod.rs`
- Test: `src/core/registry.rs`

- [ ] **Step 1: Write failing registry test**

`src/core/registry.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionRoute {
    pub from: String,
    pub to: String,
    pub backend: String,
}

pub struct Registry {
    backends: Vec<Box<dyn Backend>>,
}

impl Registry {
    pub fn new(backends: Vec<Box<dyn Backend>>) -> Self {
        Self { backends }
    }

    pub fn routes(&self) -> Vec<ConversionRoute> {
        Vec::new()
    }

    pub fn find_route(&self, from: &str, to: &str) -> Option<(ConversionRoute, bool)> {
        let _ = (from, to);
        None
    }

    pub fn backends_info(&self) -> Vec<BackendInfo> {
        self.backends.iter().map(|b| b.info()).collect()
    }

    pub fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        let _ = (job, ctx);
        Err(KonverterError::NoRoute { from: job.from.clone(), to: job.to.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
    use crate::core::error::Result;
    use crate::core::job::ConversionJob;
    use std::path::PathBuf;

    struct FakeBackend;
    impl Backend for FakeBackend {
        fn name(&self) -> &'static str { "fake" }
        fn info(&self) -> BackendInfo { BackendInfo { name: "fake".into(), available: true, tools: vec![], install_hint: "".into() } }
        fn available(&self) -> bool { true }
        fn supported_routes(&self) -> Vec<ConversionRoute> { vec![ConversionRoute { from: "json".into(), to: "yaml".into(), backend: "fake".into() }] }
        fn convert(&self, _job: &ConversionJob, _ctx: &ConvertContext) -> Result<ConvertResult> { Ok(ConvertResult { output: PathBuf::from("out.yaml") }) }
    }

    #[test]
    fn finds_route() {
        let reg = Registry::new(vec![Box::new(FakeBackend)]);
        let (route, available) = reg.find_route("json", "yaml").unwrap();
        assert_eq!(route.backend, "fake");
        assert!(available);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/konverter_cli && cargo test finds_route -- --nocapture`
Expected: FAIL (returns None).

- [ ] **Step 3: Implement backend/job/registry**

`src/core/backend.rs`:
```rust
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use crate::core::error::Result;
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

#[derive(Debug, Clone)]
pub struct BackendInfo {
    pub name: String,
    pub available: bool,
    pub tools: Vec<String>,
    pub install_hint: String,
}

#[derive(Debug, Clone)]
pub struct ConvertResult {
    pub output: PathBuf,
}

#[derive(Clone, Default)]
pub struct ConvertContext {
    pub cancel: Arc<AtomicBool>,
}

impl ConvertContext {
    pub fn is_canceled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

pub trait Backend: Send + Sync {
    fn name(&self) -> &'static str;
    fn info(&self) -> BackendInfo;
    fn available(&self) -> bool;
    fn supported_routes(&self) -> Vec<ConversionRoute>;
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult>;
}
```

`src/core/job.rs`:
```rust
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
        Self { id, input, output, from, to, backend: None }
    }
}
```

`src/core/registry.rs` (replace):
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionRoute {
    pub from: String,
    pub to: String,
    pub backend: String,
}

pub struct Registry {
    backends: Vec<Box<dyn Backend>>,
}

impl Registry {
    pub fn new(backends: Vec<Box<dyn Backend>>) -> Self {
        Self { backends }
    }

    pub fn routes(&self) -> Vec<ConversionRoute> {
        self.backends.iter().flat_map(|b| b.supported_routes()).collect()
    }

    pub fn find_route(&self, from: &str, to: &str) -> Option<(ConversionRoute, bool)> {
        for b in &self.backends {
            for r in b.supported_routes() {
                if r.from == from && r.to == to {
                    return Some((r, b.available()));
                }
            }
        }
        None
    }

    pub fn backends_info(&self) -> Vec<BackendInfo> {
        self.backends.iter().map(|b| b.info()).collect()
    }

    pub fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        let from = job.from.as_str();
        let to = job.to.as_str();
        for b in &self.backends {
            let supports = b.supported_routes().iter().any(|r| r.from == from && r.to == to);
            if supports {
                if !b.available() {
                    let info = b.info();
                    return Err(KonverterError::BackendUnavailable {
                        backend: info.name,
                        hint: info.install_hint,
                    });
                }
                return b.convert(job, ctx);
            }
        }
        Err(KonverterError::NoRoute { from: from.to_string(), to: to.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
    use crate::core::error::Result;
    use crate::core::job::ConversionJob;
    use std::path::PathBuf;

    struct FakeBackend;
    impl Backend for FakeBackend {
        fn name(&self) -> &'static str { "fake" }
        fn info(&self) -> BackendInfo { BackendInfo { name: "fake".into(), available: true, tools: vec![], install_hint: "".into() } }
        fn available(&self) -> bool { true }
        fn supported_routes(&self) -> Vec<ConversionRoute> { vec![ConversionRoute { from: "json".into(), to: "yaml".into(), backend: "fake".into() }] }
        fn convert(&self, _job: &ConversionJob, _ctx: &ConvertContext) -> Result<ConvertResult> { Ok(ConvertResult { output: PathBuf::from("out.yaml") }) }
    }

    #[test]
    fn finds_route() {
        let reg = Registry::new(vec![Box::new(FakeBackend)]);
        let (route, available) = reg.find_route("json", "yaml").unwrap();
        assert_eq!(route.backend, "fake");
        assert!(available);
    }
}
```

`src/core/mod.rs`:
```rust
pub mod backend;
pub mod detect;
pub mod error;
pub mod format;
pub mod job;
pub mod registry;
```

- [ ] **Step 4: Run tests**

Run: `cd /home/deb/Projects/konverter_cli && cargo test -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/core && git commit -m "feat: add backend trait job model and registry"
```

### Task 4: Built-in data backend (JSON/YAML/TOML/XML/CSV)

**Files:**
- Create: `src/backends/mod.rs`
- Create: `src/backends/data.rs`
- Modify: `src/main.rs`
- Test: `src/backends/data.rs`

- [ ] **Step 1: Write failing data conversion test**

`src/backends/data.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;

pub struct DataBackend;

impl DataBackend {
    pub fn new() -> Self { Self }
}

impl Backend for DataBackend {
    fn name(&self) -> &'static str { "data" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "data".into(), available: true, tools: vec!["built-in".into()], install_hint: "built-in".into() } }
    fn available(&self) -> bool { true }
    fn supported_routes(&self) -> Vec<ConversionRoute> { vec![] }
    fn convert(&self, _job: &ConversionJob, _ctx: &ConvertContext) -> Result<ConvertResult> { Err(KonverterError::ConversionFailed("not implemented".into())) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn json_to_yaml() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.yaml");
        fs::write(&input, "{\"name\":\"ok\",\"n\":1}").unwrap();
        let job = ConversionJob { id: 1, input, output: output.clone(), from: "json".into(), to: "yaml".into(), backend: None };
        let ctx = ConvertContext::default();
        DataBackend::new().convert(&job, &ctx).unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("name: ok"));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/konverter_cli && cargo test json_to_yaml -- --nocapture`
Expected: FAIL.

- [ ] **Step 3: Implement DataBackend**

Replace `src/backends/data.rs` with:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;

pub struct DataBackend;

impl DataBackend {
    pub fn new() -> Self { Self }

    fn formats() -> Vec<&'static str> {
        vec!["json", "yaml", "toml", "xml", "csv"]
    }

    fn read_value(&self, path: &std::path::Path, from: &str) -> Result<serde_json::Value> {
        let content = fs::read_to_string(path)?;
        match from {
            "json" => serde_json::from_str(&content).map_err(|e| KonverterError::ConversionFailed(e.to_string())),
            "yaml" => serde_yaml::from_str(&content).map_err(|e| KonverterError::ConversionFailed(e.to_string())),
            "toml" => {
                let v: toml::Value = toml::from_str(&content).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                serde_json::to_value(v).map_err(|e| KonverterError::ConversionFailed(e.to_string()))
            }
            "xml" => {
                let v: serde_json::Value = quick_xml::de::from_str(&content).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                Ok(v)
            }
            "csv" => {
                let mut rdr = csv::Reader::from_reader(content.as_bytes());
                let mut rows = Vec::new();
                let headers = rdr.headers().map_err(|e| KonverterError::ConversionFailed(e.to_string()))?.clone();
                for rec in rdr.records() {
                    let rec = rec.map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                    let mut obj = serde_json::Map::new();
                    for (h, v) in headers.iter().zip(rec.iter()) {
                        obj.insert(h.to_string(), serde_json::Value::String(v.to_string()));
                    }
                    rows.push(serde_json::Value::Object(obj));
                }
                Ok(serde_json::Value::Array(rows))
            }
            _ => Err(KonverterError::UnknownFormat(from.to_string())),
        }
    }

    fn write_value(&self, path: &std::path::Path, to: &str, value: &serde_json::Value) -> Result<()> {
        let out = match to {
            "json" => serde_json::to_string_pretty(value).map_err(|e| KonverterError::ConversionFailed(e.to_string()))? + "\n",
            "yaml" => serde_yaml::to_string(value).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?,
            "toml" => {
                let toml_value: toml::Value = serde_json::from_value(value.clone()).map_err(|e| KonverterError::ConversionFailed(format!("toml requires object-like data: {e}")))?;
                toml::to_string_pretty(&toml_value).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
            }
            "xml" => quick_xml::se::to_string(value).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?,
            "csv" => {
                let arr = value.as_array().ok_or_else(|| KonverterError::ConversionFailed("csv output requires an array of objects".into()))?;
                let mut wtr = csv::Writer::from_writer(vec![]);
                let mut headers: Vec<String> = Vec::new();
                if let Some(first) = arr.first().and_then(|v| v.as_object()) {
                    headers = first.keys().cloned().collect();
                    wtr.write_record(&headers).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                }
                for row in arr {
                    let obj = row.as_object().ok_or_else(|| KonverterError::ConversionFailed("csv rows must be objects".into()))?;
                    let rec: Vec<String> = headers.iter().map(|h| match obj.get(h) {
                        Some(serde_json::Value::String(s)) => s.clone(),
                        Some(v) => v.to_string(),
                        None => String::new(),
                    }).collect();
                    wtr.write_record(&rec).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                }
                let bytes = wtr.into_inner().map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                String::from_utf8(bytes).map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
            }
            _ => return Err(KonverterError::UnknownFormat(to.to_string())),
        };
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        fs::write(path, out)?;
        Ok(())
    }
}

impl Backend for DataBackend {
    fn name(&self) -> &'static str { "data" }
    fn info(&self) -> BackendInfo {
        BackendInfo { name: "data".into(), available: true, tools: vec!["built-in".into()], install_hint: "Built-in (no external tool needed)".into() }
    }
    fn available(&self) -> bool { true }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts {
            for to in &fmts {
                if from != to {
                    routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "data".into() });
                }
            }
        }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let value = self.read_value(&job.input, &job.from)?;
        self.write_value(&job.output, &job.to, &value)?;
        Ok(ConvertResult { output: job.output.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::fs;

    #[test]
    fn json_to_yaml() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.yaml");
        fs::write(&input, "{\"name\":\"ok\",\"n\":1}").unwrap();
        let job = ConversionJob { id: 1, input, output: output.clone(), from: "json".into(), to: "yaml".into(), backend: None };
        let ctx = ConvertContext::default();
        DataBackend::new().convert(&job, &ctx).unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("name: ok"));
    }

    #[test]
    fn yaml_to_json() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.yaml");
        let output = dir.path().join("out.json");
        fs::write(&input, "name: ok\nn: 1\n").unwrap();
        let job = ConversionJob { id: 1, input, output: output.clone(), from: "yaml".into(), to: "json".into(), backend: None };
        DataBackend::new().convert(&job, &ConvertContext::default()).unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("\"name\": \"ok\""));
    }

    #[test]
    fn csv_to_json() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.csv");
        let output = dir.path().join("out.json");
        fs::write(&input, "name,age\nAlice,30\n").unwrap();
        let job = ConversionJob { id: 1, input, output: output.clone(), from: "csv".into(), to: "json".into(), backend: None };
        DataBackend::new().convert(&job, &ConvertContext::default()).unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("Alice"));
    }
}
```

`src/backends/mod.rs`:
```rust
pub mod data;
```

Update `src/main.rs`:
```rust
mod backends;
mod core;

fn main() {
    println!("konverter");
}
```

- [ ] **Step 4: Run tests**

Run: `cd /home/deb/Projects/konverter_cli && cargo test data -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/backends src/main.rs && git commit -m "feat: add built-in data format backend"
```

### Task 5: Command helper and FFmpeg/ImageMagick backends

**Files:**
- Create: `src/backends/process.rs`
- Create: `src/backends/ffmpeg.rs`
- Create: `src/backends/imagemagick.rs`
- Modify: `src/backends/mod.rs`
- Test: `src/backends/ffmpeg.rs`

- [ ] **Step 1: Write failing route test for ffmpeg**

`src/backends/ffmpeg.rs`:
```rust
pub struct FfmpegBackend;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::Backend;
    #[test]
    fn supports_mp4_to_mp3() {
        let b = FfmpegBackend::new();
        assert!(b.supported_routes().iter().any(|r| r.from == "mp4" && r.to == "mp3"));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/konverter_cli && cargo test supports_mp4_to_mp3 -- --nocapture`
Expected: FAIL (missing impl).

- [ ] **Step 3: Implement process helper and backends**

`src/backends/process.rs`:
```rust
use crate::core::error::{KonverterError, Result};
use std::path::Path;
use std::process::Command;

pub fn tool_available(name: &str) -> bool {
    which::which(name).is_ok()
}

pub fn run_command(program: &str, args: &[String]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| KonverterError::ConversionFailed(format!("failed to start {program}: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(KonverterError::ConversionFailed(format!("{program} exited with {status}")))
    }
}

pub fn ensure_input(input: &Path) -> Result<()> {
    if !input.exists() {
        return Err(KonverterError::InputNotFound(input.display().to_string()));
    }
    Ok(())
}
```

`src/backends/ffmpeg.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct FfmpegBackend;

impl FfmpegBackend {
    pub fn new() -> Self { Self }
    fn formats() -> Vec<&'static str> {
        vec!["mp3","wav","flac","ogg","aac","m4a","opus","mp4","mkv","webm","avi","mov","gif","srt","vtt","ass"]
    }
}

impl Backend for FfmpegBackend {
    fn name(&self) -> &'static str { "ffmpeg" }
    fn info(&self) -> BackendInfo {
        BackendInfo { name: "ffmpeg".into(), available: self.available(), tools: vec!["ffmpeg".into()], install_hint: "Install FFmpeg and ensure `ffmpeg` is in PATH".into() }
    }
    fn available(&self) -> bool { tool_available("ffmpeg") }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts {
            for to in &fmts {
                if from != to { routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "ffmpeg".into() }); }
            }
        }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let args = vec![
            "-y".into(),
            "-i".into(), job.input.display().to_string(),
            job.output.display().to_string(),
        ];
        run_command("ffmpeg", &args)?;
        Ok(ConvertResult { output: job.output.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::Backend;
    #[test]
    fn supports_mp4_to_mp3() {
        let b = FfmpegBackend::new();
        assert!(b.supported_routes().iter().any(|r| r.from == "mp4" && r.to == "mp3"));
    }
}
```

`src/backends/imagemagick.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct ImageMagickBackend;

impl ImageMagickBackend {
    pub fn new() -> Self { Self }
    fn formats() -> Vec<&'static str> {
        vec!["png","jpg","jpeg","webp","gif","bmp","tiff","tif","ico","svg","pdf","avif","heic","ppm"]
    }
    fn program() -> &'static str {
        if tool_available("magick") { "magick" } else { "convert" }
    }
}

impl Backend for ImageMagickBackend {
    fn name(&self) -> &'static str { "imagemagick" }
    fn info(&self) -> BackendInfo {
        BackendInfo { name: "imagemagick".into(), available: self.available(), tools: vec!["magick".into(), "convert".into()], install_hint: "Install ImageMagick and ensure `magick` or `convert` is in PATH".into() }
    }
    fn available(&self) -> bool { tool_available("magick") || tool_available("convert") }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts { for to in &fmts { if from != to { routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "imagemagick".into() }); } } }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let program = Self::program();
        let args = vec![job.input.display().to_string(), job.output.display().to_string()];
        run_command(program, &args)?;
        Ok(ConvertResult { output: job.output.clone() })
    }
}
```

Update `src/backends/mod.rs`:
```rust
pub mod archive;
pub mod data;
pub mod ebook;
pub mod ffmpeg;
pub mod font;
pub mod imagemagick;
pub mod libreoffice;
pub mod pandoc;
pub mod process;
pub mod subtitle;
```
(Create empty placeholder files for not-yet-added modules to keep compilation staged? No - do not create broken placeholders. Instead only list existing modules now.)

Use this `src/backends/mod.rs` instead:
```rust
pub mod data;
pub mod ffmpeg;
pub mod imagemagick;
pub mod process;
```

- [ ] **Step 4: Run tests**

Run: `cd /home/deb/Projects/konverter_cli && cargo test -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/backends && git commit -m "feat: add ffmpeg and imagemagick backends"
```

### Task 6: LibreOffice, Pandoc, Archive, Subtitle, Font, Ebook backends

**Files:**
- Create: `src/backends/libreoffice.rs`
- Create: `src/backends/pandoc.rs`
- Create: `src/backends/archive.rs`
- Create: `src/backends/subtitle.rs`
- Create: `src/backends/font.rs`
- Create: `src/backends/ebook.rs`
- Modify: `src/backends/mod.rs`

- [ ] **Step 1: Create libreoffice backend**

`src/backends/libreoffice.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};
use std::fs;

pub struct LibreOfficeBackend;
impl LibreOfficeBackend {
    pub fn new() -> Self { Self }
    fn formats() -> Vec<&'static str> { vec!["docx","odt","rtf","txt","html","pdf","xlsx","ods","csv","pptx","odp"] }
    fn program() -> &'static str { if tool_available("soffice") { "soffice" } else { "libreoffice" } }
}

impl Backend for LibreOfficeBackend {
    fn name(&self) -> &'static str { "libreoffice" }
    fn info(&self) -> BackendInfo {
        BackendInfo { name: "libreoffice".into(), available: self.available(), tools: vec!["soffice".into(), "libreoffice".into()], install_hint: "Install LibreOffice and ensure `soffice` is in PATH".into() }
    }
    fn available(&self) -> bool { tool_available("soffice") || tool_available("libreoffice") }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts { for to in &fmts { if from != to { routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "libreoffice".into() }); } } }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let out_dir = job.output.parent().ok_or_else(|| KonverterError::ConversionFailed("output has no parent dir".into()))?;
        fs::create_dir_all(out_dir)?;
        let args = vec![
            "--headless".into(), "--convert-to".into(), job.to.clone(),
            "--outdir".into(), out_dir.display().to_string(),
            job.input.display().to_string(),
        ];
        run_command(Self::program(), &args)?;
        // soffice names output by input stem + target ext in outdir
        let stem = job.input.file_stem().and_then(|s| s.to_str()).ok_or_else(|| KonverterError::ConversionFailed("invalid input name".into()))?;
        let produced = out_dir.join(format!("{stem}.{}", job.to));
        if produced != job.output && produced.exists() {
            fs::rename(&produced, &job.output)?;
        }
        if !job.output.exists() {
            return Err(KonverterError::ConversionFailed(format!("expected output not found: {}", job.output.display())));
        }
        Ok(ConvertResult { output: job.output.clone() })
    }
}
```

- [ ] **Step 2: Create pandoc backend**

`src/backends/pandoc.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct PandocBackend;
impl PandocBackend {
    pub fn new() -> Self { Self }
    fn formats() -> Vec<&'static str> { vec!["md","html","txt","docx","odt","rtf","epub","pdf"] }
}
impl Backend for PandocBackend {
    fn name(&self) -> &'static str { "pandoc" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "pandoc".into(), available: self.available(), tools: vec!["pandoc".into()], install_hint: "Install Pandoc and ensure `pandoc` is in PATH".into() } }
    fn available(&self) -> bool { tool_available("pandoc") }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts { for to in &fmts { if from != to { routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "pandoc".into() }); } } }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let args = vec![job.input.display().to_string(), "-o".into(), job.output.display().to_string()];
        run_command("pandoc", &args)?;
        Ok(ConvertResult { output: job.output.clone() })
    }
}
```

- [ ] **Step 3: Create archive backend**

`src/backends/archive.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};
use std::fs;
use std::path::PathBuf;

pub struct ArchiveBackend;
impl ArchiveBackend {
    pub fn new() -> Self { Self }
    fn formats() -> Vec<&'static str> { vec!["zip","7z","tar","gz","tgz","bz2","xz","zst"] }
    fn has_7z() -> bool { tool_available("7z") || tool_available("7za") || tool_available("7zz") }
    fn seven_zip() -> &'static str {
        if tool_available("7z") { "7z" } else if tool_available("7zz") { "7zz" } else { "7za" }
    }
}
impl Backend for ArchiveBackend {
    fn name(&self) -> &'static str { "archive" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "archive".into(), available: self.available(), tools: vec!["7z".into(), "tar".into()], install_hint: "Install 7-Zip (`7z`) or tar for archive conversions".into() } }
    fn available(&self) -> bool { Self::has_7z() || tool_available("tar") || tool_available("zip") }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts { for to in &fmts { if from != to { routes.push(ConversionRoute { from: (*from).into(), to: (*to).into(), backend: "archive".into() }); } } }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        // Strategy: extract to temp dir, then repack to target format.
        let tmp = std::env::temp_dir().join(format!("konverter-{}-{}", job.id, std::process::id()));
        if tmp.exists() { fs::remove_dir_all(&tmp)?; }
        fs::create_dir_all(&tmp)?;
        // extract
        if Self::has_7z() {
            let args = vec!["x".into(), job.input.display().to_string(), format!("-o{}", tmp.display()), "-y".into()];
            run_command(Self::seven_zip(), &args)?;
        } else {
            let args = vec!["-xf".into(), job.input.display().to_string(), "-C".into(), tmp.display().to_string()];
            run_command("tar", &args)?;
        }
        // repack
        if job.output.exists() { fs::remove_file(&job.output)?; }
        if job.to == "zip" && tool_available("zip") {
            let args = vec!["-r".into(), job.output.display().to_string(), ".".into()];
            let status = std::process::Command::new("zip").args(&args).current_dir(&tmp).status()
                .map_err(|e| KonverterError::ConversionFailed(format!("failed to start zip: {e}")))?;
            if !status.success() { return Err(KonverterError::ConversionFailed(format!("zip exited with {status}"))); }
        } else if job.to == "tar" || job.to == "tgz" || job.to == "gz" || job.to == "bz2" || job.to == "xz" || job.to == "zst" {
            let mut args: Vec<String> = Vec::new();
            match job.to.as_str() { "gz"|"tgz" => args.push("-czf".into()), "bz2" => args.push("-cjf".into()), "xz" => args.push("-cJf".into()), "zst" => args.push("--zstd".into()), _ => args.push("-cf".into()) }
            if job.to == "zst" { args.push("-cf".into()); }
            args.push(job.output.display().to_string());
            args.push("-C".into());
            args.push(tmp.display().to_string());
            args.push(".".into());
            run_command("tar", &args)?;
        } else if Self::has_7z() {
            let args = vec!["a".into(), job.output.display().to_string(), format!("{}/.", tmp.display())];
            run_command(Self::seven_zip(), &args)?;
        } else {
            let _ = tmp;
            return Err(KonverterError::BackendUnavailable { backend: "archive".into(), hint: "Install 7z or tar/zip for this archive format".into() });
        }
        let _ = fs::remove_dir_all(&tmp);
        if !job.output.exists() {
            return Err(KonverterError::ConversionFailed(format!("expected output not found: {}", job.output.display())));
        }
        Ok(ConvertResult { output: job.output.clone() })
    }
}
```

- [ ] **Step 4: Create subtitle/font/ebook backends**

`src/backends/subtitle.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct SubtitleBackend;
impl SubtitleBackend { pub fn new() -> Self { Self } fn formats() -> Vec<&'static str> { vec!["srt","vtt","ass","ssa"] } }
impl Backend for SubtitleBackend {
    fn name(&self) -> &'static str { "subtitle" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "subtitle".into(), available: self.available(), tools: vec!["ffmpeg".into()], install_hint: "Install FFmpeg for subtitle conversion".into() } }
    fn available(&self) -> bool { tool_available("ffmpeg") }
    fn supported_routes(&self) -> Vec<ConversionRoute> { let fmts=Self::formats(); let mut r=Vec::new(); for f in &fmts { for t in &fmts { if f!=t { r.push(ConversionRoute{from:(*f).into(),to:(*t).into(),backend:"subtitle".into()}); } } } r }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?; if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let args = vec!["-y".into(), "-i".into(), job.input.display().to_string(), job.output.display().to_string()];
        run_command("ffmpeg", &args)?; Ok(ConvertResult{ output: job.output.clone() })
    }
}
```

`src/backends/font.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct FontBackend;
impl FontBackend { pub fn new() -> Self { Self } fn formats() -> Vec<&'static str> { vec!["ttf","otf","woff","woff2"] } }
impl Backend for FontBackend {
    fn name(&self) -> &'static str { "font" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "font".into(), available: self.available(), tools: vec!["fontforge".into()], install_hint: "Install FontForge for font conversion".into() } }
    fn available(&self) -> bool { tool_available("fontforge") }
    fn supported_routes(&self) -> Vec<ConversionRoute> { let fmts=Self::formats(); let mut r=Vec::new(); for f in &fmts { for t in &fmts { if f!=t { r.push(ConversionRoute{from:(*f).into(),to:(*t).into(),backend:"font".into()}); } } } r }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?; if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let script = format!("Open('{}'); Generate('{}')", job.input.display(), job.output.display());
        let args = vec!["-lang=ff".into(), "-c".into(), script];
        run_command("fontforge", &args)?; Ok(ConvertResult{ output: job.output.clone() })
    }
}
```

`src/backends/ebook.rs`:
```rust
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use crate::backends::process::{ensure_input, run_command, tool_available};

pub struct EbookBackend;
impl EbookBackend { pub fn new() -> Self { Self } fn formats() -> Vec<&'static str> { vec!["epub","mobi","azw3","fb2","pdf"] } }
impl Backend for EbookBackend {
    fn name(&self) -> &'static str { "ebook" }
    fn info(&self) -> BackendInfo { BackendInfo { name: "ebook".into(), available: self.available(), tools: vec!["ebook-convert".into()], install_hint: "Install Calibre (ebook-convert) for ebook conversion".into() } }
    fn available(&self) -> bool { tool_available("ebook-convert") }
    fn supported_routes(&self) -> Vec<ConversionRoute> { let fmts=Self::formats(); let mut r=Vec::new(); for f in &fmts { for t in &fmts { if f!=t { r.push(ConversionRoute{from:(*f).into(),to:(*t).into(),backend:"ebook".into()}); } } } r }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?; if ctx.is_canceled() { return Err(KonverterError::ConversionFailed("canceled".into())); }
        let args = vec![job.input.display().to_string(), job.output.display().to_string()];
        run_command("ebook-convert", &args)?; Ok(ConvertResult{ output: job.output.clone() })
    }
}
```

- [ ] **Step 5: Update mod.rs**

`src/backends/mod.rs`:
```rust
pub mod archive;
pub mod data;
pub mod ebook;
pub mod ffmpeg;
pub mod font;
pub mod imagemagick;
pub mod libreoffice;
pub mod pandoc;
pub mod process;
pub mod subtitle;
```

- [ ] **Step 6: Build**

Run: `cd /home/deb/Projects/konverter_cli && cargo build`
Expected: PASS.

- [ ] **Step 7: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/backends && git commit -m "feat: add office archive subtitle font and ebook backends"
```

### Task 7: CLI and registry wiring

**Files:**
- Create: `src/cli.rs`
- Create: `src/core/registry_builder.rs`
- Modify: `src/core/mod.rs`
- Modify: `src/main.rs`
- Test: `src/cli.rs`

- [ ] **Step 1: Write failing CLI parse test**

`src/cli.rs`:
```rust
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "konverter", version, about = "Cross-platform TUI/CLI file converter")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Tui { path: Option<PathBuf> },
    Convert { input: PathBuf, #[arg(long)] to: String, #[arg(short, long)] output: Option<PathBuf> },
    ListFormats { #[arg(long)] available: bool },
    Backends,
    Detect { input: PathBuf },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    #[test]
    fn parses_convert() {
        let cli = Cli::parse_from(["konverter", "convert", "in.json", "--to", "yaml"]);
        match cli.command.unwrap() {
            Commands::Convert { input, to, .. } => { assert_eq!(input, PathBuf::from("in.json")); assert_eq!(to, "yaml"); }
            _ => panic!("wrong command"),
        }
    }
}
```

- [ ] **Step 2: Run test**

Run: `cd /home/deb/Projects/konverter_cli && cargo test parses_convert -- --nocapture`
Expected: PASS (this is simple). If not, fix imports.

- [ ] **Step 3: Add registry builder and wire main**

`src/core/registry_builder.rs`:
```rust
use crate::backends::archive::ArchiveBackend;
use crate::backends::data::DataBackend;
use crate::backends::ebook::EbookBackend;
use crate::backends::ffmpeg::FfmpegBackend;
use crate::backends::font::FontBackend;
use crate::backends::imagemagick::ImageMagickBackend;
use crate::backends::libreoffice::LibreOfficeBackend;
use crate::backends::pandoc::PandocBackend;
use crate::backends::subtitle::SubtitleBackend;
use crate::core::registry::Registry;

pub fn build_registry() -> Registry {
    Registry::new(vec![
        Box::new(DataBackend::new()),
        Box::new(FfmpegBackend::new()),
        Box::new(ImageMagickBackend::new()),
        Box::new(LibreOfficeBackend::new()),
        Box::new(PandocBackend::new()),
        Box::new(ArchiveBackend::new()),
        Box::new(SubtitleBackend::new()),
        Box::new(FontBackend::new()),
        Box::new(EbookBackend::new()),
    ])
}
```

Add to `src/core/mod.rs`:
```rust
pub mod backend;
pub mod detect;
pub mod error;
pub mod format;
pub mod job;
pub mod registry;
pub mod registry_builder;
```

Update `src/main.rs`:
```rust
mod backends;
mod cli;
mod core;
mod tui;

use clap::Parser;
use cli::{Cli, Commands};
use core::backend::ConvertContext;
use core::detect::detect_format;
use core::job::ConversionJob;
use core::registry_builder::build_registry;
use std::path::PathBuf;

fn default_output(input: &PathBuf, to: &str) -> PathBuf {
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
    let parent = input.parent().unwrap_or_else(|| std::path::Path::new("."));
    parent.join(format!("{stem}.{to}"))
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let registry = build_registry();
    match cli.command.unwrap_or(Commands::Tui { path: None }) {
        Commands::Tui { path } => {
            let start = path.unwrap_or(std::env::current_dir()?);
            tui::run(start, registry)?;
        }
        Commands::Convert { input, to, output } => {
            let from = detect_format(&input).map(|f| f.id).ok_or_else(|| anyhow::anyhow!("cannot detect input format: {}", input.display()))?;
            let out = output.unwrap_or_else(|| default_output(&input, &to));
            let job = ConversionJob::new(1, input.clone(), out.clone(), from, to);
            let ctx = ConvertContext::default();
            let res = registry.convert(&job, &ctx)?;
            println!("Converted -> {}", res.output.display());
        }
        Commands::ListFormats { available } => {
            let mut routes = registry.routes();
            routes.sort_by(|a,b| (a.from.clone(), a.to.clone(), a.backend.clone()).cmp(&(b.from.clone(), b.to.clone(), b.backend.clone())));
            routes.dedup_by(|a,b| a.from==b.from && a.to==b.to && a.backend==b.backend);
            for r in routes {
                if available {
                    if let Some((_, ok)) = registry.find_route(&r.from, &r.to) { if !ok { continue; } }
                }
                println!("{} -> {} ({})", r.from, r.to, r.backend);
            }
        }
        Commands::Backends => {
            for b in registry.backends_info() {
                let status = if b.available { "available" } else { "missing" };
                println!("{} [{}] tools: {}. {}", b.name, status, b.tools.join(", "), b.install_hint);
            }
        }
        Commands::Detect { input } => {
            match detect_format(&input) {
                Some(f) => println!("{}", f.id),
                None => { eprintln!("unknown format: {}", input.display()); std::process::exit(2); }
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 4: Create tui module stub so it compiles**

Create `src/tui/mod.rs`:
```rust
use crate::core::registry::Registry;
use std::path::PathBuf;

pub fn run(_start: PathBuf, _registry: Registry) -> anyhow::Result<()> {
    println!("TUI not implemented yet");
    Ok(())
}
```

- [ ] **Step 5: Build and test**

Run: `cd /home/deb/Projects/konverter_cli && cargo test -- --nocapture`
Expected: PASS.

- [ ] **Step 6: Manual smoke**

Run: `cd /home/deb/Projects/konverter_cli && cargo run -- backends`
Expected: lists backends with availability.

Run: `cd /home/deb/Projects/konverter_cli && printf '{"a":1}\n' > /tmp/in.json && cargo run -- convert /tmp/in.json --to yaml -o /tmp/out.yaml && cat /tmp/out.yaml`
Expected: YAML output.

- [ ] **Step 7: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/cli.rs src/main.rs src/core src/tui/mod.rs && git commit -m "feat: add cli commands and registry wiring"
```

### Task 8: TUI (file browser, format picker, jobs)

**Files:**
- Create: `src/tui/app.rs`
- Create: `src/tui/file_browser.rs`
- Create: `src/tui/jobs.rs`
- Create: `src/tui/ui.rs`
- Create: `src/tui/events.rs`
- Modify: `src/tui/mod.rs`

- [ ] **Step 1: Create app state**

`src/tui/app.rs`:
```rust
use crate::core::job::JobStatus;
use crate::core::registry::Registry;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane { Browser, Formats, Jobs }

#[derive(Debug, Clone)]
pub struct JobView {
    pub id: u64,
    pub input: PathBuf,
    pub output: PathBuf,
    pub from: String,
    pub to: String,
    pub status: JobStatus,
}

pub struct App {
    pub registry: Registry,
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
    pub should_quit: bool,
}

impl App {
    pub fn new(cwd: PathBuf, registry: Registry) -> Self {
        let mut formats: Vec<String> = registry.routes().iter().map(|r| r.to.clone()).collect();
        formats.sort();
        formats.dedup();
        Self {
            registry,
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
            message: "q quit | Tab pane | Enter open | Space mark | c convert | x cancel".into(),
            should_quit: false,
        }
    }

    pub fn current_entry(&self) -> Option<&PathBuf> { self.entries.get(self.selected) }
    pub fn selected_target_format(&self) -> Option<String> { self.formats.get(self.format_selected).cloned() }
}
```

- [ ] **Step 2: Create file browser**

`src/tui/file_browser.rs`:
```rust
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
```

- [ ] **Step 3: Create jobs helper**

`src/tui/jobs.rs`:
```rust
use crate::core::job::JobStatus;
use crate::tui::app::JobView;

pub fn status_label(status: &JobStatus) -> String {
    match status {
        JobStatus::Queued => "QUEUED".into(),
        JobStatus::Running => "RUNNING".into(),
        JobStatus::Done => "DONE".into(),
        JobStatus::Failed(e) => format!("FAILED: {e}"),
        JobStatus::Canceled => "CANCELED".into(),
    }
}

pub fn push_job(jobs: &mut Vec<JobView>, job: JobView) {
    jobs.push(job);
}
```

- [ ] **Step 4: Create events**

`src/tui/events.rs`:
```rust
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::time::Duration;

pub fn next_key(timeout: Duration) -> std::io::Result<Option<KeyEvent>> {
    if event::poll(timeout)? {
        if let Event::Key(key) = event::read()? { return Ok(Some(key)); }
    }
    Ok(None)
}

pub fn is_quit(key: &KeyEvent) -> bool { matches!(key.code, KeyCode::Char('q')) }
```

- [ ] **Step 5: Create UI**

`src/tui/ui.rs`:
```rust
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use crate::tui::app::{App, Pane};
use crate::tui::file_browser::is_parent;
use crate::tui::jobs::status_label;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default().direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(8), Constraint::Length(3)])
        .split(f.area());
    let top = Layout::default().direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(chunks[0]);

    let items: Vec<ListItem> = app.entries.iter().map(|p| {
        let name = if is_parent(&app.cwd, p) { "..".to_string() } else { p.file_name().and_then(|s| s.to_str()).unwrap_or("?").to_string() };
        let mark = if app.marked.contains(p) { "[*] " } else { "[ ] " };
        let prefix = if p.is_dir() { "/" } else { " " };
        ListItem::new(format!("{mark}{prefix}{name}"))
    }).collect();
    let mut bstate = ListState::default();
    if !app.entries.is_empty() { bstate.select(Some(app.selected)); }
    let browser_title = format!("Files: {}", app.cwd.display());
    let browser = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(browser_title))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(browser, top[0], &mut bstate);

    let fmt_items: Vec<ListItem> = app.formats.iter().map(|fmt| ListItem::new(fmt.clone())).collect();
    let mut fstate = ListState::default();
    if !app.formats.is_empty() { fstate.select(Some(app.format_selected)); }
    let formats = List::new(fmt_items)
        .block(Block::default().borders(Borders::ALL).title("Target format"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(formats, top[1], &mut fstate);

    let job_items: Vec<ListItem> = app.jobs.iter().map(|j| {
        ListItem::new(format!("#{} {} -> {} [{}] {}", j.id, j.input.display(), j.output.display(), j.to, status_label(&j.status)))
    }).collect();
    let mut jstate = ListState::default();
    if !app.jobs.is_empty() { jstate.select(Some(app.job_selected.min(app.jobs.len()-1))); }
    let jobs = List::new(job_items)
        .block(Block::default().borders(Borders::ALL).title("Jobs"))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    f.render_stateful_widget(jobs, chunks[1], &mut jstate);

    let pane = match app.pane { Pane::Browser => "Browser", Pane::Formats => "Formats", Pane::Jobs => "Jobs" };
    let help = Paragraph::new(Line::from(vec![Span::raw(format!("Pane: {pane} | {}", app.message))]))
        .block(Block::default().borders(Borders::ALL).title("Help"))
        .wrap(Wrap { trim: true });
    f.render_widget(help, chunks[2]);
}
```

- [ ] **Step 6: Create real run loop**

`src/tui/mod.rs`:
```rust
mod app;
mod events;
mod file_browser;
mod jobs;
mod ui;

use anyhow::Result;
use app::{App, JobView, Pane};
use crossterm::event::KeyCode;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;
use crate::core::backend::ConvertContext;
use crate::core::detect::detect_format;
use crate::core::job::{ConversionJob, JobStatus};
use crate::core::registry::Registry;

pub fn run(start: PathBuf, registry: Registry) -> Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut app = App::new(start.clone(), registry);
    app.entries = file_browser::read_dir(&start);

    let (tx, rx) = mpsc::channel::<(u64, JobStatus)>();

    let res = loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        while let Ok((id, status)) = rx.try_recv() {
            if let Some(j) = app.jobs.iter_mut().find(|j| j.id == id) { j.status = status; }
        }

        if let Some(key) = events::next_key(Duration::from_millis(100))? {
            match key.code {
                KeyCode::Char('q') => break Ok(()),
                KeyCode::Tab => { app.pane = match app.pane { Pane::Browser => Pane::Formats, Pane::Formats => Pane::Jobs, Pane::Jobs => Pane::Browser }; }
                KeyCode::Down => match app.pane {
                    Pane::Browser => if app.selected + 1 < app.entries.len() { app.selected += 1; },
                    Pane::Formats => if app.format_selected + 1 < app.formats.len() { app.format_selected += 1; },
                    Pane::Jobs => if app.job_selected + 1 < app.jobs.len() { app.job_selected += 1; },
                },
                KeyCode::Up => match app.pane {
                    Pane::Browser => { app.selected = app.selected.saturating_sub(1); },
                    Pane::Formats => { app.format_selected = app.format_selected.saturating_sub(1); },
                    Pane::Jobs => { app.job_selected = app.job_selected.saturating_sub(1); },
                },
                KeyCode::Enter => if app.pane == Pane::Browser {
                    if let Some(entry) = app.current_entry().cloned() {
                        if entry.is_dir() {
                            app.cwd = if file_browser::is_parent(&app.cwd, &entry) { app.cwd.parent().unwrap_or(&app.cwd).to_path_buf() } else { entry };
                            app.entries = file_browser::read_dir(&app.cwd);
                            app.selected = 0;
                        }
                    }
                },
                KeyCode::Backspace => if app.pane == Pane::Browser {
                    if let Some(parent) = app.cwd.parent() { app.cwd = parent.to_path_buf(); app.entries = file_browser::read_dir(&app.cwd); app.selected = 0; }
                },
                KeyCode::Char(' ') => if app.pane == Pane::Browser {
                    if let Some(entry) = app.current_entry().cloned() {
                        if !entry.is_dir() {
                            if let Some(pos) = app.marked.iter().position(|p| p == &entry) { app.marked.remove(pos); } else { app.marked.push(entry); }
                        }
                    }
                },
                KeyCode::Char('c') => {
                    let targets: Vec<PathBuf> = if app.marked.is_empty() { app.current_entry().cloned().into_iter().collect() } else { app.marked.clone() };
                    let to = match app.selected_target_format() { Some(t) => t, None => { app.message = "No target format selected".into(); continue; } };
                    for input in targets {
                        if input.is_dir() { continue; }
                        let from = match detect_format(&input) { Some(f) => f.id, None => { app.message = format!("Cannot detect format: {}", input.display()); continue; } };
                        let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
                        let parent = input.parent().unwrap_or(&app.cwd);
                        let output = parent.join(format!("{stem}.{to}"));
                        let id = app.next_job_id; app.next_job_id += 1;
                        let job = ConversionJob::new(id, input.clone(), output.clone(), from.clone(), to.clone());
                        app.jobs.push(JobView { id, input: input.clone(), output: output.clone(), from, to: to.clone(), status: JobStatus::Running });
                        let tx2 = tx.clone();
                        // Run conversion in a thread using a fresh registry built in main context is not possible here; instead run via std::process in this thread with registry reference? Registry is owned by app.
                        // We use a small scoped approach: call synchronously in background thread by reconstructing registry.
                        // Simpler: enqueue as Running and perform in thread with its own registry.
                        std::thread::spawn(move || {
                            let reg = crate::core::registry_builder::build_registry();
                            let ctx = ConvertContext::default();
                            let status = match reg.convert(&job, &ctx) {
                                Ok(_) => JobStatus::Done,
                                Err(e) => JobStatus::Failed(e.to_string()),
                            };
                            let _ = tx2.send((id, status));
                        });
                    }
                    app.marked.clear();
                    app.message = "Jobs started".into();
                }
                KeyCode::Char('r') => { app.entries = file_browser::read_dir(&app.cwd); app.message = "Refreshed".into(); }
                _ => {}
            }
        }
    };

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    res
}
```

- [ ] **Step 7: Build**

Run: `cd /home/deb/Projects/konverter_cli && cargo build`
Expected: PASS.

- [ ] **Step 8: Manual smoke**

Run: `cd /home/deb/Projects/konverter_cli && cargo run -- tui /tmp`
Expected: TUI opens, shows files, can navigate, `q` quits.

- [ ] **Step 9: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add src/tui && git commit -m "feat: add ratatui file browser and conversion queue"
```

### Task 9: Safety/UX polish, docs, verification

**Files:**
- Modify: `src/cli.rs`
- Modify: `src/main.rs`
- Create: `README.md`

- [ ] **Step 1: Add --force to CLI convert and overwrite check**

In `src/cli.rs` change Convert variant:
```rust
Convert { input: PathBuf, #[arg(long)] to: String, #[arg(short, long)] output: Option<PathBuf>, #[arg(long)] force: bool },
```

In `src/main.rs` handle it:
```rust
Commands::Convert { input, to, output, force } => {
    let from = detect_format(&input).map(|f| f.id).ok_or_else(|| anyhow::anyhow!("cannot detect input format: {}", input.display()))?;
    let out = output.unwrap_or_else(|| default_output(&input, &to));
    if out.exists() && !force {
        anyhow::bail!("output exists: {} (use --force to overwrite)", out.display());
    }
    let job = ConversionJob::new(1, input.clone(), out.clone(), from, to);
    let ctx = ConvertContext::default();
    let res = registry.convert(&job, &ctx)?;
    println!("Converted -> {}", res.output.display());
}
```

- [ ] **Step 2: Add README**

`README.md`:
```md
# konverter

Cross-platform TUI/CLI file converter written in Rust.

## Features
- TUI file browser (nominal) + format picker + job queue
- CLI mode for scripts
- Hybrid format support:
  - Built-in: JSON/YAML/TOML/XML/CSV
  - External tools: FFmpeg (audio/video/subtitles), ImageMagick (images), LibreOffice (office), Pandoc (docs), 7z/tar/zip (archives), Calibre (ebooks), FontForge (fonts)

## Run
```bash
cargo run --            # TUI
cargo run -- tui .
cargo run -- convert input.json --to yaml -o out.yaml
cargo run -- list-formats
cargo run -- backends
cargo run -- detect input.png
```

## Notes
Format coverage depends on installed external tools. The app reports missing backends and install hints.
```

- [ ] **Step 3: Format and lint**

Run:
```bash
cd /home/deb/Projects/konverter_cli && cargo fmt && cargo clippy --all-targets --all-features -D warnings
```
Expected: no warnings/errors.

- [ ] **Step 4: Run tests**

Run: `cd /home/deb/Projects/konverter_cli && cargo test -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Manual smoke**

Run: `cd /home/deb/Projects/konverter_cli && printf '{"ok":true}\n' > /tmp/a.json && cargo run -- convert /tmp/a.json --to toml -o /tmp/a.toml && cat /tmp/a.toml`
Expected: TOML output.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/konverter_cli && git add -A && git commit -m "docs: add readme and cli overwrite safety"
```

## Self-Review

- Spec coverage: architecture/registry/backends covered (Tasks 2-6). TUI browser+queue covered (Task 8). CLI covered (Task 7). Data built-in covered (Task 4). External backends covered (Tasks 5-6). Config mentioned in spec but not fully implemented (acceptable v1; defaults work). Overwrite safety covered (Task 9).
- Placeholder scan: no TBD/TODO. Commands and code blocks included.
- Type consistency: `ConversionJob::new`, `ConvertContext::default()`, `Backend::convert(&self, job, ctx)` used consistently.

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-12-06-konverter-tui.md`. Two execution options:

1. **Subagent-Driven (recommended)** - dispatch a fresh subagent per task, review between tasks.
2. **Inline Execution** - execute tasks in this session with checkpoints.

Which approach?
