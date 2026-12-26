//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Count, Detail, Island, Tune};
use smooth_core::date::{countdown, minutes, span, Date};
use smooth_core::feeds::Sky;
use smooth_core::gear::{self, Charge};
use smooth_core::i18n::{plural, tr, weekday_short};
use smooth_core::remind::Coming;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const H: f32 = 40.0;
pub const PILL_H: f32 = 46.0;
pub const SLOT: f32 = 42.0;
const ICON: f32 = 26.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);
/// What is left of an island that was tucked away, and how far from the edge it lies.
pub const MARK: (f32, f32) = (64.0, 5.0);
pub const MARK_GAP: f32 = 3.0;

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    if st.cfg.bar.tucked(i) {
        return MARK;
    }
    let h = if i == Island::Pill { pill_height(st) } else { rest(i) };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
/// How tall an island is that has nothing special to say.
pub fn rest(i: Island) -> f32 {
    if matches!(i, Island::Pill | Island::Music) {
        PILL_H
    } else {
        H
    }
}
fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast => 62.0,
        _ => PILL_H,
    }
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    let sh = ui.p.shared();
    if st.cfg.bar.tucked(i) {
        let a = ui.p.area();
        ui.p.fill(a, a.h / 2.0, music_color(st));
        let s = ui.spot(a, tr("Show the island"), a.h / 2.0, Act::Set(Rc::new(move |c| c.bar.tuck(i, false))));
        s.alt = Act::Open(What::Menu(Menu::Island(i)));
        s.detail = song(st).unwrap_or_default();
        return;
    }
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(if i == Island::Music { Menu::Island(i) } else { Menu::Bar }));
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| Take::Stash(s.id)).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Without words on it, it says them when pointed at.
        let few = i == Island::Updates || i == Island::Ai && st.cfg.ai.detail == Detail::Rings || tight(st, ctx, i) > 0;
        s.tip = (few && !s.detail.is_empty()).then(|| s.detail.clone());
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Gpu => s.gpu.as_ref().map_or(String::new(), |g| format!("{}, {}", degrees(st, g.temp), percent(g.load))),
        Island::Weather => st.weather.as_ref().map_or(String::new(), |w| degrees(st, w.temp)),
        Island::Disk => s.disks.first().map_or(String::new(), |d| format!("{}: {} {}", d.letter, bytes(d.free), tr("free"))),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect();
            let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        Island::Updates if !st.update_says.is_empty() => st.update_says.clone(),
        Island::Updates if st.updates.restart => tr("Waits for a restart").into(),
        Island::Updates => st.updates.list.first().map_or(String::new(), |u| u.title.clone()),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Leaving(s) => (format!("{}. {}", leaving(s), tr("Cancel")), Act::Phone(PhoneAct::Stay)),
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::Folder(p) => Act::Url(p.clone()),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (song(st)?, Act::Toggle(What::Home)),
            // From how loud to where it comes out is a short way.
            Pill::Volume => (format!("{}: {}", tr("Volume"), tr("Play through")), Act::Toggle(What::Quick(Quick::Sound))),
            Pill::Live(l) => told(st, &l)?,
            Pill::Later(e) => (format!("{}, {}", e.title, st.clock(minutes(e.start))), Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Music => {
            let on = st.live_on_top().and_then(|l| Some((told(st, &l)?, l)));
            if st.track.is_none() && on.as_ref().is_none_or(|o| !o.1.alone()) {
                // Whatever it says, there is one way to everything it has.
                return st.cfg.bar.on_top().then(|| (on.map_or(tr("Open the island").into(), |o| o.0 .0), Act::Toggle(What::Music)));
            }
            let (Some(song), true) = (song(st), on.as_ref().is_none_or(|o| !o.1.alone())) else {
                // The panel opens where the island is.
                return on.map(|((s, act), _)| (s, if matches!(act, Act::Toggle(What::Home)) { Act::Toggle(What::Music) } else { act }));
            };
            Some((on.map_or(song.clone(), |o| format!("{song}. {}", o.0 .0)), Act::Toggle(What::Music)))
        }
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::Updates => w("Windows updates"),
        Island::Gpu => w("Graphics card"),
        Island::Weather => w("Weather"),
        Island::Status | Island::Apps => None,
    }
}

/// What goes on, in words, and what a click on it does.
fn told(st: &State, l: &Live) -> Option<(String, Act)> {
    let home = Act::Toggle(What::Home);
    Some(match l {
        Live::Drop => (tr("Drop here").into(), Act::Toggle(What::Shelf(Island::Music))),
        Live::Shelf => (format!("{}: {}", tr("Shelf"), files(st)), Act::Toggle(What::Shelf(Island::Music))),
        Live::Notice => {
            let n = st.notice.as_ref()?;
            (format!("{}. {}", n.title, n.body), n.act.clone())
        }
        Live::Ask => {
            let a = st.asks.last()?;
            (format!("{}. Claude Code, {}", a.project, doing(a.phase)), a.window.map_or(Act::AskDrop(st.asks.len() - 1), Act::Window))
        }
        Live::Reminder(i) => (format!("{}: {}", tr("Reminder"), st.own.get(*i)?.title), home),
        Live::Timer => (format!("{}, {}", if st.timer.as_ref()?.focus { tr("Focus") } else { tr("Timer") }, countdown(st.timer.as_ref()?.left().as_secs() as i64)), home),
        Live::Next(e) => (format!("{}, {}", e.title, st.clock(minutes(e.start))), home),
        &Live::Rain(h, sky, p) => (format!("{}, {}, {p}%", super::widgets::sky_name(sky), st.clock(h as i64 * 60)), Act::Toggle(What::Weather)),
    })
}

fn song(st: &State) -> Option<String> {
    st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}/s", bytes(v as u64))
}

fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    level_glyph(st.sound.volume, st.sound.muted)
}
pub fn level_glyph(volume: f32, muted: bool) -> char {
    match (volume * 100.0) as u32 {
        _ if muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

/// The colour of a graphics card's temperature.
pub fn heat(c: &Palette, t: f32) -> Color {
    if t >= 92.0 {
        c.bad
    } else if t >= 84.0 {
        c.warn
    } else {
        c.text
    }
}

/// How little an island says. Only those of the bar itself make room for each other that way.
fn tight(st: &State, ctx: Ctx, i: Island) -> u8 {
    if st.cfg.bar.home(i) == Some(st.cfg.bar.main()) {
        ctx.tight
    } else {
        0
    }
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    let tight = tight(st, ctx, i);
    // A small round one, with a picture in the middle.
    let round = (f.h - 24.0) / 2.0;
    if !st.says(i) {
        // It is there only to be put somewhere.
        f.gap(18.0);
        f.text(super::settings::island_name(i), 13.5, 600, c.text);
        return f.gap(18.0);
    }
    match i {
        Island::Pill if tight == TIGHTEST && st.pill() == Pill::Idle => {
            f.gap(19.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(19.0);
            return shelf_in_pill(f, st);
        }
        Island::Pill => {
            pill(f, st);
            return shelf_in_pill(f, st);
        }
        Island::Music => return top(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Status => {
            f.gap(6.0);
            let chunk = |f: &mut Flow, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(9.0);
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Bar));
                    s.detail = detail;
                }
            };
            if let Some(w) = st.weather.as_ref().filter(|_| !st.cfg.bar.has(Island::Weather)) {
                chunk(f, tr("Weather"), degrees(st, w.temp), Act::Toggle(What::Weather), &mut |f| {
                    f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
                    f.gap(5.0);
                    f.text(&degrees(st, w.temp), 13.0, 600, c.text);
                });
            }
            if let Some(v) = st.newer() {
                chunk(f, tr("New version"), v.to_string(), Act::Open(What::Settings(Page::Updates)), &mut |f| {
                    f.icon(g::UPDATE, 15.0, c.accent);
                });
            }
            let now = format!("{}, {}", if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name }, percent(st.sound.volume));
            let now = if st.mic.muted { format!("{now}, {}", tr("Microphone off")) } else { now };
            chunk(f, tr("Quick settings"), now, Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                if st.mic.muted {
                    f.icon(g::MIC_OFF, 13.0, c.bad);
                    f.gap(7.0);
                } else if !st.in_use.microphone.is_empty() {
                    f.icon(g::MIC, 13.0, c.warn);
                    f.gap(7.0);
                }
                if !st.in_use.camera.is_empty() {
                    f.icon(g::CAMERA, 13.0, c.good);
                    f.gap(7.0);
                }
                f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim });
                f.gap(8.0);
                f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text });
                if let Some(b) = &st.battery {
                    f.gap(8.0);
                    f.icon(battery_glyph(b), 17.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
                    f.gap(3.0);
                    f.sized(&format!("{}%", b.percent), "88%", 12.5, 400, c.dim);
                }
            });
            let now = smooth_core::i18n::long_date(day) + ", " + &st.clock(minutes(st.now));
            chunk(f, tr("Home"), now, Act::Toggle(What::Home), &mut |f| {
                if tight < TIGHTEST {
                    f.text(&format!("{} {}", weekday_short(day.weekday()), day.d), 13.0, 400, c.dim);
                    f.gap(7.0);
                }
                f.sized(&st.clock(minutes(st.now)), &st.clock(20 * 60), 13.5, 600, c.text);
            });
            f.gap(6.0);
            return;
        }
        Island::Memory | Island::Disk if tight == TIGHTEST => {
            let s = &st.stats;
            let (used, total) = match i {
                Island::Memory => (s.mem_used, s.mem_total),
                _ => s.disks.first().map_or((0, 0), |d| (d.total.saturating_sub(d.free), d.total)),
            };
            f.gap(round);
            gauge(f, if total > 0 { used as f32 / total as f32 } else { 0.0 }, if i == Island::Memory { g::MEMORY } else { g::DISK });
            f.gap(round);
            return;
        }
        Island::Weather => {
            let Some(w) = &st.weather else { return };
            f.gap(13.0);
            f.text(sky_glyph(w.sky, w.day), 15.0, 400, c.text);
            f.gap(6.0);
            f.text(&degrees(st, w.temp), 13.0, 600, c.text);
            f.gap(15.0);
            return;
        }
        _ => {}
    }
    f.gap(10.0);
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY);
            f.gap(8.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            if tight == 0 {
                f.gap(6.0);
                f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
            }
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            f.icon(g::CPU, 15.0, c.dim);
            f.gap(7.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            if tight == 0 {
                f.gap(8.0);
                f.add(52.0, |ui, r| {
                    let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                    while h.len() < 30 {
                        h.insert(0, 0.0);
                    }
                    ui.p.chart(rect(r.x, 11.0, r.w, r.h - 22.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
                });
            }
        }
        Island::Gpu => {
            let Some(p) = &st.stats.gpu else { return };
            gauge(f, p.load, g::SCREEN);
            f.gap(8.0);
            f.sized(&degrees(st, p.temp), &degrees(st, 88.0), 13.0, 600, heat(&c, p.temp));
            if tight == 0 {
                f.gap(6.0);
                f.sized(&percent(p.load), "88%", 12.5, 400, c.dim);
            }
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            let v = if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 };
            gauge(f, v, g::DISK);
            f.gap(8.0);
            f.text(&bytes(d.free), 13.0, 600, c.text);
            if tight == 0 {
                f.gap(5.0);
                f.text(tr("free"), 12.5, 400, c.dim);
            }
        }
        Island::Network => {
            for (glyph, v) in [('↓', st.stats.down), ('↑', st.stats.up)] {
                f.text(&glyph.to_string(), 13.0, 600, c.accent);
                f.gap(4.0);
                f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                f.gap(if glyph == '↓' { 8.0 } else { 0.0 });
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if (cfg.detail == Detail::Rings || tight == TIGHTEST) && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = w.used / 100.0;
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names && tight == 0 {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                if tight == 0 {
                    f.gap(7.0);
                    f.text(tr("AI limits"), 12.5, 400, c.dim);
                }
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            if tight == 0 {
                f.gap(5.0);
                f.text(tr("today"), 12.5, 400, c.dim);
                f.gap(9.0);
            }
            for i in (0..if tight == 0 { 7 } else { 0 }).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, if tight == 0 { 3 } else { 1 }) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(if tight == 0 { 74.0 } else { 44.0 }, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        Island::Updates => {
            f.x = (f.h - 24.0) / 2.0;
            f.add(24.0, |ui, r| {
                ui.p.icon(g::SYNC, r, 16.0, c.text);
                ui.p.circle(r.cx() + 7.0, r.cy() + 6.0, 4.5, c.warn);
            });
            f.x += (f.h - 24.0) / 2.0;
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    f.gap(5.0);
    f.add(SLOT, |ui, r| {
        let a = r.center(36.0, 32.0);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(ICON, ICON), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Power));
        s.pic = Some(START.into());
    });
    let n = st.tasks.len().min(ctx.apps);
    for t in &st.tasks[..n] {
        f.add(SLOT, |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows", ["janela", "janelas"])) };
            let s = ui.spot(r.center(38.0, 34.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
            s.tip = Some(name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            let icon = rect(r.cx() - ICON / 2.0, r.cy() - ICON / 2.0 - 1.0, ICON, ICON);
            let key = st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id);
            let draw = match ui.st.icon(key) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Drawn::Letter(name),
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let w = if on {
                    16.0
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: rect(r.cx() - w / 2.0, r.bottom() - 6.0, w, 3.4), draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < st.tasks.len() {
        f.add(SLOT, |ui, r| {
            let alert = st.tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.gap(5.0);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(SHOT_GAP, (PILL_H - SHOT_H) / 2.0, w, SHOT_H))
}

/// What plays, as much of it as the settings ask for.
fn music(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(t) = &st.track else { return };
    let has = |x: Tune| st.cfg.bar.music.contains(&x);
    f.gap(8.0);
    if has(Tune::Cover) {
        f.add(30.0, |ui, r| {
            let r = r.center(30.0, 30.0);
            match &st.cover {
                Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                None => ui.picture(&IconRef::App(t.app.clone()), r),
            }
        });
        f.gap(8.0);
    }
    // Without a title the artist is the main thing, and the other way round.
    let lines: Vec<_> = [(Tune::Title, &t.title), (Tune::Artist, &t.artist)].into_iter().filter(|l| has(l.0) && !l.1.is_empty()).map(|l| l.1).collect();
    if let Some(first) = lines.first() {
        f.gap(if has(Tune::Cover) { 2.0 } else { 8.0 });
        let second = lines.get(1);
        let w = f.sh.measure(first, 13.0, 600, None).0.max(second.map_or(0.0, |s| f.sh.measure(s, 11.5, 400, None).0)).ceil() + 2.0;
        f.add(w.clamp(60.0, 210.0), |ui, r| {
            let full = ui.p.measure(first, 13.0, 600);
            let top = if second.is_some() { rect(r.x, 6.0, r.w, 18.0) } else { r };
            let style = Ui::style(13.0, 600, c.text, Align::Left);
            if full > r.w && st.cfg.look.marquee && st.look.animations {
                ui.out.marquee = Some((top, first.to_string(), style));
            } else {
                ui.p.text(first, top, style);
            }
            if let Some(s) = second {
                ui.text(s, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            }
        });
        f.gap(8.0);
    }
    if has(Tune::Buttons) {
        use smooth_platform::media::Cmd;
        let play = if t.playing { (g::PAUSE, tr("Pause"), Cmd::Toggle) } else { (g::PLAY, tr("Play"), Cmd::Toggle) };
        let all = [t.can_prev.then_some((g::PREV, tr("Previous"), Cmd::Prev)), Some(play), t.can_next.then_some((g::NEXT, tr("Next"), Cmd::Next))];
        for (glyph, name, cmd) in all.into_iter().flatten() {
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), glyph, name, Act::Media(cmd));
            });
        }
        f.gap(2.0);
    }
    if has(Tune::Wave) {
        f.gap(6.0);
        f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
        f.gap(10.0);
    }
    f.gap(if has(Tune::Wave) || !lines.is_empty() && !has(Tune::Buttons) { 6.0 } else { 0.0 });
}
/// The shelf belongs to the island at the top. Without one it is here, unless the pill has something to say for a moment.
fn shelf_in_pill(f: &mut Flow, st: &State) {
    let quiet = match st.pill() {
        Pill::Idle | Pill::Agents | Pill::Media | Pill::Later(_) => true,
        Pill::Live(l) => !l.alone(),
        _ => false,
    };
    if quiet && st.shelf_at() == Island::Pill {
        shelf(f, st);
    }
}
fn files(st: &State) -> String {
    plural(st.shelf.items.len() as u64, "file", "files", ["arquivo", "arquivos"])
}
/// A small button with how many files wait on the shelf, if any do.
fn shelf(f: &mut Flow, st: &State) {
    let n = st.shelf.items.len();
    if n == 0 {
        return;
    }
    let (c, count) = (f.c, n.to_string());
    let w = f.sh.measure(&count, 12.5, 600, None).0.ceil() + 1.0;
    f.add(w + 36.0, |ui, r| {
        let mut r = r.center(r.w, 30.0);
        ui.p.fill(r, 15.0, c.track);
        let at = st.shelf_at();
        let s = ui.spot(r, &format!("{}: {}", tr("Shelf"), files(st)), 15.0, Act::Toggle(What::Shelf(at)));
        s.alt = Act::Open(What::Menu(if at == Island::Music { Menu::Island(at) } else { Menu::Bar }));
        s.tip = Some(tr("Shelf").into());
        r.cut_left(10.0);
        ui.p.icon(g::FILE, r.cut_left(14.0), 13.0, c.dim);
        r.cut_left(3.0);
        ui.text(&count, r, 12.5, 600, c.text);
    });
    f.gap(8.0);
}
/// The island at the top: what goes on, next to the music if there is any.
fn top(f: &mut Flow, st: &State) {
    let on = st.live_on_top();
    if let Some(l) = on.as_ref().filter(|l| l.alone() || st.track.is_none() && **l != Live::Shelf) {
        live(f, st, l);
        if !l.alone() {
            shelf(f, st);
        }
        return;
    }
    if st.track.is_none() {
        idle(f, st);
        return shelf(f, st);
    }
    music(f, st);
    if let Some(l) = on.filter(|l| *l != Live::Shelf) {
        beside(f, st, &l);
    }
    shelf(f, st);
}
/// Nothing goes on: what there is to open.
fn idle(f: &mut Flow, st: &State) {
    f.gap(16.0);
    for (glyph, col) in super::tiles::closed(st) {
        // The button after it has the files.
        if glyph == g::FILE && !st.shelf.items.is_empty() {
            continue;
        }
        f.icon(glyph, 14.0, col);
        f.gap(12.0);
    }
    if let Some(w) = &st.weather {
        f.text(sky_glyph(w.sky, w.day), 13.0, 400, f.c.text);
        f.gap(5.0);
        f.text(&degrees(st, w.temp), 12.5, 600, f.c.dim);
        f.gap(12.0);
    }
    f.gap(4.0);
}
fn until(st: &State, e: &Coming) -> String {
    let min = (e.start - st.now + 59) / 60;
    if min > 0 {
        format!("{} {min} min", tr("in"))
    } else {
        tr("now").to_string()
    }
}
/// What goes on, in few words, after the music.
fn beside(f: &mut Flow, st: &State, l: &Live) {
    let c = f.c;
    f.gap(-2.0);
    f.add(1.0, |ui, r| ui.p.fill(r.center(1.0, 22.0), 0.5, c.line));
    f.gap(12.0);
    match l {
        Live::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 2.6, left / t.total.max(1) as f32, c.accent, c.track));
            f.gap(7.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 13.0, 600, if t.paused.is_some() { c.dim } else { c.text });
        }
        Live::Next(e) => {
            f.icon(g::CALENDAR, 14.0, c.accent);
            f.gap(6.0);
            f.text(&until(st, e), 12.5, 600, c.text);
        }
        &Live::Rain(h, sky, _) => {
            f.text(sky_glyph(sky, true), 14.0, 400, c.text);
            f.gap(6.0);
            f.text(&st.clock(h as i64 * 60), 12.5, 600, c.text);
        }
        // These have the island to themselves.
        Live::Drop | Live::Notice | Live::Reminder(_) | Live::Ask => {}
        // The button after it says it.
        Live::Shelf => {}
    }
    f.gap(16.0);
}
/// What goes on, on its own.
fn live(f: &mut Flow, st: &State, l: &Live) {
    let c = f.c;
    match l {
        Live::Drop | Live::Shelf => {
            f.gap(16.0);
            f.icon(g::FILE, 15.0, c.accent);
            f.gap(9.0);
            f.text(&if *l == Live::Drop { tr("Drop here").to_string() } else { files(st) }, 13.0, 600, c.text);
            f.gap(18.0);
        }
        Live::Notice => {
            let Some(n) = &st.notice else { return };
            f.gap(12.0);
            f.add(26.0, |ui, r| match &n.icon {
                IconRef::Glyph(k) => ui.p.icon(*k, r, 17.0, n.tint.unwrap_or(c.accent)),
                i => ui.picture(i, r.center(26.0, 26.0)),
            });
            f.gap(10.0);
            let w = f.sh.measure(&n.title, 13.0, 600, None).0.max(f.sh.measure(&n.body, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w.clamp(40.0, 280.0), |ui, r| {
                if n.body.is_empty() {
                    return ui.text(&n.title, r, 13.0, 600, c.text);
                }
                ui.text(&n.title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(&n.body, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(18.0);
        }
        Live::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(30.0, 30.0), g::CLOSE, tr("End"), Act::TimerStop);
            });
            f.gap(8.0);
        }
        Live::Ask => {
            let Some(a) = st.asks.last() else { return };
            f.gap(12.0);
            f.add(26.0, |ui, r| match st.window_icon(a.window) {
                IconRef::Glyph(k) => ui.p.icon(k, r, 17.0, c.accent),
                i => ui.picture(&i, r.center(26.0, 26.0)),
            });
            f.gap(10.0);
            let more = if st.asks.len() > 1 { format!(" · +{}", st.asks.len() - 1) } else { String::new() };
            let body = format!("{}{more}", doing(a.phase));
            let w = f.sh.measure(&a.project, 13.0, 600, None).0.max(f.sh.measure(&body, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w.clamp(40.0, 280.0), |ui, r| {
                ui.text(&a.project, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(&body, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(30.0, 30.0), g::CLOSE, tr("Dismiss"), Act::AskDrop(st.asks.len() - 1));
            });
            f.gap(8.0);
        }
        &Live::Reminder(i) => {
            let Some(e) = st.own.get(i) else { return };
            f.gap(16.0);
            f.icon(g::BELL, 16.0, c.accent);
            f.gap(11.0);
            let when = st.clock(minutes(e.start));
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.max(f.sh.measure(&when, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                ui.text(&e.title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(&when, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(12.0);
            f.add(72.0, |ui, r| {
                ui.button(r.center(72.0, 30.0), None, "+10 min", Kind::Normal, Act::Snooze(i)).label = tr("Remind me in 10 minutes").into();
            });
            f.gap(6.0);
            f.add(38.0, |ui, r| {
                ui.button(r.center(38.0, 30.0), Some(g::CHECK), "", Kind::Primary, Act::EventDone(i)).label = tr("Done").into();
            });
            f.gap(9.0);
        }
        &Live::Rain(h, sky, p) => {
            f.gap(16.0);
            f.text(sky_glyph(sky, true), 15.0, 400, c.text);
            f.gap(9.0);
            f.text(super::widgets::sky_name(sky), 13.0, 600, c.text);
            f.gap(8.0);
            f.text(&format!("{} · {p}%", st.clock(h as i64 * 60)), 12.5, 400, c.dim);
            f.gap(18.0);
        }
        Live::Next(e) => {
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&e.title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&until(st, e), 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}
fn leaving(s: Session) -> &'static str {
    match s {
        Session::Restart => tr("This PC restarts"),
        Session::ShutDown => tr("This PC shuts down"),
        _ => tr("This PC goes to sleep"),
    }
}
fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    match st.pill() {
        Pill::Leaving(s) => {
            let left = st.leaving.map_or(0, |l| l.at.saturating_duration_since(std::time::Instant::now()).as_secs_f32().ceil() as u32);
            f.gap(18.0);
            f.icon(g::POWER, 15.0, c.warn);
            f.gap(10.0);
            f.text(leaving(s), 13.5, 600, c.text);
            f.gap(8.0);
            f.sized(&format!("{left} s"), "88 s", 13.0, 400, c.dim);
            f.gap(12.0);
            let label = tr("Cancel");
            let w = f.sh.measure(label, 13.0, 600, None).0.ceil() + 28.0;
            f.add(w, |ui, r| {
                ui.button(r.center(w, 30.0), None, label, Kind::Primary, Act::Phone(PhoneAct::Stay));
            });
            f.gap(9.0);
        }
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            f.text(&greeting(st), 13.5, 600, c.text);
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you", ["agente espera por você", "agentes esperam por você"]),
                _ => plural(n, "agent at work", "agents at work", ["agente trabalhando", "agentes trabalhando"]),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => music(f, st),
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(16.0);
            f.add(32.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.5, 600, None).0.max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, rect(r.x, 11.0, r.w, 20.0), 13.5, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, 31.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Later(e) => {
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.dim);
            f.gap(10.0);
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&e.title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&st.clock(minutes(e.start)), 12.5, 400, c.dim);
            f.gap(18.0);
        }
        Pill::Live(l) => live(f, st, &l),
    }
}

/// What is said of a device that has just been connected.
pub fn connected(g: &gear::Gear) -> String {
    [Some(tr("Connected").to_string()), g.charge.map(charge)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}
pub fn gear_glyph(k: gear::Kind) -> char {
    match k {
        gear::Kind::Headphones => g::HEADPHONES,
        gear::Kind::Controller => g::PAD,
        gear::Kind::Other => g::BLUETOOTH,
    }
}
pub fn charge(c: Charge) -> String {
    match c {
        Charge::Percent(p) => format!("{p}%"),
        Charge::Empty => tr("Battery empty").into(),
        Charge::Low => tr("Battery low").into(),
        Charge::Medium => tr("Battery half full").into(),
        Charge::Full => tr("Battery full").into(),
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&format!("{} {}", tr("Code from"), k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
