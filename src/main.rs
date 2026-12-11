mod backends;
mod cli;
mod core;
mod tui;

use clap::Parser;
use cli::{Cli, Commands};
use core::backend::ConvertContext;
use core::detect::detect_format;
use core::error::KonverterError;
use core::job::ConversionJob;
use core::registry_builder::build_registry;
use std::path::{Path, PathBuf};

fn default_output(input: &Path, to: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    input.with_file_name(format!("{stem}.{to}"))
}

/// Write one line to stdout, returning false when stdout is closed (e.g. piped
/// into `head`) so callers can stop printing instead of panicking on EPIPE.
fn print_line(line: &str) -> bool {
    use std::io::Write;
    writeln!(std::io::stdout().lock(), "{line}").is_ok()
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let registry = build_registry();

    match cli.command.unwrap_or(Commands::Tui { path: None }) {
        Commands::Tui { path } => {
            let start = path.unwrap_or(std::env::current_dir()?);
            tui::run(start, registry)?;
        }
        Commands::Convert {
            input,
            to,
            output,
            force,
        } => {
            let detected = detect_format(&input)
                .ok_or_else(|| KonverterError::UnknownFormat(input.display().to_string()))?;
            let target = to.trim().trim_start_matches('.').to_ascii_lowercase();
            let output = output.unwrap_or_else(|| default_output(&input, &target));
            if output == input {
                anyhow::bail!("refusing to overwrite input file: {}", input.display());
            }
            if output.exists() && !force {
                anyhow::bail!(
                    "output exists: {} (use --force to overwrite)",
                    output.display()
                );
            }
            let output_existed = output.exists();
            let job = ConversionJob::new(1, input, output.clone(), detected.id, target);
            let ctx = ConvertContext::default();
            let result = match registry.convert(&job, &ctx) {
                Ok(result) => result,
                Err(e) => {
                    // Remove a partial output, but never a pre-existing file.
                    if !output_existed {
                        let _ = std::fs::remove_file(&output);
                    }
                    return Err(e.into());
                }
            };
            let _ = print_line(&format!("Converted -> {}", result.output.display()));
        }
        Commands::ListFormats { available } => {
            let mut routes = registry.routes();
            routes.sort_by(|a, b| a.from.cmp(&b.from).then(a.to.cmp(&b.to)));
            routes.dedup_by(|a, b| a.from == b.from && a.to == b.to && a.backend == b.backend);
            for r in routes {
                if available {
                    let backend = registry
                        .backends_info()
                        .into_iter()
                        .find(|b| b.name == r.backend);
                    if !backend.map(|b| b.available).unwrap_or(false) {
                        continue;
                    }
                }
                if !print_line(&format!("{} -> {} ({})", r.from, r.to, r.backend)) {
                    break;
                }
            }
        }
        Commands::Backends => {
            for b in registry.backends_info() {
                let status = if b.available { "available" } else { "missing" };
                if !print_line(&format!(
                    "{}\t[{}]\ttools: {}\t{}",
                    b.name,
                    status,
                    b.tools.join(","),
                    b.install_hint
                )) {
                    break;
                }
            }
        }
        Commands::Detect { input } => match detect_format(&input) {
            Some(fmt) => {
                let _ = print_line(&fmt.id);
            }
            None => {
                use std::io::Write;
                let _ = writeln!(std::io::stderr(), "unknown format: {}", input.display());
                std::process::exit(2);
            }
        },
    }

    Ok(())
}
