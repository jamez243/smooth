//! How much of an AI plan is used up, read from what the tools leave on this PC.
use crate::config::{Ai, Number, Seat};
use crate::date::{Date, DAY};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// What is limited, when it is not simply everything: a model, a feature.
    pub label: String,
    /// Per cent.
    pub used: f32,
    /// Unix seconds; 0 when nobody said.
    pub resets_at: i64,
    pub length: i64,
}

/// One account somewhere.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// Stays the same from one reading to the next, whoever did the reading.
    pub id: String,
    pub name: String,
    /// Whose service it is; may be the same as the name.
    pub maker: String,
    pub windows: Vec<Window>,
    /// When the numbers were written, Unix seconds.
    pub seen: i64,
    /// How often a limit can still be reset by hand.
    pub spare: u32,
}

/// Something worth telling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    NearlyOut,
    Fresh,
}
const NEARLY: f32 = 90.0;

/// What happened between two readings of the same limit, in per cent.
pub fn turn(was: f32, is: f32) -> Option<Turn> {
    match (was >= NEARLY, is >= NEARLY) {
        (false, true) => Some(Turn::NearlyOut),
        (true, false) if is < was / 2.0 => Some(Turn::Fresh),
        _ => None,
    }
}

impl Window {
    /// The window as of `now`: after its reset nothing is used.
    pub fn current(&self, now: i64) -> Window {
        let over = self.resets_at > 0 && now >= self.resets_at;
        Window { used: if over { 0.0 } else { self.used }, ..self.clone() }
    }
    /// How much of its time has gone by, 0–1.
    pub fn gone(&self, now: i64) -> Option<f32> {
        let left = self.resets_at - now;
        (self.length > 0 && left > 0 && left <= self.length).then_some(1.0 - left as f32 / self.length as f32)
    }
    /// In how many seconds it will be used up, if things go on like this and that is before the reset.
    pub fn runs_out(&self, now: i64) -> Option<i64> {
        let left = self.resets_at - now;
        let gone = self.length - left;
        // The first moments of a window say little about the rest.
        if left <= 0 || gone <= self.length / 20 || self.used <= 1.0 {
            return None;
        }
        let empty = ((100.0 - self.used) * gone as f32 / self.used) as i64;
        (empty < left).then_some(empty.max(0))
    }
}

impl Plan {
    /// The one number that stands for the whole plan.
    pub fn main(&self, which: Number, now: i64) -> Option<Window> {
        // A limit on everything says more than one on a single model.
        let whole: Vec<_> = self.windows.iter().filter(|w| w.label.is_empty()).collect();
        let from = if whole.is_empty() { self.windows.iter().collect() } else { whole };
        let from = from.into_iter().map(|w| w.current(now));
        match which {
            Number::Fullest => from.max_by(|a, b| a.used.total_cmp(&b.used)),
            Number::Session => from.min_by_key(|w| w.length),
            Number::Week => from.min_by_key(|w| (w.length - 7 * DAY).abs()),
        }
    }
}

/// Where each account is shown. Unless told otherwise, the first account of each of the first three
/// services is on the bar.
pub fn seats(cfg: &Ai, plans: &[Plan]) -> Vec<Seat> {
    let mut makers: Vec<&str> = vec![];
    plans
        .iter()
        .map(|p| {
            let first = !makers.contains(&p.maker.as_str());
            if first {
                makers.push(&p.maker);
            }
            cfg.accounts.get(&p.id).copied().unwrap_or(if first && makers.len() <= 3 { Seat::Bar } else { Seat::Panel })
        })
        .collect()
}

/// The same account can be read in more than one way: keep the newest numbers, in the order of first sight.
pub fn merge(all: Vec<Plan>) -> Vec<Plan> {
    let mut out: Vec<Plan> = vec![];
    for p in all {
        match out.iter_mut().find(|o| o.id == p.id) {
            Some(o) if p.seen > o.seen => *o = p,
            Some(_) => {}
            None => out.push(p),
        }
    }
    out
}

fn num(v: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| v.get(k)).and_then(|x| x.as_f64().or_else(|| x.as_str()?.parse().ok()))
}
/// Whole seconds, within reason: what is read may be anything.
fn secs(n: f64) -> i64 {
    n.clamp(0.0, 1e11) as i64
}
fn length(minutes: Option<f64>) -> i64 {
    secs(minutes.unwrap_or(0.0) * 60.0)
}
/// A moment as Unix seconds, or written out: `2026-12-26T17:50:51.000Z`.
fn moment(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_f64() {
        // Some count in thousandths.
        return Some(secs(if n > 1e11 { n / 1000.0 } else { n }));
    }
    let s = v.as_str()?;
    let day = Date::parse(s.get(..10)?)?;
    let part = |r: std::ops::Range<usize>| s.get(r).and_then(|x| x.parse::<i64>().ok());
    let mut t = day.days() * DAY;
    if s.len() > 10 {
        t += part(11..13)? * 3600 + part(14..16)? * 60 + part(17..19).unwrap_or(0);
    }
    // `+02:00` at the end.
    let zone = s.len().checked_sub(6).and_then(|i| s.get(i..)).filter(|z| s.len() > 19 && z.starts_with(['+', '-']) && z.as_bytes()[3] == b':');
    if let Some(z) = zone {
        let away = z.get(1..3)?.parse::<i64>().ok()? * 3600 + z.get(4..6)?.parse::<i64>().ok()? * 60;
        t -= if z.starts_with('-') { -away } else { away };
    }
    Some(t)
}

/// What Claude Code passes to a status line command on stdin.
pub fn claude(json: &str, seen: i64) -> Option<Plan> {
    let v: Value = serde_json::from_str(json).ok()?;
    let limits = v.get("rate_limits")?;
    let win = |k: &str, length: i64| {
        let w = limits.get(k)?;
        Some(Window { label: String::new(), used: num(w, &["used_percentage"])? as f32, resets_at: secs(num(w, &["resets_at"]).unwrap_or(0.0)), length })
    };
    // The last one is what an organization may spend.
    let windows: Vec<_> = [win("five_hour", 5 * 3600), win("seven_day", 7 * DAY), win("spend_limit", 30 * DAY)].into_iter().flatten().collect();
    (!windows.is_empty()).then(|| Plan { id: "claude".into(), name: "Claude".into(), maker: "Claude".into(), windows, seen, spare: 0 })
}

fn plan(name: &str, windows: Vec<Window>, seen: i64) -> Option<Plan> {
    (!windows.is_empty()).then(|| Plan { id: name.to_lowercase(), name: name.into(), maker: name.into(), windows, seen, spare: 0 })
}

/// What Claude Code answers to `-p /usage --output-format stream-json`: one JSON object per line, one of them
/// with a `usage_report`. Without a plan there is none.
pub fn claude_report(jsonl: &str, seen: i64) -> Option<Plan> {
    let v = jsonl.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|v| v.get("usage_report").is_some())?;
    let limits = v.pointer("/usage_report/rate_limits/limits")?.as_array()?;
    let window = |l: &Value| {
        let of = |k: &str| l.pointer(k).and_then(Value::as_str).filter(|s| !s.is_empty());
        let length = match (of("/group"), of("/kind")) {
            (Some("session"), _) | (_, Some("session")) => 5 * 3600,
            _ => 7 * DAY,
        };
        let label = of("/scope/model/display_name").or(of("/scope/surface/display_name")).unwrap_or("").into();
        Some(Window { label, used: num(l, &["percent"])?.clamp(0.0, 100.0) as f32, resets_at: l.get("resets_at").and_then(moment).unwrap_or(0), length })
    };
    plan("Claude", limits.iter().filter_map(window).collect(), seen)
}

/// What `grok agent stdio` answers to `_x.ai/billing`. The answer may lie in another one.
pub fn grok(json: &str, seen: i64) -> Option<Plan> {
    fn find(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(m) if ["creditUsagePercent", "monthlyLimit", "currentPeriod"].iter().any(|k| m.contains_key(*k)) => Some(v),
            Value::Object(m) => m.values().find_map(find),
            Value::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    let v: Value = serde_json::from_str(json).ok()?;
    let c = find(&v)?;
    let cents = |k: &str| num(c.get(k)?, &["val"]);
    // Nothing used is left out, as Google's way of writing JSON has it.
    let used = num(c, &["creditUsagePercent"]).or_else(|| Some(cents("used").unwrap_or(0.0) * 100.0 / cents("monthlyLimit").filter(|l| *l > 0.0)?)).or(c.get("currentPeriod").map(|_| 0.0))?;
    let period = c.get("currentPeriod");
    let resets_at = period.and_then(|p| p.get("end")).or(c.get("billingPeriodEnd")).and_then(moment).unwrap_or(0);
    let week = period.and_then(|p| p.get("type")).and_then(Value::as_str).is_some_and(|t| t.contains("WEEK"));
    plan("Grok", vec![Window { label: String::new(), used: used.clamp(0.0, 100.0) as f32, resets_at, length: if week { 7 * DAY } else { 30 * DAY } }], seen)
}

/// The answer of `agy usage --json`. Google describes the parts of a limit only for its status line, so
/// they are looked for wherever they are: `"gemini-5h": {"remaining_fraction": 0.93, "reset_time": "…"}`.
pub fn antigravity(json: &str, seen: i64) -> Option<Plan> {
    fn look(v: &Value, name: &str, seen: i64, out: &mut Vec<Window>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| look(x, name, seen, out)),
            Value::Object(m) => {
                let part = num(v, &["remaining_fraction", "remainingFraction"]).or_else(|| num(v, &["remaining_percent", "remaining_percentage", "remainingPercent"]).map(|p| p / 100.0));
                let said = |keys: &[&str]| keys.iter().find_map(|k| v.get(k)?.as_str()).unwrap_or_default();
                let Some(left) = part.filter(|_| v.get("disabled").and_then(Value::as_bool) != Some(true)) else {
                    // A group has the name, and the limits in it only their length.
                    let group = said(&["name", "id"]);
                    return m.iter().filter(|(_, x)| x.is_object() || x.is_array()).for_each(|(k, x)| look(x, &format!("{group} {k}"), seen, out));
                };
                let id = format!("{name} {} {}", said(&["id", "bucket", "bucket_id", "model_group", "name"]), said(&["limit", "window"])).to_lowercase();
                let length = if id.contains("5h") || id.contains("five") || id.contains("5-hour") {
                    5 * 3600
                } else if id.contains("week") {
                    7 * DAY
                } else {
                    0
                };
                let label = if id.contains("gemini") { "Gemini" } else { "Claude, GPT" };
                let after = num(v, &["reset_in_seconds", "resetInSeconds"]).map(|s| seen + secs(s));
                let resets_at = ["reset_time", "resetTime", "resets_at"].iter().find_map(|k| moment(v.get(k)?)).filter(|t| *t > 0).or(after).unwrap_or(0);
                let label = match length {
                    0 => label.to_string(),
                    l => format!("{label}, {}", if l < DAY { crate::i18n::tr("Session") } else { crate::i18n::tr("Week") }),
                };
                out.push(Window { label, used: ((1.0 - left) * 100.0).clamp(0.0, 100.0) as f32, resets_at, length });
            }
            _ => {}
        }
    }
    let mut windows = vec![];
    look(&serde_json::from_str(json).ok()?, "", seen, &mut windows);
    plan("Antigravity", windows, seen)
}

/// The last limits recorded in a Codex session file (one JSON object per line).
pub fn codex(jsonl: &str, seen: i64) -> Option<Plan> {
    jsonl.lines().rev().filter(|l| l.contains("rate_limits")).find_map(|l| {
        let v: Value = serde_json::from_str(l).ok()?;
        let limits = v.pointer("/payload/rate_limits").or_else(|| v.get("rate_limits"))?;
        let mut windows = vec![];
        for k in ["primary", "secondary"] {
            let Some(w) = limits.get(k).filter(|w| w.is_object()) else { continue };
            let long = num(w, &["window_minutes"]).map(|m| length(Some(m))).unwrap_or(if k == "primary" { 5 * 3600 } else { 7 * DAY });
            let resets_at = num(w, &["resets_at", "resetsAt", "reset_at"]).map(secs).or_else(|| num(w, &["resets_in_seconds"]).map(|t| seen + secs(t)))?;
            windows.push(Window { label: String::new(), used: num(w, &["used_percent", "usedPercent"])? as f32, resets_at, length: long });
        }
        (!windows.is_empty()).then(|| Plan { id: "codex".into(), name: "Codex".into(), maker: "Codex".into(), windows, seen, spare: 0 })
    })
}

/// One of the files in which T3 Code keeps what it knows about a provider.
pub fn t3(json: &str) -> Option<Plan> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default();
    if v.get("enabled").and_then(Value::as_bool) == Some(false) {
        return None;
    }
    let limits = v.get("usageLimits")?;
    let windows: Vec<_> = limits
        .get("windows")?
        .as_array()?
        .iter()
        .filter_map(|w| {
            let label = w.get("label").and_then(Value::as_str).unwrap_or_default();
            Some(Window {
                label: if ["", "Session", "Weekly", "Monthly", "Overall"].contains(&label) { String::new() } else { label.into() },
                used: num(w, &["usedPercent"])? as f32,
                resets_at: w.get("resetsAt").and_then(moment).unwrap_or(0),
                length: length(num(w, &["windowDurationMins"])),
            })
        })
        .collect();
    let (driver, instance) = (text("driver"), text("instanceId"));
    let maker = match driver {
        "claudeAgent" => "Claude".into(),
        "opencode" => "OpenCode".into(),
        d => crate::i18n::capital(d),
    };
    let id = match instance {
        "claudeAgent" => "claude",
        "" => driver,
        i => i,
    };
    if windows.is_empty() || id.is_empty() {
        return None;
    }
    Some(Plan {
        id: id.into(),
        name: if text("displayName").is_empty() { maker.clone() } else { text("displayName").into() },
        maker,
        windows,
        seen: limits.get("checkedAt").and_then(moment).unwrap_or(0),
        spare: limits.pointer("/resetCredits/availableCount").and_then(Value::as_u64).unwrap_or(0) as u32,
    })
}

/// Numbers somebody writes down for us: one account, a list of them, or `{"accounts": […]}`.
/// `{"name": "…", "windows": [{"label": "…", "used": 42, "of": 100, "resets_at": …, "minutes": 10080}]}`
pub fn own(json: &str, from: &str, seen: i64) -> Vec<Plan> {
    if let Some(p) = t3(json) {
        return vec![p];
    }
    let Ok(v) = serde_json::from_str::<Value>(json) else { return vec![] };
    let list = match v.get("accounts").unwrap_or(&v) {
        Value::Array(a) => a.clone(),
        one => vec![one.clone()],
    };
    let plan = |v: &Value| {
        let name = v.get("name")?.as_str()?.to_string();
        let one = |w: &Value| {
            let of = num(w, &["of"]).filter(|o| *o > 0.0).unwrap_or(100.0);
            Some(Window {
                label: w.get("label").and_then(Value::as_str).unwrap_or_default().into(),
                used: (num(w, &["used"])? / of * 100.0).clamp(0.0, 100.0) as f32,
                resets_at: w.get("resets_at").and_then(moment).unwrap_or(0),
                length: length(num(w, &["minutes"])),
            })
        };
        let windows: Vec<_> = v.get("windows")?.as_array()?.iter().filter_map(one).collect();
        let seen = v.get("seen").and_then(moment).unwrap_or(seen);
        (!windows.is_empty()).then(|| Plan { id: format!("{from}#{name}"), maker: name.clone(), name, windows, seen, spare: 0 })
    };
    list.iter().filter_map(plan).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn win(used: f32, resets_at: i64, length: i64) -> Window {
        Window { label: String::new(), used, resets_at, length }
    }
    #[test]
    fn reads_claude() {
        let p = claude(r#"{"model":{},"rate_limits":{"five_hour":{"used_percentage":34,"resets_at":1000},"seven_day":{"used_percentage":58.5,"resets_at":2000}}}"#, 5).unwrap();
        assert_eq!(p.windows, [win(34.0, 1000, 18000), win(58.5, 2000, 7 * DAY)]);
        assert_eq!(claude(r#"{"rate_limits":{}}"#, 0), None);
        assert_eq!(claude("nope", 0), None);
    }
    #[test]
    fn reads_the_last_codex_line() {
        let f = "{\"payload\":{\"type\":\"token_count\",\"rate_limits\":{\"primary\":{\"used_percent\":10.0,\"window_minutes\":300,\"resets_at\":50}}}}\n{\"x\":1}\n{\"payload\":{\"rate_limits\":{\"primary\":{\"used_percent\":46.0,\"window_minutes\":300,\"resets_at\":99},\"secondary\":{\"used_percent\":61.0,\"window_minutes\":10080,\"resets_in_seconds\":10}}}}\nbroken rate_limits";
        assert_eq!(codex(f, 100).unwrap().windows, [win(46.0, 99, 18000), win(61.0, 110, 7 * DAY)]);
    }
    const T3: &str = r#"{"displayName":"Work","driver":"cursor","instanceId":"cursor_work","enabled":true,"auth":{"x":1},"usageLimits":{"checkedAt":"1970-01-02T00:00:10.500Z","windows":[
        {"id":"a","kind":"monthly","label":"Other Models","usedPercent":100,"resetsAt":"1970-01-03T01:00:00.000Z","windowDurationMins":44640},
        {"id":"t","kind":"monthly","label":"Overall","usedPercent":66.6,"resetsAt":"1970-01-03T01:00:00.000Z","windowDurationMins":44640}],"resetCredits":{"availableCount":2}}}"#;
    #[test]
    fn reads_t3_code() {
        let p = t3(T3).unwrap();
        assert_eq!((p.id.as_str(), p.name.as_str(), p.maker.as_str(), p.seen, p.spare), ("cursor_work", "Work", "Cursor", DAY + 10, 2));
        assert_eq!(p.windows[1], win(66.6, 2 * DAY + 3600, 44640 * 60));
        assert_eq!(p.main(Number::Fullest, 0).unwrap().used, 66.6, "one model being used up is not the whole plan");
        assert_eq!(t3(r#"{"driver":"claudeAgent","instanceId":"claudeAgent","usageLimits":{"windows":[{"label":"Weekly","usedPercent":3}]}}"#).unwrap().id, "claude");
        for bad in ["", "[]", "{}", r#"{"driver":"x","usageLimits":{"windows":[],"unavailable":{}}}"#, &T3.replace("true", "false")] {
            assert_eq!(t3(bad), None, "{bad}");
        }
    }
    #[test]
    fn reads_what_people_write() {
        let p = own(r#"[{"name":"Budget","windows":[{"label":"Tokens","used":5,"of":20,"resets_at":"1970-01-02","minutes":60}]},{"name":"empty","windows":[]},7]"#, "f", 9);
        assert_eq!((p.len(), p[0].id.as_str(), p[0].windows[0].used, p[0].windows[0].resets_at, p[0].seen), (1, "f#Budget", 25.0, DAY, 9));
        assert_eq!(own(r#"{"accounts":[{"name":"A","windows":[{"used":300}]}]}"#, "f", 0)[0].windows[0].used, 100.0);
        assert_eq!(own(T3, "f", 0)[0].id, "cursor_work");
        assert!(own("{", "f", 0).is_empty() && own("{}", "f", 0).is_empty());
    }
    #[test]
    fn knows_moments() {
        let m = |s: &str| moment(&Value::String(s.into()));
        assert_eq!(m("1970-01-01T02:00:00+02:00"), Some(0));
        assert_eq!(m("1970-01-01T00:00:05.250Z"), Some(5));
        assert_eq!(moment(&serde_json::json!(1_700_000_000_000i64)), Some(1_700_000_000));
        assert_eq!((m("soon"), m("1970-01-01T"), m("ąęśćżźółnń")), (None, None, None));
    }
    #[test]
    fn the_newest_reading_counts() {
        let p = |id: &str, seen| Plan { id: id.into(), seen, ..Default::default() };
        let m = merge(vec![p("a", 1), p("b", 5), p("a", 3), p("b", 2)]);
        assert_eq!(m.iter().map(|p| (p.id.as_str(), p.seen)).collect::<Vec<_>>(), [("a", 3), ("b", 5)]);
    }
    #[test]
    fn one_account_of_each_service_is_on_the_bar() {
        let p = |id: &str, maker: &str| Plan { id: id.into(), maker: maker.into(), ..Default::default() };
        let all = [p("a", "A"), p("a2", "A"), p("b", "B"), p("c", "C"), p("d", "D")];
        let mut cfg = Ai::default();
        assert_eq!(seats(&cfg, &all), [Seat::Bar, Seat::Panel, Seat::Bar, Seat::Bar, Seat::Panel]);
        cfg.accounts = [("a".to_string(), Seat::Hidden), ("a2".to_string(), Seat::Bar)].into();
        assert_eq!(seats(&cfg, &all)[..2], [Seat::Hidden, Seat::Bar]);
    }
    #[test]
    fn predicts() {
        let w = win(80.0, 18000, 18000);
        assert!(w.runs_out(9000).is_some_and(|s| (s - 2250).abs() < 3));
        assert_eq!((w.current(18000).used, win(80.0, 0, 0).current(5).used), (0.0, 80.0));
        assert_eq!((w.gone(9000), w.gone(-1), w.gone(18000)), (Some(0.5), None, None));
        assert_eq!((win(30.0, 7 * DAY, 7 * DAY).runs_out(5 * DAY), win(9.0, 18000, 18000).runs_out(10), win(50.0, 0, 0).runs_out(5)), (None, None, None));
    }
    #[test]
    fn says_it_once() {
        assert_eq!([turn(89.0, 91.0), turn(91.0, 95.0), turn(95.0, 89.0), turn(95.0, 0.0), turn(0.0, 10.0)], [Some(Turn::NearlyOut), None, None, Some(Turn::Fresh), None]);
    }
    #[test]
    fn antigravity_tells_what_is_left() {
        let p = antigravity(r#"{"quota":{"gemini-5h":{"remaining_fraction":0.75,"reset_time":"2026-07-06T07:50:32Z"},"3p-weekly":{"remaining_fraction":0.5,"reset_in_seconds":60},"3p-5h":{"remaining_fraction":0,"disabled":true}}}"#, 100).unwrap();
        let seen: Vec<_> = p.windows.iter().map(|w| (w.label.as_str(), w.used, w.length)).collect();
        assert_eq!(seen, [("Gemini, Session", 25.0, 5 * 3600), ("Claude, GPT, Week", 50.0, 7 * DAY)]);
        assert_eq!((p.windows[0].resets_at > 1_700_000_000, p.windows[1].resets_at), (true, 160));
        assert_eq!(antigravity(r#"[{"model_group":"Gemini","limit":"weekly","remaining_percent":90}]"#, 0).unwrap().windows[0].length, 7 * DAY);
        assert!(antigravity("{}", 0).is_none() && antigravity("sign in", 0).is_none());
    }
    #[test]
    fn antigravity_groups_name_their_limits() {
        let t = r#"{"command":{"data":{"groups":[{"name":"Gemini Models","buckets":[{"id":"a","window":"weekly","remaining_fraction":0.9,"reset_time":"2026-12-30T00:00:00Z"},{"id":"b","window":"5h","remaining_fraction":1}]},{"name":"Claude and GPT models","buckets":[{"id":"c","window":"5h","remaining_fraction":0.5}]}]}}}"#;
        let seen: Vec<_> = antigravity(t, 0).unwrap().windows.iter().map(|w| (w.label.clone(), w.used.round(), w.length)).collect();
        assert_eq!(seen, [("Gemini, Week".to_string(), 10.0, 7 * DAY), ("Gemini, Session".into(), 0.0, 5 * 3600), ("Claude, GPT, Session".into(), 50.0, 5 * 3600)]);
    }
    #[test]
    fn claude_reports_without_a_terminal() {
        let t = concat!(
            r#"{"type":"system","subtype":"init"}"#,
            "\n",
            r#"{"type":"assistant","message":{},"usage_report":{"session":{},"rate_limits":{"limits":[{"kind":"session","group":"session","percent":12,"resets_at":"2026-12-26T17:00:00Z"},{"kind":"weekly_all","group":"weekly","percent":34.5,"resets_at":null},{"kind":"weekly_scoped","group":"weekly","percent":50,"scope":{"model":{"display_name":"Opus"}}}]}}}"#,
            "\n",
            r#"{"type":"result"}"#
        );
        let p = claude_report(t, 9).unwrap();
        assert_eq!((p.id.as_str(), p.seen, p.windows[0].length, p.windows[0].resets_at > 0), ("claude", 9, 5 * 3600, true));
        assert_eq!((p.windows[1].used, p.windows[1].length, p.windows[2].label.as_str()), (34.5, 7 * DAY, "Opus"));
        assert!(claude_report(r#"{"type":"assistant","usage_report":{"rate_limits":null}}"#, 0).is_none() && claude_report("{}\nx", 0).is_none());
    }
    #[test]
    fn grok_tells_its_credits() {
        let p = grok(r#"{"jsonrpc":"2.0","id":2,"result":{"result":{"config":{"creditUsagePercent":42.5,"currentPeriod":{"type":"USAGE_PERIOD_TYPE_WEEKLY","start":"2026-12-22T00:00:00Z","end":"2026-12-29T00:00:00Z"}},"subscription_tier":"SuperGrok"}}}"#, 1).unwrap();
        assert_eq!((p.id.as_str(), p.windows[0].used, p.windows[0].length, p.windows[0].resets_at > 0), ("grok", 42.5, 7 * DAY, true));
        let old = grok(r#"{"result":{"config":{"monthlyLimit":{"val":2000},"used":{"val":500},"billingPeriodEnd":"2027-01-01T00:00:00Z"}}}"#, 1).unwrap();
        assert_eq!((old.windows[0].used, old.windows[0].length), (25.0, 30 * DAY));
        assert!(grok(r#"{"id":2,"error":{"code":-32000,"message":"no"}}"#, 1).is_none());
    }
    #[test]
    fn claude_can_leave_out_a_window() {
        let p = claude(r#"{"rate_limits":{"five_hour":null,"seven_day":{"used_percentage":40}}}"#, 5).unwrap();
        assert_eq!((p.windows.len(), p.windows[0].used, p.windows[0].length), (1, 40.0, 7 * DAY));
        assert!(claude(r#"{"model":{}}"#, 5).is_none());
    }
}
