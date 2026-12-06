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
        let mut unavailable: Option<(ConversionRoute, bool)> = None;
        for b in &self.backends {
            for r in b.supported_routes() {
                if r.from == from && r.to == to {
                    let available = b.available();
                    if available {
                        return Some((r, true));
                    }
                    if unavailable.is_none() {
                        unavailable = Some((r, false));
                    }
                }
            }
        }
        unavailable
    }

    pub fn backends_info(&self) -> Vec<BackendInfo> {
        self.backends.iter().map(|b| b.info()).collect()
    }

    pub fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        let from = job.from.as_str();
        let to = job.to.as_str();
        let mut unavailable: Option<BackendInfo> = None;
        for b in &self.backends {
            if let Some(preferred) = &job.backend {
                if b.name() != preferred {
                    continue;
                }
            }
            let supports = b
                .supported_routes()
                .iter()
                .any(|r| r.from == from && r.to == to);
            if !supports {
                continue;
            }
            if b.available() {
                return b.convert(job, ctx);
            }
            if unavailable.is_none() {
                unavailable = Some(b.info());
            }
        }
        if let Some(info) = unavailable {
            return Err(KonverterError::BackendUnavailable {
                backend: info.name,
                hint: info.install_hint,
            });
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

    struct UnavailableBackend;
    impl Backend for UnavailableBackend {
        fn name(&self) -> &'static str {
            "unavailable"
        }
        fn info(&self) -> BackendInfo {
            BackendInfo {
                name: "unavailable".into(),
                available: false,
                tools: vec!["tool".into()],
                install_hint: "install tool".into(),
            }
        }
        fn available(&self) -> bool {
            false
        }
        fn supported_routes(&self) -> Vec<ConversionRoute> {
            vec![ConversionRoute {
                from: "json".into(),
                to: "yaml".into(),
                backend: "unavailable".into(),
            }]
        }
        fn convert(&self, _job: &ConversionJob, _ctx: &ConvertContext) -> Result<ConvertResult> {
            Err(crate::core::error::KonverterError::ConversionFailed(
                "should not run".into(),
            ))
        }
    }

    #[test]
    fn convert_returns_no_route() {
        let reg = Registry::new(vec![Box::new(FakeBackend)]);
        let job = ConversionJob::new(
            1,
            PathBuf::from("in.json"),
            PathBuf::from("out.mp3"),
            "json".into(),
            "mp3".into(),
        );
        let err = reg.convert(&job, &ConvertContext::default()).unwrap_err();
        match err {
            crate::core::error::KonverterError::NoRoute { from, to } => {
                assert_eq!(from, "json");
                assert_eq!(to, "mp3");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn convert_returns_unavailable_with_hint() {
        let reg = Registry::new(vec![Box::new(UnavailableBackend)]);
        let job = ConversionJob::new(
            1,
            PathBuf::from("in.json"),
            PathBuf::from("out.yaml"),
            "json".into(),
            "yaml".into(),
        );
        let err = reg.convert(&job, &ConvertContext::default()).unwrap_err();
        match err {
            crate::core::error::KonverterError::BackendUnavailable { backend, hint } => {
                assert_eq!(backend, "unavailable");
                assert!(hint.contains("install"));
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn prefers_available_backend_over_unavailable() {
        let reg = Registry::new(vec![Box::new(UnavailableBackend), Box::new(FakeBackend)]);
        let (route, available) = reg.find_route("json", "yaml").unwrap();
        assert_eq!(route.backend, "fake");
        assert!(available);
        let job = ConversionJob::new(
            1,
            PathBuf::from("in.json"),
            PathBuf::from("out.yaml"),
            "json".into(),
            "yaml".into(),
        );
        let out = reg.convert(&job, &ConvertContext::default()).unwrap();
        assert_eq!(out.output, PathBuf::from("out.yaml"));
    }
}
