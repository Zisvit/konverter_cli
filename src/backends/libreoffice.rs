use crate::backends::process::{ensure_input, run_command, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;

pub struct LibreOfficeBackend;

impl LibreOfficeBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec![
            "docx", "odt", "rtf", "txt", "html", "pdf", "xlsx", "ods", "csv", "pptx", "odp",
        ]
    }

    fn program() -> &'static str {
        if tool_available("soffice") {
            "soffice"
        } else {
            "libreoffice"
        }
    }
}

impl Backend for LibreOfficeBackend {
    fn name(&self) -> &'static str {
        "libreoffice"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "libreoffice".into(),
            available: self.available(),
            tools: vec!["soffice".into(), "libreoffice".into()],
            install_hint: "Install LibreOffice and ensure `soffice` is in PATH".into(),
        }
    }

    fn available(&self) -> bool {
        tool_available("soffice") || tool_available("libreoffice")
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
                        backend: "libreoffice".into(),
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
        let out_dir = job
            .output
            .parent()
            .ok_or_else(|| KonverterError::ConversionFailed("output has no parent dir".into()))?;
        fs::create_dir_all(out_dir)?;
        let args = vec![
            "--headless".into(),
            "--convert-to".into(),
            job.to.clone(),
            "--outdir".into(),
            out_dir.display().to_string(),
            job.input.display().to_string(),
        ];
        run_command(Self::program(), &args, ctx)?;
        // soffice names output by input stem + target ext in outdir
        let stem = job
            .input
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| KonverterError::ConversionFailed("invalid input name".into()))?;
        let produced = out_dir.join(format!("{stem}.{}", job.to));
        if produced != job.output && produced.exists() {
            if job.output.exists() {
                fs::remove_file(&job.output)?;
            }
            if let Err(_e) = fs::rename(&produced, &job.output) {
                fs::copy(&produced, &job.output)?;
                let _ = fs::remove_file(&produced);
            }
        }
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
