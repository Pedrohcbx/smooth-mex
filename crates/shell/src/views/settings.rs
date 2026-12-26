//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::degrees;
use super::bar::{limit, utc};
use super::menu::layout_name;
use super::welcome::mark;
use crate::companion::Mate;
use crate::state::*;
use crate::ui::*;
use smooth_core::companion::Phase;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{capital, long_date, plural, tr};
use smooth_core::release::{Release, Version};
use smooth_core::usage::seats;
use smooth_core::watch::Rule;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::Updates => (g::UPDATE, tr("Updates")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    for x in Page::ALL {
        let r = nav.cut_top(40.0).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
    }
    // Always there, whatever page is open.
    let newer = ui.st.newer();
    let r = nav.cut_bottom(26.0);
    let version = format!("{} {}", tr("Version"), smooth_core::release::build());
    let mut q = r.inset(11.0, 0.0);
    if newer.is_some() {
        ui.p.fill(q.cut_right(8.0).center(8.0, 8.0), 4.0, c.accent);
    }
    ui.text(&version, q, 12.0, 400, c.dim);
    ui.spot(r, &version, 10.0, Act::Open(What::Settings(Page::Updates))).detail = newer.map_or(String::new(), |v| tr("Version {} is available").replace("{}", &v.to_string()));
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect());
    }
    fn choose(&mut self, title: &str, sub: &str, v: Vec<(String, bool, Act)>) {
        let w = v.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * v.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        self.press(title, sub, label, Kind::Normal, act);
    }
    fn press(&mut self, title: &str, sub: &str, label: &str, kind: Kind, act: Act) {
        self.buttons(title, sub, &[(label, kind, act)]);
    }
    fn buttons(&mut self, title: &str, sub: &str, all: &[(&str, Kind, Act)]) {
        let wide: Vec<_> = all.iter().map(|b| self.ui.p.measure(b.0, 13.0, 600) + 32.0).collect();
        let w = wide.iter().sum::<f32>() + 8.0 * (all.len() - 1) as f32;
        let Some(q) = self.row(title, sub, w) else { return };
        let mut x = q.right() - w;
        for ((label, kind, act), w) in all.iter().zip(wide) {
            self.ui.button(rect(x, q.cy() - 16.0, w, 32.0), None, label, *kind, act.clone()).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
            x += w + 8.0;
        }
    }
    fn value(&mut self, title: &str, sub: &str, v: &str) {
        if let Some(q) = self.row(title, sub, 120.0) {
            self.ui.right(v, rect(q.right() - 120.0, q.y, 120.0, q.h), 13.5, 600, self.ui.c.text);
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// Dark on white in both themes, with the margin that cameras look for.
    fn qr(&mut self, q: &smooth_core::phone::Qr) {
        const SQUARE: f32 = 5.0;
        let side = (q.side + 8) as f32 * SQUARE;
        let r = self.a.cut_top(side + 12.0);
        if self.dry {
            return;
        }
        let r = r.center(side, side);
        self.ui.p.fill(r, 10.0, smooth_core::color::rgb(0xffffff));
        for (y, row) in q.dark.chunks(q.side).enumerate() {
            let mut x = 0;
            // Squares beside each other in one go, or fine lines show between them.
            for run in row.chunk_by(|a, b| a == b) {
                if run[0] {
                    let at = |n: usize| (n + 4) as f32 * SQUARE;
                    self.ui.p.fill(rect(r.x + at(x), r.y + at(y), run.len() as f32 * SQUARE, SQUARE + 0.3), 0.0, smooth_core::color::rgb(0x000000));
                }
                x += run.len();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
    ($cur:expr, $a:ident . $b:ident . $d:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b.$d = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Pill => tr("Pill"),
        Island::Music => tr("Music"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Updates => tr("Windows updates"),
        Island::Gpu => tr("Graphics card"),
        Island::Weather => tr("Weather"),
    }
}

/// What a group is called: like what is in it.
pub fn group_name(st: &State, k: usize) -> String {
    let bar = &st.cfg.bar;
    if k == bar.main() {
        return tr("Bar").into();
    }
    bar.groups.get(k).map_or(String::new(), |g| g.islands.iter().map(|i| island_name(*i)).collect::<Vec<_>>().join(", "))
}
/// The choices for one group, for the panel for arranging the bar.
pub fn group_rows(ui: &mut Ui, a: &mut Rect, k: usize) {
    let mut l = List { a: *a, ui, dry: false };
    screens(&mut l, tr("Screen"), k);
    sizes(&mut l, tr("Size"), k);
    *a = l.a;
}
pub fn group_rows_height(st: &State, k: usize) -> f32 {
    if st.displays.len() < 2 && st.cfg.bar.groups[k].monitor.is_none() {
        62.0
    } else {
        124.0
    }
}
/// How the companion is doing, and whether to offer starting it again.
fn companion(m: Mate) -> (&'static str, bool) {
    match m {
        Mate::Off | Mate::Starting => (tr("Starting…"), false),
        Mate::On => (tr("Connected"), false),
        Mate::Lost => (tr("Disconnected. It is started again in a moment"), true),
        Mate::GaveUp => (tr("Disconnected. It has stopped too often"), true),
        Mate::Mismatch => (tr("Its files are from another version of Smooth"), true),
        Mate::NoNode => (tr("Needs Node.js 26 or newer, from its installer"), false),
        Mate::OldNode => (tr("This Node.js is too old. It needs 26 or newer"), false),
        Mate::NoFiles => (tr("The folder “companion” is missing next to smooth.exe"), true),
    }
}

/// How long something has to last before it is told, and when it is told again.
fn when(l: &mut List, r: &Rule, of: fn(&mut Config) -> &mut Rule, lasts: bool) {
    if r.limit == 0 {
        return;
    }
    let (now, again) = (r.minutes, r.again);
    if lasts {
        let to = |s, m: u32| (s, now == m, Rc::new(move |c: &mut Config| of(c).minutes = m) as Change);
        l.pick(tr("For at least"), "", &[to("2 min", 2), to("5 min", 5), to("10 min", 10), to("20 min", 20)]);
    }
    let to = |s, h: u32| (s, again == h, Rc::new(move |c: &mut Config| of(c).again = h) as Change);
    l.pick(tr("Tell again after"), "", &[to("1 h", 1), to("6 h", 6), to("12 h", 12), to("24 h", 24)]);
}

/// Which screen a group is on. With a single one there is nothing to choose.
fn screens(l: &mut List, title: &str, k: usize) {
    let st = l.ui.st;
    let now = &st.cfg.bar.groups[k].monitor;
    let all = &st.displays;
    if all.len() < 2 && now.is_none() {
        return;
    }
    let to = |on: bool, m: Option<&str>| {
        let m = m.map(String::from);
        (on, Rc::new(move |c: &mut Config| c.bar.groups[k].monitor = m.clone()) as Change)
    };
    let keys: Vec<_> = all.iter().map(|d| d.key.as_str()).collect();
    let at = now.as_deref().filter(|m| *m != MAIN).and_then(|m| Some((m, smooth_core::layout::screen_of(Some(m), &keys)?)));
    // The main one also stands in for one that is not there.
    let away = at.is_some_and(|(m, n)| n == 0 && keys.first().is_none_or(|k| k.split(':').next() != m.split(':').next()));
    let numbers: Vec<_> = (1..=all.len()).map(|n| n.to_string()).collect();
    let mut items = vec![("", to(now.is_none(), None)), ("", to(now.as_deref() == Some(MAIN), Some(MAIN)))];
    (items[0].0, items[1].0) = (tr("Every"), tr("Main"));
    for (n, d) in all.iter().enumerate().filter(|(_, d)| all.len() > 1 && !d.key.is_empty()) {
        items.push((&numbers[n], to(!away && at.is_some_and(|a| a.1 == n), Some(&d.key))));
    }
    let names = all.iter().enumerate().map(|(n, d)| format!("{}: {}", n + 1, if d.label.is_empty() { tr("Screen") } else { &d.label })).collect::<Vec<_>>().join(", ");
    let sub = if away { tr("Its screen is not connected, so it is on the main one").to_string() } else { names };
    let items: Vec<_> = items.into_iter().map(|(s, (on, f))| (s, on, f)).collect();
    l.pick(title, &sub, &items);
}

/// How large a group is. Nothing said, it is like the rest.
fn sizes(l: &mut List, title: &str, k: usize) {
    let now = l.ui.st.cfg.bar.groups[k].size;
    let all = [(tr("General"), None), (tr("Small"), Some(Size::Small)), (tr("Normal"), Some(Size::Normal)), (tr("Large"), Some(Size::Large)), (tr("Larger"), Some(Size::Larger))];
    l.pick(title, tr("Size, also of what opens from it"), &all.map(|(s, z)| (s, now == z, Rc::new(move |c: &mut Config| c.bar.groups[k].size = z) as Change)));
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; "English" => Lang::En, "Português" => Lang::Pt));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Fit windows"), tr("Drag a window to the top and let it go on a part of the screen"), cfg.general.fit_windows, |c| c.general.fit_windows ^= true);
            if cfg.general.fit_windows && st.snap_bar {
                l.button(tr("Windows shows its own shapes too"), tr("Switch them off there, under Snap windows"), tr("Open"), Act::Url("ms-settings:multitasking".into()));
            }
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
            l.section(tr("Music"));
            l.toggle(tr("Colour from the album cover"), tr("Otherwise the music has the accent colour"), cfg.look.album_colour, |c| c.look.album_colour ^= true);
        }
        Page::Bar => {
            l.section(tr("Position"));
            let e = cfg.bar.edge(Island::Apps);
            let to = |s, x: Edge| (s, e == x, Rc::new(move |c: &mut Config| c.bar.set_edge(x)) as Change);
            l.pick(tr("Place on the screen"), "", &[to(tr("Bottom"), Edge::Bottom), to(tr("Top"), Edge::Top)]);
            let a = cfg.bar.groups.get(cfg.bar.main()).map_or(Align::Center, |g| g.align);
            let to = |s, x: Align| (s, a == x, Rc::new(move |c: &mut Config| c.bar.set_align(x)) as Change);
            l.pick(tr("Along the edge"), tr("Away from what you write in, for example"), &[to(tr("Left side"), Align::Left), to(tr("Middle"), Align::Center), to(tr("Right side"), Align::Right)]);
            screens(l, tr("Screen"), cfg.bar.main());
            if cfg.bar.groups[cfg.bar.main()].monitor.is_some() && st.displays.len() > 1 {
                l.note(tr("The other screens have no bar. The Windows taskbar stays hidden there too."));
            }
            sizes(l, tr("Bar"), cfg.bar.main());
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            if !cfg.bar.reserve_space || cfg.bar.hide != Hide::Never {
                l.toggle(tr("Keep to the page"), tr("When a panel opens at the side of the browser, the bar moves next to it"), cfg.bar.follow_page, |c| c.bar.follow_page ^= true);
            }
            // Islands with a place of their own may stay, or go, on their own.
            for (k, g) in cfg.bar.groups.iter().enumerate().filter(|(k, _)| *k != cfg.bar.main()) {
                let now = cfg.bar.hides(g);
                let to = |s, h: Hide| (s, now == h, Rc::new(move |c: &mut Config| c.bar.groups[k].hide = Some(h)) as Change);
                let names = group_name(st, k);
                screens(l, &names, k);
                sizes(l, &names, k);
                l.pick(&names, tr("Hide by itself"), &[to(tr("Never"), Hide::Never), to(tr("When in the way"), Hide::Covered), to(tr("Always"), Hide::Always)]);
                if now == Hide::Never && cfg.bar.reserve_space {
                    let on = g.float;
                    l.switch(tr("Lie over the windows"), tr("Otherwise maximised windows end next to it"), on, Act::Set(Rc::new(move |c| c.bar.groups[k].float = !on)));
                }
                if g.can_tuck() {
                    let on = g.tucked;
                    l.switch(tr("Leave only a mark"), tr("A click on it brings the island back"), on, Act::Set(Rc::new(move |c| c.bar.groups[k].tucked = !on)));
                }
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them, or away from it to give them a place of their own at the top or the bottom."));
            l.button(tr("Arrange the bar"), tr("Move whole groups on the screen, with lines to guide them"), tr("Start"), Act::Arrange(Arrange::Start));
            l.button(tr("Arrangement"), tr("Every island where it was at first"), tr("Reset"), Act::Set(Rc::new(|c| c.bar.groups = Bar::default().groups)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed()) {
                let on = cfg.bar.has(i);
                let sub = match i {
                    Island::Updates => tr("Only there while Windows has one waiting"),
                    Island::Gpu => tr("Temperature and load, from NVIDIA only"),
                    Island::Weather => tr("Without it, the weather is next to the clock"),
                    _ => "",
                };
                l.switch(island_name(i), sub, on, Act::Set(Rc::new(move |c| c.bar.switch(i, !on))));
            }
            if cfg.bar.has(Island::Music) {
                l.section(tr("Closed music island"));
                let names =
                    [(Tune::Cover, tr("Album cover")), (Tune::Title, tr("Title")), (Tune::Artist, tr("Artist")), (Tune::Buttons, tr("Previous, pause and next")), (Tune::Wave, tr("Sound wave"))];
                for (t, name) in names {
                    let on = cfg.bar.music.contains(&t);
                    l.switch(name, "", on, Act::Set(Rc::new(move |c| c.bar.show_tune(t, !on))));
                }
            }
            l.section(tr("Layouts"));
            l.note(tr("A layout keeps where the islands are, on which screen, and when they hide. Change it, and only the one in use changes."));
            if !cfg.bar.layouts.is_empty() {
                l.field(tr("In use"), tr("What it is called"), Field::LayoutName, tr("Standard"));
            }
            for name in cfg.bar.layout_names().into_iter().filter(|n| *n != cfg.bar.layout) {
                let to = name.to_string();
                l.buttons(
                    layout_name(name),
                    "",
                    &[(tr("Use"), Kind::Normal, Act::Set(Rc::new(move |c| c.bar.use_layout(&to)))), (tr("Delete"), Kind::Normal, Act::Open(What::Menu(Menu::LayoutDelete(name.into()))))],
                );
            }
            l.field(tr("New layout"), tr("Starts as a copy of this one. Type a name and press Enter"), Field::LayoutNew, tr("Work"));
            l.section(tr("Apps"));
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.toggle(tr("Headphones and controllers"), tr("When one is connected, with its battery if it tells"), cfg.alerts.gear, |c| c.alerts.gear ^= true);
            l.section(tr("When there is nothing else to tell"));
            l.toggle(tr("Next today"), tr("What comes next in your calendars and reminders"), cfg.alerts.later, |c| c.alerts.later ^= true);
            l.toggle(
                tr("Rain on its way"),
                if cfg.weather.town.is_some() { tr("When it is likely within three hours") } else { tr("Needs your town, under “Weather and accounts”") },
                cfg.alerts.rain,
                |c| c.alerts.rain ^= true,
            );
            l.section(tr("This computer"));
            l.note(tr("Told in the pill once it has lasted, and not during a game."));
            let off = tr("Off");
            let r = cfg.watch;
            l.pick(tr("Graphics card hotter than"), "", picks!(r.gpu.limit, watch.gpu.limit; off => 0, &degrees(st, 80.0) => 80, &degrees(st, 85.0) => 85, &degrees(st, 90.0) => 90));
            when(l, &r.gpu, |c| &mut c.watch.gpu, true);
            l.pick(tr("Disk with less free than"), "", picks!(r.disk.limit, watch.disk.limit; off => 0, "15%" => 85, "10%" => 90, "5%" => 95));
            when(l, &r.disk, |c| &mut c.watch.disk, false);
            l.pick(tr("Memory in use above"), "", picks!(r.memory.limit, watch.memory.limit; off => 0, "80%" => 80, "90%" => 90, "95%" => 95));
            when(l, &r.memory, |c| &mut c.watch.memory, true);
            l.pick(tr("A program busy in the background"), tr("Share of one core of the processor"), picks!(r.process.limit, watch.process.limit; off => 0, "50%" => 50, "70%" => 70, "90%" => 90));
            when(l, &r.process, |c| &mut c.watch.process, true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section("Claude Code");
            let to = |s: &str, a: Agents| (s.to_string(), st.claude_tells == a, Act::ClaudeTells(a));
            l.choose(tr("Tell me"), tr("A click opens its window"), vec![to(tr("Off"), Agents::Off), to(tr("When needed"), Agents::Needed), to(tr("Also when done"), Agents::All)]);
            l.note(tr("This adds hooks to the settings of Claude Code, and Off removes them. Smooth never reads the conversation."));
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("Microphone"));
            let key = cfg.general.mic_key.as_str();
            let (sub, label) = match key {
                _ if st.recording => (tr("Esc changes nothing, Del takes the shortcut away"), tr("Press the keys…")),
                "" => (tr("Switches it off and on for every app"), tr("Choose keys")),
                _ if st.mic_key_taken => (tr("Another program has these keys. Choose others"), key),
                _ => (tr("Switches it off and on for every app"), key),
            };
            l.button(tr("Mute the microphone"), sub, label, Act::MicKey);
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["conta com limites", "contas com limites"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            if st.claude_ready {
                l.row("Claude Code", tr("Connected: limits update while you use it"), 0.0);
            } else {
                l.button("Claude Code", tr("Reads your limits from its status line, never your account"), tr("Connect"), Act::ClaudeSetup);
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["conta com limites", "contas com limites"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.has(Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| c.bar.switch(Island::Ai, !on))));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in st.calendars.iter().enumerate() {
                let (name, how) = match u {
                    Some(u) => (short_url(u), tr("Refreshes every half hour")),
                    None => (tr("A calendar").into(), tr("Its address was protected for another Windows account. Add it again")),
                };
                l.button(
                    &name,
                    how,
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
            l.section(tr("Music"));
            match st.spotify {
                Account::Off => {
                    l.field("Spotify", tr("Client ID of your own app there; needs Premium"), Field::Spotify, "Client ID");
                    l.button(tr("Redirect URI for that app"), REDIRECT, tr("Copy"), Act::Copy(REDIRECT.into()));
                    if !cfg.feeds.spotify.is_empty() {
                        l.button(tr("Save songs to Spotify"), tr("Your browser opens to sign in. The player then has a heart"), tr("Connect"), Act::Spotify(true));
                    }
                }
                Account::Waiting => l.button("Spotify", tr("Waiting for your browser"), tr("Cancel"), Act::Spotify(false)),
                Account::On => l.button("Spotify", tr("Connected. A heart in the player saves the song"), tr("Disconnect"), Act::Spotify(false)),
            }
            l.note(tr("The sign-in is encrypted on this PC and lasts six months. To take it back at Spotify too, remove the app under spotify.com/account/apps."));
            l.section(tr("Companion"));
            l.note(tr("A second program, in Node.js, for what needs a login or the network. It runs only while something here is on."));
            l.toggle(tr("Try the companion"), tr("Says what time it is. Uses no internet"), cfg.companion.test, |c| c.companion.test ^= true);
            if cfg.companion.test {
                let (how, again) = companion(st.mate);
                match st.mate {
                    Mate::NoNode | Mate::OldNode => l.button(tr("Companion"), how, "nodejs.org", Act::Url("https://nodejs.org/en/download".into())),
                    Mate::On => {
                        let ready = st.parts.get("test").is_some_and(|p| p.0 == Phase::Ready);
                        let sub = if st.mate_time.is_empty() { how } else { &st.mate_time };
                        if ready {
                            l.button(tr("Companion"), sub, tr("Ask"), Act::Mate("test", "time"));
                        } else {
                            l.row(tr("Companion"), sub, 0.0);
                        }
                    }
                    _ => {}
                }
                if again {
                    l.button(tr("Companion"), how, tr("Try again"), Act::MateAgain);
                } else if matches!(st.mate, Mate::Off | Mate::Starting) {
                    l.row(tr("Companion"), how, 0.0);
                }
            }
            iphone(l);
            l.section("Claude");
            l.toggle(tr("Let Claude look at this computer"), tr("Load, temperature, programs and alerts of the last 24 hours. It can only read"), cfg.companion.claude, |c| c.companion.claude ^= true);
            if cfg.companion.claude {
                match &st.node {
                    None => l.button("Node.js", tr("Needs Node.js 26 or newer, from its installer"), "nodejs.org", Act::Url("https://nodejs.org/en/download".into())),
                    Some(n) => {
                        let (code, desktop) = crate::share::setup(n);
                        l.button("Claude Code", tr("A command for the Command Prompt"), tr("Copy"), Act::Copy(code));
                        l.button("Claude Desktop", tr("For claude_desktop_config.json"), tr("Copy"), Act::Copy(desktop));
                    }
                }
                l.note(tr("What Claude asks for goes to Anthropic, as everything you write to it does. Never what you copied, notifications, window titles or files. Switching this off deletes what was kept."));
            }
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.pick(
                tr("Forget it after"),
                tr("What you keep stays"),
                picks!(cfg.feeds.clipboard_days, feeds.clipboard_days; tr("1 day") => 1, tr("7 days") => 7, tr("30 days") => 30, tr("Never") => 0),
            );
            if !st.stash.items.is_empty() {
                l.button(tr("What you copied"), "", tr("Clear everything"), Act::Open(What::Menu(Menu::StashClear)));
            }
            l.section(tr("What goes online"));
            l.note(tr("A question to GitHub for new versions, unless you switch it off under Updates. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub, saving songs to Spotify. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::Updates => {
            let own = Version::own();
            let day = |r: &Release| r.day.map_or(String::new(), |d| capital(&long_date(d)));
            l.section(smooth_core::APP);
            l.value(tr("Installed version"), "", &smooth_core::release::build());
            if let Some(r) = st.releases.first() {
                l.value(tr("Newest version"), &day(r), &r.version.to_string());
            }
            if let Some(v) = st.newer() {
                let title = tr("Version {} is available").replace("{}", &v.to_string());
                l.press(&title, tr("Smooth closes for a few seconds and opens again"), tr("Update"), Kind::Primary, Act::Update(v));
            }
            let how = match st.looked {
                Looked::Never => tr("Not looked yet").into(),
                Looked::Now => tr("Looking…").into(),
                Looked::Failed => tr("GitHub did not answer. Nothing has changed").into(),
                Looked::At(t) if st.newer().is_none() => format!("{} · {}", tr("You have the newest version"), st.clock(minutes(t))),
                Looked::At(t) => st.clock(minutes(t)),
            };
            l.button(tr("Look for new versions"), &how, tr("Look now"), Act::Releases);
            l.toggle(tr("Look by itself"), tr("Asks GitHub after the start and once a day. Nothing is downloaded"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("A window opens that downloads the version, checks it and puts it in place. It asks whether Smooth opened well, and goes back if not."));
            let others: Vec<_> = st.releases.iter().filter(|r| r.version != own && Some(r.version) != st.newer()).collect();
            if !others.is_empty() {
                l.section(tr("Other versions"));
                l.note(tr("Every version gets back the settings it had. One you have not used takes the present ones, and may not understand all of them."));
                for r in others {
                    l.button(&r.version.to_string(), &day(r), tr("Use this one"), Act::Update(r.version));
                }
            }
        }
        Page::About => {
            l.section(smooth_core::APP);
            l.button(&format!("{} {}", tr("Version"), smooth_core::release::build()), tr("A newer one is put in place only when you say so"), tr("Updates"), Act::Open(What::Settings(Page::Updates)));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// What the user registers at Spotify. The port may be another one when it is used.
const REDIRECT: &str = "http://127.0.0.1:3000/callback";

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn iphone(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg.companion;
    l.section("iPhone");
    l.toggle(tr("Let an iPhone in"), tr("Files, texts and music, by its Shortcuts and your own Tailscale network"), cfg.iphone, |c| c.companion.iphone ^= true);
    if !cfg.iphone {
        return;
    }
    let (how, again) = companion(st.mate);
    let part = st.parts.get("iphone");
    let ready = part.is_some_and(|p| p.0 == Phase::Ready);
    match (st.mate, part.and_then(|p| p.1.as_deref())) {
        (Mate::NoNode | Mate::OldNode, _) => l.button(tr("Companion"), how, "nodejs.org", Act::Url("https://nodejs.org/en/download".into())),
        (Mate::On, _) if ready => match &st.phone_qr {
            None => l.button(tr("Add an iPhone"), tr("Shows a code for the shortcut “Smooth: parear”. It is good for five minutes"), tr("Show code"), Act::Phone(PhoneAct::Pair)),
            Some(q) => {
                l.button(tr("Add an iPhone"), tr("Scan it with the shortcut “Smooth: parear”, not with the camera"), tr("Cancel"), Act::Phone(PhoneAct::StopPairing));
                l.qr(q);
            }
        },
        (Mate::On, Some("no-tailscale")) => {
            l.button("Tailscale", tr("Not connected on this PC. Nothing listens until it is"), "tailscale.com", Act::Url("https://tailscale.com/download/windows".into()))
        }
        (Mate::On, Some("port-in-use")) => l.row("iPhone", tr("Another program uses its port, 41780"), 0.0).map_or((), drop),
        (Mate::On, Some("no-folder")) => l.row("iPhone", tr("The folder cannot be used. Choose another one"), 0.0).map_or((), drop),
        _ if again => l.button(tr("Companion"), how, tr("Try again"), Act::MateAgain),
        _ => l.row(tr("Companion"), how, 0.0).map_or((), drop),
    }
    for (id, name) in &st.phones {
        l.press(name, tr("Paired"), tr("Remove"), Kind::Normal, Act::Phone(PhoneAct::Forget(id.clone())));
    }
    if let Some(f) = crate::phone::folder(&cfg.iphone_folder) {
        let f = f.to_string_lossy().into_owned();
        l.buttons(tr("Folder"), &f, &[(tr("Open"), Kind::Normal, Act::Url(f.clone())), (tr("Change"), Kind::Normal, Act::Phone(PhoneAct::Folder))]);
    }
    l.toggle(tr("It may switch this PC off"), tr("Lock, sleep, restart and shut down, with 30 seconds to cancel"), cfg.iphone_power, |c| c.companion.iphone_power ^= true);
    let log = crate::phone::log();
    if log.is_file() {
        l.button(tr("What it did"), tr("Times and kinds, never contents"), tr("Open"), Act::Url(log.to_string_lossy().into_owned()));
    }
    l.note(tr("Files are only stored, never opened, and replace nothing. What you put into the folder “To iPhone” can be fetched from there."));
}

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 290.0) else { return };
    let c = l.ui.c;
    let choices = ["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let col = smooth_core::color::Color::parse(hex).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if hex.is_empty() {
            l.ui.center("A", r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = if hex.is_empty() { tr("Automatic") } else { hex };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
