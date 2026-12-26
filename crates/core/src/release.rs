//! Published versions: what GitHub lists, and which of them is newer. Fetching one is up to `atualizar-smooth.cmd`.
use crate::date::Date;
use serde_json::Value;
use std::fmt;

/// Where they are published, for people and for programs.
pub const PAGE: &str = "https://github.com/Pedrohcbx/smooth-mex/releases";
pub const LIST: &str = "https://api.github.com/repos/Pedrohcbx/smooth-mex/releases?per_page=20";
/// Without these there is nothing the script could put in place, or compare.
const FILES: [&str; 2] = ["smooth.exe", "SHA256SUMS.txt"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);
impl Version {
    /// `0.5.0`, also with a `v` in front. Digits and dots only: it becomes an argument of a script.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.strip_prefix('v').unwrap_or(s);
        let mut n = s.split('.').map(|p| p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok()).flatten());
        let v = Version(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
    /// The one that is running.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}
/// The version with the commit it was built from, as test builds share their number. Only builds of the workflow know it.
pub fn build() -> String {
    let commit = option_env!("GITHUB_SHA").and_then(|s| s.get(..7)).map_or(String::new(), |s| format!(" · {s}"));
    format!("{}{commit}", Version::own())
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub day: Option<Date>,
}

/// The answer of `LIST`, newest first. `None` if it is no list at all.
pub fn read(json: &str) -> Option<Vec<Release>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let mut all: Vec<Release> = v.as_array()?.iter().filter_map(one).collect();
    all.sort_by_key(|r| std::cmp::Reverse(r.version));
    all.dedup_by_key(|r| r.version);
    Some(all)
}
fn one(v: &Value) -> Option<Release> {
    let is = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    let files: Vec<&str> = v.get("assets")?.as_array()?.iter().filter_map(|a| a.get("name")?.as_str()).collect();
    if is("draft") || is("prerelease") || !FILES.iter().all(|f| files.contains(f)) {
        return None;
    }
    let day = v.get("published_at").and_then(Value::as_str).and_then(|t| Date::parse(t.get(..10)?));
    Some(Release { version: Version::parse(v.get("tag_name")?.as_str()?)?, day })
}

/// The newest one, if it is newer than `own`.
pub fn newer(all: &[Release], own: Version) -> Option<Version> {
    all.iter().map(|r| r.version).max().filter(|v| *v > own)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(Version::parse("v0.5.0"), Some(Version(0, 5, 0)));
        assert_eq!(Version::parse("0.10.2").unwrap().to_string(), "0.10.2");
        assert!(Version(0, 10, 0) > Version(0, 9, 9));
        for s in ["", "v", "0.5", "0.5.0.1", "0.5.0-beta", "0.5.+1", "0..1", "0.5.0 & calc", "vv0.5.0", "99999999999.0.0"] {
            assert_eq!(Version::parse(s), None, "{s}");
        }
        assert!(Version::own() > Version::default());
    }

    #[test]
    fn a_list() {
        let files = r#""assets":[{"name":"smooth.exe"},{"name":"SHA256SUMS.txt"}]"#;
        let json = format!(
            r#"[{{"tag_name":"v0.5.0","published_at":"2026-12-25T21:10:15Z",{files}}},
                {{"tag_name":"v0.6.0","published_at":null,{files}}},
                {{"tag_name":"v0.9.0","draft":true,{files}}},
                {{"tag_name":"v0.8.0","prerelease":true,{files}}},
                {{"tag_name":"v0.7.0","assets":[{{"name":"smooth.exe"}}]}},
                {{"tag_name":"nightly",{files}}}, 7]"#
        );
        let all = read(&json).unwrap();
        assert_eq!(all, [Release { version: Version(0, 6, 0), day: None }, Release { version: Version(0, 5, 0), day: Some(Date::new(2026, 12, 25)) }]);
        assert_eq!(newer(&all, Version(0, 5, 0)), Some(Version(0, 6, 0)));
        assert_eq!(newer(&all, Version(0, 6, 0)), None);
        assert_eq!(newer(&[], Version(0, 6, 0)), None);
        assert_eq!(read("[]"), Some(vec![]));
        assert_eq!(read(r#"{"message":"API rate limit exceeded"}"#), None);
        assert_eq!(read("<html>"), None);
    }
}
