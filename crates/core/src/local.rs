//! Which models a server on this PC, or in the same home, holds in memory, and how to let them go.
use crate::config::{Endpoint, Provider};
use crate::llm::{request, Bad, Request};
use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
    pub name: String,
    /// What the server calls it when it is to let go.
    pub id: String,
    /// Bytes on the graphics card, where the server says so.
    pub vram: Option<u64>,
}

/// The servers that can be asked.
pub fn knows(p: Provider) -> bool {
    matches!(p, Provider::Ollama | Provider::LmStudio | Provider::Unsloth)
}
/// Their own calls lie next to those everybody has.
fn root(e: &Endpoint) -> Endpoint {
    let url = e.url.trim().trim_end_matches('/');
    Endpoint { url: url.strip_suffix("/v1").unwrap_or(url).into(), ..e.clone() }
}
pub fn look(e: &Endpoint, key: &str) -> Result<Request, Bad> {
    let path = match e.provider {
        Provider::Ollama => "api/ps",
        Provider::LmStudio => "api/v1/models",
        _ => "v1/models",
    };
    request(&root(e), key, path, None)
}
pub fn stop(e: &Endpoint, key: &str, id: &str) -> Result<Request, Bad> {
    let (path, body) = match e.provider {
        Provider::Ollama => ("api/generate", json!({ "model": id, "keep_alive": 0 })),
        Provider::LmStudio => ("api/v1/models/unload", json!({ "instance_id": id })),
        _ => ("api/inference/unload", json!({ "model_path": id })),
    };
    request(&root(e), key, path, Some(body))
}
pub fn loaded(p: Provider, text: &str) -> Option<Vec<Loaded>> {
    let v: Value = serde_json::from_str(text).ok()?;
    let s = |v: &Value, k: &str| v[k].as_str().map(String::from);
    let list = v["models"].as_array().or(v["data"].as_array())?;
    Some(match p {
        Provider::Ollama => list.iter().filter_map(|m| Some(Loaded { name: s(m, "name")?, id: s(m, "name")?, vram: m["size_vram"].as_u64() })).collect(),
        Provider::LmStudio => list
            .iter()
            .flat_map(|m| {
                let name = s(m, "display_name").or(s(m, "key")).unwrap_or_default();
                m["loaded_instances"].as_array().into_iter().flatten().filter_map(move |i| Some(Loaded { name: name.clone(), id: s(i, "id")?, vram: None }))
            })
            .collect(),
        _ => list.iter().filter(|m| m["loaded"] == true).filter_map(|m| Some(Loaded { name: s(m, "id")?, id: s(m, "id")?, vram: None })).collect(),
    })
}
/// A name short enough for the bar: without who made it and how it was packed.
pub fn short(name: &str) -> &str {
    let n = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let n = n.strip_suffix(":latest").unwrap_or(n);
    let low = n.to_ascii_lowercase();
    ["-gguf", ".gguf", "-bnb-4bit"].iter().find_map(|e| low.find(e)).filter(|at| *at > 0).map_or(n, |at| &n[..at])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn servers_tell_what_they_hold() {
        let one = |p, t| loaded(p, t).unwrap();
        let o = one(Provider::Ollama, r#"{"models":[{"name":"qwen3:latest","size":9,"size_vram":7}]}"#);
        assert_eq!((o.len(), o[0].vram, short(&o[0].name)), (1, Some(7), "qwen3"));
        let l = one(Provider::LmStudio, r#"{"models":[{"key":"a","display_name":"A","loaded_instances":[{"id":"a:2"}]},{"key":"b","loaded_instances":[]}]}"#);
        assert_eq!(l, [Loaded { name: "A".into(), id: "a:2".into(), vram: None }]);
        let u = one(Provider::Unsloth, r#"{"data":[{"id":"unsloth/Qwen3-GGUF","loaded":true},{"id":"x","loaded":false}]}"#);
        assert_eq!((u.len(), short(&u[0].name)), (1, "Qwen3"));
        assert_eq!((loaded(Provider::Ollama, "<html>"), one(Provider::Ollama, r#"{"models":[]}"#).len()), (None, 0));
    }
    #[test]
    fn calls_go_next_to_v1() {
        let e = |p: Provider| Endpoint { provider: p, url: p.url().into(), ..Default::default() };
        assert_eq!(look(&e(Provider::Ollama), "").unwrap().url, "http://localhost:11434/api/ps");
        assert_eq!(look(&e(Provider::Unsloth), "").unwrap().url, "http://localhost:8888/v1/models");
        let s = stop(&e(Provider::LmStudio), "k", "a\"b").unwrap();
        assert_eq!((s.url.as_str(), s.body.as_deref()), ("http://localhost:1234/api/v1/models/unload", Some(r#"{"instance_id":"a\"b"}"#)));
    }
}
