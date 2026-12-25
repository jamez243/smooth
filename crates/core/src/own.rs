//! Pills of the user's own: a number or a word from an address or a script.
use crate::config::Own;
use crate::llm::{address, Bad, Request};
use serde_json::Value;

/// The longest text that still fits on the bar.
const LONGEST: usize = 40;

/// A script on this PC and not an address.
pub fn script(o: &Own) -> bool {
    !o.from.contains("://")
}
/// How to ask. The key goes into a header and never into the address.
pub fn request(o: &Own, key: &str) -> Result<Request, Bad> {
    let (at, more) = o.from.trim().split_once('?').map_or((o.from.trim(), None), |(a, b)| (a, Some(b)));
    if more.is_some_and(|m| m.chars().any(|c| c.is_whitespace() || c.is_control() || c == '#')) {
        return Err(Bad::Address);
    }
    let key = key.trim();
    // A line break here would let the key write headers of its own.
    if !key.chars().all(|c| c.is_ascii_graphic()) {
        return Err(Bad::Key);
    }
    let url = address(at)? + &more.map_or(String::new(), |m| format!("?{m}"));
    let headers = if key.is_empty() { vec![] } else { vec![("Authorization", format!("Bearer {key}"))] };
    Ok(Request { url, headers, body: None })
}

/// What to show of an answer. `field` is the way to it in JSON, such as `attributes.temperature` or
/// `list.0.name`; empty takes the state of a thing in Home Assistant, or the first line of a text.
pub fn value(text: &str, field: &str) -> Option<String> {
    let field = field.trim();
    let text = text.trim_start_matches('\u{feff}').trim();
    let Ok(json) = serde_json::from_str::<Value>(text) else {
        return if field.is_empty() { short(text.lines().next()?) } else { None };
    };
    let mut v = &json;
    if field.is_empty() {
        v = v.get("state").unwrap_or(v);
    }
    for k in field.split('.').filter(|k| !k.is_empty()) {
        v = match v {
            Value::Array(a) => a.get(k.parse::<usize>().ok()?)?,
            v => v.get(k)?,
        };
    }
    match v {
        Value::String(s) => short(s),
        Value::Number(n) => short(&n.as_f64().filter(|_| n.is_f64()).map_or(n.to_string(), |f| ((f * 100.0).round() / 100.0).to_string())),
        Value::Bool(b) => Some(if *b { "on" } else { "off" }.into()),
        _ => None,
    }
}
fn short(s: &str) -> Option<String> {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let s = s.trim();
    let cut: String = s.chars().take(LONGEST).collect();
    let more = cut.len() < s.len();
    (!s.is_empty()).then(|| if more { cut + "…" } else { cut })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_are_found() {
        let ha = r#"{"entity_id":"sensor.x","state":"21.4","attributes":{"unit_of_measurement":"°C","list":[1.23456,{"a":true}]}}"#;
        assert_eq!(value(ha, "").as_deref(), Some("21.4"));
        assert_eq!(value(ha, "attributes.unit_of_measurement").as_deref(), Some("°C"));
        assert_eq!(value(ha, "attributes.list.0").as_deref(), Some("1.23"));
        assert_eq!(value(ha, "attributes.list.1.a").as_deref(), Some("on"));
        assert_eq!((value(ha, "attributes"), value(ha, "attributes.list.9"), value(ha, "no.such")), (None, None, None));
        assert_eq!(value("\u{feff}  12 open\r\nmore", "").as_deref(), Some("12 open"));
        assert_eq!((value("42", "").as_deref(), value("", ""), value("plain", "a")), (Some("42"), None, None));
        assert_eq!(value(&"x".repeat(100), "").unwrap().chars().count(), LONGEST + 1);
    }
    #[test]
    fn keys_only_travel_safely() {
        let own = |from: &str| Own { from: from.into(), ..Default::default() };
        let r = request(&own(" http://192.168.1.5:8123/api/states/sensor.x "), " k ").unwrap();
        assert_eq!((r.url.as_str(), r.headers), ("http://192.168.1.5:8123/api/states/sensor.x", vec![("Authorization", "Bearer k".into())]));
        assert_eq!(request(&own("https://a.com/x?q=1&b=2"), "").unwrap().url, "https://a.com/x?q=1&b=2");
        assert_eq!(request(&own("http://a.com/x"), "").unwrap_err(), Bad::Open);
        assert_eq!(request(&own("https://a.com/x?a b"), "").unwrap_err(), Bad::Address);
        assert_eq!(request(&own("https://a.com"), "k\nX: y").unwrap_err(), Bad::Key);
        assert!(script(&own("C:\\my\\it.ps1")) && !script(&own("https://a.com")));
    }
}
