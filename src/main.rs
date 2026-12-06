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
            let job = ConversionJob::new(1, input, output.clone(), detected.id, target);
            let ctx = ConvertContext::default();
            let result = registry.convert(&job, &ctx)?;
            println!("Converted -> {}", result.output.display());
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
                println!("{} -> {} ({})", r.from, r.to, r.backend);
            }
        }
        Commands::Backends => {
            for b in registry.backends_info() {
                let status = if b.available { "available" } else { "missing" };
                println!(
                    "{}\t[{}]\ttools: {}\t{}",
                    b.name,
                    status,
                    b.tools.join(","),
                    b.install_hint
                );
            }
        }
        Commands::Detect { input } => match detect_format(&input) {
            Some(fmt) => println!("{}", fmt.id),
            None => {
                eprintln!("unknown format: {}", input.display());
                std::process::exit(2);
            }
        },
    }

    Ok(())
}
