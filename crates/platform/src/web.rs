//! Fetching documents.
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

/// Not much more than this is read, whatever the server sends.
const LIMIT: usize = 8 << 20;

/// What a server said, whether or not it had what was asked for.
pub struct Answer {
    pub code: u32,
    pub text: String,
    /// It wants to be left alone for so many seconds.
    pub wait: Option<u32>,
}

pub fn get(url: &str) -> Result<String> {
    let a = ask(url)?;
    if a.code != 200 {
        return Err(Error::new(HRESULT(0x8019_0000u32 as i32 | a.code as i32), format!("HTTP {}", a.code)));
    }
    Ok(a.text)
}
pub fn ask(url: &str) -> Result<Answer> {
    send(&Ask { method: "GET", url, headers: "", body: "" })
}
/// A question with more to it than an address.
pub struct Ask<'a> {
    pub method: &'a str,
    pub url: &'a str,
    /// Each ends with a line break. With any, no other address is followed to: they may hold a key.
    pub headers: &'a str,
    pub body: &'a str,
}
pub fn send(a: &Ask) -> Result<Answer> {
    let url = a.url;
    unsafe {
        let wide: Vec<u16> = url.encode_utf16().collect();
        let mut u = URL_COMPONENTS { dwStructSize: size_of::<URL_COMPONENTS>() as u32, dwHostNameLength: u32::MAX, dwUrlPathLength: u32::MAX, ..Default::default() };
        WinHttpCrackUrl(&wide, 0, &mut u)?;
        // Nothing the shell fetches has a reason to travel unencrypted.
        let tested = cfg!(test) && url.starts_with("http://127.0.0.1:");
        if u.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS && !tested {
            return Err(E_INVALIDARG.into());
        }
        let host = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszHostName.0, u.dwHostNameLength as usize));
        let path = HSTRING::from_wide(std::slice::from_raw_parts(u.lpszUrlPath.0, wide.as_ptr_range().end.offset_from(u.lpszUrlPath.0) as usize));
        let agent = HSTRING::from(concat!("Smooth/", env!("CARGO_PKG_VERSION")));
        let s = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(s.0, 5000, 5000, 5000, 10000)?;
        // No compression: with it, reading fails on some machines, and the documents are small.
        let c = Handle::new(WinHttpConnect(s.0, &host, u.nPort, 0))?;
        let r = Handle::new(WinHttpOpenRequest(c.0, &HSTRING::from(a.method), &path, None, None, std::ptr::null(), if tested { Default::default() } else { WINHTTP_FLAG_SECURE }))?;
        if !a.headers.is_empty() || !a.body.is_empty() {
            WinHttpSetOption(Some(r.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes()))?;
        }
        let headers: Vec<u16> = a.headers.encode_utf16().collect();
        let (body, n) = (a.body.as_bytes(), a.body.len() as u32);
        WinHttpSendRequest(r.0, (!headers.is_empty()).then_some(&headers), (n > 0).then_some(body.as_ptr() as _), n, n, 0)?;
        WinHttpReceiveResponse(r.0, std::ptr::null_mut())?;
        let number = |what: u32| -> Result<u32> {
            let (mut v, mut n) = (0u32, 4u32);
            WinHttpQueryHeaders(r.0, what | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut v as *mut _ as _), &mut n, std::ptr::null_mut())?;
            Ok(v)
        };
        let code = number(WINHTTP_QUERY_STATUS_CODE)?;
        let wait = number(WINHTTP_QUERY_RETRY_AFTER).ok();
        let mut out = vec![];
        let mut b = [0u8; 16384];
        loop {
            let mut n = 0;
            WinHttpReadData(r.0, b.as_mut_ptr() as _, b.len() as u32, &mut n)?;
            if n == 0 || out.len() > LIMIT {
                break;
            }
            out.extend_from_slice(&b[..n as usize]);
        }
        Ok(Answer { code, text: String::from_utf8_lossy(&out).into_owned(), wait })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    /// Answers one question and gives back what it was.
    fn once(answer: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/a?b=c%3Ad", l.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let (mut all, mut b) = (vec![], [0u8; 4096]);
            while let Ok(n) = s.read(&mut b) {
                all.extend_from_slice(&b[..n]);
                if n == 0 {
                    break;
                }
            }
            let _ = s.write_all(answer.as_bytes());
            String::from_utf8_lossy(&all).into_owned()
        });
        (url, t)
    }
    #[test]
    fn says_exactly_what_it_is_told() {
        let (url, t) = once("HTTP/1.1 429 Slow\r\nRetry-After: 7\r\nContent-Length: 2\r\nConnection: close\r\n\r\nno");
        let a = send(&Ask { method: "PUT", url: &url, headers: "Authorization: Bearer x\r\n", body: "" }).unwrap();
        assert_eq!((a.code, a.text.as_str(), a.wait), (429, "no", Some(7)));
        let q = t.join().unwrap();
        assert!(q.starts_with("PUT /a?b=c%3Ad HTTP/1.1\r\n") && q.contains("\r\nAuthorization: Bearer x\r\n"), "{q}");
        assert!(q.contains("\r\nContent-Length: 0\r\n"), "servers refuse a PUT without it: {q}");

        let (url, t) = once("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        let a = send(&Ask { method: "POST", url: &url, headers: "Content-Type: text/plain\r\n", body: "a=b" }).unwrap();
        assert_eq!((a.code, a.text.as_str(), a.wait), (200, "ok", None));
        let q = t.join().unwrap();
        assert!(q.contains("\r\nContent-Length: 3\r\n") && q.ends_with("\r\n\r\na=b"), "{q}");
    }
    #[test]
    fn a_key_goes_nowhere_else() {
        let (url, t) = once("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        let a = send(&Ask { method: "GET", url: &url, headers: "Authorization: Bearer x\r\n", body: "" }).unwrap();
        assert_eq!(a.code, 302);
        t.join().unwrap();
        assert!(get("http://example.com/").is_err(), "nothing travels unencrypted");
    }
}
