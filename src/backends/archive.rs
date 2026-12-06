use crate::backends::process::{ensure_input, run_command, run_command_in_dir, tool_available};
use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ArchiveBackend;

impl ArchiveBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec!["zip", "7z", "tar", "gz", "tgz", "bz2", "xz", "zst"]
    }

    fn has_7z() -> bool {
        tool_available("7z") || tool_available("7za") || tool_available("7zz")
    }

    fn seven_zip() -> &'static str {
        if tool_available("7z") {
            "7z"
        } else if tool_available("7zz") {
            "7zz"
        } else {
            "7za"
        }
    }

    fn abs_path(path: &Path) -> PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path)
        }
    }

    fn make_temp_dir(job_id: u64) -> Result<PathBuf> {
        let base = std::env::temp_dir();
        for i in 0..1000u32 {
            let p = base.join(format!("konverter-{}-{}-{}", job_id, std::process::id(), i));
            match fs::create_dir(&p) {
                Ok(_) => return Ok(p),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(KonverterError::Io(e)),
            }
        }
        Err(KonverterError::ConversionFailed(
            "failed to create temp dir".into(),
        ))
    }
}

impl Backend for ArchiveBackend {
    fn name(&self) -> &'static str {
        "archive"
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "archive".into(),
            available: self.available(),
            tools: vec!["7z".into(), "tar".into(), "zip".into()],
            install_hint: "Install 7-Zip (`7z`) or tar/zip for archive conversions".into(),
        }
    }

    fn available(&self) -> bool {
        // need an extraction tool; zip alone cannot extract.
        Self::has_7z() || tool_available("tar")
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
                        backend: "archive".into(),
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

        let tmp = Self::make_temp_dir(job.id)?;

        // extract
        let extract_result: Result<()> = if Self::has_7z() {
            let args = vec![
                "x".into(),
                job.input.display().to_string(),
                format!("-o{}", tmp.display()),
                "-y".into(),
            ];
            run_command(Self::seven_zip(), &args, ctx)
        } else if tool_available("tar") {
            // tar fallback cannot reliably extract .7z
            if job.from == "7z" {
                Err(KonverterError::BackendUnavailable {
                    backend: "archive".into(),
                    hint: "Install 7-Zip (`7z`) to extract .7z archives".into(),
                })
            } else {
                let args = vec![
                    "-xf".into(),
                    job.input.display().to_string(),
                    "-C".into(),
                    tmp.display().to_string(),
                ];
                run_command("tar", &args, ctx)
            }
        } else {
            Err(KonverterError::BackendUnavailable {
                backend: "archive".into(),
                hint: "Install 7-Zip (`7z`) or tar for archive extraction".into(),
            })
        };

        if let Err(e) = extract_result {
            let _ = fs::remove_dir_all(&tmp);
            return Err(e);
        }

        if ctx.is_canceled() {
            let _ = fs::remove_dir_all(&tmp);
            return Err(KonverterError::ConversionFailed("canceled".into()));
        }

        // repack
        if job.output.exists() {
            if let Err(e) = fs::remove_file(&job.output) {
                let _ = fs::remove_dir_all(&tmp);
                return Err(KonverterError::Io(e));
            }
        }

        let output_abs = Self::abs_path(&job.output);
        let output_str = output_abs.display().to_string();

        let repack_result: Result<()> = if job.to == "zip" && tool_available("zip") {
            let args = vec!["-r".into(), output_str, ".".into()];
            run_command_in_dir("zip", &args, &tmp, ctx)
        } else if matches!(job.to.as_str(), "tar" | "tgz" | "gz" | "bz2" | "xz" | "zst") {
            if !tool_available("tar") {
                Err(KonverterError::BackendUnavailable {
                    backend: "archive".into(),
                    hint: "Install tar for tar/gz/bz2/xz/zst archive creation".into(),
                })
            } else {
                let mut args: Vec<String> = Vec::new();
                match job.to.as_str() {
                    "gz" | "tgz" => args.push("-czf".into()),
                    "bz2" => args.push("-cjf".into()),
                    "xz" => args.push("-cJf".into()),
                    "zst" => {
                        args.push("--zstd".into());
                        args.push("-cf".into());
                    }
                    _ => args.push("-cf".into()),
                }
                args.push(output_str);
                args.push("-C".into());
                args.push(tmp.display().to_string());
                args.push(".".into());
                run_command("tar", &args, ctx)
            }
        } else if Self::has_7z() {
            let args = vec!["a".into(), output_str, ".".into()];
            run_command_in_dir(Self::seven_zip(), &args, &tmp, ctx)
        } else {
            Err(KonverterError::BackendUnavailable {
                backend: "archive".into(),
                hint: "Install 7-Zip (`7z`) or tar/zip for this archive format".into(),
            })
        };

        if let Err(e) = repack_result {
            let _ = fs::remove_dir_all(&tmp);
            return Err(e);
        }

        let _ = fs::remove_dir_all(&tmp);

        if !job.output.exists() && !output_abs.exists() {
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
