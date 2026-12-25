//! The words of a song and when each line is sung. They come from LRCLIB, in the LRC format.
use crate::search::encode;
use serde_json::Value;

/// What is asked for, and nothing else: the service learns no more than this about whoever listens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub seconds: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Seconds from the start of the song.
    pub at: f64,
    /// Empty while nobody sings.
    pub text: String,
}

impl Song {
    /// `None` if this is not a song that could be found: without an artist or a length it may be anything.
    pub fn new(title: &str, artist: &str, seconds: f64) -> Option<Song> {
        let (title, artist) = (title.trim(), artist.trim());
        let fits = !title.is_empty() && !artist.is_empty() && (1.0..=3600.0).contains(&seconds);
        fits.then(|| Song { title: title.into(), artist: artist.into(), seconds: seconds.round() as u32 })
    }
    /// Where to ask, the most exact first. Players add things to a title that the name of the song does not have.
    pub fn addresses(&self) -> Vec<String> {
        let url = |t: &str, a: &str| format!("https://lrclib.net/api/get?track_name={}&artist_name={}&duration={}", encode(t), encode(a), self.seconds);
        let mut v = vec![url(&self.title, &self.artist)];
        let plain = url(plain(&self.title), self.artist.split([',', ';']).next().unwrap_or("").trim());
        if plain != v[0] {
            v.push(plain);
        }
        v
    }
}
/// `Song - Remastered 2011` and `Song (feat. Somebody)` without what is added.
fn plain(title: &str) -> &str {
    let added = |s: &str| {
        let s = s.to_lowercase();
        ["remaster", "feat.", "ft.", "with ", "radio edit", "single version", "album version", "mono", "stereo"].iter().any(|w| s.contains(w))
    };
    let cut = [" - ", " (", " ["].iter().filter_map(|m| title.find(m)).filter(|i| *i > 0 && added(&title[*i..])).min();
    title[..cut.unwrap_or(title.len())].trim()
}

/// The lines in an answer of LRCLIB; none if it knows only the words, or if nobody sings.
pub fn answer(json: &str) -> Vec<Line> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    v.get("syncedLyrics").and_then(|s| s.as_str()).map(lines).unwrap_or_default()
}
/// More than any song has.
const MOST: usize = 2000;
pub fn lines(lrc: &str) -> Vec<Line> {
    let (mut out, mut offset) = (vec![], 0.0);
    for row in lrc.lines().take(MOST) {
        let (mut rest, mut times) = (row.trim(), vec![]);
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(t) = time(tag) {
                times.push(t);
            } else if let Some(ms) = tag.strip_prefix("offset:").and_then(|o| o.trim().parse::<f64>().ok()) {
                offset = ms / 1000.0;
            } else if times.is_empty() {
                // Who wrote it, and the like.
                rest = "";
                break;
            } else {
                break;
            }
            rest = after.trim_start();
        }
        let text = words(rest);
        out.extend(times.into_iter().map(|at| Line { at, text: text.clone() }));
    }
    // A positive offset means that everything comes sooner.
    out.iter_mut().for_each(|l| l.at = (l.at - offset).max(0.0));
    out.retain(|l| l.at.is_finite());
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    out.truncate(MOST);
    if out.iter().all(|l| l.text.is_empty()) {
        out.clear();
    }
    out
}
/// `03:25.40` in seconds.
fn time(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    (digits(m) && digits(s)).then_some(())?;
    Some(m.parse::<u32>().ok()? as f64 * 60.0 + s.parse::<f64>().ok()?)
}
/// Without the times some files have for every word.
fn words(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some((before, tag, after)) = rest.split_once('<').and_then(|(b, r)| r.split_once('>').map(|(t, a)| (b, t, a))) {
        out.push_str(before);
        if time(tag).is_none() {
            out.push_str(&format!("<{tag}>"));
        }
        rest = after;
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Which line is sung at `now`; `None` before the first.
pub fn current(lines: &[Line], now: f64) -> Option<usize> {
    lines.partition_point(|l| l.at <= now).checked_sub(1)
}
/// How long until another line is, in seconds.
pub fn next(lines: &[Line], now: f64) -> Option<f64> {
    lines.get(lines.partition_point(|l| l.at <= now)).map(|l| l.at - now)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(v: &[Line]) -> Vec<(f64, &str)> {
        v.iter().map(|l| (l.at, l.text.as_str())).collect()
    }
    #[test]
    fn reads_what_lrclib_sends() {
        let v = answer(r#"{"id":1,"instrumental":false,"plainLyrics":"One\nTwo","syncedLyrics":"[00:01.50] One\n[00:04.00]\n[01:02.25] Two"}"#);
        assert_eq!(at(&v), [(1.5, "One"), (4.0, ""), (62.25, "Two")]);
        for none in [r#"{"instrumental":true,"syncedLyrics":null}"#, r#"{"plainLyrics":"One"}"#, r#"{"syncedLyrics":7}"#, "[]", "", "<html>"] {
            assert!(answer(none).is_empty(), "{none}");
        }
    }
    #[test]
    fn other_ways_to_write_the_same() {
        let v = lines("[ar:Somebody]\n[00:10.00][00:30.00] Again\n[00:20] <00:20.10>In <00:20.90>between <3\nno time\n");
        assert_eq!(at(&v), [(10.0, "Again"), (20.0, "In between <3"), (30.0, "Again")]);
        assert_eq!(at(&lines("[offset:+500]\n[00:10.00] Sooner\n[00:00.20] First")), [(0.0, "First"), (9.5, "Sooner")]);
        assert_eq!(at(&lines("[00:01.00] [Chorus] La")), [(1.0, "[Chorus] La")]);
        assert!(lines("[00:01.00]\n[00:02.00] ").is_empty(), "only silence");
    }
    #[test]
    fn nothing_odd_breaks_it() {
        for odd in ["[", "]", "[]", "[:]", "[1:]", "[-1:-2]x", "[99999999999:00]x", "[00:1.2.3]x", "[nan:inf]x", "[offset:nan]\n[0:1]x", "<", "[0:1]<é", "[ł:ż]ó"] {
            let v = lines(odd);
            assert!(v.iter().all(|l| l.at.is_finite()), "{odd}");
        }
        assert!(lines(&"[00:01.00][00:02.00]x\n".repeat(5000)).len() <= MOST);
    }
    #[test]
    fn the_line_for_a_moment() {
        let v = lines("[00:02.00] a\n[00:05.00] b");
        assert_eq!([0.0, 2.0, 4.9, 5.0, 99.0].map(|t| current(&v, t)), [None, Some(0), Some(0), Some(1), Some(1)]);
        assert_eq!([0.0, 2.0, 5.0].map(|t| next(&v, t)), [Some(2.0), Some(3.0), None]);
        assert_eq!((current(&[], 1.0), next(&[], 1.0)), (None, None));
    }
    #[test]
    fn asks_for_the_song_and_nothing_more() {
        let s = Song::new(" Água & Sal - Remastered 2011 ", "Ana, Bia", 200.4).unwrap();
        let v = s.addresses();
        assert_eq!(v.len(), 2);
        assert_eq!(v[1], format!("https://lrclib.net/api/get?track_name={}&artist_name=Ana&duration=200", encode("Água & Sal")));
        assert!(v.iter().all(|u| u.matches('&').count() == 2), "nothing in a title can add to the question");
        assert_eq!(Song::new("Song", "Ana", 200.0).unwrap().addresses().len(), 1);
        for (t, a, n) in [("", "Ana", 9.0), ("Song", " ", 9.0), ("Song", "Ana", 0.0), ("Song", "Ana", 7200.0), ("Song", "Ana", f64::NAN)] {
            assert!(Song::new(t, a, n).is_none());
        }
    }
    #[test]
    fn only_what_players_add_is_left_out() {
        let same = ["Song - Part Two", "(I Can't Get No) Satisfaction", "Song (Live)", "Song"];
        assert_eq!(same.map(plain), same);
        assert_eq!(["Song (feat. Bia) - Remastered", "Song - 2009 Remaster", "Song [ft. Bia]"].map(plain), ["Song"; 3]);
    }
}
