use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct ImageMagickBackend;

impl ImageMagickBackend {
    pub fn new() -> Self {
        Self
    }
    fn formats() -> Vec<&'static str> {
        vec![
            "png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "tif", "ico", "svg", "pdf", "avif",
            "heic", "ppm",
        ]
    }
    fn program() -> Option<&'static str> {
        if tool_available("magick") {
            return Some("magick");
        }
        #[cfg(not(windows))]
        {
            if tool_available("convert") {
                return Some("convert");
            }
        }
        None
    }
}

impl Backend for ImageMagickBackend {
    fn name(&self) -> &'static str {
        "imagemagick"
    }
    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "imagemagick".into(),
            available: self.available(),
            tools: vec!["magick".into(), "convert".into()],
            install_hint: "Install ImageMagick and ensure `magick` or `convert` is in PATH".into(),
        }
    }
    fn available(&self) -> bool {
        Self::program().is_some()
    }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts {
            for to in &fmts {
                if from != to {
                    routes.push(ConversionRoute {
                        from: (*from).into(),
                        to: (*to).into(),
                        backend: "imagemagick".into(),
                    });
                }
            }
        }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        ensure_input(&job.input)?;
        if ctx.is_canceled() {
            return Err(KonverterError::ConversionFailed("canceled".into()));
        }
        let program = Self::program().ok_or_else(|| KonverterError::BackendUnavailable {
            backend: "imagemagick".into(),
            hint:
                "Install ImageMagick and ensure `magick` (or `convert` on non-Windows) is in PATH"
                    .into(),
        })?;
        let args = vec![
            job.input.display().to_string(),
            job.output.display().to_string(),
        ];
        run_command(program, &args, ctx)?;
        if !job.output.exists() {
            return Err(KonverterError::ConversionFailed(format!(
                "expected output not found: {}",
                job.output.display()
            )));
        }
        Ok(ConvertResult {
            output: job.output.clone(),
        })
    }
}
