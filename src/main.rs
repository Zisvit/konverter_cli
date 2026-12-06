mod backends;
mod cli;
mod core;
mod tui;

use clap::Parser;
use cli::{Cli, Commands};
use core::backend::ConvertContext;
use core::detect::detect_format;
use core::job::ConversionJob;
use core::registry_builder::build_registry;
use std::path::{Path, PathBuf};

fn default_output(input: &Path, to: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}.{to}"))
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let registry = build_registry();
    match cli.command.unwrap_or(Commands::Tui { path: None }) {
        Commands::Tui { path } => {
            let start = path.unwrap_or(std::env::current_dir()?);
            tui::run(start, registry)?;
        }
        Commands::Convert { input, to, output } => {
            let from = detect_format(&input).map(|f| f.id).ok_or_else(|| {
                anyhow::anyhow!("cannot detect input format: {}", input.display())
            })?;
            let to = to.trim().trim_start_matches('.').to_ascii_lowercase();
            let out = output.unwrap_or_else(|| default_output(&input, &to));
            let job = ConversionJob::new(1, input.clone(), out.clone(), from, to);
            let ctx = ConvertContext::default();
            let res = registry.convert(&job, &ctx)?;
            println!("Converted -> {}", res.output.display());
        }
        Commands::ListFormats { available } => {
            let mut routes = registry.routes();
            routes.sort_by(|a, b| {
                (a.from.clone(), a.to.clone(), a.backend.clone()).cmp(&(
                    b.from.clone(),
                    b.to.clone(),
                    b.backend.clone(),
                ))
            });
            routes.dedup_by(|a, b| a.from == b.from && a.to == b.to && a.backend == b.backend);
            let backend_info = registry.backends_info();
            for r in routes {
                if available {
                    let backend_available = backend_info
                        .iter()
                        .any(|b| b.name == r.backend && b.available);
                    if !backend_available {
                        continue;
                    }
                }
                println!("{} -> {} ({})", r.from, r.to, r.backend);
            }
        }
        Commands::Backends => {
            for b in registry.backends_info() {
                let status = if b.available { "available" } else { "missing" };
                println!(
                    "{} [{}] tools: {}. {}",
                    b.name,
                    status,
                    b.tools.join(", "),
                    b.install_hint
                );
            }
        }
        Commands::Detect { input } => match detect_format(&input) {
            Some(f) => println!("{}", f.id),
            None => {
                eprintln!("unknown format: {}", input.display());
                std::process::exit(2);
            }
        },
    }
    Ok(())
}
