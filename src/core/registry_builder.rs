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
