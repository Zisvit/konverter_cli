use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct FontBackend;

impl FontBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec!["ttf", "otf", "woff", "woff2"]
    }
}

impl Backend for FontBackend {
    fn name(&self) -> &'static str {
        "font"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "font".into(),
            available: self.available(),
            tools: vec!["fontforge".into()],
            install_hint: "Install FontForge for font conversion".into(),
        }
    }

    fn available(&self) -> bool {
        tool_available("fontforge")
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
                        backend: "font".into(),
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
        let input = job.input.display().to_string();
        let output = job.output.display().to_string();
        for p in [&input, &output] {
            if p.contains('\'') || p.contains('\\') || p.contains('\0') {
                return Err(KonverterError::ConversionFailed(
                    "font paths containing ', \\, or NUL are not supported".into(),
                ));
            }
        }
        let script = format!("Open('{input}'); Generate('{output}')");
        let args = vec!["-lang=ff".into(), "-c".into(), script];
        run_command("fontforge", &args, ctx)?;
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
