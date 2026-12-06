use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "konverter",
    version,
    about = "Cross-platform TUI file converter"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Run interactive TUI
    Tui {
        /// Start directory
        path: Option<PathBuf>,
    },
    /// Convert a file
    Convert {
        /// Input file
        input: PathBuf,
        /// Target format, e.g. png, mp3, pdf
        #[arg(long)]
        to: String,
        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Overwrite output if it exists
        #[arg(long)]
        force: bool,
    },
    /// List supported formats/routes
    ListFormats {
        /// Show only routes whose backend is available
        #[arg(long)]
        available: bool,
    },
    /// Show backend availability
    Backends,
    /// Detect input format
    Detect { input: PathBuf },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_convert() {
        let cli = Cli::try_parse_from(["konverter", "convert", "in.png", "--to", "jpg"]).unwrap();
        match cli.command.unwrap() {
            Commands::Convert {
                input,
                to,
                output,
                force,
            } => {
                assert_eq!(input, PathBuf::from("in.png"));
                assert_eq!(to, "jpg");
                assert!(output.is_none());
                assert!(!force);
            }
            _ => panic!("wrong command"),
        }
    }

    #[test]
    fn parses_convert_with_output() {
        let cli = Cli::try_parse_from([
            "konverter",
            "convert",
            "in.png",
            "--to",
            "jpg",
            "-o",
            "out.jpg",
            "--force",
        ])
        .unwrap();
        match cli.command.unwrap() {
            Commands::Convert {
                input,
                to,
                output,
                force,
            } => {
                assert_eq!(input, PathBuf::from("in.png"));
                assert_eq!(to, "jpg");
                assert_eq!(output, Some(PathBuf::from("out.jpg")));
                assert!(force);
            }
            _ => panic!("wrong command"),
        }
    }
}
