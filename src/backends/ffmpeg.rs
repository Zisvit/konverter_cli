use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;

pub struct FfmpegBackend;

impl FfmpegBackend {
    pub fn new() -> Self {
        Self
    }
    fn formats() -> Vec<&'static str> {
        vec![
            "mp3", "wav", "flac", "ogg", "aac", "m4a", "opus", "mp4", "mkv", "webm", "avi", "mov",
            "gif", "srt", "vtt", "ass",
        ]
    }
}

impl Backend for FfmpegBackend {
    fn name(&self) -> &'static str {
        "ffmpeg"
    }
    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "ffmpeg".into(),
            available: self.available(),
            tools: vec!["ffmpeg".into()],
            install_hint: "Install FFmpeg and ensure `ffmpeg` is in PATH".into(),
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
                        backend: "ffmpeg".into(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::Backend;

    #[test]
    fn supports_mp4_to_mp3() {
        let b = FfmpegBackend::new();
        assert!(b
            .supported_routes()
            .iter()
            .any(|r| r.from == "mp4" && r.to == "mp3"));
    }
}
