use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct EbookBackend;

impl EbookBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec!["epub", "mobi", "azw3", "fb2", "pdf", "txt", "html"]
    }
}

impl Backend for EbookBackend {
    fn name(&self) -> &'static str {
        "ebook"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "ebook".into(),
            available: self.available(),
            tools: vec!["ebook-convert".into()],
            install_hint: "Install Calibre (ebook-convert) for ebook conversion".into(),
        }
    }

    fn available(&self) -> bool {
        tool_available("ebook-convert")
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
                        backend: "ebook".into(),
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
        let args = vec![
            job.input.display().to_string(),
            job.output.display().to_string(),
        ];
        run_command("ebook-convert", &args, ctx)?;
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
