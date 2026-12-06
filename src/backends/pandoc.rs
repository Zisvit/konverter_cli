use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct PandocBackend;

impl PandocBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec![
            "md", "markdown", "html", "txt", "docx", "odt", "rtf", "epub", "pdf",
        ]
    }
}

impl Backend for PandocBackend {
    fn name(&self) -> &'static str {
        "pandoc"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "pandoc".into(),
            available: self.available(),
            tools: vec!["pandoc".into()],
            install_hint: "Install Pandoc and ensure `pandoc` is in PATH".into(),
        }
    }

    fn available(&self) -> bool {
        tool_available("pandoc")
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
                        backend: "pandoc".into(),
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
            "-o".into(),
            job.output.display().to_string(),
        ];
        run_command("pandoc", &args, ctx)?;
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
