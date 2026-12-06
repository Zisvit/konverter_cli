use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "konverter",
    version,
    about = "Cross-platform TUI/CLI file converter"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Open the TUI file browser (default)
    Tui { path: Option<PathBuf> },
    /// Convert a file to another format
    Convert {
        input: PathBuf,
        #[arg(long)]
        to: String,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// List supported conversion routes
    ListFormats {
        #[arg(long)]
        available: bool,
    },
    /// Show backend availability and tool hints
    Backends,
    /// Detect the format of a file
    Detect { input: PathBuf },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_convert() {
        let cli = Cli::parse_from(["konverter", "convert", "in.json", "--to", "yaml"]);
        match cli.command.unwrap() {
            Commands::Convert { input, to, .. } => {
                assert_eq!(input, PathBuf::from("in.json"));
                assert_eq!(to, "yaml");
            }
            _ => panic!("wrong command"),
        }
    }

    #[test]
    fn parses_convert_with_output() {
        let cli = Cli::parse_from([
            "konverter",
            "convert",
            "in.json",
            "--to",
            "yaml",
            "-o",
            "out.yaml",
        ]);
        match cli.command.unwrap() {
            Commands::Convert { input, to, output } => {
                assert_eq!(input, PathBuf::from("in.json"));
                assert_eq!(to, "yaml");
                assert_eq!(output, Some(PathBuf::from("out.yaml")));
            }
            _ => panic!("wrong command"),
        }
    }
}
