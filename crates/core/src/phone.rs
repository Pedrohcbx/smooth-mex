//! What a paired iPhone may ask of this computer. `companion/src/iphone` lets it in; here is decided what is done.
use crate::stash::{StashItem, StashKind};
use serde_json::{Map, Value};

/// How long there is to stop what a phone has asked for.
pub const COUNTDOWN: u64 = 30;
/// A text has to fit into one message to the companion, with room for the rest of it.
const TEXT: usize = crate::companion::MAX - 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Lock,
    Sleep,
    Restart,
    ShutDown,
    Cancel,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Do {
    ClipGet,
    ClipSet(String),
    Battery(u8),
    Toggle,
    Next,
    Previous,
    Power(Power),
    /// So many files have arrived.
    FilePut(u32),
    FileGet,
    Paired,
    /// Somebody was turned away.
    Refused,
}
impl Do {
    /// For the log: never what was in it.
    pub fn name(&self) -> &'static str {
        match self {
            Do::ClipGet => "clip-get",
            Do::ClipSet(_) => "clip-set",
            Do::Battery(_) => "battery",
            Do::Toggle => "music-toggle",
            Do::Next => "music-next",
            Do::Previous => "music-previous",
            Do::Power(Power::Lock) => "power-lock",
            Do::Power(Power::Sleep) => "power-sleep",
            Do::Power(Power::Restart) => "power-restart",
            Do::Power(Power::ShutDown) => "power-shut-down",
            Do::Power(Power::Cancel) => "power-cancel",
            Do::FilePut(_) => "file-put",
            Do::FileGet => "file-get",
            Do::Paired => "paired",
            Do::Refused => "refused",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    /// 0: nobody waits for an answer.
    pub id: u32,
    pub device: String,
    pub what: Do,
}

/// The name of a phone comes from the phone.
fn plain(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).unwrap_or("").chars().filter(|c| !c.is_control()).take(40).collect()
}
pub fn asked(m: &Map<String, Value>) -> Option<Asked> {
    let number = |k: &str, most: u64| m.get(k)?.as_u64().filter(|n| *n <= most);
    let what = match m.get("do")?.as_str()? {
        "clip-get" => Do::ClipGet,
        "clip-set" => Do::ClipSet(m.get("text")?.as_str().filter(|t| !t.is_empty())?.to_string()),
        "battery" => Do::Battery(number("level", 100)? as u8),
        "music-toggle" => Do::Toggle,
        "music-next" => Do::Next,
        "music-previous" => Do::Previous,
        "power-lock" => Do::Power(Power::Lock),
        "power-sleep" => Do::Power(Power::Sleep),
        "power-restart" => Do::Power(Power::Restart),
        "power-shut-down" => Do::Power(Power::ShutDown),
        "power-cancel" => Do::Power(Power::Cancel),
        "file-put" => Do::FilePut(number("count", 10_000)? as u32),
        "file-get" => Do::FileGet,
        "paired" => Do::Paired,
        "refused" => Do::Refused,
        _ => return None,
    };
    Some(Asked { id: number("id", u32::MAX as u64)? as u32, device: plain(m.get("device")), what })
}

/// The phones that are paired: what the companion calls them, and their names.
pub fn devices(m: &Map<String, Value>) -> Option<Vec<(String, String)>> {
    let one = |d: &Value| Some((d.get("id")?.as_str()?.chars().take(32).collect(), plain(d.get("name"))));
    Some(m.get("devices")?.as_array()?.iter().filter_map(one).take(8).collect())
}

/// The text copied last, or why there is none for the phone.
pub fn last_text(items: &[StashItem]) -> Result<String, &'static str> {
    match items.iter().max_by_key(|i| i.at).map(|i| &i.kind) {
        None => Err("nothing-there"),
        Some(StashKind::Text(t)) if serde_json::to_string(t).map_or(0, |t| t.len()) <= TEXT => Ok(t.clone()),
        Some(StashKind::Text(_)) => Err("too-large"),
        // Codes from messages included: they were on the phone already.
        Some(_) => Err("not-a-text"),
    }
}

/// A line of the log. The name has no line breaks, and its quotes are not mistaken for the end of it.
pub fn line(time: &str, a: &Asked, went: Result<(), &str>) -> String {
    let device = a.device.replace('"', "'");
    format!("{time} \"{device}\" {} {}\n", a.what.name(), went.err().unwrap_or("ok"))
}
/// The log without its first half, once it is too long.
pub fn trim(log: &str) -> Option<&str> {
    if log.len() < 256 * 1024 {
        return None;
    }
    let half = log.as_bytes()[log.len() / 2..].iter().position(|b| *b == b'\n')?;
    Some(&log[log.len() / 2 + half + 1..])
}

/// The dark squares of a QR code, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Qr {
    pub side: usize,
    pub dark: Vec<bool>,
}
pub fn qr(text: &str) -> Option<Qr> {
    let q = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium).ok()?;
    let n = q.size();
    Some(Qr { side: n as usize, dark: (0..n * n).map(|i| q.get_module(i % n, i / n)).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(t: &str) -> Option<Asked> {
        asked(serde_json::from_str::<Value>(t).unwrap().as_object().unwrap())
    }
    #[test]
    fn only_what_is_on_the_list() {
        let a = ask(r#"{"do":"clip-set","id":3,"device":"My\niPhone","text":"hi"}"#).unwrap();
        assert_eq!(a, Asked { id: 3, device: "MyiPhone".into(), what: Do::ClipSet("hi".into()) });
        assert_eq!(ask(r#"{"do":"battery","id":1,"device":"","level":80}"#).unwrap().what, Do::Battery(80));
        for bad in [
            r#"{"do":"run","id":1}"#,
            r#"{"id":1}"#,
            r#"{"do":"clip-get"}"#,
            r#"{"do":"clip-get","id":-1}"#,
            r#"{"do":"clip-set","id":1}"#,
            r#"{"do":"battery","id":1,"level":101}"#,
            r#"{"do":"battery","id":1,"level":"9"}"#,
        ] {
            assert_eq!(ask(bad), None, "{bad}");
        }
        // The log says the same words.
        for w in ["clip-get", "music-toggle", "music-next", "music-previous", "power-lock", "power-sleep", "power-restart", "power-shut-down", "power-cancel", "file-get", "paired", "refused"] {
            assert_eq!(ask(&format!(r#"{{"do":"{w}","id":1}}"#)).unwrap().what.name(), w);
        }
    }
    #[test]
    fn the_last_text() {
        let i = |at, kind| StashItem { id: at as u64, at, pinned: false, kind, picture: None };
        let t = |s: &str| StashKind::Text(s.into());
        assert_eq!(last_text(&[]), Err("nothing-there"));
        assert_eq!(last_text(&[i(1, t("old")), i(5, t("new")), i(3, StashKind::Image("a".into()))]), Ok("new".into()));
        assert_eq!(last_text(&[i(1, t("old")), i(5, StashKind::Files(vec![]))]), Err("not-a-text"));
        assert_eq!(last_text(&[i(1, t(&"\u{1}".repeat(12_000)))]), Err("too-large"));
    }
    #[test]
    fn the_log_has_no_contents() {
        let a = Asked { id: 1, device: "a\"b".into(), what: Do::ClipSet("secret".into()) };
        assert_eq!(line("2026-12-26 10:00", &a, Ok(())), "2026-12-26 10:00 \"a'b\" clip-set ok\n");
        assert_eq!(trim("short"), None);
        let long = "é line\n".repeat(40_000);
        let t = trim(&long).unwrap();
        assert!(t.starts_with("é line\n") && t.len() <= long.len() / 2);
    }
    #[test]
    fn a_code_to_scan() {
        let q = qr(r#"{"url":"http://100.100.100.100:41780","code":"abcdefghijklmnopqrstuvwxyz0"}"#).unwrap();
        assert_eq!(q.dark.len(), q.side * q.side);
        // The square in the corner.
        assert!(q.dark[..7].iter().all(|d| *d) && !q.dark[7]);
        assert_eq!(qr(&"a".repeat(5000)), None);
    }
}
