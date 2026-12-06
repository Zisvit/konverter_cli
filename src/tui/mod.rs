use crate::core::registry::Registry;
use std::path::PathBuf;

pub fn run(_start: PathBuf, _registry: Registry) -> anyhow::Result<()> {
    println!("TUI not implemented yet");
    Ok(())
}
