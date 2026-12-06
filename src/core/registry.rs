use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversionRoute {
    pub from: String,
    pub to: String,
    pub backend: String,
}

pub struct Registry {
    backends: Vec<Box<dyn Backend>>,
}

impl Registry {
    pub fn new(backends: Vec<Box<dyn Backend>>) -> Self {
        Self { backends }
    }

    pub fn routes(&self) -> Vec<ConversionRoute> {
        self.backends
            .iter()
            .flat_map(|b| b.supported_routes())
            .collect()
    }

    pub fn find_route(&self, from: &str, to: &str) -> Option<(ConversionRoute, bool)> {
        for b in &self.backends {
            for r in b.supported_routes() {
                if r.from == from && r.to == to {
                    return Some((r, b.available()));
                }
            }
        }
        None
    }

    pub fn backends_info(&self) -> Vec<BackendInfo> {
        self.backends.iter().map(|b| b.info()).collect()
    }

    pub fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        let from = job.from.as_str();
        let to = job.to.as_str();
        for b in &self.backends {
            let supports = b
                .supported_routes()
                .iter()
                .any(|r| r.from == from && r.to == to);
            if supports {
                if !b.available() {
                    let info = b.info();
                    return Err(KonverterError::BackendUnavailable {
                        backend: info.name,
                        hint: info.install_hint,
                    });
                }
                return b.convert(job, ctx);
            }
        }
        Err(KonverterError::NoRoute {
            from: from.to_string(),
            to: to.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
    use crate::core::error::Result;
    use crate::core::job::ConversionJob;
    use std::path::PathBuf;

    struct FakeBackend;
    impl Backend for FakeBackend {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn info(&self) -> BackendInfo {
            BackendInfo {
                name: "fake".into(),
                available: true,
                tools: vec![],
                install_hint: "".into(),
            }
        }
        fn available(&self) -> bool {
            true
        }
        fn supported_routes(&self) -> Vec<ConversionRoute> {
            vec![ConversionRoute {
                from: "json".into(),
                to: "yaml".into(),
                backend: "fake".into(),
            }]
        }
        fn convert(&self, _job: &ConversionJob, _ctx: &ConvertContext) -> Result<ConvertResult> {
            Ok(ConvertResult {
                output: PathBuf::from("out.yaml"),
            })
        }
    }

    #[test]
    fn finds_route() {
        let reg = Registry::new(vec![Box::new(FakeBackend)]);
        let (route, available) = reg.find_route("json", "yaml").unwrap();
        assert_eq!(route.backend, "fake");
        assert!(available);
    }
}
