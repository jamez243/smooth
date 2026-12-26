//! Fetching documents, and new versions of the program.
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Handle> {
        if p.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Handle(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

const LIMIT: usize = 8 << 20;

pub fn get(url: &str) -> Result<String> {
    fetch(url, LIMIT, |_| {}).map(|b| String::from_utf8_lossy(&b).into_owned())
}
/// The server has answered that there is no such thing.
pub fn missing(e: &Error) -> bool {
    e.code() == status(404)
}
fn status(code: u32) -> HRESULT {
    HRESULT(0x8019_0000u32 as i32 | code as i32)
}

/// An answer whose status is known and whose text is still on its way.
struct Reply {
    code: u32,
    request: Handle,
    _connection: Handle,
    _session: Handle,
}
/// Without `open` nothing travels unencrypted. `wait` is how long the server may think, in ms.
fn send(url: &str, headers: &str, body: Option<&str>, open: bool, wait: i32) -> Result<Reply> {
    unsafe {
        let wide: Vec<u16> = url.encode_utf16().collect();
        let mut u = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, ..Default::default() };
        WinHttpCrackUrl(&wide, 0, &mut u)?;
        let secure = u.nScheme == WINHTTP_INTERNET_SCHEME_HTTPS;
        if !secure && !open {
            return Err(E_INVALIDARG.into());
        }
        let host = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszHostName.0, u.dwHostNameLength as usize));
        let path = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszUrlPath.0, wide.as_ptr_range().end.offset_from(u.lpszUrlPath.0) as usize));
        let agent = HSTRING::from(concat!("Smooth/", env!("CARGO_PKG_VERSION")));
        // What is not encrypted stays in the house, so no proxy gets to see it.
        let proxy = if secure { WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY } else { WINHTTP_ACCESS_TYPE_NO_PROXY };
        let s = Handle::new(WinHttpOpen(&agent, proxy, None, None, 0))?;
        WinHttpSetTimeouts(s.0, 5000, 5000, 5000.max(wait / 4), wait)?;
        // No compression: with it, reading fails on some machines, and the documents are small.
        let c = Handle::new(WinHttpConnect(s.0, &host, u.nPort, 0))?;
        let verb = if body.is_some() { w!("POST") } else { w!("GET") };
        let r = Handle::new(WinHttpOpenRequest(c.0, verb, &path, None, None, std::ptr::null(), if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) }))?;
        if !headers.is_empty() {
            // They can hold a key, which is not for whoever the server points to.
            WinHttpSetOption(Some(r.0), WINHTTP_OPTION_REDIRECT_POLICY, Some(&WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_le_bytes()))?;
            WinHttpAddRequestHeaders(r.0, &headers.encode_utf16().collect::<Vec<_>>(), WINHTTP_ADDREQ_FLAG_ADD)?;
        }
        let n = body.map_or(0, |b| b.len() as u32);
        WinHttpSendRequest(r.0, None, body.map(|b| b.as_ptr() as *const c_void), n, n, 0)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
        let (mut code, mut n) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
        Ok(Reply { code, request: r, _connection: c, _session: s })
    }
}
impl Reply {
    fn read(&self, limit: usize, mut so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
        let mut out = vec![];
        let mut b = [0u8; 16384];
        loop {
            let mut n = 0;
            unsafe { WinHttpReadData(self.request.0, b.as_mut_ptr() as _, b.len() as u32, &mut n)? };
            if n == 0 || out.len() > limit {
                return Ok(out);
            }
            out.extend_from_slice(&b[..n as usize]);
            so_far(out.len());
        }
    }
}

/// Not more than about `limit` bytes. `so_far` hears how many there are.
pub fn fetch(url: &str, limit: usize, so_far: impl FnMut(usize)) -> Result<Vec<u8>> {
    let r = send(url, "", None, false, 10000)?;
    if r.code != 200 {
        return Err(Error::new(status(r.code), format!("HTTP {}", r.code)));
    }
    r.read(limit, so_far)
}
/// A call with headers of one's own, for a model: the status and the text, whatever they are.
/// Whether the address may be used without encryption is for `smooth_core::llm::address` to say.
pub fn call(r: &smooth_core::llm::Request) -> Result<(u32, String)> {
    let headers: String = r.headers.iter().map(|(k, v)| format!("{k}: {v}\r\n")).collect();
    // A model on one's own graphics card may have to be loaded first.
    let wait = if r.body.is_some() { 180_000 } else { 15_000 };
    // Never empty, so that no call is sent on to another address.
    let a = send(&r.url, &format!("Accept: application/json\r\n{headers}"), r.body.as_deref(), true, wait)?;
    Ok((a.code, String::from_utf8_lossy(&a.read(LIMIT, |_| {})?).into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::llm::Request;
    use std::io::{Read, Write};
    /// A server for one call: says what it heard.
    fn hear(reply: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/x", l.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let (mut got, mut b) = (String::new(), [0u8; 4096]);
            while !got.contains("\r\n\r\n") || (got.starts_with("POST") && !got.ends_with('}')) {
                let n = s.read(&mut b).unwrap();
                got.push_str(std::str::from_utf8(&b[..n]).unwrap());
            }
            s.write_all(reply.as_bytes()).unwrap();
            got
        });
        (url, t)
    }
    #[test]
    fn a_call_carries_its_headers_and_text() {
        let (url, t) = hear("HTTP/1.1 401 No\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno");
        let r = Request { url, headers: vec![("Authorization", "Bearer k".into())], body: Some("{\"a\":1}".into()) };
        assert_eq!(call(&r).unwrap(), (401, "no".into()));
        let got = t.join().unwrap();
        assert!(got.starts_with("POST /v1/x ") && got.contains("Authorization: Bearer k\r\n") && got.ends_with("{\"a\":1}"), "{got}");
    }
    #[test]
    fn a_key_is_not_sent_on() {
        let (url, t) = hear("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(call(&Request { url, headers: vec![], body: None }).unwrap().0, 302);
        assert!(t.join().unwrap().starts_with("GET "));
        assert!(get("http://127.0.0.1:9/").is_err());
    }
}
