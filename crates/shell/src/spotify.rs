//! The user's account at Spotify: signing in through the browser, and saving the song that plays. All of it happens because
//! somebody clicked. In between nothing is asked, and nothing waits.
use crate::jobs::{Link, Msg};
use smooth_core::i18n::tr;
use smooth_core::spotify::{self as api, Back};
use smooth_platform::util::{self, data_dir, thread};
use smooth_platform::{secret, web};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub title: String,
    pub artist: String,
    pub seconds: f64,
}
#[derive(Debug, PartialEq)]
pub enum Did {
    SignedIn,
    /// With what Spotify calls the song.
    Saved(Shown, String),
    Removed,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    Offline,
    /// The sign-in is no longer good.
    Over,
    NotAllowed,
    AnotherSong,
    TooMuch,
    Nobody,
}
impl Trouble {
    pub fn words(self) -> &'static str {
        match self {
            Trouble::Offline => tr("Spotify cannot be reached"),
            Trouble::Over => tr("The sign-in has run out. Connect it again under Weather and accounts"),
            Trouble::NotAllowed => tr("Spotify did not allow it. Your account needs Premium and access to your app there"),
            Trouble::AnotherSong => tr("Spotify is playing another song, so nothing was saved"),
            Trouble::TooMuch => tr("Too many requests. Try again later"),
            Trouble::Nobody => tr("Nobody signed in"),
        }
    }
}

/// How long the browser may take.
const PATIENCE: Duration = Duration::from_secs(300);

#[derive(Default)]
struct Now {
    /// Goes up with every sign-in and sign-out, so that whatever began before is dropped.
    turn: u64,
    /// Good for an hour, and never written down.
    access: Option<(String, Instant)>,
    /// Where the browser is expected.
    port: Option<u16>,
}
static NOW: Mutex<Now> = Mutex::new(Now { turn: 0, access: None, port: None });
fn now() -> MutexGuard<'static, Now> {
    NOW.lock().unwrap_or_else(|e| e.into_inner())
}
/// The sign-in, sealed for this Windows account.
fn file() -> PathBuf {
    data_dir().join("spotify.txt")
}
pub fn connected() -> bool {
    file().exists()
}
/// Forget the sign-in, and stop waiting for one.
pub fn sign_out() {
    let mut n = now();
    n.turn += 1;
    n.access = None;
    let _ = std::fs::remove_file(file());
    if let Some(p) = n.port.take() {
        knock(p);
    }
}
/// Wakes whoever waits at that port.
fn knock(port: u16) {
    let _ = TcpStream::connect((Ipv4Addr::LOCALHOST, port));
}
/// Keep what Spotify handed out, unless the user has signed out since.
fn keep(turn: u64, t: &api::Tokens) -> Result<(), Trouble> {
    let mut n = now();
    if n.turn != turn {
        return Err(Trouble::Nobody);
    }
    if let Some(r) = &t.refresh {
        // Better not at all than in plain text.
        let sealed = secret::seal(r).map_err(|_| Trouble::Over)?;
        smooth_core::store::write_atomic(&file(), sealed.as_bytes()).map_err(|_| Trouble::Over)?;
    }
    n.access = Some((t.access.clone(), Instant::now() + Duration::from_secs(t.seconds.saturating_sub(60))));
    Ok(())
}
fn tokens(form: &str) -> Result<api::Tokens, Trouble> {
    let a = web::send(&web::Ask { method: "POST", url: api::TOKEN, headers: "Content-Type: application/x-www-form-urlencoded\r\n", body: form }).map_err(|_| Trouble::Offline)?;
    match a.code {
        200 => api::tokens(&a.text).ok_or(Trouble::Offline),
        429 => Err(Trouble::TooMuch),
        _ if api::is_over(&a.text) => Err(Trouble::Over),
        403 => Err(Trouble::NotAllowed),
        _ => Err(Trouble::Offline),
    }
}

/// Opens the browser and waits until it comes back to this computer.
pub fn sign_in(link: &Link, client: String) {
    let link = link.clone();
    let turn = {
        let mut n = now();
        n.turn += 1;
        n.turn
    };
    thread("spotify", move || {
        let done = enter(turn, &client);
        // Not if it was given up: then somebody else may be waiting by now.
        if now().turn == turn {
            link.send(Msg::Spotify(done.map(|()| Did::SignedIn)));
        }
    });
}
fn enter(turn: u64, client: &str) -> Result<(), Trouble> {
    let chance = |_| Trouble::Offline;
    let verifier = api::base64url(&secret::random::<64>().map_err(chance)?);
    let state = api::base64url(&secret::random::<24>().map_err(chance)?);
    let challenge = api::base64url(&secret::sha256(verifier.as_bytes()).map_err(chance)?);
    // Only this computer can reach it, and only until the browser is back.
    let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| Trouble::Offline)?;
    let port = door.local_addr().map_err(|_| Trouble::Offline)?.port();
    {
        let mut n = now();
        if n.turn != turn {
            return Err(Trouble::Nobody);
        }
        n.port = Some(port);
    }
    util::open(&api::sign_in(client, port, &challenge, &state));
    let code = wait(&door, port, turn, &state);
    drop(door);
    {
        let mut n = now();
        if n.port == Some(port) {
            n.port = None;
        }
    }
    let t = tokens(&api::first(client, port, &code?, &verifier))?;
    if t.refresh.is_none() {
        return Err(Trouble::Offline);
    }
    keep(turn, &t)
}
fn wait(door: &TcpListener, port: u16, turn: u64, state: &str) -> Result<String, Trouble> {
    let until = Instant::now() + PATIENCE;
    // `accept` waits forever, so somebody knocks when the time is up.
    let (_here, gone) = channel::<()>();
    thread("spotify clock", move || {
        if gone.recv_timeout(PATIENCE) == Err(RecvTimeoutError::Timeout) {
            knock(port);
        }
    });
    loop {
        let (mut s, _) = door.accept().map_err(|_| Trouble::Offline)?;
        if now().turn != turn || Instant::now() >= until {
            return Err(Trouble::Nobody);
        }
        match api::came_back(&request(&mut s), state) {
            Back::Code(c) => {
                reply(&mut s, "200 OK", tr("You can close this page and go back to Smooth."));
                return Ok(c);
            }
            Back::Refused => {
                reply(&mut s, "200 OK", tr("Spotify is not connected"));
                return Err(Trouble::Nobody);
            }
            Back::Other => reply(&mut s, "404 Not Found", ""),
        }
    }
}
fn request(s: &mut TcpStream) -> String {
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let (mut all, mut b) = (vec![], [0u8; 2048]);
    while all.len() < 16384 && !all.windows(4).any(|w| w == b"\r\n\r\n") {
        match s.read(&mut b) {
            Ok(n) if n > 0 => all.extend_from_slice(&b[..n]),
            _ => break,
        }
    }
    String::from_utf8_lossy(&all).into_owned()
}
fn reply(s: &mut TcpStream, code: &str, words: &str) {
    let page = format!("<!doctype html><meta charset=utf-8><title>Smooth</title><body style=\"font:18px system-ui;margin:20vh auto;text-align:center\">{words}");
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    let _ = write!(
        s,
        "HTTP/1.1 {code}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
}

/// Save the song on show, or take `out` back out of the library.
pub fn like(link: &Link, client: String, song: Shown, out: Option<String>) {
    let link = link.clone();
    let turn = now().turn;
    thread("spotify", move || {
        let done = match out {
            Some(uri) => call(turn, &client, "DELETE", &api::library(&uri)).map(|_| Did::Removed),
            None => save(turn, &client, song),
        };
        if now().turn == turn {
            link.send(Msg::Spotify(done));
        }
    });
}
fn save(turn: u64, client: &str, song: Shown) -> Result<Did, Trouble> {
    // Windows does not say which song it is for Spotify, only what it is called. So Spotify is asked, and the two have to agree.
    let p = api::playing(&call(turn, client, "GET", api::PLAYING)?).filter(|p| p.is(&song.title, &song.artist, song.seconds)).ok_or(Trouble::AnotherSong)?;
    call(turn, client, "PUT", &api::library(&p.uri))?;
    Ok(Did::Saved(song, p.uri))
}
fn call(turn: u64, client: &str, method: &str, url: &str) -> Result<String, Trouble> {
    for again in [false, true] {
        let headers = format!("Authorization: Bearer {}\r\n", access(turn, client)?);
        let a = web::send(&web::Ask { method, url, headers: &headers, body: "" }).map_err(|_| Trouble::Offline)?;
        match a.code {
            200..=299 => return Ok(a.text),
            // Taken back before its time.
            401 if !again => now().access = None,
            401 => return Err(Trouble::Over),
            403 => return Err(Trouble::NotAllowed),
            429 => return Err(Trouble::TooMuch),
            _ => return Err(Trouble::Offline),
        }
    }
    Err(Trouble::Over)
}
fn access(turn: u64, client: &str) -> Result<String, Trouble> {
    {
        let n = now();
        if n.turn != turn {
            return Err(Trouble::Nobody);
        }
        if let Some((a, _)) = n.access.as_ref().filter(|a| a.1 > Instant::now()) {
            return Ok(a.clone());
        }
    }
    let sealed = std::fs::read_to_string(file()).map_err(|_| Trouble::Over)?;
    let refresh = secret::open(sealed.trim()).map_err(|_| Trouble::Over)?;
    let t = tokens(&api::again(client, &refresh))?;
    keep(turn, &t)?;
    Ok(t.access)
}
