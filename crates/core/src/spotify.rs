//! Signing in to Spotify and saving the song that plays: what is asked for and what the answers mean. The sign-in is the
//! authorization code flow with PKCE, which needs no secret in the program.
use crate::search::encode;
use serde_json::Value;

/// To see which song plays, and to put it into the library. The library itself is never read.
pub const SCOPES: &str = "user-read-currently-playing user-library-modify";
pub const TOKEN: &str = "https://accounts.spotify.com/api/token";
pub const PLAYING: &str = "https://api.spotify.com/v1/me/player/currently-playing";
/// Where the browser comes back to. The port is a free one: Spotify accepts any if the rest is what the user registered.
pub const PATH: &str = "/callback";

/// Is this what Spotify calls a client id? It is no secret, but nothing else belongs into an address.
pub fn is_client(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}
/// Does this app id belong to the Spotify app?
pub fn is_app(id: &str) -> bool {
    id.rsplit('\\').next().is_some_and(|n| n.to_lowercase().starts_with("spotify"))
}

/// Text for addresses out of any bytes, without padding.
pub fn base64url(b: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = c.iter().fold(0u32, |n, b| n << 8 | *b as u32) << (8 * (3 - c.len()));
        out.extend((0..=c.len()).map(|i| LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char));
    }
    out
}

pub fn redirect(port: u16) -> String {
    format!("http://127.0.0.1:{port}{PATH}")
}
/// The page where the user says yes. `challenge` is the hash of a secret that stays here until the end.
pub fn sign_in(client: &str, port: u16, challenge: &str, state: &str) -> String {
    format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={}&scope={}&redirect_uri={}&code_challenge_method=S256&code_challenge={}&state={}",
        encode(client),
        encode(SCOPES),
        encode(&redirect(port)),
        encode(challenge),
        encode(state)
    )
}

#[derive(Clone, Debug, PartialEq)]
pub enum Back {
    Code(String),
    /// The user said no, or Spotify did.
    Refused,
    /// Not the answer that is waited for: another page, or somebody else's sign-in.
    Other,
}
/// What the browser brings back, from the first line of its request.
pub fn came_back(request: &str, state: &str) -> Back {
    let mut line = request.lines().next().unwrap_or("").split(' ');
    let (Some("GET"), Some(target)) = (line.next(), line.next()) else { return Back::Other };
    let Some((PATH, query)) = target.split_once('?') else { return Back::Other };
    let get = |k: &str| query.split('&').find_map(|p| p.split_once('=').filter(|p| p.0 == k)).map(|p| decode(p.1));
    if state.is_empty() || get("state").as_deref() != Some(state) {
        return Back::Other;
    }
    match get("code").filter(|c| !c.is_empty()) {
        Some(c) if get("error").is_none() => Back::Code(c),
        _ => Back::Refused,
    }
}
fn decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        let hex = |k: usize| b.get(k).and_then(|b| (*b as char).to_digit(16));
        match (b[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h << 4 | l) as u8);
                i += 2;
            }
            (b'+', ..) => out.push(b' '),
            (c, ..) => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The question for the first tokens.
pub fn first(client: &str, port: u16, code: &str, verifier: &str) -> String {
    format!("grant_type=authorization_code&client_id={}&code={}&redirect_uri={}&code_verifier={}", encode(client), encode(code), encode(&redirect(port)), encode(verifier))
}
/// The question for a new one, once an hour at the most.
pub fn again(client: &str, refresh: &str) -> String {
    format!("grant_type=refresh_token&client_id={}&refresh_token={}", encode(client), encode(refresh))
}
#[derive(Clone, PartialEq)]
pub struct Tokens {
    pub access: String,
    /// `None`: the one from before stays good.
    pub refresh: Option<String>,
    /// For how many seconds `access` is good.
    pub seconds: u64,
}
pub fn tokens(json: &str) -> Option<Tokens> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |k: &str| v.get(k)?.as_str().filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_graphic())).map(String::from);
    Some(Tokens { access: text("access_token")?, refresh: text("refresh_token"), seconds: v.get("expires_in").and_then(|n| n.as_u64()).unwrap_or(3600).min(86400) })
}
/// Is the sign-in over? It is after 180 days, and when the user takes it back at Spotify.
pub fn is_over(json: &str) -> bool {
    serde_json::from_str::<Value>(json).is_ok_and(|v| matches!(v.get("error").and_then(|e| e.as_str()), Some("invalid_grant" | "invalid_client")))
}

/// What Spotify says is playing, on whichever device.
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    pub uri: String,
    pub title: String,
    pub artists: Vec<String>,
    pub seconds: f64,
}
pub fn playing(json: &str) -> Option<Playing> {
    let v: Value = serde_json::from_str(json).ok()?;
    let i = v.get("item")?;
    let uri = i.get("uri")?.as_str()?;
    // Neither an episode nor a file of one's own.
    let id = uri.strip_prefix("spotify:track:")?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(())?;
    let artists = i.get("artists")?.as_array()?.iter().filter_map(|a| a.get("name")?.as_str()).map(String::from).collect();
    Some(Playing { uri: uri.into(), title: i.get("name")?.as_str()?.into(), artists, seconds: i.get("duration_ms")?.as_f64()? / 1000.0 })
}
impl Playing {
    /// Is it the song on show? The account may be playing something else on a phone, or the song has just changed.
    pub fn is(&self, title: &str, artist: &str, seconds: f64) -> bool {
        let low = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        let artist = low(artist);
        let named = self.artists.iter().map(|a| low(a)).any(|a| !a.is_empty() && (artist == a || artist.split([',', ';', '&']).any(|x| x.trim() == a)));
        low(&self.title) == low(title) && named && (seconds <= 0.0 || (seconds - self.seconds).abs() < 3.0)
    }
}
pub fn library(uri: &str) -> String {
    format!("https://api.spotify.com/v1/me/library?uris={}", encode(uri))
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "0123456789abcdef0123456789ABCDEF";
    #[test]
    fn letters_for_addresses() {
        assert_eq!(["", "f", "fo", "foo", "foob"].map(|s| base64url(s.as_bytes())), ["", "Zg", "Zm8", "Zm9v", "Zm9vYg"]);
        assert_eq!(base64url(&[0xfb, 0xff, 0xfe]), "-__-");
        // From RFC 7636, appendix B.
        let hash = [19, 211, 30, 150, 26, 26, 216, 236, 47, 22, 177, 12, 76, 152, 46, 8, 118, 168, 120, 173, 109, 241, 68, 86, 110, 225, 137, 74, 203, 112, 249, 195];
        assert_eq!(base64url(&hash), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(base64url(&[7; 64]).len(), 86, "a verifier has 43 to 128");
    }
    #[test]
    fn only_client_ids() {
        assert!(is_client(ID));
        for bad in ["", "abc", &ID[1..], "0123456789abcdef0123456789abcdeg", "0123456789abcdef0123456789abcde&"] {
            assert!(!is_client(bad), "{bad}");
        }
        assert!(is_app("Spotify.exe") && is_app("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify") && is_app(r"C:\a\Spotify.exe"));
        assert!(!is_app("MSEdge") && !is_app("") && !is_app(r"C:\Spotify\vlc.exe"));
    }
    #[test]
    fn asks_for_little() {
        let u = sign_in(ID, 5123, "abc", "xyz");
        assert!(u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5123%2Fcallback&") && u.contains("scope=user-read-currently-playing%20user-library-modify&"));
        assert!(!u.contains("secret") && !first(ID, 1, "c", "v").contains("secret") && !again(ID, "r").contains("secret"));
        assert!(again(ID, "a&b=c").ends_with("refresh_token=a%26b%3Dc"));
    }
    #[test]
    fn only_the_answer_that_is_waited_for() {
        let at = |s: &str| came_back(s, "xyz");
        assert_eq!(at("GET /callback?code=a%2Fb%3D&state=xyz HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n"), Back::Code("a/b=".into()));
        assert_eq!(at("GET /callback?error=access_denied&state=xyz HTTP/1.1"), Back::Refused);
        for other in [
            "GET /callback?code=a&state=abc HTTP/1.1",
            "GET /callback?code=a HTTP/1.1",
            "GET /favicon.ico HTTP/1.1",
            "POST /callback?code=a&state=xyz HTTP/1.1",
            "GET /other?code=a&state=xyz H",
            "",
            "GET",
            "GET /callback?%",
            "GET /callback?state=%C3 ",
        ] {
            assert_eq!(at(other), Back::Other, "{other}");
        }
        assert_eq!(came_back("GET /callback?code=a&state= HTTP/1.1", ""), Back::Other);
    }
    #[test]
    fn reads_tokens() {
        let t = tokens(r#"{"access_token":"A","token_type":"Bearer","expires_in":3600,"refresh_token":"R"}"#).unwrap();
        assert!(t.access == "A" && t.refresh.as_deref() == Some("R") && t.seconds == 3600);
        assert!(tokens(r#"{"access_token":"A"}"#).unwrap().refresh.is_none());
        // A line break would add a header of its own.
        for bad in ["", "{}", r#"{"access_token":""}"#, r#"{"access_token":"A\r\nX: y"}"#] {
            assert!(tokens(bad).is_none(), "{bad}");
        }
        assert!(is_over(r#"{"error":"invalid_grant"}"#) && !is_over(r#"{"error":"server_error"}"#) && !is_over("<html>"));
    }
    #[test]
    fn never_another_song() {
        let p = playing(r#"{"is_playing":true,"item":{"uri":"spotify:track:4uLU6hMCjMI75M1A2tKUQC","name":"Água  Viva","duration_ms":200400,"artists":[{"name":"Ana"},{"name":"Bia"}]}}"#).unwrap();
        assert!(p.is("água viva", "Ana", 201.0) && p.is("Água Viva", "Ana, Bia", 0.0) && p.is("Água Viva", "Bia", 200.0));
        assert!(!p.is("Água", "Ana", 200.0) && !p.is("Água Viva", "Mariana", 200.0) && !p.is("Água Viva", "", 200.0) && !p.is("Água Viva", "Ana", 260.0));
        assert_eq!(library(&p.uri), "https://api.spotify.com/v1/me/library?uris=spotify%3Atrack%3A4uLU6hMCjMI75M1A2tKUQC");
        for none in [
            "",
            "{}",
            r#"{"item":null}"#,
            r#"{"item":{"uri":"spotify:episode:abc","name":"x","duration_ms":1,"artists":[]}}"#,
            r#"{"item":{"uri":"spotify:track:a,b","name":"x","duration_ms":1,"artists":[]}}"#,
        ] {
            assert!(playing(none).is_none(), "{none}");
        }
    }
}
