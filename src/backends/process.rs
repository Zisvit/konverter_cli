use crate::core::error::{KonverterError, Result};
use std::path::Path;
use std::process::Command;

pub fn tool_available(name: &str) -> bool {
    which::which(name).is_ok()
}

pub fn run_command(program: &str, args: &[String]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| KonverterError::ConversionFailed(format!("failed to start {program}: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(KonverterError::ConversionFailed(format!(
            "{program} exited with {status}"
        )))
    }
}

pub fn ensure_input(input: &Path) -> Result<()> {
    if !input.exists() {
        return Err(KonverterError::InputNotFound(input.display().to_string()));
    }
    Ok(())
}
