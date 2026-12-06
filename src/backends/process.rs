use crate::core::backend::ConvertContext;
use crate::core::error::{KonverterError, Result};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub fn tool_available(name: &str) -> bool {
    which::which(name).is_ok()
}

fn spawn_reader<R: Read + Send + 'static>(mut reader: R) -> Arc<Mutex<String>> {
    let buf = Arc::new(Mutex::new(String::new()));
    let buf_clone = Arc::clone(&buf);
    thread::spawn(move || {
        let mut s = String::new();
        let _ = reader.read_to_string(&mut s);
        if let Ok(mut guard) = buf_clone.lock() {
            guard.push_str(&s);
        }
    });
    buf
}

fn wait_child(mut child: std::process::Child, program: &str, ctx: &ConvertContext) -> Result<()> {
    let stdout_buf = child.stdout.take().map(spawn_reader);
    let stderr_buf = child.stderr.take().map(spawn_reader);

    loop {
        if ctx.is_canceled() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(KonverterError::ConversionFailed("canceled".into()));
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                // Ensure process is reaped; try_wait already reaped on Unix but wait is safe.
                let _ = child.wait();
                let out_buf = stdout_buf
                    .as_ref()
                    .and_then(|b| b.lock().ok().map(|s| s.clone()))
                    .unwrap_or_default();
                let err_buf = stderr_buf
                    .as_ref()
                    .and_then(|b| b.lock().ok().map(|s| s.clone()))
                    .unwrap_or_default();
                if status.success() {
                    return Ok(());
                }
                let err_trim = err_buf.trim();
                let out_trim = out_buf.trim();
                let msg = if !err_trim.is_empty() {
                    err_trim.to_string()
                } else if !out_trim.is_empty() {
                    out_trim.to_string()
                } else {
                    format!("{program} exited with {status}")
                };
                return Err(KonverterError::ConversionFailed(msg));
            }
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(KonverterError::ConversionFailed(format!(
                    "failed waiting for {program}: {e}"
                )));
            }
        }
    }
}

pub fn run_command(program: &str, args: &[String], ctx: &ConvertContext) -> Result<()> {
    let child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| KonverterError::ConversionFailed(format!("failed to start {program}: {e}")))?;
    wait_child(child, program, ctx)
}

pub fn run_command_in_dir(
    program: &str,
    args: &[String],
    dir: &Path,
    ctx: &ConvertContext,
) -> Result<()> {
    let child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| KonverterError::ConversionFailed(format!("failed to start {program}: {e}")))?;
    wait_child(child, program, ctx)
}

pub fn ensure_input(input: &Path) -> Result<()> {
    if !input.exists() {
        return Err(KonverterError::InputNotFound(input.display().to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::ConvertContext;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    #[test]
    fn ensure_input_missing_returns_error() {
        let err = ensure_input(&PathBuf::from("/no/such/konverter_test_input")).unwrap_err();
        match err {
            KonverterError::InputNotFound(_) => {}
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn run_command_canceled_returns_error() {
        let ctx = ConvertContext {
            cancel: Arc::new(AtomicBool::new(true)),
        };
        // Canceled before spawn/first loop check; should return an error.
        let res = run_command("sh", &["-c".into(), "sleep 1".into()], &ctx);
        assert!(res.is_err());
        let msg = res.unwrap_err().to_string();
        assert!(msg.contains("canceled"));
    }
}
