use crate::core::backend::{Backend, BackendInfo, ConvertContext, ConvertResult};
use crate::core::error::{KonverterError, Result};
use crate::core::job::ConversionJob;
use crate::core::registry::ConversionRoute;
use std::fs;

pub struct DataBackend;

struct XmlFrame {
    name: String,
    map: serde_json::Map<String, serde_json::Value>,
    text: String,
}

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
                Ok(Self::toml_to_json(v))
            }
            "xml" => Self::parse_xml(&content),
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
                        obj.insert(h.to_string(), Self::parse_csv_cell(v));
                    }
                    rows.push(serde_json::Value::Object(obj));
                }
                Ok(serde_json::Value::Array(rows))
            }
            _ => Err(KonverterError::UnknownFormat(from.to_string())),
        }
    }

    /// Parse XML into JSON directly: repeated child tags become arrays,
    /// text-only elements become scalars, attributes become `@name` keys.
    fn parse_xml(content: &str) -> Result<serde_json::Value> {
        use quick_xml::events::Event;

        let mut reader = quick_xml::Reader::from_str(content);
        let mut stack: Vec<XmlFrame> = Vec::new();
        let mut root: Option<serde_json::Value> = None;

        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    let map = Self::xml_attributes(&e);
                    stack.push(XmlFrame {
                        name,
                        map,
                        text: String::new(),
                    });
                }
                Ok(Event::Empty(e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    let map = Self::xml_attributes(&e);
                    let value = if map.is_empty() {
                        serde_json::Value::Null
                    } else {
                        serde_json::Value::Object(map)
                    };
                    Self::push_xml_child(&mut stack, &mut root, name, value);
                }
                Ok(Event::Text(e)) => {
                    if let Some(frame) = stack.last_mut() {
                        let text = e.unescape().map(|t| t.to_string()).unwrap_or_default();
                        frame.text.push_str(&text);
                    }
                }
                Ok(Event::CData(e)) => {
                    if let Some(frame) = stack.last_mut() {
                        frame
                            .text
                            .push_str(&String::from_utf8_lossy(&e.into_inner()));
                    }
                }
                Ok(Event::End(_)) => {
                    if let Some(mut frame) = stack.pop() {
                        let name = std::mem::take(&mut frame.name);
                        let value = Self::finish_xml_frame(frame);
                        Self::push_xml_child(&mut stack, &mut root, name, value);
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    return Err(KonverterError::ConversionFailed(format!(
                        "invalid xml: {e}"
                    )))
                }
                _ => {}
            }
        }

        root.ok_or_else(|| KonverterError::ConversionFailed("empty xml document".into()))
    }

    fn xml_attributes(
        e: &quick_xml::events::BytesStart,
    ) -> serde_json::Map<String, serde_json::Value> {
        let mut map = serde_json::Map::new();
        for attr in e.attributes().flatten() {
            let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
            let value = attr
                .unescape_value()
                .map(|v| v.to_string())
                .unwrap_or_default();
            map.insert(format!("@{key}"), serde_json::Value::String(value));
        }
        map
    }

    fn finish_xml_frame(frame: XmlFrame) -> serde_json::Value {
        let mut map = frame.map;
        let text = frame.text;
        if map.is_empty() {
            return if text.is_empty() {
                serde_json::Value::Null
            } else {
                Self::parse_scalar(&text)
            };
        }
        if !text.trim().is_empty() {
            map.insert("$text".into(), Self::parse_scalar(&text));
        }
        serde_json::Value::Object(map)
    }

    fn push_xml_child(
        stack: &mut [XmlFrame],
        root: &mut Option<serde_json::Value>,
        name: String,
        value: serde_json::Value,
    ) {
        if let Some(parent) = stack.last_mut() {
            match parent.map.remove(&name) {
                None => {
                    parent.map.insert(name, value);
                }
                Some(existing) => {
                    let mut arr = match existing {
                        serde_json::Value::Array(arr) => arr,
                        other => vec![other],
                    };
                    arr.push(value);
                    parent.map.insert(name, serde_json::Value::Array(arr));
                }
            }
        } else if root.is_none() {
            *root = Some(value);
        }
    }

    /// Parse a text scalar only when it serializes back to the exact same
    /// string, so values like "001" or "1.50" stay strings.
    fn parse_scalar(text: &str) -> serde_json::Value {
        let trimmed = text.trim();
        if let Ok(n) = trimmed.parse::<i64>() {
            if n.to_string() == trimmed {
                return serde_json::Value::from(n);
            }
        }
        if let Ok(n) = trimmed.parse::<f64>() {
            if n.to_string() == trimmed {
                return serde_json::Value::from(n);
            }
        }
        match trimmed {
            "true" => serde_json::Value::Bool(true),
            "false" => serde_json::Value::Bool(false),
            _ => serde_json::Value::String(text.to_string()),
        }
    }

    fn parse_csv_cell(cell: &str) -> serde_json::Value {
        if cell.is_empty() {
            serde_json::Value::Null
        } else {
            Self::parse_scalar(cell)
        }
    }

    fn contains_null(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Null => true,
            serde_json::Value::Array(a) => a.iter().any(Self::contains_null),
            serde_json::Value::Object(o) => o.values().any(Self::contains_null),
            _ => false,
        }
    }

    fn toml_to_json(value: toml::Value) -> serde_json::Value {
        use toml::Value as T;
        match value {
            T::String(s) => serde_json::Value::String(s),
            T::Integer(i) => serde_json::Value::from(i),
            T::Float(f) => serde_json::Value::from(f),
            T::Boolean(b) => serde_json::Value::Bool(b),
            // JSON has no datetime type: keep the TOML text representation.
            T::Datetime(d) => serde_json::Value::String(d.to_string()),
            T::Array(a) => {
                serde_json::Value::Array(a.into_iter().map(Self::toml_to_json).collect())
            }
            T::Table(t) => serde_json::Value::Object(
                t.into_iter()
                    .map(|(k, v)| (k, Self::toml_to_json(v)))
                    .collect(),
            ),
        }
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
                        if Self::contains_null(value) {
                            KonverterError::ConversionFailed(
                                "toml cannot represent null values".into(),
                            )
                        } else {
                            KonverterError::ConversionFailed(format!("toml conversion failed: {e}"))
                        }
                    })?;
                if toml_value.as_table().is_none() {
                    return Err(KonverterError::ConversionFailed(
                        "toml output requires an object/table at the top level".into(),
                    ));
                }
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
                // Union of all keys, in first-seen order, so rows with
                // different shapes are not silently truncated.
                let mut headers: Vec<String> = Vec::new();
                for row in arr {
                    let obj = row.as_object().ok_or_else(|| {
                        KonverterError::ConversionFailed("csv rows must be objects".into())
                    })?;
                    for key in obj.keys() {
                        if !headers.contains(key) {
                            headers.push(key.clone());
                        }
                    }
                }
                if !headers.is_empty() {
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
                            Some(serde_json::Value::Null) | None => String::new(),
                            Some(v) => v.to_string(),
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
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, serde_json::json!({"name": "ok", "n": 1}));
    }

    #[test]
    fn xml_round_trip_preserves_scalar_types() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let xml = dir.path().join("mid.xml");
        let output = dir.path().join("out.json");
        let original = serde_json::json!({
            "n": 1,
            "f": 1.5,
            "ok": true,
            "name": "x",
            "code": "001",
            "nested": {"d": "y"}
        });
        fs::write(&input, original.to_string()).unwrap();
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
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, original);
    }

    #[test]
    fn xml_round_trip_preserves_arrays() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let xml = dir.path().join("mid.xml");
        let output = dir.path().join("out.json");
        let original = serde_json::json!({
            "b": [2, 3],
            "o": [{"x": 1}, {"x": 2}]
        });
        fs::write(&input, original.to_string()).unwrap();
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
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, original);
    }

    #[test]
    fn xml_attributes_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.xml");
        let output = dir.path().join("out.json");
        fs::write(&input, r#"<root><item id="1">x</item></root>"#).unwrap();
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
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"item": {"@id": "1", "$text": "x"}})
        );
    }

    #[test]
    fn csv_round_trip_keeps_header_order_and_types() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let csv = dir.path().join("mid.csv");
        let output = dir.path().join("out.json");
        let original = serde_json::json!([{"b": "x", "a": 1}, {"b": "y", "a": 2}]);
        fs::write(&input, original.to_string()).unwrap();
        let ctx = ConvertContext::default();
        let be = DataBackend::new();
        be.convert(
            &ConversionJob {
                id: 1,
                input,
                output: csv.clone(),
                from: "json".into(),
                to: "csv".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        let csv_text = fs::read_to_string(&csv).unwrap();
        assert_eq!(csv_text.lines().next().unwrap(), "b,a");
        be.convert(
            &ConversionJob {
                id: 2,
                input: csv,
                output: output.clone(),
                from: "csv".into(),
                to: "json".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        let out = fs::read_to_string(output).unwrap();
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, original);
    }

    #[test]
    fn csv_null_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let csv = dir.path().join("mid.csv");
        let output = dir.path().join("out.json");
        let original = serde_json::json!([{"a": null, "b": 1}]);
        fs::write(&input, original.to_string()).unwrap();
        let ctx = ConvertContext::default();
        let be = DataBackend::new();
        be.convert(
            &ConversionJob {
                id: 1,
                input,
                output: csv.clone(),
                from: "json".into(),
                to: "csv".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        be.convert(
            &ConversionJob {
                id: 2,
                input: csv,
                output: output.clone(),
                from: "csv".into(),
                to: "json".into(),
                backend: None,
            },
            &ctx,
        )
        .unwrap();
        let out = fs::read_to_string(output).unwrap();
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, original);
    }

    #[test]
    fn toml_datetime_becomes_string() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.toml");
        let output = dir.path().join("out.json");
        fs::write(&input, "d = 2024-01-02T03:04:05Z\n").unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "toml".into(),
            to: "json".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value, serde_json::json!({"d": "2024-01-02T03:04:05Z"}));
    }

    #[test]
    fn json_null_to_toml_has_clear_error() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.toml");
        fs::write(&input, r#"{"a":null}"#).unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output,
            from: "json".into(),
            to: "toml".into(),
            backend: None,
        };
        let err = DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap_err();
        assert!(err.to_string().contains("cannot represent null"));
    }

    #[test]
    fn csv_writes_union_of_row_keys() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.csv");
        fs::write(&input, r#"[{"a":1},{"b":2}]"#).unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output: output.clone(),
            from: "json".into(),
            to: "csv".into(),
            backend: None,
        };
        DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap();
        let out = fs::read_to_string(output).unwrap();
        assert_eq!(out, "a,b\n1,\n,2\n");
    }

    #[test]
    fn csv_non_object_row_returns_error() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("in.json");
        let output = dir.path().join("out.csv");
        fs::write(&input, r#"[1,2]"#).unwrap();
        let job = ConversionJob {
            id: 1,
            input,
            output,
            from: "json".into(),
            to: "csv".into(),
            backend: None,
        };
        let err = DataBackend::new()
            .convert(&job, &ConvertContext::default())
            .unwrap_err();
        assert!(err.to_string().contains("csv rows must be objects"));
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
