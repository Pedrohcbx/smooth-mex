//! A paired iPhone: what it asks for, by way of the companion. See `docs/IPHONE.md`.
use crate::app::App;
use crate::companion::Cmd;
use crate::state::{Act, Leaving, PhoneAct, Session, To};
use crate::views::topic;
use serde_json::{json, Map, Value};
use smooth_core::i18n::tr;
use smooth_core::phone::{asked, devices, last_text, line, qr, trim, Asked, Do, Power, COUNTDOWN};
use smooth_platform::media;
use smooth_platform::util::{self, data_dir};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const NAME: &str = "iphone";

pub fn log() -> PathBuf {
    data_dir().join("iphone.log")
}
/// Where files from the phone go: what the user chose, or a folder among the downloads.
pub fn folder(chosen: &str) -> Option<PathBuf> {
    let p = if chosen.is_empty() { smooth_platform::apps::downloads()?.join("iPhone") } else { PathBuf::from(chosen) };
    // The companion may write into it, so it is never a whole disk, everything the user has, or where we are.
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    let ours = [home, data_dir(), std::env::current_exe().unwrap_or_default()];
    (p.is_absolute() && p.parent().is_some() && !ours.iter().any(|o| o.starts_with(&p))).then_some(p)
}
/// The folder, once it is there with the one for the phone in it.
pub fn ready(chosen: &str) -> Option<PathBuf> {
    let p = folder(chosen)?;
    std::fs::create_dir_all(p.join("To iPhone")).ok()?;
    Some(p)
}

impl App {
    /// Tell the companion what is switched on.
    pub fn want_mate(&self) {
        let c = &self.st.cfg.companion;
        let folder = c.iphone.then(|| ready(&c.iphone_folder)).flatten();
        let _ = self.to.mate.send(Cmd::Want(c.on(), folder));
    }
    fn tell_phone(&self, action: &str, args: Value) {
        let args = if let Value::Object(m) = args { m } else { Map::new() };
        let _ = self.to.mate.send(Cmd::Act(NAME.into(), action.into(), args));
    }
    pub fn phone_act(&mut self, a: PhoneAct) {
        match a {
            PhoneAct::Pair => self.tell_phone("pair", json!({})),
            PhoneAct::StopPairing => self.tell_phone("stop-pairing", json!({})),
            PhoneAct::Forget(id) => self.tell_phone("forget", json!({ "id": id })),
            PhoneAct::Folder => crate::jobs::choose_folder(&self.link),
            PhoneAct::Stay => {
                self.st.leaving = None;
                self.dirty |= topic::PILL;
            }
        }
    }
    /// News from the companion.
    pub fn phone(&mut self, m: Map<String, Value>) {
        if let Some(d) = devices(&m) {
            self.st.phones = d;
        }
        if let Some(t) = m.get("pair").and_then(Value::as_str) {
            self.st.phone_qr = if t.is_empty() { None } else { qr(t) };
        }
        let Some(a) = asked(&m) else { return };
        let went = self.phone_asks(&a);
        if a.id > 0 {
            let (ok, text) = match &went {
                Ok(t) => (true, t.as_str()),
                Err(e) => (false, *e),
            };
            self.tell_phone("answer", json!({ "id": a.id, "ok": ok, "text": text }));
        }
        note(&a, went.map(|_| ()));
    }
    fn phone_asks(&mut self, a: &Asked) -> Result<String, &'static str> {
        let done = |t: &str| Ok(t.to_string());
        match &a.what {
            Do::ClipGet if !self.st.cfg.feeds.clipboard => Err("switched-off"),
            Do::ClipGet => last_text(&self.st.stash.items),
            Do::ClipSet(t) => {
                if !self.copy(t) {
                    return Err("failed");
                }
                self.phone_says(&a.device, tr("A text from the iPhone is in the clipboard"), To::Sender);
                done("Copiado no PC")
            }
            Do::Battery(p) => {
                self.st.phone_battery = Some((*p, util::now()));
                self.dirty |= topic::NET;
                done("ok")
            }
            Do::Toggle | Do::Next | Do::Previous if self.st.track.is_none() => Err("nothing-there"),
            Do::Toggle => self.phone_plays(media::Cmd::Toggle),
            Do::Next => self.phone_plays(media::Cmd::Next),
            Do::Previous => self.phone_plays(media::Cmd::Prev),
            Do::Power(Power::Cancel) => {
                if self.st.leaving.take().is_none() {
                    return Err("nothing-there");
                }
                self.dirty |= topic::PILL;
                done("Cancelado")
            }
            Do::Power(_) if !self.st.cfg.companion.iphone_power => Err("switched-off"),
            Do::Power(p) => {
                let (what, words) = match p {
                    Power::Sleep => (Session::Sleep, "O PC vai suspender em 30 segundos"),
                    Power::Restart => (Session::Restart, "O PC vai reiniciar em 30 segundos"),
                    Power::ShutDown => (Session::ShutDown, "O PC vai desligar em 30 segundos"),
                    _ => (Session::Lock, "PC bloqueado"),
                };
                // Whoever wants it locked wants it now, and nothing is lost by it.
                if what == Session::Lock {
                    self.act(Act::Session(what), self.keyboard());
                } else {
                    self.st.leaving = Some(Leaving { what, at: Instant::now() + Duration::from_secs(COUNTDOWN) });
                    self.dirty |= topic::PILL;
                }
                done(words)
            }
            Do::FilePut(n) => {
                let words = if *n == 1 { tr("A file has arrived").to_string() } else { tr("{} files have arrived").replace("{}", &n.to_string()) };
                if let Some(f) = folder(&self.st.cfg.companion.iphone_folder) {
                    self.phone_says(&a.device, &words, To::Folder(f.to_string_lossy().into_owned()));
                }
                done("")
            }
            Do::Paired => {
                self.phone_says(&a.device, tr("Is paired now"), To::Sender);
                done("")
            }
            Do::FileGet => done(""),
            Do::Refused => Err("refused"),
        }
    }
    fn phone_plays(&mut self, c: media::Cmd) -> Result<String, &'static str> {
        self.act(Act::Media(c), self.keyboard());
        Ok("ok".into())
    }
    fn phone_says(&mut self, device: &str, body: &str, to: To) {
        self.say(device, body);
        if let Some(t) = &mut self.st.toast {
            t.to = to;
        }
    }
    /// Once a second while the countdown runs.
    pub fn countdown(&mut self) {
        let Some(l) = self.st.leaving else { return };
        let late = Instant::now().saturating_duration_since(l.at);
        if Instant::now() < l.at {
            return;
        }
        self.st.leaving = None;
        self.dirty |= topic::PILL;
        // The computer slept in the meantime. Nobody wants it off now that somebody is back.
        if late < Duration::from_secs(5) {
            self.act(Act::Session(l.what), self.keyboard());
        }
    }
}

/// Write down what was asked, without what was in it.
fn note(a: &Asked, went: Result<(), &str>) {
    let file = log();
    if let Some(t) = std::fs::read_to_string(&file).ok().as_deref().and_then(trim) {
        let _ = smooth_core::store::write_atomic(&file, t.as_bytes());
    }
    let (d, m) = (smooth_core::date::Date::of(util::local_now()), util::local_now().rem_euclid(86400) / 60);
    let time = format!("{:04}-{:02}-{:02} {:02}:{:02}", d.y, d.m, d.d, m / 60, m % 60);
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(file) {
        let _ = f.write_all(line(&time, a, went).as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_a_whole_disk() {
        let home = std::env::var("USERPROFILE").unwrap();
        for bad in ["C:\\", "C:\\Users", home.as_str(), "relative"] {
            assert_eq!(folder(bad), None, "{bad}");
        }
        assert_eq!(folder("D:\\Phone"), Some(PathBuf::from("D:\\Phone")));
        assert!(folder("").is_some_and(|f| f.ends_with("iPhone")));
    }
}
