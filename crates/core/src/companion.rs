//! What Smooth and its companion say to each other: one JSON object per line. The other side is `companion/src/protocol.ts`; the
//! examples in `companion/test/messages.json` are tried on both. What is not exactly as described here is dropped.
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const VERSION: u64 = 1;
/// The longest line, in bytes.
pub const MAX: usize = 64 * 1024;
/// More messages than this in one second end the connection.
const RATE: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Off,
    Connecting,
    Ready,
    NeedsLogin,
    Error,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum FromNode {
    Hello { key: String },
    State { name: String, state: Phase, code: Option<String> },
    Data { name: String, data: Map<String, Value> },
    Result { id: u32, ok: bool, code: Option<String> },
    SecretGet { id: u32, name: String, key: String },
    SecretSet { name: String, key: String, value: String },
    SecretDelete { name: String, key: String },
    Pong { id: u32 },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ToNode {
    Welcome { on: Vec<String> },
    Enable { name: String },
    Disable { name: String },
    Action { id: u32, name: String, action: String, args: Map<String, Value> },
    Secret { id: u32, value: Option<String> },
    Ping { id: u32 },
    Bye,
}

/// Names of integrations and actions, codes of errors, keys of secrets.
fn word(t: &str) -> bool {
    (1..=32).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The message in a line, or nothing if there is anything wrong with it.
pub fn parse(line: &[u8]) -> Option<FromNode> {
    let mut v: Value = serde_json::from_slice(line).ok()?;
    if v.as_object_mut()?.shift_remove("v")?.as_u64() != Some(VERSION) {
        return None;
    }
    let m: FromNode = serde_json::from_value(v).ok()?;
    let good = match &m {
        FromNode::Hello { key } => key.len() <= 128,
        FromNode::State { name, code, .. } => word(name) && code.as_deref().is_none_or(word),
        FromNode::Data { name, .. } => word(name),
        FromNode::Result { id, code, .. } => *id > 0 && code.as_deref().is_none_or(word),
        FromNode::SecretGet { id, name, key } => *id > 0 && word(name) && word(key),
        FromNode::SecretSet { name, key, value } => word(name) && word(key) && value.len() <= 8192,
        FromNode::SecretDelete { name, key } => word(name) && word(key),
        FromNode::Pong { id } => *id > 0,
    };
    good.then_some(m)
}
/// The line for a message, with its end.
pub fn format(m: &ToNode) -> Vec<u8> {
    let mut v = serde_json::to_value(m).unwrap_or_default();
    if let Some(o) = v.as_object_mut() {
        o.insert("v".into(), VERSION.into());
    }
    let mut b = v.to_string().into_bytes();
    b.push(b'\n');
    b
}

/// The first line to the companion, by way of its standard input. `folder`: the one it may write to.
pub fn greeting(pipe: &str, key: &str, folder: Option<&str>) -> String {
    serde_json::json!({ "pipe": pipe, "key": key, "folder": folder }).to_string() + "\n"
}

/// Nobody honest sends that much.
#[derive(Debug, PartialEq)]
pub struct TooMuch;

/// Cuts what arrives into lines, and counts them.
#[derive(Default)]
pub struct Lines {
    rest: Vec<u8>,
    second: u64,
    count: u32,
}
impl Lines {
    /// The lines that are complete now. `now`: seconds of any clock.
    pub fn push(&mut self, now: u64, b: &[u8]) -> Result<Vec<Vec<u8>>, TooMuch> {
        self.rest.extend_from_slice(b);
        let mut out = vec![];
        let mut from = 0;
        while let Some(n) = self.rest[from..].iter().position(|b| *b == b'\n') {
            if n > MAX {
                return Err(TooMuch);
            }
            out.push(self.rest[from..from + n].to_vec());
            from += n + 1;
        }
        self.rest.drain(..from);
        if self.second != now {
            (self.second, self.count) = (now, 0);
        }
        self.count += out.len() as u32;
        if self.rest.len() > MAX || self.count > RATE {
            Err(TooMuch)
        } else {
            Ok(out)
        }
    }
}

/// When to start it again after it fell over. Seconds of any clock.
#[derive(Default)]
pub struct Falls(Vec<u64>);
impl Falls {
    /// How many seconds to wait, or `None`: it has fallen too often, and the user decides.
    pub fn next(&mut self, now: u64) -> Option<u64> {
        self.0.retain(|t| now.saturating_sub(*t) < 600);
        self.0.push(now);
        [1, 5, 30].get(self.0.len() - 1).copied()
    }
    pub fn forget(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn examples(who: &str, kind: &str) -> Vec<Value> {
        let v: Value = serde_json::from_str(include_str!("../../../companion/test/messages.json")).unwrap();
        v[who][kind].as_array().unwrap().clone()
    }
    #[test]
    fn the_examples_of_what_it_says() {
        for m in examples("from_node", "good") {
            assert!(parse(m.to_string().as_bytes()).is_some(), "{m}");
        }
        for m in examples("from_node", "bad") {
            assert_eq!(parse(m.to_string().as_bytes()), None, "{m}");
        }
        for t in ["", "{", "\u{feff}{}", r#"{"v":1,"type":"pong","id":1} x"#] {
            assert_eq!(parse(t.as_bytes()), None);
        }
        assert_eq!(parse(b"{\"v\":1,\"type\":\"hello\",\"key\":\"\xff\"}"), None);
        let long = serde_json::json!({ "v": 1, "type": "secret-set", "name": "a", "key": "b", "value": "x".repeat(8193) });
        assert_eq!(parse(long.to_string().as_bytes()), None);
        let deep = format!(r#"{{"v":1,"type":"data","name":"a","data":{{"x":{}{}}}}}"#, "[".repeat(5000), "]".repeat(5000));
        assert_eq!(parse(deep.as_bytes()), None);
    }
    #[test]
    fn what_we_say_looks_like_the_examples() {
        let args = |v: Value| v.as_object().unwrap().clone();
        let ours = [
            ToNode::Welcome { on: vec![] },
            ToNode::Welcome { on: vec!["test".into(), "spotify".into()] },
            ToNode::Enable { name: "test".into() },
            ToNode::Disable { name: "test".into() },
            ToNode::Action { id: 7, name: "spotify".into(), action: "like".into(), args: Map::new() },
            ToNode::Action { id: u32::MAX, name: "test".into(), action: "time".into(), args: args(serde_json::json!({ "a": [1, null, "ł"] })) },
            ToNode::Secret { id: 1, value: None },
            ToNode::Secret { id: 1, value: Some("token".into()) },
            ToNode::Ping { id: 3 },
            ToNode::Bye,
        ];
        let theirs = examples("to_node", "good");
        assert_eq!(ours.len(), theirs.len());
        for (a, b) in ours.iter().zip(theirs) {
            let line = format(a);
            assert_eq!(line.iter().position(|b| *b == b'\n'), Some(line.len() - 1));
            assert_eq!(serde_json::from_slice::<Value>(&line).unwrap(), b);
        }
    }
    #[test]
    fn lines_arrive_in_pieces() {
        let mut l = Lines::default();
        assert_eq!(l.push(0, b"on"), Ok(vec![]));
        assert_eq!(l.push(0, b"e\ntwo\n\nth"), Ok(vec![b"one".to_vec(), b"two".to_vec(), vec![]]));
        assert_eq!(l.push(0, b"ree\n"), Ok(vec![b"three".to_vec()]));
    }
    #[test]
    fn too_long_or_too_many_end_it() {
        let x = vec![b'x'; MAX];
        assert!(Lines::default().push(0, &[&x[..], b"\n"].concat()).is_ok());
        assert_eq!(Lines::default().push(0, &[&x[..], b"x"].concat()), Err(TooMuch));
        assert_eq!(Lines::default().push(0, &[&x[..], b"x\n"].concat()), Err(TooMuch));
        let mut l = Lines::default();
        assert!(l.push(1, &b"\n".repeat(100)).is_ok() && l.push(2, &b"\n".repeat(100)).is_ok());
        assert_eq!(l.push(2, b"\n"), Err(TooMuch));
    }
    #[test]
    fn it_is_not_started_again_for_ever() {
        let mut f = Falls::default();
        assert_eq!([f.next(0), f.next(10), f.next(20), f.next(60), f.next(70)], [Some(1), Some(5), Some(30), None, None]);
        assert_eq!(f.next(700), Some(1));
        f.forget();
        assert_eq!(f.next(701), Some(1));
    }
}
