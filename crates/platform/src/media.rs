//! What is playing, from whichever app plays it.
use crate::image::{self, Pixels};
use crate::Post;
use smooth_core::player::{shown, Repeat};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::Instant;
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::*;
use windows::Media::MediaPlaybackAutoRepeatMode as Mode;
use windows::Storage::Streams::*;

type Session = GlobalSystemMediaTransportControlsSession;
type Manager = GlobalSystemMediaTransportControlsSessionManager;

#[derive(Clone, Debug)]
pub struct Track {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub cover: Option<Arc<Pixels>>,
    pub playing: bool,
    /// Seconds at the moment `at`.
    pub position: f64,
    pub duration: f64,
    pub at: Instant,
    pub can_next: bool,
    pub can_prev: bool,
    pub can_seek: bool,
    /// `None` if the app does not let others change it.
    pub shuffle: Option<bool>,
    pub repeat: Option<Repeat>,
    /// The apps that offer something to play, each once.
    pub players: Vec<String>,
    /// The one the user chose. While it has nothing to play, `app` is another one.
    pub picked: Option<String>,
}
impl Track {
    pub fn now(&self) -> f64 {
        let p = self.position + if self.playing { self.at.elapsed().as_secs_f64() } else { 0.0 };
        if self.duration > 0.0 {
            p.min(self.duration)
        } else {
            p
        }
    }
}
impl PartialEq for Track {
    fn eq(&self, o: &Self) -> bool {
        let same_cover = match (&self.cover, &o.cover) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        same_cover
            && (&self.app, &self.title, &self.artist, self.playing, self.duration, self.can_next, self.can_prev, self.can_seek)
                == (&o.app, &o.title, &o.artist, o.playing, o.duration, o.can_next, o.can_prev, o.can_seek)
            && (self.shuffle, self.repeat, &self.players, &self.picked) == (o.shuffle, o.repeat, &o.players, &o.picked)
            && (self.now() - o.now()).abs() < 1.5
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// Sessions came or went; look again.
    Sessions,
    /// The chosen one has nothing to show; look for another.
    Aside,
    /// Something about the current one changed.
    Changed,
    /// Title or cover changed.
    Song,
    Toggle,
    Next,
    Prev,
    Seek(f64),
    /// Shuffle or not, the other way than now.
    Shuffle,
    /// Repeat in the next way there is.
    Repeat,
    /// Show this app; without one, whichever Windows calls the current one.
    Pick(Option<String>),
}

const TICKS: f64 = 1e7;

fn cover(r: &IRandomAccessStreamReference) -> Option<Pixels> {
    let s = r.OpenReadAsync().ok()?.join().ok()?;
    let n = s.Size().ok()?;
    if n == 0 || n > 20_000_000 {
        return None;
    }
    let rd = DataReader::CreateDataReader(&s.GetInputStreamAt(0).ok()?).ok()?;
    rd.LoadAsync(n as u32).ok()?.join().ok()?;
    let mut b = vec![0u8; n as usize];
    rd.ReadBytes(&mut b).ok()?;
    image::decode(&b, 400).ok()
}

struct Watch {
    session: Session,
    tokens: [i64; 3],
}
impl Watch {
    fn new(session: Session, tx: &Sender<Cmd>) -> Result<Watch> {
        let send = |c: Cmd| {
            let tx = tx.clone();
            move || {
                let _ = tx.send(c.clone());
                Ok(())
            }
        };
        let (a, b, c) = (send(Cmd::Song), send(Cmd::Changed), send(Cmd::Changed));
        let tokens = [
            session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| a()))?,
            session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| b()))?,
            session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| c()))?,
        ];
        Ok(Watch { session, tokens })
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.session.RemoveMediaPropertiesChanged(self.tokens[0]);
        let _ = self.session.RemovePlaybackInfoChanged(self.tokens[1]);
        let _ = self.session.RemoveTimelinePropertiesChanged(self.tokens[2]);
    }
}

type Info = GlobalSystemMediaTransportControlsSessionPlaybackInfo;
fn shuffle(i: &Info) -> Option<bool> {
    i.Controls().ok()?.IsShuffleEnabled().ok()?.then(|| i.IsShuffleActive().and_then(|v| v.Value()).unwrap_or(false))
}
fn repeat(i: &Info) -> Option<Repeat> {
    i.Controls().ok()?.IsRepeatEnabled().ok()?.then(|| match i.AutoRepeatMode().and_then(|v| v.Value()) {
        Ok(Mode::List) => Repeat::All,
        Ok(Mode::Track) => Repeat::One,
        _ => Repeat::Off,
    })
}
/// Asks for the opposite of what the player says at this moment. Its answer comes as an announcement, so nothing is claimed before.
fn turn_shuffle(s: &Session) -> Result<()> {
    if let Some(on) = shuffle(&s.GetPlaybackInfo()?) {
        s.TryChangeShuffleActiveAsync(!on)?;
    }
    Ok(())
}
fn turn_repeat(s: &Session) -> Result<()> {
    if let Some(r) = repeat(&s.GetPlaybackInfo()?) {
        s.TryChangeAutoRepeatModeAsync(match r.next() {
            Repeat::Off => Mode::None,
            Repeat::All => Mode::List,
            Repeat::One => Mode::Track,
        })?;
    }
    Ok(())
}
/// An app that stopped names no title, and neither does one that is between two songs.
fn stopped(s: &Session) -> bool {
    use GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status;
    !s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).is_ok_and(|p| p == Status::Playing || p == Status::Changing)
}

fn read(s: &Session, song: &(String, String, Option<Arc<Pixels>>), players: &[String], picked: &Option<String>) -> Result<Track> {
    let i = s.GetPlaybackInfo()?;
    let c = i.Controls()?;
    let t = s.GetTimelineProperties()?;
    let playing = i.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let end = t.EndTime()?.Duration as f64 / TICKS - t.StartTime()?.Duration as f64 / TICKS;
    // The position is as old as its timestamp says.
    let stamp = t.LastUpdatedTime()?.UniversalTime as f64 / TICKS - 11_644_473_600.0;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
    let age = if playing && stamp > 1e9 { (now - stamp).clamp(0.0, 6.0 * 3600.0) } else { 0.0 };
    Ok(Track {
        app: s.SourceAppUserModelId()?.to_string(),
        title: song.0.clone(),
        artist: song.1.clone(),
        cover: song.2.clone(),
        playing,
        position: (t.Position()?.Duration as f64 / TICKS + age).max(0.0),
        duration: end.max(0.0),
        at: Instant::now(),
        can_next: c.IsNextEnabled()?,
        can_prev: c.IsPreviousEnabled()?,
        can_seek: c.IsPlaybackPositionEnabled()? && end > 0.0,
        shuffle: shuffle(&i),
        repeat: repeat(&i),
        players: players.to_vec(),
        picked: picked.clone(),
    })
}

pub fn start(post: Post<Option<Track>>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("media", move || {
        let Ok(m) = Manager::RequestAsync().and_then(|a| a.join()) else { return };
        let send = own.clone();
        let _ = m.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }));
        let send = own.clone();
        let _ = m.SessionsChanged(&TypedEventHandler::new(move |_, _| {
            let _ = send.send(Cmd::Sessions);
            Ok(())
        }));
        let mut watch: Option<Watch> = None;
        let mut picked: Option<String> = None;
        // The one that was picked, while it has nothing to show.
        let mut idle: Option<String> = None;
        let mut song = (String::new(), String::new(), None);
        let mut last: Option<Track> = None;
        let mut cmd = Cmd::Sessions;
        loop {
            let all: Vec<Session> = m.GetSessions().map(|v| v.into_iter().collect()).unwrap_or_default();
            let name = |s: &Session| s.SourceAppUserModelId().map(|h| h.to_string()).unwrap_or_default();
            let mut players: Vec<String> = vec![];
            for n in all.iter().map(name) {
                if !n.is_empty() && !players.contains(&n) {
                    players.push(n);
                }
            }
            if let Cmd::Pick(p) = &cmd {
                picked = p.clone();
            }
            if matches!(cmd, Cmd::Sessions | Cmd::Pick(_)) {
                idle = None;
            }
            if matches!(cmd, Cmd::Sessions | Cmd::Pick(_) | Cmd::Aside) || watch.is_none() {
                let current = m.GetCurrentSession().ok();
                let now = current.as_ref().map(name);
                // An app may have several. Of those the current one is the right one.
                let chosen = match shown(&players, picked.as_deref(), idle.as_deref(), now.as_deref()).map(|i| &players[i]) {
                    Some(p) if now.as_ref() != Some(p) => all.iter().find(|s| name(s) == *p).cloned(),
                    _ => current,
                };
                let same = matches!((&watch, &chosen), (Some(w), Some(c)) if w.session == *c);
                if !same {
                    watch = chosen.and_then(|c| Watch::new(c, &own).ok());
                    cmd = Cmd::Song;
                }
            }
            if let Some(w) = &watch {
                let s = &w.session;
                let _ = match &cmd {
                    Cmd::Toggle => s.TryTogglePlayPauseAsync().map(|_| ()),
                    Cmd::Next => s.TrySkipNextAsync().map(|_| ()),
                    Cmd::Prev => s.TrySkipPreviousAsync().map(|_| ()),
                    Cmd::Shuffle => turn_shuffle(s),
                    Cmd::Repeat => turn_repeat(s),
                    Cmd::Seek(t) => s.TryChangePlaybackPositionAsync((t * TICKS) as i64).map(|_| ()),
                    _ => Ok(()),
                };
                if cmd == Cmd::Song {
                    if let Ok(p) = s.TryGetMediaPropertiesAsync().and_then(|a| a.join()) {
                        let title = p.Title().map(|t| t.to_string()).unwrap_or_default();
                        let artist = p.Artist().map(|t| t.to_string()).unwrap_or_default();
                        let new = p.Thumbnail().ok().and_then(|t| cover(&t));
                        // Keep the same picture object when nothing changed, so nothing is redrawn.
                        let keep = song.0 == title && song.1 == artist && song.2.as_deref() == new.as_ref();
                        if !keep {
                            song = (title, artist, new.map(Arc::new));
                        }
                    }
                    if song.0.is_empty() && idle.is_none() && picked == Some(name(s)) && players.len() > 1 && stopped(s) {
                        idle = picked.clone();
                        cmd = Cmd::Aside;
                        continue;
                    }
                }
            } else {
                song = Default::default();
            }
            let now = watch.as_ref().and_then(|w| read(&w.session, &song, &players, &picked).ok()).filter(|t| !t.title.is_empty());
            if now != last {
                last = now.clone();
                post(now);
            }
            cmd = match rx.recv() {
                Ok(c) => c,
                Err(_) => break,
            };
            // Players announce every change several times over.
            while cmd == Cmd::Changed {
                match rx.try_recv() {
                    Ok(c) => cmd = c,
                    Err(_) => break,
                }
            }
        }
    });
    tx
}
