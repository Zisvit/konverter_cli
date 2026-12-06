use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct SubtitleBackend;

impl SubtitleBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec!["srt", "vtt", "ass", "ssa"]
    }
}

impl Backend for SubtitleBackend {
    fn name(&self) -> &'static str {
        "subtitle"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "subtitle".into(),
            available: self.available(),
            tools: vec!["ffmpeg".into()],
            install_hint: "Install FFmpeg for subtitle conversion".into(),
        }
    }

    fn available(&self) -> bool {
        tool_available("ffmpeg")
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
                        backend: "subtitle".into(),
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
            "-y".into(),
            "-i".into(),
            job.input.display().to_string(),
            job.output.display().to_string(),
        ];
        run_command("ffmpeg", &args, ctx)?;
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
