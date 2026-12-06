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
    #[allow(dead_code)]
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

#[cfg(test)]
mod tests {
    use super::Category;

    #[test]
    fn category_labels_work() {
        assert_eq!(Category::Image.label(), "Image");
        assert_eq!(Category::Model3D.label(), "3D");
    }
}
