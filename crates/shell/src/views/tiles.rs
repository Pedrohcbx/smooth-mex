//! What the island at the top always has at hand, whether or not there is anything to tell.
use super::bar::{charge, degrees, gear_glyph, heat, percent, sky_glyph};
use super::widgets::sky_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::config::{Agents, Island};
use smooth_core::i18n::{plural, tr};
use smooth_core::{rect, Rect};

pub const TILE: f32 = 62.0;
const GAP: f32 = 6.0;

enum Face {
    Glyph(char),
    Sky(&'static str),
}
struct Tile {
    face: Face,
    name: String,
    /// How it is right now, or what a click would set up.
    says: String,
    /// The colour of the picture, if it is not the quiet one.
    tint: Option<Color>,
    act: Act,
}

/// Every one of them is always there. One that has nothing yet leads to where that is changed.
fn tiles(st: &State) -> [Tile; 8] {
    let c = &st.pal;
    let tile = |glyph, name: &str, says: String, tint, act| Tile { face: Face::Glyph(glyph), name: name.into(), says, tint, act };
    let on = Some(c.accent);
    let none = || tr("No data").to_string();

    let n = st.shelf.items.len();
    let files = if n == 0 { tr("Empty").into() } else { plural(n as u64, "file", "files", ["arquivo", "arquivos"]) };
    let shelf = tile(g::FILE, tr("Shelf"), files, on.filter(|_| n > 0), Act::Toggle(What::Shelf(Island::Music)));

    let (glyph, says, tint) = match st.mic {
        m if !m.there => (g::MIC, tr("Not found"), None),
        m if m.muted => (g::MIC_OFF, tr("Off"), Some(c.bad)),
        _ => (g::MIC, tr("On"), Some(c.good)),
    };
    let mic = tile(glyph, tr("Microphone"), says.into(), tint, Act::Mic);

    let device = st.sound.devices.iter().find(|d| d.id == st.sound.device);
    let glyph = if device.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER };
    let sound = tile(glyph, tr("Sound output"), device.map_or(tr("Not found").into(), |d| d.name.clone()), None, Act::Open(What::Menu(Menu::Output)));

    let gear = match st.gear.first() {
        Some(x) => tile(gear_glyph(x.kind), &x.name, x.charge.map_or(tr("Connected").into(), charge), on, Act::Open(What::Quick(Quick::Bluetooth))),
        None => tile(g::BLUETOOTH, "Bluetooth", tr("No device").into(), None, Act::Open(What::Quick(Quick::Bluetooth))),
    };

    let weather = match &st.weather {
        Some(w) => Tile { face: Face::Sky(sky_glyph(w.sky, w.day)), name: tr("Weather").into(), says: degrees(st, w.temp), tint: None, act: Act::Open(What::Weather) },
        None => tile(g::SUN, tr("Weather"), if st.cfg.weather.town.is_some() { none() } else { tr("Choose town").into() }, None, Act::Open(What::Settings(Page::Feeds))),
    };

    let gpu = match &st.stats.gpu {
        Some(x) => tile(g::SPEED, tr("Graphics card"), format!("{} · {}", degrees(st, x.temp), percent(x.load)), Some(heat(c, x.temp)), Act::Open(What::Widget(Island::Gpu))),
        None => tile(g::SPEED, tr("Graphics card"), none(), None, Act::Open(What::Settings(Page::Bar))),
    };

    let settings = Act::Open(What::Settings(Page::Alerts));
    let claude = match st.asks.last() {
        Some(a) => tile(g::CODE, "Claude Code", tr("Waiting").into(), Some(c.warn), a.window.map_or(settings, Act::Window)),
        None if st.claude_tells == Agents::Off => tile(g::CODE, "Claude Code", tr("Switch on").into(), None, settings),
        None => tile(g::CODE, "Claude Code", tr("On").into(), on, settings),
    };

    let account = Act::Open(What::Settings(Page::Feeds));
    let spotify = match (st.spotify, st.likes()) {
        (Account::Off, _) => tile(g::HEART, "Spotify", tr("Connect").into(), None, account),
        (Account::Waiting, _) => tile(g::HEART, "Spotify", tr("Waiting").into(), None, account),
        (Account::On, None) => tile(g::HEART, "Spotify", tr("Connected").into(), on, account),
        (Account::On, Some(true)) => tile(g::HEART_FULL, "Spotify", tr("Saved").into(), on, Act::Like),
        (Account::On, Some(false)) => tile(g::HEART, "Spotify", tr("Save song").into(), on, Act::Like),
    };
    [shelf, mic, sound, gear, weather, gpu, claude, spotify]
}

/// Those of a section, in one row. The weather has a line of its own in the day.
fn row(st: &State, s: Section) -> Vec<Tile> {
    let [shelf, mic, sound, gear, _, gpu, claude, spotify] = tiles(st);
    match s {
        Section::Sound => vec![sound, mic, gear, spotify],
        Section::Day => vec![],
        Section::Tools => vec![shelf, gpu, claude],
    }
}
fn face(ui: &Ui, t: &Tile, r: Rect) {
    match t.face {
        Face::Glyph(k) => ui.p.icon(k, r, 15.0, t.tint.unwrap_or(ui.c.dim)),
        Face::Sky(s) => ui.p.text(s, r, Ui::style(14.0, 400, ui.c.text, smooth_compose::Align::Center)),
    }
}
pub fn draw(ui: &mut Ui, a: Rect, s: Section) {
    let c = ui.c;
    let row = row(ui.st, s);
    for (t, r) in row.iter().zip(a.columns(row.len(), GAP)) {
        ui.card(r);
        let q = r.inset(10.0, 0.0);
        face(ui, t, rect(q.x, r.y + 8.0, 18.0, 18.0));
        ui.text(&t.name, rect(q.x, r.y + 27.0, q.w, 15.0), 11.0, 400, c.dim);
        ui.text(&t.says, rect(q.x, r.y + 41.0, q.w, 16.0), 12.0, 600, c.text);
        let s = ui.spot(r, &t.name, 16.0, t.act.clone());
        s.detail = t.says.clone();
        // There is little room for the name of a device.
        s.tip = Some(format!("{}: {}", t.name, t.says));
    }
}
/// The weather as a line among those of the day.
pub fn weather(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let [_, _, _, _, t, ..] = tiles(st);
    ui.card(r);
    let s = ui.spot(r, &t.name, 16.0, t.act.clone());
    s.detail = t.says.clone();
    let mut a = r.inset(10.0, 7.0);
    face(ui, &t, a.cut_left(20.0));
    a.cut_left(8.0);
    ui.right(&t.says, a.cut_right(120.0), 12.5, 600, c.dim);
    a.cut_right(8.0);
    ui.text(st.weather.as_ref().map_or(&t.name, |w| sky_name(w.sky)), a, 13.0, 600, c.text);
}

/// The same for the closed island while nothing goes on: pictures only, and how the weather is.
pub fn closed(st: &State) -> Vec<(char, Color)> {
    let c = &st.pal;
    let [shelf, mic, sound, ..] = tiles(st);
    let quiet = [(g::TIMER, None), (g::BELL, None)].into_iter();
    let known = [shelf, mic, sound].into_iter().filter_map(|t| match t.face {
        // Only what is wrong stands out here.
        Face::Glyph(k) => Some((k, t.tint.filter(|x| *x == c.bad))),
        Face::Sky(_) => None,
    });
    quiet.chain(known).map(|(k, t)| (k, t.unwrap_or(c.dim))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nothing_is_left_out_for_want_of_news() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true };
        let mut st = State::new(Default::default(), look);
        assert!(tiles(&st).iter().all(|t| !t.name.is_empty() && !t.says.is_empty() && !matches!(t.act, Act::None)));
        // What is not set up leads to the settings.
        assert!(tiles(&st)[4..].iter().all(|t| matches!(t.act, Act::Open(What::Settings(_)))));
        // Each has its section; only the weather is a line instead.
        assert_eq!(Section::ALL.map(|s| row(&st, s).len()).iter().sum::<usize>() + 1, tiles(&st).len());
        st.shelf.add(&["C:\\a".into()]);
        st.mic = smooth_platform::mic::Mic { there: true, muted: true };
        let v = tiles(&st);
        assert!(v[0].tint.is_some() && v[1].tint == Some(st.pal.bad));
        assert!(closed(&st).contains(&(g::MIC_OFF, st.pal.bad)));
    }
}
