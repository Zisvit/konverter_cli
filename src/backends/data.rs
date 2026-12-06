use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;

pub struct DataBackend;

impl DataBackend {
    pub fn new() -> Self {
        Self
    }

    fn formats() -> Vec<&'static str> {
        vec!["json", "yaml", "toml", "xml", "csv"]
    }

    fn read_value(&self, path: &std::path::Path, from: &str) -> Result<serde_json::Value> {
        let content = fs::read_to_string(path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                KonverterError::InputNotFound(path.display().to_string())
            } else {
                KonverterError::Io(e)
            }
        })?;
        match from {
            "json" => serde_json::from_str(&content)
                .map_err(|e| KonverterError::ConversionFailed(e.to_string())),
            "yaml" => serde_yaml::from_str(&content)
                .map_err(|e| KonverterError::ConversionFailed(e.to_string())),
            "toml" => {
                let v: toml::Value = toml::from_str(&content)
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                serde_json::to_value(v).map_err(|e| KonverterError::ConversionFailed(e.to_string()))
            }
            "xml" => {
                let v: serde_json::Value = quick_xml::de::from_str(&content)
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                Ok(Self::unwrap_xml_root(v))
            }
            "csv" => {
                let mut rdr = csv::Reader::from_reader(content.as_bytes());
                let mut rows = Vec::new();
                let headers = rdr
                    .headers()
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
                    .clone();
                for rec in rdr.records() {
                    let rec = rec.map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                    let mut obj = serde_json::Map::new();
                    for (h, v) in headers.iter().zip(rec.iter()) {
                        obj.insert(h.to_string(), serde_json::Value::String(v.to_string()));
                    }
                    rows.push(serde_json::Value::Object(obj));
                }
                Ok(serde_json::Value::Array(rows))
            }
            _ => Err(KonverterError::UnknownFormat(from.to_string())),
        }
    }

    fn unwrap_xml_root(v: serde_json::Value) -> serde_json::Value {
        if let serde_json::Value::Object(map) = &v {
            if map.len() == 1 {
                if let Some(inner) = map.get("root") {
                    return inner.clone();
                }
            }
        }
        v
    }

    fn write_value(
        &self,
        path: &std::path::Path,
        to: &str,
        value: &serde_json::Value,
    ) -> Result<()> {
        let out = match to {
            "json" => {
                serde_json::to_string_pretty(value)
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
                    + "\n"
            }
            "yaml" => serde_yaml::to_string(value)
                .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?,
            "toml" => {
                let toml_value: toml::Value =
                    serde_json::from_value(value.clone()).map_err(|e| {
                        KonverterError::ConversionFailed(format!(
                            "toml requires object-like data: {e}"
                        ))
                    })?;
                toml::to_string_pretty(&toml_value)
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
            }
            "xml" => quick_xml::se::to_string_with_root("root", value)
                .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?,
            "csv" => {
                let arr = value.as_array().ok_or_else(|| {
                    KonverterError::ConversionFailed(
                        "csv output requires an array of objects".into(),
                    )
                })?;
                let mut wtr = csv::Writer::from_writer(vec![]);
                let mut headers: Vec<String> = Vec::new();
                if let Some(first) = arr.first().and_then(|v| v.as_object()) {
                    headers = first.keys().cloned().collect();
                    wtr.write_record(&headers)
                        .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                }
                for row in arr {
                    let obj = row.as_object().ok_or_else(|| {
                        KonverterError::ConversionFailed("csv rows must be objects".into())
                    })?;
                    let rec: Vec<String> = headers
                        .iter()
                        .map(|h| match obj.get(h) {
                            Some(serde_json::Value::String(s)) => s.clone(),
                            Some(v) => v.to_string(),
                            None => String::new(),
                        })
                        .collect();
                    wtr.write_record(&rec)
                        .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                }
                let bytes = wtr
                    .into_inner()
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?;
                String::from_utf8(bytes)
                    .map_err(|e| KonverterError::ConversionFailed(e.to_string()))?
            }
            _ => return Err(KonverterError::UnknownFormat(to.to_string())),
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, out)?;
        Ok(())
    }
}

impl Backend for DataBackend {
    fn name(&self) -> &'static str {
        "data"
    }
    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "data".into(),
            available: true,
            tools: vec!["built-in".into()],
            install_hint: "Built-in (no external tool needed)".into(),
        }
    }
    fn available(&self) -> bool {
        true
    }
    fn supported_routes(&self) -> Vec<ConversionRoute> {
        let fmts = Self::formats();
        let mut routes = Vec::new();
        for from in &fmts {
            for to in &fmts {
                if from != to {
                    routes.push(ConversionRoute {
                        from: (*from).into(),
                        to: (*to).into(),
                        backend: "data".into(),
                    });
                }
            }
        }
        routes
    }
    fn convert(&self, job: &ConversionJob, ctx: &ConvertContext) -> Result<ConvertResult> {
        if ctx.is_canceled() {
            return Err(KonverterError::ConversionFailed("canceled".into()));
        }
        let value = self.read_value(&job.input, &job.from)?;
        self.write_value(&job.output, &job.to, &value)?;
        Ok(ConvertResult {
            output: job.output.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn json_to_yaml() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.yaml");
        fs::write(&input, "{\"name\":\"ok\",\"n\":1}").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "json".into(),
            to: "yaml".into(),
            backend: None,
        };
        let ctx = ConvertContext::default();
        DataBackend::new().convert(&job, &ctx).unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("name: ok"));
    }

    #[test]
    fn yaml_to_json() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.yaml");
        let output = dir.path().join("out.json");
        fs::write(&input, "name: ok\nn: 1\n").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "yaml".into(),
            to: "json".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("\"name\": \"ok\""));
    }

    #[test]
    fn csv_to_json() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.csv");
        let output = dir.path().join("out.json");
        fs::write(&input, "name,age\nAlice,30\n").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "csv".into(),
            to: "json".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("Alice"));
    }

    #[test]
    fn json_to_xml_works() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.xml");
        fs::write(&input, r#"{"name":"ok","n":1}"#).unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "json".into(),
            to: "xml".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("<root>"));
        assert!(out.contains("ok"));
    }

    #[test]
    fn xml_to_json_works() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.xml");
        let output = dir.path().join("out.json");
        fs::write(&input, "<root><name>ok</name><n>1</n></root>").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "xml".into(),
            to: "json".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert!(out.contains("ok"));
    }

    #[test]
    fn json_xml_json_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let xml = dir.path().join("mid.xml");
        let output = dir.path().join("out.json");
        fs::write(&input, r#"{"name":"ok","n":1}"#).unwrap();
        let ctx = ConvertContext::default();
        let be = DataBackend::new();
        be.convert(
            &ConversionJob {
                id: 1,
                input,
                output: xml.clone(),
                from: "json".into(),
                to: "xml".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        let xml_text = fs::read_to_string(&xml).unwrap();
        assert!(xml_text.contains("<root"));
        be.convert(
            &ConversionJob {
                id: 2,
                input: xml,
                output: output.clone(),
                from: "xml".into(),
                to: "json".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        let out = fs::read_to_string(output).unwrap();
        // quick-xml serde may represent leaf values as {"$text": ...};
        // the important property is the data survives the round trip.
        assert!(out.contains("ok"));
        assert!(out.contains("name"));
    }

    #[test]
    fn missing_input_returns_input_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("nope.json");
        let output = dir.path().join("out.yaml");
        let job = ConversionJob {
            id: 1,
            input,
            output,
            from: "json".into(),
            to: "yaml".into(),
            backend: None,
        };
        let err = DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap_err();
        match err {
            KonverterError::InputNotFound(_) => {}
            other => panic!("expected InputNotFound, got {other:?}"),
        }
    }

    #[test]
    fn unknown_format_returns_error() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.bin");
        let output = dir.path().join("out.json");
        fs::write(&input, "hello").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output,
            from: "bogus".into(),
            to: "json".into(),
            backend: None,
        };
        let err = DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap_err();
        match err {
            KonverterError::UnknownFormat(f) => assert_eq!(f, "bogus"),
            other => panic!("expected UnknownFormat, got {other:?}"),
        }
    }

    #[test]
    fn cancellation_returns_canceled_error() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.yaml");
        fs::write(&input, "{}").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output,
            from: "json".into(),
            to: "yaml".into(),
            backend: None,
        };
        let ctx = ConvertContext::default();
        ctx.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        let err = DataBackend::new().convert(&job, &ctx).unwrap_err();
        match err {
            KonverterError::ConversionFailed(msg) => assert_eq!(msg, "canceled"),
            other => panic!("expected canceled ConversionFailed, got {other:?}"),
        }
    }
}
