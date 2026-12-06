use thiserror::Error;

#[derive(Debug, Error)]
pub enum KonverterError {
    #[error("input not found: {0}")]
    InputNotFound(String),
    #[error("unknown format: {0}")]
    UnknownFormat(String),
    #[error("no conversion route from {from} to {to}")]
    NoRoute { from: String, to: String },
    #[error("backend '{backend}' is not available: {hint}")]
    BackendUnavailable { backend: String, hint: String },
    #[error("conversion failed: {0}")]
    ConversionFailed(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KonverterError>;
