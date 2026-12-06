use crate::core::error::Result;
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct BackendInfo {
    pub name: String,
    pub available: bool,
    pub tools: Vec<String>,
    pub install_hint: String,
}

#[derive(Debug, Clone)]
pub struct ConvertResult {
    pub output: PathBuf,
}

#[derive(Clone, Default)]
pub struct ConvertContext {
    pub cancel: Arc<AtomicBool>,
}

impl ConvertContext {
    pub fn is_canceled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

pub trait Backend: Send + Sync {
    fn name(&self) -> &'static str;
    fn info(&self) -> BackendInfo;
    fn available(&self) -> bool;
    fn supported_routes(&self) -> Vec<ConversionRoute>;
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult>;
}
