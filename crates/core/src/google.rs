//! Google Calendar with a client ID of one's own: the sign-in for programs on a computer, and the events.
//! <https://developers.google.com/identity/protocols/oauth2/native-app>
use crate::date::Date;
use crate::ics::Event;
use crate::search::encode;
use serde_json::Value;

const SCOPES: &str = "https://www.googleapis.com/auth/calendar.calendarlist.readonly https://www.googleapis.com/auth/calendar.events.readonly";
pub const TOKEN: &str = "https://oauth2.googleapis.com/token";
pub const LIST: &str = "https://www.googleapis.com/calendar/v3/users/me/calendarList?maxResults=250";

/// What a client ID looks like: `123-abc.apps.googleusercontent.com`.
pub fn is_id(s: &str) -> bool {
    s.strip_suffix(".apps.googleusercontent.com").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

/// What is in the file Google gives with a client.
#[derive(Debug, PartialEq)]
pub enum Client {
    Ready {
        id: String,
        secret: String,
    },
    /// One for a web site, which Google does not let into a program.
    Web,
    Nothing,
}
pub fn client(json: &str) -> Client {
    let v: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap_or_default();
    let get = |k: &str| v["installed"][k].as_str().unwrap_or("").trim().to_string();
    match (get("client_id"), v.get("web").is_some()) {
        (id, _) if is_id(&id) => Client::Ready { id, secret: get("client_secret") },
        (_, true) => Client::Web,
        _ => Client::Nothing,
    }
}

/// Base64 the way addresses like it, without the signs at the end.
fn base64url(b: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.extend((0..=c.len()).map(|i| ABC[(n >> (18 - 6 * i) & 63) as usize] as char));
    }
    out
}
/// The proof that goes ahead, from the SHA-256 of the one that follows, in hexadecimal letters.
fn challenge(hex: &str) -> String {
    base64url(&(0..hex.len() / 2).filter_map(|i| u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()).collect::<Vec<_>>())
}

fn home(port: u16) -> String {
    format!("http://127.0.0.1:{port}")
}
/// The page where one says yes.
pub fn consent(id: &str, port: u16, proof_hash: &str, state: &str) -> String {
    format!(
        "https://accounts.google.com/o/oauth2/v2/auth?response_type=code&client_id={}&redirect_uri={}&scope={}&code_challenge={}&code_challenge_method=S256&state={state}&prompt=consent&access_type=offline",
        encode(id),
        encode(&home(port)),
        encode(SCOPES),
        challenge(proof_hash)
    )
}

/// What the browser brings back: nothing if it asks for something else, or a no.
pub fn answer(line: &str, state: &str) -> Option<Result<String, String>> {
    let query = line.strip_prefix("GET /?")?.split(' ').next()?;
    let get = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == k).map(|p| decode(p.1));
    if get("state").as_deref() != Some(state) {
        return None;
    }
    get("code").map(Ok).or_else(|| get("error").map(Err))
}
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        out.push(hex.unwrap_or(b[i]));
        i += if hex.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form(fields: &[(&str, &str)]) -> String {
    fields.iter().filter(|f| !f.1.is_empty()).map(|(k, v)| format!("{k}={}", encode(v))).collect::<Vec<_>>().join("&")
}
pub fn exchange(id: &str, secret: &str, code: &str, proof: &str, port: u16) -> String {
    form(&[("grant_type", "authorization_code"), ("client_id", id), ("client_secret", secret), ("code", code), ("code_verifier", proof), ("redirect_uri", &home(port))])
}
pub fn refresh(id: &str, secret: &str, token: &str) -> String {
    form(&[("grant_type", "refresh_token"), ("client_id", id), ("client_secret", secret), ("refresh_token", token)])
}
/// The key for the next hour, and the one that brings new ones, if it came along.
pub fn tokens(json: &str) -> Option<(String, Option<String>)> {
    let v: Value = serde_json::from_str(json).ok()?;
    let get = |k: &str| v[k].as_str().filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_graphic())).map(str::to_string);
    Some((get("access_token")?, get("refresh_token")))
}
/// Google no longer accepts the sign-in.
pub fn over(json: &str) -> bool {
    serde_json::from_str::<Value>(json).is_ok_and(|v| v["error"] == "invalid_grant")
}
/// What went wrong, in the words of Google.
pub fn problem(json: &str) -> String {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let text = v["error_description"].as_str().or(v["error"]["message"].as_str()).or(v["error"].as_str()).unwrap_or("");
    text.chars().take(200).collect()
}

/// The calendars that are switched on there.
pub fn calendars(json: &str) -> Vec<String> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let on = |c: &&Value| c["selected"] == true || c["primary"] == true;
    v["items"].as_array().into_iter().flatten().filter(on).filter_map(|c| c["id"].as_str().map(str::to_string)).collect()
}
pub fn events_url(calendar: &str, from: Date, to: Date, page: &str) -> String {
    let next = if page.is_empty() { String::new() } else { format!("&pageToken={}", encode(page)) };
    format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events?singleEvents=true&orderBy=startTime&maxResults=500&timeMin={}T00:00:00Z&timeMax={}T00:00:00Z&fields=nextPageToken,items(status,summary,location,start,end){next}",
        encode(calendar),
        from.key(),
        to.key()
    )
}
/// The events of one page, and the sign of the next.
pub fn events(json: &str, to_local: &dyn Fn(i64) -> i64) -> (Vec<Event>, String) {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let when = |t: &Value| match t["date"].as_str() {
        Some(d) => Some((Date::parse(d)?.at(0), true)),
        None => Some((to_local(moment(t["dateTime"].as_str()?)?), false)),
    };
    let one = |e: &Value| {
        let ((start, all_day), end) = (when(&e["start"])?, when(&e["end"]));
        let text = |k: &str| e[k].as_str().unwrap_or("").replace(['\r', '\n'], " ").trim().to_string();
        (e["status"] != "cancelled").then(|| Event { title: text("summary"), place: text("location"), start, end: end.map_or(start, |e| e.0).max(start), all_day })
    };
    (v["items"].as_array().into_iter().flatten().filter_map(one).collect(), v["nextPageToken"].as_str().unwrap_or("").into())
}
/// `2026-06-03T10:00:00-07:00` in seconds.
fn moment(s: &str) -> Option<i64> {
    let n = |a: usize| s.get(a..a + 2)?.parse::<i64>().ok();
    let t = Date::parse(s.get(..10)?)?.at(0) + n(11)? * 3600 + n(14)? * 60 + n(17)?;
    let zone = s.get(19..)?.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let off = || Some(zone.get(1..3)?.parse::<i64>().ok()? * 3600 + zone.get(4..6)?.parse::<i64>().ok()? * 60);
    match zone.get(..1)? {
        "Z" | "z" => Some(t),
        "+" => Some(t - off()?),
        "-" => Some(t + off()?),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_file_of_a_client_is_read() {
        let id = "12-ab.apps.googleusercontent.com";
        assert_eq!(client(&format!(r#"{{"installed":{{"client_id":"{id}","client_secret":"s"}}}}"#)), Client::Ready { id: id.into(), secret: "s".into() });
        assert_eq!((client(r#"{"web":{"client_id":"x"}}"#), client("nothing")), (Client::Web, Client::Nothing));
    }
    #[test]
    fn the_proof_is_that_of_the_standard() {
        // RFC 7636, appendix B.
        let sum = "13d31e961a1ad8ec2f16b10c4c982e0876a878ad6df144566ee1894acb70f9c3";
        assert_eq!(challenge(sum), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let u = consent("1-a.apps.googleusercontent.com", 9004, sum, "s1");
        assert!(u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A9004&") && u.contains("&state=s1&"), "{u}");
        assert!(is_id("1-a.apps.googleusercontent.com") && !is_id("a b.apps.googleusercontent.com") && !is_id("x"));
    }
    #[test]
    fn only_the_right_answer_counts() {
        assert_eq!(answer("GET /?state=s1&code=4%2F0Ab HTTP/1.1", "s1"), Some(Ok("4/0Ab".into())));
        assert_eq!(answer("GET /?state=other&code=4 HTTP/1.1", "s1"), None);
        assert_eq!(answer("GET /favicon.ico HTTP/1.1", "s1"), None);
        assert_eq!(answer("GET /?error=access_denied&state=s1 HTTP/1.1", "s1"), Some(Err("access_denied".into())));
        assert_eq!(refresh("i", "", "a/b"), "grant_type=refresh_token&client_id=i&refresh_token=a%2Fb");
    }
    #[test]
    fn answers_are_read() {
        assert_eq!(tokens(r#"{"access_token":"a","refresh_token":"r","expires_in":3599}"#), Some(("a".into(), Some("r".into()))));
        assert_eq!(tokens(r#"{"access_token":"a\nb"}"#), None);
        assert!(over(r#"{"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#) && !over("no"));
        assert_eq!(problem(r#"{"error":{"message":"API not enabled"}}"#), "API not enabled");
        assert_eq!(calendars(r#"{"items":[{"id":"me","primary":true},{"id":"on","selected":true},{"id":"off"}]}"#), ["me", "on"]);
    }
    #[test]
    fn events_are_in_local_time() {
        let json = r#"{"nextPageToken":"p2","items":[
            {"status":"confirmed","summary":"Call","location":"Here","start":{"dateTime":"2026-06-03T10:00:00-07:00"},"end":{"dateTime":"2026-06-03T18:00:00.000Z"}},
            {"summary":"Trip","start":{"date":"2026-06-04"},"end":{"date":"2026-06-06"}},
            {"status":"cancelled","start":{"date":"2026-06-04"},"end":{"date":"2026-06-05"}}]}"#;
        let (v, next) = events(json, &|t| t + 3600);
        let day = Date::new(2026, 6, 3);
        assert_eq!((v.len(), next.as_str()), (2, "p2"));
        assert_eq!((v[0].start, v[0].end, v[0].all_day), (day.at(18 * 60), day.at(19 * 60), false));
        assert_eq!((v[1].start, v[1].end, v[1].all_day), (day.at(24 * 60), day.at(72 * 60), true));
        assert!(events_url("a@b", day, day.add(1), "p 2").contains("/calendars/a%40b/events?") && events("", &|t| t).0.is_empty());
    }
}
