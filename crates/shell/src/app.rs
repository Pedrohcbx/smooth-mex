//! The program: one thread that waits, hears what happened, changes the state and repaints
//! what the change touched. Between events it sleeps.
use crate::companion::{self, Mate, News};
use crate::icons::FACE;
use crate::jobs::{self, Link, Loader, Msg};
use crate::overlay::{belongs_to, in_the_middle, Overlay, Panel, Scene, Shown, Side, Sides, Slot};
use crate::state::*;
use crate::surface::{Place, Poke, LEAP};
use crate::ui::g;
use crate::views::topic;
use crate::win::{self, Call, Ev};
use smooth_compose::{Bitmap, Gfx};
use smooth_core::agents::{Agent, Phase};
use smooth_core::claude::Told;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, Config, Edge, Glass, Hide, Island, Lang, MotionSpeed, MotionStyle, Seat, Theme};
use smooth_core::edit::TextBox;
use smooth_core::gear;
use smooth_core::i18n::tr;
use smooth_core::remind;
use smooth_core::shortcut::Shortcut;
use smooth_core::store;
use smooth_core::usage::{self, Turn};
use smooth_core::watch::{Kind, Reading, Watch};
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Speed, Style};
use smooth_platform as os;
use smooth_platform::{audio, keys, media, net, notify, power, taskbar, tray, updates, util, wins};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Things that happen at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Minute,
    Second,
    Stats,
    /// Something the pill shows has run out.
    Pill,
    Windows,
    /// Is anything covering a screen?
    Look,
    Cover,
    Tip,
    /// The pointer left a preview.
    Unhover,
    /// Is something still being dragged?
    Drag,
    /// Nothing has come of what was started.
    Passing,
    /// Put what was chosen where the user was writing.
    Paste,
    /// The picture of a screenshot reaches the pill.
    Land,
    /// What is being dragged hangs straight again.
    Level,
    Reveal,
    /// Is the window on the pointer still wanted there?
    Haul,
    /// Where is the window that somebody drags?
    Fit,
    /// It was let go, and can be put in its place.
    Fitted,
    /// Icons of what is being started hop again.
    Hop,
    Switcher,
    Apps,
    Files,
    Towns,
    Rescan,
    /// Which controllers are there?
    Pads,
    /// Has something been connected?
    Gear,
    /// By now it may tell how full it is.
    Charge,
    Weather,
    Calendars,
    Github,
    Releases,
    Limits,
    Updates,
    /// Is anything of this computer worth a word?
    Watch,
    Agents,
    /// Something that was copied may be too old now.
    Expire,
    Save,
    Restyle,
    Display,
    Trim,
    /// The second click of a double click on a tray icon did not come.
    TrayClick,
}

/// After this many failures the taskbar comes back while we keep trying.
const GIVE_BACK: u32 = 3;
/// How long a login code is offered.
const CODE: Duration = Duration::from_secs(45);
/// How long the pill of a hidden bar stays out for a reminder.
const RING: Duration = Duration::from_secs(60);

/// What must be written to disk.
#[derive(Default)]
pub struct Unsaved {
    pub config: bool,
    pub todos: bool,
    pub own: bool,
    pub timer: bool,
    pub stash: bool,
    pub shelf: bool,
    pub screen: bool,
}

/// Something is being started. Until its window comes, the keyboard stays where it was, and that may be
/// with us. Windows lets the new window have it only sometimes: not after the next key, and that is
/// already the release of Enter; and not if a program hands the work to a copy that is running, as browsers do.
struct Passing {
    /// Who had the keyboard at the start, and who gets it back if nothing comes.
    holder: isize,
    before: isize,
    /// The windows that were open then.
    known: Vec<isize>,
}

pub struct Services {
    pub audio: Sender<audio::Cmd>,
    pub media: Sender<media::Cmd>,
    pub net: Sender<net::Cmd>,
    pub mic: Sender<os::mic::Cmd>,
    pub notes: Sender<notify::Cmd>,
    pub light: Sender<power::Cmd>,
    pub stats: Sender<jobs::Ask>,
    pub clips: Sender<()>,
    pub mate: Sender<companion::Cmd>,
    pub loader: Loader,
}

/// How it was started.
#[derive(Clone, Copy, Default)]
pub struct Run {
    /// Beside the Windows taskbar: no keys taken, nothing hidden.
    pub trial: bool,
    /// Never take the keyboard; for automatic checks.
    pub hands_off: bool,
    /// Only on these screens: the first is bit 0. None of them means whatever the settings say.
    pub screens: u32,
}

pub struct App {
    pub gfx: Rc<Gfx>,
    pub st: State,
    pub motion: Motion,
    pub run: Run,
    pub link: Link,
    rx: Receiver<Msg>,
    host: isize,
    pub to: Services,
    pub screens: Vec<Overlay>,
    pub shown: Shown,
    /// A window that somebody drags, and one that is about to go to its place.
    pub fitted: Option<isize>,
    pub fit_later: Option<(isize, Rect)>,
    pub dirty: u32,
    timers: Vec<(Tick, Instant)>,
    pub unsaved: Unsaved,
    lister: wins::Lister,
    walls: HashMap<isize, Rc<Bitmap>>,
    /// How full each limit was at the last look: account, limit, length.
    used_up: HashMap<(String, String, i64), f32>,
    /// Windows with an icon next to the clock, and whether they belong to Windows Update.
    updaters: HashMap<isize, bool>,
    /// Whether there is a graphics card that tells about itself was asked not long ago.
    gpu_asked: bool,
    watch: Watch,
    /// What the watch has found and nobody was told yet.
    worth: Vec<Reading>,
    /// When T3 Code last wrote something.
    agents_at: Option<(u64, std::time::SystemTime)>,
    /// Where Claude Code last asked for the user, and when.
    claude_asked: Option<(String, Instant)>,
    // The pointer and the keyboard.
    pub hover: Option<(isize, Slot, Option<Place>)>,
    /// Where it is, on which input window.
    pub pointer: Option<(isize, f32, f32)>,
    /// Where the last event had it, on the desktop.
    pub last: (i32, i32),
    /// Parts of a wheel step not used yet.
    pub turned: i32,
    pub grab: crate::input::Grab,
    pub focus_tray: bool,
    pub focus: Option<(isize, Slot, Place)>,
    /// What the place with the focus is called.
    pub focus_name: String,
    /// The panel was opened by pointing, so it leaves with the pointer and never takes the keyboard.
    pub soft: bool,
    /// Whose keyboard it was before a panel took it.
    before: isize,
    active: bool,
    passing: Option<Passing>,
    // The world outside.
    /// Screens covered by something that is full screen, and those where a window reaches a group of islands.
    pub covered: Vec<isize>,
    reached: Vec<(isize, usize)>,
    /// The screen where the pointer called the bar back.
    pub revealed: Option<(isize, Edge)>,
    pub game: bool,
    visible: bool,
    listening: bool,
    used: (String, i64),
    /// The last notification shown, and when.
    said: (String, Instant),
    /// How many times in a row the screens could not be set up.
    failed: u32,
    pub tray_click: Option<(usize, Instant)>,
    /// Apps being started, how many windows each had before, and how many hops are left.
    starting: Vec<(String, usize, u32)>,
    pub switch_all: Vec<isize>,
    // What was copied; see `clips`.
    pub pasting: Option<crate::clips::Pasting>,
    pub flight: Option<crate::clips::Flight>,
    pub shots: smooth_core::stash::ShotOffers,
    /// The last version of a screenshot that is being drawn on.
    pub sketch: Option<u64>,
    /// What is being dragged into another program.
    pub taking: Option<crate::clips::Taking>,
    /// Bring what is selected into view after the next painting.
    pub reveal: bool,
    /// Whether the island at the top had something to show.
    top: bool,
    /// The reminder the pill came out for: its name and its time.
    rang: Option<(String, i64)>,
    apps_at: Option<Instant>,
    /// How long to wait before each further look at them, the next one last.
    apps_again: Vec<u64>,
    /// The pins the order of the apps was made for.
    pins_were: Vec<String>,
    /// Until then everything connected was there before us.
    settled: Instant,
    quit: bool,
}

pub fn file(name: &str) -> PathBuf {
    util::data_dir().join(name)
}

impl App {
    pub fn new(run: Run) -> Result<App> {
        let _ = std::fs::create_dir_all(util::data_dir());
        let mut cfg = Config::load(&file("config.toml"));
        // Written by hand, or by a version that did not protect them.
        let mut sealed = false;
        for c in cfg.feeds.calendars.iter_mut().filter(|c| !os::secret::is_sealed(c)) {
            if let Ok(s) = os::secret::seal(c) {
                (*c, sealed) = (s, true);
            }
        }
        let look = util::system_look();
        win::register()?;
        let host = win::host()?;
        let (link, rx) = Link::new(host);
        let gfx = Gfx::new()?;
        gfx.shared.set_family(&cfg.look.font);
        let mut st = State::new(cfg, look);
        st.user = util::user_name();
        st.todos = store::load(&file("todos.json"));
        st.own = store::load(&file("events.json"));
        st.timer = store::load::<Option<store::KeptTimer>>(&file("timer.json")).and_then(|k| Timer::kept(&k, util::now()));
        st.stash = store::load(&file("stash.json"));
        st.shelf = store::load(&file("shelf.json"));
        let kept = st.stash.items.len();
        st.stash.drop_codes();
        let codes = kept != st.stash.items.len();
        st.open_calendars();
        st.screen = store::load(&file("screen.json"));
        if crate::spotify::connected() {
            st.spotify = Account::On;
        }
        st.battery = power::battery();
        (st.claude_ready, st.claude_tells) = (crate::install::claude_ready(), crate::install::claude_tells());
        st.autostart = crate::install::autostart();
        let to = Services {
            audio: audio::start(link.post(Msg::Sound)),
            media: media::start(link.post(Msg::Track)),
            net: net::start(link.post(Msg::Net)),
            mic: os::mic::start(link.post(|(m, ours)| Msg::Mic(m, ours))),
            notes: notify::start(link.post(Msg::Notes)),
            light: power::brightness(link.post(Msg::Screens)),
            stats: jobs::stats(&link),
            clips: jobs::clips(&link),
            mate: companion::start(&link),
            loader: Loader::new(&link),
        };
        let mut a = App {
            gfx,
            st,
            motion: Motion::default(),
            run,
            link,
            rx,
            host,
            to,
            screens: vec![],
            shown: Shown::default(),
            fitted: None,
            fit_later: None,
            dirty: topic::ALL,
            timers: vec![],
            unsaved: Unsaved::default(),
            lister: wins::Lister::default(),
            walls: HashMap::new(),
            used_up: HashMap::new(),
            updaters: HashMap::new(),
            gpu_asked: false,
            watch: Watch::default(),
            worth: vec![],
            agents_at: None,
            claude_asked: None,
            hover: None,
            pointer: None,
            last: (0, 0),
            turned: 0,
            grab: crate::input::Grab::None,
            focus_tray: false,
            focus: None,
            focus_name: String::new(),
            soft: false,
            before: 0,
            passing: None,
            active: false,
            covered: vec![],
            reached: vec![],
            revealed: None,
            game: false,
            visible: true,
            listening: false,
            used: (String::new(), util::now()),
            said: (String::new(), Instant::now()),
            failed: 0,
            tray_click: None,
            starting: vec![],
            switch_all: vec![],
            pasting: None,
            flight: None,
            shots: Default::default(),
            sketch: None,
            taking: None,
            reveal: false,
            top: false,
            rang: None,
            apps_at: None,
            apps_again: vec![],
            pins_were: vec![],
            settled: Instant::now() + Duration::from_secs(10),
            quit: false,
        };
        a.tidy();
        a.unsaved.config |= sealed;
        a.unsaved.stash |= codes;
        if sealed || codes {
            a.after(Tick::Save, 500);
        }
        a.expire();
        a.look();
        a.windows();
        a.build()?;
        a.take_over();
        a.mic_key();
        // Everything else arrives while the bar is already there.
        wins::watch(a.link.post(Msg::Windows));
        os::privacy::watch(a.link.post(Msg::InUse));
        os::apps::watch(a.link.post(|()| Msg::AppsChanged));
        a.refresh_apps();
        a.wallpaper();
        a.power();
        let now = Instant::now();
        for t in [Tick::Minute, Tick::Weather, Tick::Calendars, Tick::Github, Tick::Limits, Tick::Agents, Tick::Look, Tick::Pads] {
            a.at(t, now);
        }
        // Later than all of these: the start is busy enough, and this one can wait.
        a.after(Tick::Releases, 40_000);
        // It takes a while, and nobody waits for it.
        a.after(Tick::Updates, 45_000);
        a.after(Tick::Watch, 60_000);
        if !a.st.cfg.companion.on().is_empty() {
            a.want_mate();
        }
        crate::install::refresh();
        if crate::install::fresh() {
            a.apps_changed(4000);
        }
        if !a.st.cfg.general.welcomed && !run.hands_off {
            a.open(What::Welcome(0), None, None);
        }
        Ok(a)
    }

    // Time.

    /// Do this at `when`; an earlier appointment is kept.
    pub fn at(&mut self, t: Tick, when: Instant) {
        match self.timers.iter_mut().find(|x| x.0 == t) {
            Some(x) => x.1 = x.1.min(when),
            None => self.timers.push((t, when)),
        }
    }
    pub fn after(&mut self, t: Tick, ms: u64) {
        self.at(t, Instant::now() + Duration::from_millis(ms));
    }
    /// Do this `ms` from now, however often it was asked for before.
    pub fn later(&mut self, t: Tick, ms: u64) {
        self.cancel(t);
        self.after(t, ms);
    }
    pub fn cancel(&mut self, t: Tick) {
        self.timers.retain(|x| x.0 != t);
    }
    pub fn waiting(&self, t: Tick) -> bool {
        self.timers.iter().any(|x| x.0 == t)
    }

    pub fn main_loop(&mut self) {
        while !self.quit {
            let next = self.settle();
            // The compositor sends what was changed from inside `GetMessageW`. Waiting in any
            // other way, however similar, leaves its changes lying around until something else happens.
            unsafe {
                let mut m = MSG::default();
                let due = next.is_some_and(|t| t <= Instant::now());
                if !due {
                    let ms = next.map_or(60_000, |t| t.saturating_duration_since(Instant::now()).as_millis().min(60_000) as u32 + 1);
                    SetTimer(Some(util::hwnd(self.host)), 1, ms, None);
                    if !GetMessageW(&mut m, None, 0, 0).as_bool() {
                        self.quit = true;
                    }
                    // Without this the key that wakes us up types nothing.
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    if m.message == WM_QUIT {
                        self.quit = true;
                    }
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            while let Some(e) = win::next() {
                self.event(e);
            }
            self.link.awake();
            while let Ok(m) = self.rx.try_recv() {
                self.message(m);
            }
            let now = Instant::now();
            let due: Vec<Tick> = self.timers.iter().filter(|t| t.1 <= now).map(|t| t.0).collect();
            for t in due {
                self.cancel(t);
                self.tick(t);
            }
        }
        self.leave();
    }

    /// Repaint what changed and find out when something happens next.
    fn settle(&mut self) -> Option<Instant> {
        if self.dirty != 0 {
            self.come_and_go();
            self.aside();
            let dirty = std::mem::take(&mut self.dirty);
            self.refresh(dirty);
        }
        let now = Instant::now();
        let mut next = None::<Instant>;
        for s in &mut self.screens {
            if let Some(t) = s.tick(now) {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        }
        self.timers.iter().map(|t| t.1).chain(next).min()
    }

    /// The music is there only while something plays, except at the top.
    fn come_and_go(&mut self) {
        if self.panel() == Some(&What::Music) && !self.st.says(Island::Music) {
            self.close(false);
        }
        let there = self.st.present(Island::Music);
        if std::mem::replace(&mut self.top, there) != there {
            // It has to know whether something is in its way.
            self.follow();
            self.later(Tick::Look, 60);
        }
    }
    fn refresh(&mut self, dirty: u32) {
        let mut failed = false;
        for s in &mut self.screens {
            failed |= s.refresh(&self.st, self.motion, &self.shown, dirty).is_err();
        }
        // The graphics device can be taken away at any time: a driver update, a crash, sleep.
        if failed && self.gfx.recover() {
            self.restyle();
            for s in &mut self.screens {
                let _ = s.refresh(&self.st, self.motion, &self.shown, topic::ALL);
            }
        }
        let wanted: Vec<String> = self.st.wanted.borrow_mut().drain().collect();
        self.take_off();
        if std::mem::take(&mut self.reveal) {
            if let Some((n, slot)) = self.front() {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
                    let what = s.what.clone();
                    s.page.reveal(cx, &what)
                });
            }
        }
        if !wanted.is_empty() {
            self.thin_out();
        }
        for k in wanted {
            // Remember that it is on its way, or it would be asked for with every repaint.
            if self.st.icons.borrow_mut().insert(k.clone(), None).is_none() {
                self.to.loader.load(k);
            }
        }
        self.check_focus();
        self.demand();
        crate::uia::publish(self);
    }

    /// Is something open that has the graphics card on it?
    fn gpu_on_show(&self) -> bool {
        matches!(self.panel(), Some(What::Widget(Island::Gpu))) || self.panel() == Some(&What::Music) && self.st.section == Section::Tools
    }
    /// Start and stop whatever costs something, depending on what is on show.
    fn demand(&mut self) {
        let widget = match self.shown.panel.as_ref().map(|p| &p.what) {
            Some(What::Widget(i)) => Some(*i),
            _ => None,
        };
        // The tools of the open island have the graphics card, wherever that has an island of its own.
        let top = self.gpu_on_show() && widget.is_none();
        let measured = |i: &Island| matches!(i, Island::Memory | Island::Cpu | Island::Disk | Island::Network | Island::Gpu);
        let seen = |i: &Island| self.screens.iter().any(|s| s.sides.shows(*i));
        let stats =
            top || widget.is_some_and(|i| measured(&i)) || self.visible && !self.game && (Island::ALL.iter().any(|i| measured(i) && seen(i)) || self.st.cfg.bar.has(Island::Gpu) && !self.gpu_asked);
        if stats && !self.waiting(Tick::Stats) {
            // Real numbers as soon as possible: the processor's load needs two looks.
            self.after(
                Tick::Stats,
                if self.st.cpu.len() < 2 {
                    250
                } else if widget.is_some() {
                    1000
                } else {
                    2000
                },
            );
        } else if !stats {
            self.cancel(Tick::Stats);
        }
        // The second hand: a running timer, or a song that is being looked at.
        let player = self.shown.panel.as_ref().is_some_and(|p| matches!(p.what, What::Home | What::Music));
        let playing = self.st.track.as_ref().is_some_and(|t| t.playing);
        let running = self.st.timer.as_ref().filter(|t| t.paused.is_none()).map(|t| t.left());
        if let Some(left) = running {
            let ms = left.subsec_millis() as u64 + 2;
            self.after(Tick::Second, if ms > 990 || left.is_zero() { 1 } else { ms });
        } else if player && playing || self.st.leaving.is_some() {
            self.after(Tick::Second, 1000);
        }
        // When does what the pill shows run out?
        let now = Instant::now();
        let ends = [
            self.st.volume_until,
            self.st.toast.as_ref().map(|t| t.until),
            self.st.code.as_ref().map(|c| c.until),
            self.st.shot.map(|s| s.until),
            self.st.notice.as_ref().map(|n| n.until),
            self.st.ringing,
        ];
        if let Some(t) = ends.into_iter().flatten().filter(|t| *t > now).min() {
            self.cancel(Tick::Pill);
            self.at(Tick::Pill, t);
        }
        let dance = self.visible && !self.game && playing && !self.motion.reduced && self.screens.iter().any(|s| s.has_wave());
        if dance != self.listening {
            self.listening = dance;
            if dance {
                audio::listen(self.link.post(Msg::Levels));
            } else {
                audio::stop_listening();
                for s in &self.screens {
                    s.levels(&[0.0; 5], Duration::from_millis(250));
                }
            }
        }
    }

    fn tick(&mut self, t: Tick) {
        match t {
            Tick::Minute => {
                self.st.now = util::local_now();
                self.dirty |= topic::CLOCK | topic::AGENDA;
                self.remind();
                self.power();
                self.screen_time();
                if self.st.now / 60 % 10 == 0 && self.st.stats.gpu.is_none() {
                    self.gpu_asked = false;
                }
                self.after(Tick::Minute, (60 - self.st.now.rem_euclid(60)) as u64 * 1000 + 20);
            }
            Tick::Second => {
                self.countdown();
                if self.st.timer.as_ref().is_some_and(|t| t.paused.is_none() && t.left().is_zero()) {
                    self.timer_done();
                }
                self.dirty |= topic::TIMER | if self.shown.panel.as_ref().is_some_and(|p| matches!(p.what, What::Home | What::Music)) { topic::MEDIA } else { 0 };
            }
            Tick::Stats => {
                let top = match self.shown.panel.as_ref().map(|p| &p.what) {
                    Some(What::Widget(Island::Memory)) => Some(true),
                    Some(What::Widget(Island::Cpu)) => Some(false),
                    _ => None,
                };
                let gpu = self.st.cfg.bar.has(Island::Gpu) || self.gpu_on_show();
                // Its island comes only with an answer, so somebody has to ask first.
                self.gpu_asked |= gpu;
                let _ = self.to.stats.send(jobs::Ask::Show { top, gpu });
            }
            Tick::Watch => {
                let r = &self.st.cfg.watch;
                let share = self.st.cfg.companion.claude;
                if r.any() || share {
                    let (gpu, processes) = (share || r.gpu.limit > 0, (share || r.process.limit > 0) && !self.game);
                    let _ = self.to.stats.send(jobs::Ask::Watch { gpu, processes, share });
                    self.after(Tick::Watch, 60_000);
                }
            }
            Tick::Pill => {
                let now = Instant::now();
                if self.st.toast.as_ref().is_some_and(|t| t.until <= now) {
                    self.st.toast = None;
                }
                if self.st.code.as_ref().is_some_and(|c| c.until <= now) {
                    self.st.code = None;
                    if self.soft && self.panel() == Some(&What::Code) {
                        self.close(false);
                    }
                }
                if self.st.notice.as_ref().is_some_and(|n| n.until <= now) {
                    self.st.notice = None;
                }
                self.shot_expires();
                self.dirty |= topic::PILL | topic::NOTES;
            }
            Tick::Paste => self.go_on_pasting(),
            Tick::Land => self.land(),
            Tick::Level => self.level(),
            Tick::Windows => {
                self.windows();
                self.look_around();
            }
            Tick::Passing => {
                if let Some(p) = self.passing.take() {
                    let ours = self.screens.iter().any(|s| s.input == p.holder);
                    if ours && wins::foreground() == p.holder && self.shown.panel.is_none() && wins::exists(p.before) {
                        wins::activate(p.before);
                    }
                }
            }
            Tick::Haul => {
                self.haul();
                self.watch_island();
            }
            Tick::Fit => self.window_dragged(),
            Tick::Fitted => self.fit_window(),
            Tick::Look => {
                self.look_around();
                self.after(Tick::Look, 2000);
            }
            Tick::Cover => taskbar::cover(),
            Tick::Tip => self.show_tip(),
            Tick::Unhover => {
                if self.soft {
                    self.close(false);
                }
            }
            Tick::Drag => self.drag_seen(util::holding()),
            Tick::Reveal => {
                if let Some(at) = self.screens.iter().find_map(|s| Some((s.m.id, self.calls(s)?))) {
                    self.revealed = Some(at);
                    self.look_around();
                }
            }
            Tick::Hop => self.hop(),
            Tick::Switcher => self.open_switcher(),
            Tick::Apps => {
                self.apps_at = None;
                self.refresh_apps();
                if let Some(ms) = self.apps_again.pop() {
                    self.after(Tick::Apps, ms);
                }
            }
            Tick::Files => {
                let q = self.st.draft(Field::Search).trim().to_string();
                if self.st.cfg.search.files && q.chars().count() >= 2 {
                    jobs::files(&self.link, q);
                }
            }
            Tick::Towns => {
                let q = self.st.draft(Field::Town).trim().to_string();
                if q.chars().count() >= 2 {
                    jobs::towns(&self.link, &q);
                }
            }
            Tick::Rescan => {
                if matches!(self.panel(), Some(What::Quick(Quick::Wifi | Quick::Bluetooth))) {
                    let _ = self.to.net.send(net::Cmd::Scan);
                    self.after(Tick::Rescan, 10_000);
                }
            }
            Tick::Pads => jobs::pads(&self.link),
            Tick::Gear => self.gear(),
            Tick::Charge => self.look_at_gear(),
            Tick::Weather => {
                if let Some(t) = &self.st.cfg.weather.town {
                    jobs::weather(&self.link, t);
                    self.after(Tick::Weather, 30 * 60_000);
                }
            }
            Tick::Calendars => {
                let urls: Vec<String> = self.st.calendars.iter().flatten().cloned().collect();
                if !urls.is_empty() {
                    jobs::calendars(&self.link, urls);
                    self.after(Tick::Calendars, 30 * 60_000);
                }
            }
            Tick::Github => {
                if !self.st.cfg.feeds.github.is_empty() {
                    jobs::github(&self.link, &self.st.cfg.feeds.github);
                    self.after(Tick::Github, 60 * 60_000);
                }
            }
            Tick::Releases => {
                if self.st.cfg.general.updates && !self.run.hands_off {
                    self.look_for_releases();
                }
            }
            Tick::Updates if self.st.cfg.bar.has(Island::Updates) => {
                jobs::updates(&self.link);
                // While something waits, it may have been installed in the meantime.
                self.after(Tick::Updates, if self.st.says(Island::Updates) { 30 } else { 180 } * 60_000);
            }
            Tick::Updates => {}
            Tick::Limits => {
                jobs::limits(&self.link, &self.st.cfg.ai);
                self.after(Tick::Limits, if self.st.cfg.bar.has(Island::Ai) { 60_000 } else { 600_000 });
            }
            Tick::Agents if self.st.cfg.alerts.agents != Agents::Off => {
                let now = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::stamp(&r));
                if now != self.agents_at {
                    self.agents_at = now;
                    jobs::agents(&self.link);
                }
                self.after(Tick::Agents, 2000);
            }
            Tick::Agents => {
                (self.agents_at, self.st.agents) = (None, None);
                self.dirty |= topic::APPS | topic::PILL;
            }
            Tick::Expire => self.expire(),
            Tick::Save => self.save(),
            Tick::Restyle => self.restyle(),
            Tick::Display => self.rebuild(),
            Tick::Trim => {
                if self.shown.panel.is_none() {
                    self.thin_out();
                    self.gfx.trim();
                    util::give_back();
                }
            }
            Tick::TrayClick => self.tray_click = None,
        }
    }

    // What the system says.

    fn event(&mut self, e: Ev) {
        match e {
            Ev::Active(h, on) => {
                if !self.screens.iter().any(|s| s.input == h) {
                    return;
                }
                self.active = on;
                if !on {
                    self.record(false);
                }
                // Clicking anywhere else closes what is open.
                if !on && !self.soft && self.shown.panel.is_some() && !matches!(self.panel(), Some(What::Switcher | What::Welcome(_))) {
                    self.close(false);
                } else if !on {
                    self.close_menu();
                }
                if self.desk().is_some() {
                    // The settings stay, without the caret.
                    if !on && self.shown.panel.is_none() {
                        self.set_field(None);
                        self.show_focus(None);
                    }
                    self.aside();
                }
            }
            Ev::Shell(code, h) => self.shell(code, h),
            Ev::Clipboard => {
                if self.st.cfg.feeds.clipboard {
                    let _ = self.to.clips.send(());
                }
            }
            Ev::Settings(what) => {
                // SPI_SETDESKWALLPAPER
                if what == 0x14 {
                    self.wallpaper();
                }
                let look = util::system_look();
                if look != self.st.look {
                    self.st.look = look;
                    self.look();
                    self.restyle();
                    self.wallpaper();
                }
                self.after(Tick::Display, 400);
            }
            Ev::Display => self.after(Tick::Display, 400),
            Ev::Resumed => {
                self.after(Tick::Display, 800);
                self.after(Tick::Minute, 0);
                for t in [Tick::Weather, Tick::Calendars, Tick::Github] {
                    self.later(t, 8000);
                }
                self.after(Tick::Updates, 60_000);
                let _ = self.to.net.send(net::Cmd::Refresh);
            }
            Ev::Visible(on) => {
                self.screen_time();
                self.visible = on;
                self.dirty |= topic::CLOCK;
            }
            Ev::Power => self.power(),
            Ev::Hotkey => self.act_mic(),
            // One thing plugged in is several devices, and they take a moment.
            Ev::Plugged => self.later(Tick::Pads, 1000),
            Ev::Explorer => {
                // A new taskbar knows nothing about the old one, nor about our strips.
                if !self.run.trial {
                    taskbar::cover_again();
                }
                for s in &mut self.screens {
                    s.forget_strips();
                }
                self.reserve();
                self.after(Tick::Cover, 1500);
            }
            Ev::Ending => {
                self.screen_time();
                self.save();
            }
            Ev::Call(Call::Quit) => self.quit(),
            Ev::Call(Call::Show) => self.open(What::Settings(Page::General), None, None),
            Ev::Claude(t) => self.claude(t),
            Ev::Drop(h, files, text) => self.dropped(h, files, text),
            Ev::Drag(h, at, files) => self.dragged(h, at, files),
            Ev::Ask(h, n, a) => self.asked(h, n, a),
            e => self.input(e),
        }
    }

    fn shell(&mut self, code: u32, h: isize) {
        const ACTIVATED: [u32; 2] = [4, 0x8004];
        const FLASH: u32 = 0x8006;
        if code == FLASH && self.pass_to(h) {
            return;
        }
        if code == FLASH {
            if h != self.st.active && self.st.attention.insert(h) {
                self.dirty |= topic::APPS;
                if let Some(id) = self.st.owner.get(&h).cloned() {
                    self.poke(&id, Poke::Hop(LEAP));
                }
            }
            return;
        }
        if ACTIVATED.contains(&code) {
            self.activated();
            for s in &self.screens {
                s.raise();
            }
        }
        self.after(Tick::Windows, 40);
    }
    /// Something is about to be started: its window is to have the keyboard.
    pub fn expect(&mut self) {
        let known = self.st.wins.iter().filter(|w| !w.minimized).map(|w| w.hwnd).collect();
        let holder = wins::foreground();
        self.passing = Some(Passing { holder, before: self.before, known });
        // Started from the bar, the keyboard is with another program, where somebody may go on typing.
        let ours = self.screens.iter().any(|s| s.input == holder);
        self.later(Tick::Passing, if ours { 15_000 } else { 5000 });
        wins::let_forward();
    }
    /// This is the window that was started, or one that wants to come forward and may not.
    fn pass_to(&mut self, h: isize) -> bool {
        let Some(p) = self.passing.take() else { return false };
        self.cancel(Tick::Passing);
        // Somebody else has the keyboard by now, most likely the right one.
        let still = wins::foreground() == p.holder && h != p.holder;
        if still {
            wins::activate(h);
        }
        still
    }
    /// Let the icon of an app feel something, wherever it can be seen.
    pub fn poke(&mut self, id: &str, p: Poke) {
        for s in self.screens.iter_mut().filter(|s| s.sides.shows(Island::Apps)) {
            let _ = s.with(&self.st, self.motion, Slot::Bar(Island::Apps), |cx, s| s.page.poke(cx, id, p));
        }
    }
    /// The icon hops until the app has a new window, or it takes too long.
    pub fn starts(&mut self, id: &str) {
        let had = self.open_windows(id);
        self.starting.retain(|s| s.0 != id);
        // An app that is open already may only come to the front.
        self.starting.push((id.into(), had, if had > 0 { 2 } else { 8 }));
        self.later(Tick::Hop, 0);
    }
    fn open_windows(&self, id: &str) -> usize {
        self.st.tasks.iter().find(|t| t.id == id).map_or(0, |t| t.windows.len())
    }
    fn hop(&mut self) {
        let mut list = std::mem::take(&mut self.starting);
        list.retain_mut(|(id, had, left)| {
            let on = *left > 0 && self.open_windows(id) <= *had;
            if on {
                *left -= 1;
                self.poke(id, Poke::Hop(LEAP));
            }
            on
        });
        self.starting = list;
        let time = self.motion.hop();
        if !self.starting.is_empty() && !time.is_zero() {
            self.after(Tick::Hop, time.as_millis() as u64 + 40);
        }
    }
    /// Another window came to the front.
    fn activated(&mut self) {
        let h = wins::root_owner(wins::foreground());
        if self.screens.iter().any(|s| s.input == h) || h == 0 {
            return;
        }
        if self.st.active != h {
            self.screen_time();
            self.st.active = h;
            self.st.attention.remove(&h);
            self.dirty |= topic::APPS;
            self.seen(h);
        }
        self.used.0 = self.st.owner.get(&h).cloned().unwrap_or_default();
    }

    pub fn message(&mut self, m: Msg) {
        let st = &mut self.st;
        match m {
            Msg::Key(k) => self.key(k),
            Msg::Track(t) => {
                let new = t.as_ref().and_then(|t| t.cover.clone());
                match new {
                    Some(p) => {
                        if !st.cover.as_ref().is_some_and(|c| std::sync::Arc::ptr_eq(&c.0, &p)) {
                            let tint = smooth_core::color::accent(&p.rgba());
                            st.cover = Some((p.clone(), Bitmap::new(p.w, p.h, p.bgra.clone()), tint));
                        }
                    }
                    None => st.cover = None,
                }
                st.track = t;
                self.dirty |= topic::MEDIA;
            }
            Msg::Levels(v) => {
                st.levels = v;
                for s in self.screens.iter().filter(|s| s.has_wave()) {
                    s.levels(&v, Duration::from_millis(60));
                }
            }
            Msg::Sound(s) => {
                // While a slider is being dragged it knows better.
                let mine = matches!(&self.grab, crate::input::Grab::Slide(Slide::Volume | Slide::App(_), ..));
                if st.sound.devices != s.devices {
                    self.later(Tick::Gear, 1200);
                }
                let st = &mut self.st;
                if !mine && st.sound != s {
                    st.sound = s;
                    self.dirty |= topic::SOUND;
                }
            }
            Msg::Net(n) => {
                if st.net.devices != n.devices {
                    self.later(Tick::Gear, 1200);
                }
                let st = &mut self.st;
                if st.net != n {
                    st.net = n;
                    self.dirty |= topic::NET;
                }
            }
            Msg::Pads(v) => {
                if st.pads != v {
                    st.pads = v;
                    self.later(Tick::Gear, 200);
                }
            }
            Msg::Mic(m, ours) => {
                st.mic = m;
                self.dirty |= topic::SOUND;
                if ours {
                    self.tell(mic_notice(&self.st));
                }
            }
            Msg::Screens(v) => {
                if !matches!(&self.grab, crate::input::Grab::Slide(Slide::Brightness(_), ..)) {
                    st.screens = v;
                    self.dirty |= topic::SOUND;
                }
            }
            Msg::InUse(v) => {
                st.in_use = v;
                self.dirty |= topic::PRIVACY;
            }
            Msg::Notes(e) => self.notes(e),
            Msg::Tray(e) => self.tray(e),
            Msg::Windows(wins::Change::List) => self.after(Tick::Windows, 40),
            Msg::Windows(wins::Change::Moved) => self.after(Tick::Look, 60),
            Msg::Windows(wins::Change::Taken(h)) => self.window_taken(h),
            Msg::Windows(wins::Change::Dropped(h)) => self.window_dropped(h),
            Msg::Windows(wins::Change::Drag(on)) => self.drag_seen(on),
            Msg::Windows(wins::Change::Taskbar) => {
                if !self.run.trial {
                    taskbar::cover();
                    self.after(Tick::Cover, 300);
                }
            }
            Msg::Stats(s, top) => {
                st.cpu.push_back(s.cpu);
                st.traffic.push_back((s.down as f32, s.up as f32));
                while st.cpu.len() > 60 {
                    st.cpu.pop_front();
                }
                while st.traffic.len() > 60 {
                    st.traffic.pop_front();
                }
                if let Some(g) = &s.gpu {
                    st.gpu.push_back(g.load);
                    while st.gpu.len() > 60 {
                        st.gpu.pop_front();
                    }
                }
                let was = st.says(Island::Gpu);
                st.stats = s;
                if let Some(t) = top {
                    st.top = t;
                }
                self.dirty |= topic::STATS;
                self.came_or_went(Island::Gpu, was);
            }
            Msg::Watched(v) => self.watched(v),
            Msg::Companion(n) => self.companion(n),
            Msg::Copied(c) => self.copied(c),
            Msg::Missing(asked, gone) => {
                if st.shelf.looked(&asked, &gone) {
                    self.dirty |= topic::LISTS;
                }
            }
            Msg::Dragged => self.drag_on(),
            Msg::Taken(yes) => self.taken(yes),
            Msg::Icon(k, p) => {
                // Whatever is still in use will be asked for again.
                if st.icons.borrow().len() > 500 {
                    st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
                }
                st.icons.borrow_mut().insert(k, p.map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                self.dirty |= topic::ICONS;
            }
            Msg::Apps(v) => {
                if st.apps == v {
                    return;
                }
                let gone: Vec<String> = st.apps.iter().map(|a| a.id.clone()).filter(|id| !v.iter().any(|a| a.id == *id)).collect();
                if !gone.is_empty() {
                    let mut icons = st.icons.borrow_mut();
                    for id in &gone {
                        icons.remove(id);
                    }
                    self.dirty |= topic::ICONS;
                }
                st.apps = v;
                self.mend_pins();
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH;
            }
            Msg::AppsChanged => {
                self.apps_changed(1200);
            }
            Msg::Uninstalled(_, name, Err(e)) => self.say(&format!("{}: {name}", tr("That did not work")), &e),
            Msg::Uninstalled(id, name, Ok(())) => {
                st.apps.retain(|a| a.id != id);
                st.icons.borrow_mut().remove(&id);
                let start = st.cfg.bar.start_pins.clone().filter(|v| v.contains(&id));
                let bar = Some(st.pins().to_vec()).filter(|v| v.contains(&id));
                if start.is_some() || bar.is_some() {
                    let without = |v: Vec<String>| v.into_iter().filter(|p| *p != id).collect::<Vec<_>>();
                    let (start, bar) = (start.map(without), bar.map(without));
                    self.set(|c| {
                        c.bar.start_pins = start.or(c.bar.start_pins.take());
                        c.bar.pins = bar.or(c.bar.pins.take());
                    });
                }
                self.windows();
                self.refresh_search();
                self.dirty |= topic::APPS | topic::SEARCH | topic::ICONS;
                // Its shortcut may go a moment later, so rescan once it has settled.
                self.apps_changed(2000);
                self.say(&tr("{} is uninstalled").replace("{}", &name), "");
            }
            Msg::Pins(v) => {
                st.taskbar_pins = v.iter().map(|p| p.id.clone()).collect();
                st.shortcuts = v;
                self.mend_pins();
                self.windows();
            }
            Msg::Name(exe, name) => {
                st.names.insert(exe, name);
                self.dirty |= topic::APPS | topic::STATS;
            }
            Msg::Recent(v) => {
                st.recent = v;
                self.dirty |= topic::SEARCH;
            }
            Msg::Files(q, v) => {
                if st.draft(Field::Search).trim() == q {
                    st.results.retain(|h| !matches!(h.icon, IconRef::File(_)));
                    st.results.extend(v.iter().map(crate::search::file_hit));
                    crate::search::sort(&mut st.results);
                    self.dirty |= topic::SEARCH;
                }
            }
            Msg::Weather(w) => match w {
                Some(w) => {
                    let was = st.says(Island::Weather);
                    st.weather = Some(w);
                    self.dirty |= topic::WEATHER;
                    self.came_or_went(Island::Weather, was);
                }
                // Perhaps there is no network yet.
                None => self.later(Tick::Weather, 60_000),
            },
            Msg::Towns(v) => {
                st.towns = v;
                self.dirty |= topic::VIEW;
            }
            Msg::Events(v) => {
                st.events = v;
                self.dirty |= topic::AGENDA;
            }
            Msg::Github(v) => {
                st.github = v;
                self.dirty |= topic::GITHUB;
            }
            Msg::Spotify(r) => self.spotify(r),
            Msg::Releases(v) => {
                let again = if v.is_some() { 24 * 60 } else { 60 };
                match v {
                    Some(v) => (st.releases, st.looked) = (v, Looked::At(st.now)),
                    None => st.looked = Looked::Failed,
                }
                self.dirty |= topic::RELEASES;
                self.later(Tick::Releases, again * 60_000);
            }
            Msg::Updates(f) => {
                if st.updates != f {
                    let was = st.says(Island::Updates);
                    st.updates = f;
                    self.updates_changed(was);
                }
            }
            Msg::Limits(accounts, found) => {
                if st.accounts != accounts || st.found != found {
                    (st.accounts, st.found) = (accounts, found);
                    self.dirty |= topic::LIMITS;
                }
                self.limits();
            }
            Msg::Agents(now) => {
                if now != st.agents {
                    self.agents(now);
                }
            }
            Msg::Wallpaper(small, accent, blurred) => {
                st.wallpaper = Some(Bitmap::new(small.w, small.h, small.bgra));
                self.walls = blurred.into_iter().map(|(id, p)| (id, Bitmap::new(p.w, p.h, p.bgra))).collect();
                let accent = accent.unwrap_or(smooth_core::color::rgb(0x7aa2f7));
                let glass = !self.walls.is_empty();
                if accent != st.accent || glass {
                    st.accent = accent;
                    self.look();
                    self.restyle();
                }
                self.dirty |= topic::WALL;
            }
            Msg::Wallpapers(v) => {
                st.wallpapers = v;
                self.dirty |= topic::WALL;
            }
            Msg::ChosenIcon(id, path) => self.set(move |c| {
                c.bar.icons.insert(id.clone(), path.clone());
            }),
            Msg::ChosenFolder(p) => {
                if crate::phone::ready(&p).is_some() {
                    self.set(move |c| c.companion.iphone_folder = p.clone());
                } else {
                    self.say(tr("That did not work"), tr("Choose a folder of its own, not a whole disk"));
                }
            }
            Msg::Picked(p) => self.picked(p),
        }
    }

    // The desktop around.

    /// Everything about how it looks: language, colours, motion.
    pub fn look(&mut self) {
        let (cfg, sys) = (&self.st.cfg, self.st.look);
        smooth_core::i18n::set_portuguese(cfg.general.language == Lang::Pt);
        let dark = match cfg.look.theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::Auto => sys.dark,
        };
        let accent = Color::parse(&cfg.look.accent).unwrap_or(self.st.accent);
        self.motion = Motion {
            style: if cfg.look.style == MotionStyle::Calm { Style::Calm } else { Style::Springy },
            speed: match cfg.look.speed {
                MotionSpeed::Relaxed => Speed::Relaxed,
                MotionSpeed::Normal => Speed::Normal,
                MotionSpeed::Snappy => Speed::Snappy,
            },
            reduced: !sys.animations,
        };
        self.st.pal = Palette::new(dark, accent, cfg.look.tint);
    }
    /// Without transparency in Windows there is nothing to blur.
    fn solid(&self) -> bool {
        !self.st.look.transparency || self.st.cfg.look.glass == Glass::Solid
    }
    pub fn restyle(&mut self) {
        let solid = self.solid();
        for s in &mut self.screens {
            let wall = self.walls.get(&s.m.id).filter(|_| self.st.cfg.look.glass == Glass::Wallpaper);
            let _ = s.restyle(&self.st, self.motion, solid, wall);
        }
        self.dirty = topic::ALL;
    }
    pub fn wallpaper(&self) {
        let v = if self.st.cfg.look.glass == Glass::Wallpaper { self.screens.iter().map(|s| (s.m.id, s.m.x, s.m.y, s.m.w, s.m.h)).collect() } else { vec![] };
        let main = self.screens.first().map_or((0, 0), |s| (s.m.x + s.m.w / 2, s.m.y + s.m.h / 2));
        jobs::wallpaper(&self.link, main, v);
    }

    fn displays(&self) -> Vec<util::Monitor> {
        let all = util::monitors();
        match self.run.screens {
            0 => all,
            bits => all.into_iter().enumerate().filter(|(n, _)| bits >> n & 1 == 1).map(|m| m.1).collect(),
        }
    }
    /// The screens that have something of ours.
    fn wanted(&self) -> Vec<util::Monitor> {
        self.st.displays.iter().filter(|m| self.st.edit.as_ref().is_some_and(|e| e.monitor == m.id) || self.st.cfg.bar.groups.iter().any(|g| self.st.on(g, m.id))).cloned().collect()
    }
    fn build(&mut self) -> Result<()> {
        self.screens.clear();
        self.st.displays = self.displays();
        for m in self.wanted() {
            self.screens.push(Overlay::new(&self.gfx, &self.st, &m)?);
        }
        for s in &self.screens {
            crate::drop::accept(s.input);
        }
        self.st.monitor = self.screens.iter().find(|s| self.st.island_on(Island::Pill, s.m.id)).or(self.screens.first()).map_or(0, |s| s.m.id);
        self.sharpen();
        self.restyle();
        self.reserve();
        Ok(())
    }
    /// Load the icons as large as they are shown.
    fn sharpen(&mut self) {
        let zoom = self.st.cfg.bar.groups.iter().map(|g| self.st.cfg.zoom(g)).fold(1.0, f32::max);
        let px = if self.screens.iter().any(|s| s.scale * zoom > 1.55) { 96 } else { 64 };
        if crate::icons::SIZE.swap(px, Relaxed) != px {
            self.st.icons.borrow_mut().retain(|k, _| k.starts_with("tray:"));
        }
    }
    /// Screens came, went or changed size.
    fn rebuild(&mut self) {
        let now = self.displays();
        if now != self.st.displays {
            // Perhaps one without anything on it, but the settings name them all.
            self.st.displays = now;
            self.dirty |= topic::VIEW;
            // What was arranged was for the screens as they were.
            self.arranged(false);
        }
        if self.settled() {
            if self.gfx.recover() {
                self.restyle();
            }
            return;
        }
        self.start_over();
        let _ = self.to.light.send(power::Cmd::Refresh);
    }
    /// Is there a window for each screen that needs one, and for no other?
    pub fn settled(&self) -> bool {
        let now = self.wanted();
        now.len() == self.screens.len() && now.iter().zip(&self.screens).all(|(a, b)| *a == b.m)
    }
    pub fn start_over(&mut self) {
        // The settings come back afterwards: they may be what changed all this.
        let (settings, at) = (self.shown.settings.take(), self.shown.at);
        (self.shown, self.hover, self.pointer, self.focus) = (Shown { settings, at, ..Default::default() }, None, None, None);
        self.grab = crate::input::Grab::None;
        self.gfx.recover();
        if self.build().is_ok() {
            if self.failed >= GIVE_BACK {
                self.take_over();
            }
            self.failed = 0;
            let here = self.st.monitor;
            if let Some(p) = self.shown.settings.as_mut().filter(|p| !self.screens.iter().any(|s| s.m.id == p.monitor)) {
                p.monitor = here;
            }
        } else {
            self.after(Tick::Display, 2000);
            self.failed += 1;
            if self.failed == GIVE_BACK && !self.run.trial {
                // Nothing to show, so nobody should have to do without the real one.
                keys::stop();
                tray::stop();
                taskbar::give_back(Duration::ZERO);
            }
        }
        self.wallpaper();
        self.look_around();
        // Again once it is known where everything is.
        self.after(Tick::Look, 60);
    }

    /// Hide the taskbar, take the keys: whatever the settings say.
    pub fn take_over(&mut self) {
        let g = &self.st.cfg.general;
        let on = !self.run.trial;
        keys::WIN.store(on && g.win_key, Relaxed);
        keys::ALT_TAB.store(on && g.alt_tab, Relaxed);
        keys::VOLUME.store(on && g.media_keys, Relaxed);
        // The list of Windows does the job when ours has nothing to show.
        let clips = g.clips_key && self.st.cfg.feeds.clipboard;
        keys::CLIPS.store(on && clips, Relaxed);
        if on && !self.game && (g.win_key || g.alt_tab || g.media_keys || clips) {
            keys::start(self.link.post(Msg::Key));
        } else {
            keys::stop();
        }
        if on && g.replace_taskbar {
            taskbar::hide();
            self.after(Tick::Cover, 500);
            // Better before there is a tray host of ours in between, but not at any price.
            taskbar::finish(Duration::from_millis(300));
            tray::start(self.link.post(Msg::Tray));
        } else if on {
            tray::stop();
            taskbar::give_back(Duration::ZERO);
            self.st.tray.clear();
        }
        self.reserve();
    }
    /// Keep maximised windows off the bar, or keep an eye on whether they reach it.
    fn reserve(&mut self) {
        self.follow();
        let c = &self.st.cfg;
        let on = c.bar.reserve_space && c.general.replace_taskbar && !self.run.trial;
        for s in &mut self.screens {
            let id = s.m.id;
            s.reserve(|e| c.kept(e, |g| self.st.on(g, id)).filter(|_| on));
        }
    }
    /// Does the bar lie over the windows, and look for a place where it is not in the way of what is in them?
    fn beside(&self) -> bool {
        let c = &self.st.cfg;
        c.bar.follow_page && !(c.bar.reserve_space && c.general.replace_taskbar && !self.run.trial)
    }
    /// The part of the edge the bar keeps to: next to a panel of the browser, not over it. The first window from the front that
    /// is as wide as the screen counts, so that a small one on top of it changes nothing.
    fn part(&self, s: &Overlay) -> Option<(i32, i32)> {
        let strip = s.area(&self.st, self.st.cfg.bar.main()).filter(|_| self.beside())?;
        let wide = |w: &&wins::Win| wins::frame(w.hwnd).is_some_and(|f| f.0 <= strip.0 && f.2 >= strip.2 && f.1 < strip.1 && f.3 > strip.1);
        let w = self.st.wins.iter().filter(|w| w.monitor == s.m.id && !w.minimized).find(wide)?;
        smooth_core::layout::beside(&wins::pages(w.hwnd), strip)
    }
    /// Moving windows matter only while there is something they could be in the way of.
    fn follow(&self) {
        let st = &self.st;
        let on = self.beside() || st.cfg.bar.groups.iter().any(|g| !g.tucked && st.cfg.bar.hides(g) == Hide::Covered && g.islands.iter().any(|i| st.present(*i)));
        wins::FOLLOW.store(on, Relaxed);
    }

    pub fn refresh_apps(&mut self) {
        if self.apps_at.is_none_or(|t| t.elapsed().as_secs() > 600) {
            self.apps_at = Some(Instant::now());
            jobs::apps(&self.link);
        }
    }
    /// Look at the apps again in `ms`, and twice more: Windows takes some seconds to put a new shortcut into its own
    /// list, or to drop one, and does not say when it has.
    fn apps_changed(&mut self, ms: u64) {
        self.apps_at = None;
        self.apps_again = vec![10_000, 4000];
        self.later(Tick::Apps, ms);
    }
    fn refresh_search(&mut self) {
        if self.panel() != Some(&What::Start) {
            return;
        }
        let q = self.st.draft(Field::Search).to_string();
        if q.trim().is_empty() {
            return;
        }
        self.st.results = crate::search::refresh(&self.st, &q, &self.st.results);
        self.st.selected = self.st.selected.min(self.st.results.len().saturating_sub(1));
    }

    /// Exchange pins that cannot be started for the apps they stand for.
    fn mend_pins(&mut self) {
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mend = |v: &[String]| smooth_core::tasks::mend(v, &st.shortcuts, &apps);
        let (bar, start) = (st.cfg.bar.pins.as_deref().map(mend), st.cfg.bar.start_pins.as_deref().map(mend));
        st.taskbar_pins = mend(&st.taskbar_pins);
        self.set(|c| (c.bar.pins, c.bar.start_pins) = (bar, start));
    }

    /// Read the list of windows and match them with apps.
    pub fn windows(&mut self) {
        let list = self.lister.list();
        let st = &mut self.st;
        let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        let mut owner = HashMap::new();
        for w in &list {
            let own = smooth_core::tasks::own_shortcut(&w.aumid, &st.shortcuts, &apps).map(str::to_string);
            let app = || smooth_core::tasks::match_app(&w.aumid, &w.exe, &apps).map(|i| st.apps[i].id.clone());
            let id = own.or_else(app).unwrap_or_else(|| {
                // A pinned program that is not in the app list goes by its path.
                if !w.exe.is_empty() {
                    w.exe.clone()
                } else {
                    w.aumid.clone()
                }
            });
            owner.insert(w.hwnd, id);
        }
        let pairs: Vec<(isize, String)> = list.iter().map(|w| (w.hwnd, owner[&w.hwnd].clone())).collect();
        let pins = st.pins().to_vec();
        if st.cfg.bar.pins.is_none() && self.pins_were != pins {
            // The taskbar's pins arrive after the first look at the windows, and again with better ids. An arrangement
            // of one's own is in the settings.
            smooth_core::tasks::pins_first(&mut st.order, &pins);
            self.pins_were.clone_from(&pins);
        }
        let tasks = smooth_core::tasks::arrange(&mut st.order, &pins, &pairs, &st.cfg.bar.hidden_apps);
        for id in owner.values() {
            if id.contains(":\\") && !st.apps.iter().any(|a| a.id == *id) && !st.names.contains_key(id) {
                st.names.insert(id.clone(), util::file_stem(id));
                jobs::describe(&self.link, id.clone());
            }
        }
        if tasks != st.tasks || list != st.wins {
            self.dirty |= topic::APPS;
        }
        st.attention.retain(|h| owner.contains_key(h));
        let asks = st.asks.len();
        st.asks.retain(|a| a.window.is_none_or(|h| owner.contains_key(&h)));
        if st.asks.len() != asks {
            self.dirty |= topic::PILL;
        }
        (st.wins, st.owner, st.tasks) = (list, owner, tasks);
        self.activated();
        if let Some(p) = &self.passing {
            if let Some(h) = self.st.wins.iter().find(|w| !w.minimized && !p.known.contains(&w.hwnd)).map(|w| w.hwnd) {
                self.pass_to(h);
            }
        }
    }

    /// Step aside on screens where something covers everything; let go of the keys during games.
    pub fn look_around(&mut self) {
        let front = wins::foreground();
        let mut covered: Vec<isize> = vec![];
        self.reached.clear();
        for s in &self.screens {
            for (k, g) in self.st.cfg.bar.groups.iter().enumerate().filter(|(_, g)| self.st.on(g, s.m.id)) {
                let Some(area) = Some(g).filter(|g| !g.tucked && self.st.cfg.bar.hides(g) == Hide::Covered).and_then(|_| s.area(&self.st, k)) else { continue };
                if self.st.wins.iter().any(|w| !w.minimized && wins::reaches(w.hwnd, s.m.id, area)) {
                    self.reached.push((s.m.id, k));
                }
            }
            // What is in front on that screen decides, not only what has the keyboard.
            let top = self.st.wins.iter().find(|w| w.monitor == s.m.id && !w.minimized).map(|w| w.hwnd);
            if [Some(front), top].into_iter().flatten().any(|h| wins::fullscreen(h) == Some(s.m.id)) {
                covered.push(s.m.id);
            }
        }
        let game = self.st.cfg.games.step_aside && !covered.is_empty() && {
            let exe = self.st.wins.iter().find(|w| w.hwnd == front).map(|w| w.exe.to_lowercase()).unwrap_or_default();
            let known = exe.contains("\\steamapps\\common\\") || self.st.cfg.games.exes.iter().any(|e| exe.ends_with(&e.to_lowercase()));
            wins::fullscreen(front).is_some() && known || wins::game_running()
        };
        if game != self.game {
            self.game = game;
            if game {
                self.arranged(false);
                self.close(false);
                keys::stop();
            } else {
                self.take_over();
            }
            for s in &self.screens {
                s.vanish(game);
            }
            self.dirty |= topic::CLOCK;
        }
        if let Some((m, edge)) = self.revealed {
            // Shown by the pointer at the edge; hidden again once the pointer is elsewhere.
            let there = |k: usize| self.st.cfg.bar.groups.get(k).is_some_and(|g| g.edge == edge && self.st.on(g, m));
            let near = !covered.contains(&m) && self.screens.iter().any(|s| s.m.id == m && (0..self.st.cfg.bar.groups.len()).any(|k| there(k) && self.near(s, k)));
            let busy = self.shown.panel.is_some() || self.shown.menu.is_some() || !matches!(self.grab, crate::input::Grab::None);
            if !near && !busy {
                self.revealed = None;
            } else {
                self.after(Tick::Look, 400);
            }
        }
        self.covered = covered;
        if self.st.edit.as_ref().is_some_and(|e| self.covered.contains(&e.monitor)) {
            self.arranged(false);
        }
        // Not from under the pointer that drags something along it.
        if matches!(self.grab, crate::input::Grab::None) {
            for n in 0..self.screens.len() {
                // What is arranged is measured against the whole edge.
                let part = self.st.edit.is_none().then(|| self.part(&self.screens[n])).flatten();
                if self.screens[n].keep_to(part) {
                    self.dirty |= topic::CLOCK;
                }
            }
        }
        self.aside();
    }
    /// Show as much of the bar on each screen as is wanted there.
    pub fn aside(&mut self) {
        for n in 0..self.screens.len() {
            let id = self.screens[n].m.id;
            let full = self.covered.contains(&id);
            self.screens[n].keep_off(&self.st, full);
            let s = &self.screens[n];
            let panel = self.shown.panel.as_ref().filter(|p| p.monitor == id).map(|p| &p.what);
            let middle = panel.is_some_and(in_the_middle);
            let cargo = self.shown.cargo.as_ref().is_some_and(|c| s.concerns(c)) || self.taking.as_ref().is_some_and(|t| s.touches(t.size, t.at));
            let menu = panel.is_none() && self.shown.menu.as_ref().is_some_and(|p| p.monitor == id);
            // The card of a screenshot is the pill still, and the rest of the bar stays away.
            let shot = panel == Some(&What::Shot);
            // The window that has the mouse has to stay while the settings are dragged to another screen.
            let dragged = matches!(self.grab, crate::input::Grab::Settings(h, ..) if h == s.input);
            let window = self.desk().is_some_and(|p| p.monitor == id) && (!full || self.active);
            // The shapes for windows take the place of what is at the top.
            let shapes = self.shown.fit.is_some_and(|f| f.monitor == id);
            let mut sides = Sides { groups: vec![], more: middle || cargo || dragged || shapes || self.shown.picker.as_ref().is_some_and(|p| p.monitor == id), window };
            let (mut revealed, mut look) = (self.revealed, false);
            for (k, g) in self.st.cfg.bar.groups.iter().enumerate().filter(|(_, g)| self.st.on(g, id) && g.islands.iter().any(|i| self.st.present(*i))) {
                // A mark is in nobody's way, except for something that is full screen.
                let hide = if g.tucked { Hide::Never } else { self.st.cfg.bar.hides(g) };
                let was = s.sides.of(k);
                // One that has just come up waits until it is known whether something is in its place.
                let unknown = hide == Hide::Covered && s.reach(&self.st, k).is_none();
                // Something new brings the island at the top out, as it does the pill.
                let top = g.islands == [Island::Music] && self.st.cfg.bar.on_top();
                let rings = top && (self.st.dragging || self.st.ringing.is_some_and(|t| t > Instant::now()));
                // Whether they hear you matters in a game above all.
                let urgent = top && self.st.notice.as_ref().is_some_and(|n| n.urgent && n.until > Instant::now());
                let away = !urgent && full || !rings && self.st.edit.is_none() && (hide == Hide::Always || unknown || self.reached.contains(&(id, k)));
                // It does not leave from under the pointer, except for something that is full screen.
                if away && !full && was == Side::Here && revealed.is_none() && self.near(s, k) {
                    revealed = Some((id, g.edge));
                }
                let has = |i: Island| g.islands.contains(&i);
                // Nor does the pill, while it is pointed at.
                let pointed = was == Side::Pill && matches!(self.hover, Some((w, Slot::Bar(Island::Pill), _)) if w == s.input);
                let side = Side::of(Scene {
                    away,
                    revealed: revealed == Some((id, g.edge)),
                    used: panel.is_some_and(|w| !middle && !shot && has(belongs_to(w))) || menu && was != Side::Gone,
                    news: has(Island::Pill) && (pointed || shot || self.news(full)),
                });
                let side = if shapes && g.edge == Edge::Top { Side::Gone } else { side };
                look |= pointed;
                sides.groups.push((k, g.islands.clone(), side));
            }
            if revealed != self.revealed || look {
                self.revealed = revealed;
                self.after(Tick::Look, 400);
            }
            let s = &self.screens[n];
            if s.sides != sides {
                let from = self.along(s);
                self.screens[n].step_aside(&self.st, self.motion, sides, from);
                self.dirty |= topic::CLOCK;
            }
        }
    }
    /// Has the pill something to say that is worth coming out for? Over a video only the volume and the microphone are.
    fn news(&self, full: bool) -> bool {
        let (st, now) = (&self.st, Instant::now());
        let secs = Duration::from_secs(st.cfg.alerts.seconds as u64);
        // A code is offered for longer than anyone wants the pill in the way.
        let code = st.code.as_ref().is_some_and(|c| c.until > now && (c.copied || c.until - now + secs > CODE));
        let shot = st.shot.is_some_and(|s| s.until > now);
        let notice = st.notice.as_ref().filter(|n| n.until > now && !st.cfg.bar.on_top());
        st.volume_until.is_some_and(|t| t > now)
            || notice.is_some_and(|n| !full || n.urgent)
            || !full && (shot || !st.cfg.bar.on_top() && st.ringing.is_some_and(|t| t > now) || st.toast.as_ref().is_some_and(|t| t.until > now) || code)
    }
    /// Where the pointer is on the desktop. Automatic checks only pretend to have one.
    pub fn pointer(&self) -> (i32, i32) {
        if self.run.hands_off {
            self.last
        } else {
            util::cursor()
        }
    }
    /// How far the pointer is from an edge, if it is on that screen.
    fn depth(&self, s: &Overlay, edge: Edge) -> Option<i32> {
        let (x, y) = self.pointer();
        (util::monitor_at(x, y) == s.m.id).then_some(if edge == Edge::Bottom { s.m.y + s.m.h - y } else { y - s.m.y })
    }
    /// Where along the bar the pointer is, if it is on that screen.
    fn along(&self, s: &Overlay) -> Option<f32> {
        let (x, y) = self.pointer();
        (util::monitor_at(x, y) == s.m.id).then(|| s.point(x - s.m.x, 0).0)
    }
    pub fn at_edge(&self, s: &Overlay, edge: Edge) -> bool {
        self.depth(s, edge).is_some_and(|d| (d as f32) <= (6.0 * s.scale).max(4.0))
    }
    /// The edge where the pointer calls back something hidden. What is full screen has its edges to itself: a video
    /// has buttons there, and in a game the pointer goes anywhere without being seen.
    pub fn calls(&self, s: &Overlay) -> Option<Edge> {
        if self.covered.contains(&s.m.id) {
            return None;
        }
        let x = self.along(s)?;
        let hidden = s.sides.groups.iter().filter(|g| g.2 != Side::Here).map(|g| g.0);
        let at = |k: &usize| s.reach(&self.st, *k).is_some_and(|(a, b)| x >= a && x <= b) && self.at_edge(s, self.st.cfg.bar.groups[*k].edge);
        hidden.filter(|k| *k < self.st.cfg.bar.groups.len()).find(at).map(|k| self.st.cfg.bar.groups[k].edge)
    }
    /// Is the pointer about where that group is?
    fn near(&self, s: &Overlay, group: usize) -> bool {
        let (Some((a, b)), Some(x)) = (s.reach(&self.st, group), self.along(s)) else { return false };
        x >= a - 40.0 && x <= b + 40.0 && self.depth(s, self.st.cfg.bar.groups[group].edge).is_some_and(|d| (d as f32) < 80.0 * s.scale)
    }

    /// Switch the microphone, wherever this was asked for. The island tells when it has happened.
    pub fn act_mic(&mut self) {
        let _ = self.to.mic.send(os::mic::Cmd::Toggle);
    }
    /// Have the keys for it, unless new ones are being chosen or none may be taken.
    pub fn mic_key(&mut self) {
        let off = self.run.trial || self.run.hands_off || self.st.recording;
        let k = Shortcut::parse(&self.st.cfg.general.mic_key).filter(|_| !off);
        self.st.mic_key_taken = !crate::win::hotkey(self.host, k);
        self.dirty |= topic::VIEW;
    }
    pub fn record(&mut self, on: bool) {
        if self.st.recording != on {
            self.st.recording = on;
            self.mic_key();
        }
    }
    /// Ask everybody who knows about batteries.
    fn look_at_gear(&mut self) {
        let _ = self.to.net.send(net::Cmd::Devices);
        jobs::pads(&self.link);
    }
    fn gear(&mut self) {
        let now = self.st.find_gear();
        let old = std::mem::replace(&mut self.st.gear, now);
        if old != self.st.gear {
            self.dirty |= topic::NET | topic::PILL;
        }
        // The battery is often known a moment later.
        if let Some(n) = &mut self.st.notice {
            if let Some(g) = self.st.gear.iter().find(|g| g.name == n.title) {
                n.body = crate::views::bar::connected(g);
            }
        }
        // What was there before us is no news.
        let Some(g) = gear::arrived(&old, &self.st.gear).filter(|_| Instant::now() > self.settled).cloned() else { return };
        if g.charge.is_none() {
            self.after(Tick::Charge, 3000);
        }
        if self.st.cfg.alerts.gear && !self.quiet() {
            let icon = IconRef::Glyph(crate::views::bar::gear_glyph(g.kind));
            self.notice(icon, &g.name, &crate::views::bar::connected(&g), Act::Toggle(What::Quick(Quick::Main)));
        }
    }

    fn power(&mut self) {
        let b = power::battery();
        if b != self.st.battery {
            self.st.battery = b;
            self.dirty |= topic::POWER;
        }
    }
    /// Give the time since the last look to the app that was in front, unless nobody was there.
    fn screen_time(&mut self) {
        let now = util::now();
        let secs = now - self.used.1;
        self.used.1 = now;
        if self.visible && (1..=300).contains(&secs) && util::idle_seconds() < 180 && !self.used.0.is_empty() {
            let id = self.used.0.clone();
            self.st.screen.add(self.st.today(), &id, secs);
            self.unsaved.screen = true;
            self.after(Tick::Save, 60_000);
            self.dirty |= topic::SCREEN;
        }
    }

    // Panels.

    pub fn panel(&self) -> Option<&What> {
        self.shown.panel.as_ref().map(|p| &p.what)
    }
    /// The screen to open something on when nobody said which.
    pub fn here(&self) -> isize {
        let (x, y) = util::cursor();
        let m = util::monitor_at(x, y);
        if self.screens.iter().any(|s| s.m.id == m) {
            m
        } else {
            self.st.monitor
        }
    }
    pub fn screen(&self, id: isize) -> Option<&Overlay> {
        self.screens.iter().find(|s| s.m.id == id)
    }

    /// Open a panel. `from`: what it belongs to; found out when not given.
    pub fn open(&mut self, what: What, monitor: Option<isize>, from: Option<Rect>) {
        if matches!(what, What::Settings(_)) {
            return self.open_settings(what, monitor);
        }
        self.close_menu();
        self.cancel(Tick::Unhover);
        // A screen that has just lost its bar cannot show anything.
        let monitor = monitor.filter(|m| self.screen(*m).is_some()).unwrap_or_else(|| match &self.shown.panel {
            Some(p) => p.monitor,
            None => self.here(),
        });
        let island = belongs_to(&what);
        // Nor can one without the island that this grows out of or belongs to.
        let there = |m: isize| in_the_middle(&what) || self.st.island_on(if self.st.cfg.bar.has(island) { island } else { Island::Pill }, m);
        let elsewhere = (!there(monitor)).then(|| self.screens.iter().map(|s| s.m.id).find(|m| there(*m))).flatten();
        let (monitor, from) = elsewhere.map_or((monitor, from), |m| (m, None));
        let from = from.or_else(|| {
            let s = self.screen(monitor)?;
            s.island(island).or_else(|| s.island(Island::Pill))
        });
        let fresh = self.panel() != Some(&what);
        let was = std::mem::take(&mut self.soft);
        self.shown.panel = Some(Panel { what: what.clone(), monitor, from: from.unwrap_or(rect(0.0, 0.0, 0.0, 0.0)) });
        self.passing = None;
        self.shown.tip = None;
        self.st.monitor = monitor;
        self.focus = None;
        self.set_field(None);
        if fresh || was {
            self.prepare(&what);
        }
        self.dirty |= topic::VIEW;
        if what != What::Switcher && !self.run.hands_off {
            self.take_keyboard(monitor);
        }
    }
    /// Give the keyboard to our window on that screen, and remember who had it.
    pub fn take_keyboard(&mut self, monitor: isize) {
        let Some(h) = self.screen(monitor).map(|s| s.input).filter(|_| !self.run.hands_off) else { return };
        let front = wins::foreground();
        if front != h {
            if !self.screens.iter().any(|s| s.input == front) {
                self.before = front;
            }
            win::focus(h);
        }
    }
    /// The settings are a window of their own. They stay where they were dragged to, whatever else opens and closes.
    fn open_settings(&mut self, what: What, monitor: Option<isize>) {
        // Not over what is being arranged.
        if self.st.edit.is_some() {
            return;
        }
        self.leave_panels();
        self.cancel(Tick::Unhover);
        let was = self.shown.settings.take();
        let monitor = monitor.filter(|m| self.screen(*m).is_some()).or(was.as_ref().map(|p| p.monitor)).unwrap_or_else(|| self.here());
        self.st.monitor = monitor;
        self.focus = None;
        self.set_field(None);
        if was.is_none_or(|p| p.what != what) {
            self.prepare(&what);
        }
        self.shown.settings = Some(Panel { what, monitor, from: rect(0.0, 0.0, 0.0, 0.0) });
        self.dirty |= topic::VIEW;
        self.take_keyboard(monitor);
    }
    /// Close what is open, for something else of ours that needs the keyboard.
    pub fn leave_panels(&mut self) {
        let before = self.before;
        self.close(false);
        self.before = before;
    }
    pub fn close_settings(&mut self) {
        self.close_menu();
        self.shown.tip = None;
        if self.shown.settings.take().is_none() {
            return;
        }
        self.set_field(None);
        self.focus = None;
        self.dirty |= topic::VIEW;
        self.later(Tick::Trim, 5000);
        if self.shown.panel.is_none() {
            self.return_keyboard();
        }
    }
    /// Give the keyboard back to whoever had it.
    pub fn return_keyboard(&mut self) {
        let mine = wins::foreground();
        if self.before != 0 && self.screens.iter().any(|s| s.input == mine) && wins::exists(self.before) {
            wins::activate(self.before);
        }
        self.before = 0;
    }
    /// Open by pointing: no keyboard, and it leaves with the pointer.
    pub fn open_soft(&mut self, what: What, monitor: isize, from: Rect) {
        self.shown.panel = Some(Panel { what, monitor, from });
        self.shown.tip = None;
        self.soft = true;
        self.dirty |= topic::VIEW;
    }
    /// Have ready what a panel is going to show.
    fn prepare(&mut self, w: &What) {
        let watch = matches!(w, What::Quick(Quick::Sound) | What::Music) || *w == What::Home && self.st.cfg.home.media;
        let _ = self.to.audio.send(audio::Cmd::Watch(watch));
        match w {
            What::Start => {
                self.st.drafts.insert(Field::Search, TextBox::default());
                (self.st.results, self.st.selected) = (vec![], 0);
                self.set_field(Some(Field::Search));
                self.refresh_apps();
                if self.st.cfg.search.recent {
                    jobs::recent(&self.link);
                }
            }
            What::Clips => self.open_clips(),
            What::Shelf(_) => self.look_at_shelf(),
            What::Music => {
                self.st.now = util::local_now();
                self.st.section = self.st.section_first();
                self.look_at_gear();
                self.later(Tick::Stats, 0);
            }
            What::Home => {
                self.st.day = self.st.today();
                self.st.now = util::local_now();
            }
            What::Quick(q) => {
                self.st.mode = power::mode();
                self.st.plans = power::plans();
                let _ = self.to.light.send(power::Cmd::Refresh);
                match q {
                    Quick::Wifi | Quick::Bluetooth => {
                        self.forget_password();
                        self.after(Tick::Rescan, 0);
                    }
                    Quick::Main => {
                        self.look_at_gear();
                    }
                    _ => {}
                }
            }
            What::Widget(Island::Wallpaper) => jobs::wallpapers(&self.link),
            What::Widget(Island::Ai) => self.after(Tick::Limits, 0),
            What::Widget(Island::Updates) => self.later(Tick::Updates, 0),
            What::Widget(Island::ScreenTime) => {
                self.st.screen_day = 0;
                self.screen_time();
            }
            What::Widget(Island::Memory | Island::Cpu | Island::Disk | Island::Network | Island::Gpu) => {
                self.st.top.clear();
                self.later(Tick::Stats, 0);
            }
            What::Settings(_) => {
                let c = &self.st.cfg;
                for (f, t) in [(Field::Name, &c.general.name), (Field::LayoutName, &c.bar.layout), (Field::Font, &c.look.font), (Field::Github, &c.feeds.github), (Field::Spotify, &c.feeds.spotify)] {
                    self.st.drafts.insert(f, TextBox::new(t));
                }
                self.st.autostart = crate::install::autostart();
                self.st.snap_bar = util::snap_bar();
                self.st.node = os::companion::node().map(|p| p.to_string_lossy().into_owned());
                (self.st.claude_ready, self.st.claude_tells) = (crate::install::claude_ready(), crate::install::claude_tells());
            }
            _ => {}
        }
    }
    /// Close what is open. `back`: return the keyboard to whoever had it.
    pub fn close(&mut self, back: bool) {
        self.close_menu();
        self.shown.tip = None;
        let Some(p) = self.shown.panel.take() else { return };
        self.commit_field();
        self.set_field(None);
        self.forget_password();
        if matches!(p.what, What::Welcome(_)) && !self.st.cfg.general.welcomed {
            self.set(|c| c.general.welcomed = true);
        }
        let _ = self.to.audio.send(audio::Cmd::Watch(false));
        self.focus = None;
        self.soft = false;
        self.dirty |= topic::VIEW;
        self.later(Tick::Trim, 5000);
        let mine = wins::foreground();
        if back && self.before != 0 && self.screens.iter().any(|s| s.input == mine) && wins::exists(self.before) {
            wins::activate(self.before);
        }
        self.before = 0;
    }
    pub fn forget_password(&mut self) {
        self.st.wifi_ask = None;
        self.st.drafts.remove(&Field::WifiPassword);
    }
    pub fn close_menu(&mut self) {
        if self.shown.menu.take().is_some() {
            self.focus = None;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_menu(&mut self, what: What, monitor: isize, x: f32, y: f32) {
        self.shown.tip = None;
        self.cancel(Tick::Tip);
        self.focus = None;
        self.shown.menu = Some(Panel { what, monitor, from: rect(x, y, 0.0, 0.0) });
        self.dirty |= topic::VIEW;
        if !self.run.hands_off {
            if let Some(h) = self.screen(monitor).map(|s| s.input) {
                if wins::foreground() != h {
                    self.before = wins::foreground();
                    win::focus(h);
                }
            }
        }
    }
    /// Whether this is already open, in any of its variants.
    pub fn is_open(&self, w: &What, monitor: isize) -> bool {
        self.shown.panel.as_ref().is_some_and(|p| p.monitor == monitor && (p.what == *w || matches!((&p.what, w), (What::Quick(_), What::Quick(_)))))
    }

    // Things that happen to the user.

    fn notes(&mut self, e: notify::Event) {
        match e {
            notify::Event::Denied => self.st.notes_denied = true,
            notify::Event::All(v, new) => {
                self.st.notes_denied = false;
                self.st.notes = v;
                // Pictures of people go when their messages do.
                let notes = &self.st.notes;
                self.st.icons.borrow_mut().retain(|k, _| k.strip_prefix(FACE).is_none_or(|p| notes.iter().any(|n| n.face.as_ref().is_some_and(|f| f.path == p))));
                let fresh: Vec<_> = self.st.notes.iter().filter(|n| new.contains(&n.id) && !self.st.cfg.alerts.muted.contains(&n.aumid)).cloned().collect();
                for n in fresh.into_iter().rev() {
                    self.toast(n);
                }
            }
        }
        self.dirty |= topic::NOTES;
    }
    pub fn quiet(&self) -> bool {
        self.st.cfg.alerts.do_not_disturb || self.st.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    /// Let the pill say something.
    pub fn toast(&mut self, n: notify::Note) {
        // The same thing said twice: by a program and by the phone, or as a balloon that Windows
        // turns into a notification.
        let text = format!("{}\n{}", n.title, n.body);
        let again = self.said.0 == text && self.said.1.elapsed() < Duration::from_secs(4);
        self.said = (text, Instant::now());
        if again || self.told_by_shot(&n.aumid) {
            return;
        }
        // The agents of T3 Code are told about by `agents`, which knows the thread.
        if self.st.cfg.alerts.agents != Agents::Off && self.st.t3().is_some_and(|a| a.id == self.st.sender(&n)) {
            return;
        }
        let secs = Duration::from_secs(self.st.cfg.alerts.seconds as u64);
        if self.st.cfg.alerts.codes {
            if let Some(d) = smooth_core::codes::find(&format!("{}\n{}", n.title, n.body)) {
                let from = if n.title.is_empty() { n.app.clone() } else { n.title.clone() };
                // Offered for a moment, and never written down.
                self.st.code = Some(Code { digits: d, from, copied: false, until: Instant::now() + CODE });
                self.dirty |= topic::PILL;
                return;
            }
        }
        if self.st.cfg.alerts.in_pill && !self.quiet() {
            self.st.toast = Some(Toast { note: n, until: Instant::now() + secs, to: To::Sender });
            self.dirty |= topic::NOTES;
        }
    }
    /// A message of our own.
    pub fn look_for_releases(&mut self) {
        if self.st.looked != Looked::Now {
            self.st.looked = Looked::Now;
            self.dirty |= topic::RELEASES;
            jobs::releases(&self.link);
        }
    }
    pub fn say(&mut self, title: &str, body: &str) {
        let n = notify::Note { id: 0, app: smooth_core::APP.into(), aumid: String::new(), title: title.into(), body: body.into(), at: util::now(), face: None };
        self.st.toast = Some(Toast { note: n, until: Instant::now() + Duration::from_secs(self.st.cfg.alerts.seconds as u64), to: To::Sender });
        crate::uia::announce(self, &format!("{title} {body}"));
        self.dirty |= topic::NOTES;
    }
    fn tray(&mut self, e: tray::Event) {
        match e {
            tray::Event::Icons(v) => {
                let mut icons = self.st.icons.borrow_mut();
                icons.retain(|k, _| !k.starts_with("tray:"));
                for (i, t) in v.iter().enumerate() {
                    let b = t.image.as_ref().map(|p| Bitmap::new(p.w, p.h, p.bgra.clone()));
                    icons.insert(format!("tray:{i}"), b);
                }
                drop(icons);
                self.st.tray = v;
                self.dirty |= topic::TRAY;
                self.update_icon();
            }
            tray::Event::Balloon { hwnd, title, body } => {
                let exe = self.st.tray.iter().find(|i| i.hwnd == hwnd).and_then(|i| util::process_path(tray::owner_pid(i))).unwrap_or_default();
                let id = self.st.apps.iter().find(|a| a.target.eq_ignore_ascii_case(&exe)).map_or(exe, |a| a.id.clone());
                if !self.st.cfg.alerts.muted.contains(&id) {
                    let app = self.st.app_name(&id);
                    self.toast(notify::Note { id: 0, app, aumid: id, title, body, at: util::now(), face: None });
                }
            }
        }
    }
    /// The icon of Windows Update comes when there is something to do, and its words say how long that takes.
    fn update_icon(&mut self) {
        let tray = &self.st.tray;
        self.updaters.retain(|h, _| tray.iter().any(|i| i.hwnd == *h));
        for i in tray {
            self.updaters.entry(i.hwnd).or_insert_with(|| util::process_path(tray::owner_pid(i)).is_some_and(|p| updates::speaks(&p)));
        }
        let says = tray.iter().find(|i| !i.hidden && self.updaters.get(&i.hwnd) == Some(&true)).map_or(String::new(), |i| i.tip.split_whitespace().collect::<Vec<_>>().join(" "));
        if says != self.st.update_says {
            let was = self.st.says(Island::Updates);
            self.st.update_says = says;
            self.updates_changed(was);
            self.later(Tick::Updates, 3000);
        }
    }
    fn updates_changed(&mut self, was: bool) {
        self.dirty |= topic::UPDATES;
        self.came_or_went(Island::Updates, was);
    }
    /// Some islands are there only while they have something to show.
    fn came_or_went(&mut self, i: Island, was: bool) {
        let is = self.st.says(i);
        if was != is {
            if !is && self.panel() == Some(&What::Widget(i)) {
                self.close(false);
            }
            // Its island comes or goes, and has to know whether something is in its way.
            self.follow();
            self.later(Tick::Look, 60);
        }
    }
    fn companion(&mut self, n: News) {
        let st = &mut self.st;
        match n {
            News::Mate(m) => {
                st.mate = m;
                if m != Mate::On {
                    st.parts.clear();
                    st.mate_time.clear();
                    st.phone_qr = None;
                }
            }
            News::Part(name, phase, code) => {
                st.parts.insert(name, (phase, code));
            }
            News::Data(name, data) => {
                // Text from outside: only what is expected, and not more of it.
                if let ("test", Some(t)) = (name.as_str(), data.get("time").and_then(|t| t.as_str())) {
                    st.mate_time = t.chars().take(8).collect();
                } else if name == "iphone" {
                    self.phone(data);
                }
            }
            News::Failed(name, code) => self.say(tr("That did not work"), &format!("{} ({name}: {code})", tr("The companion did not answer as expected"))),
        }
        self.dirty |= topic::VIEW;
    }
    /// Tell what has gone on for too long, one thing at a time and not during a game.
    fn watched(&mut self, mut all: Vec<Reading>) {
        // What the user is looking at may take what it needs.
        let front = self.st.wins.iter().find(|w| w.hwnd == self.st.active).map(|w| w.exe.clone()).unwrap_or_default();
        all.retain(|r| r.kind != Kind::Process || !r.what.eq_ignore_ascii_case(&front));
        let rules = self.st.cfg.watch;
        self.worth.retain(|w| rules.of(w.kind).limit > 0);
        let news = self.watch.look(util::now(), &rules, &all);
        if self.st.cfg.companion.claude && !news.is_empty() {
            let _ = self.to.stats.send(jobs::Ask::Told(news.clone()));
        }
        for r in news {
            self.worth.retain(|w| (w.kind, &w.what) != (r.kind, &r.what));
            self.worth.push(r);
        }
        if self.worth.is_empty() || self.game || !self.covered.is_empty() || self.quiet() {
            return;
        }
        let r = self.worth.remove(0);
        let much = crate::views::bar::percent(r.value / 100.0);
        let (title, body) = match r.kind {
            Kind::Gpu => (tr("The graphics card is hot").to_string(), tr("{} for some time").replace("{}", &crate::views::bar::degrees(&self.st, r.value))),
            Kind::Disk => (tr("Disk {} is nearly full").replace("{}", &format!("{}:", r.what)), tr("{} in use").replace("{}", &much)),
            Kind::Memory => (tr("The memory is nearly full").to_string(), tr("{} for some time").replace("{}", &much)),
            Kind::Process => {
                let id = self.st.apps.iter().find(|a| a.target.eq_ignore_ascii_case(&r.what)).map_or(&r.what, |a| &a.id);
                (tr("{} keeps the processor busy").replace("{}", &self.st.app_name(id)), tr("{} of one core, in the background").replace("{}", &much))
            }
        };
        self.say(&title, &body);
    }
    /// Say when a limit is nearly used up, and when it is back.
    fn limits(&mut self) {
        let now = util::now();
        let seats = usage::seats(&self.st.cfg.ai, &self.st.accounts);
        let mut news = vec![];
        for (p, seat) in self.st.accounts.iter().zip(seats) {
            for w in &p.windows {
                let is = w.current(now);
                let was = self.used_up.insert((p.id.clone(), w.label.clone(), w.length), is.used);
                if let Some(t) = was.and_then(|was| usage::turn(was, is.used)).filter(|_| seat != Seat::Hidden) {
                    news.push((p.name.clone(), t, is));
                }
            }
        }
        if self.st.cfg.ai.warn && !self.quiet() {
            for (name, t, w) in news {
                let what = crate::views::widgets::window_name(&w);
                let limit = |used| crate::views::bar::limit(&self.st.cfg.ai, used);
                match t {
                    Turn::NearlyOut if w.resets_at > now => {
                        self.say(&format!("{name}: {}", tr("limit nearly used up")), &format!("{what}: {}, {} {}", limit(w.used), tr("resets in"), smooth_core::date::span(w.resets_at - now)))
                    }
                    Turn::NearlyOut => self.say(&format!("{name}: {}", tr("limit nearly used up")), &format!("{what}: {}", limit(w.used))),
                    Turn::Fresh => self.say(&format!("{name}: {}", tr("limit is back")), &what),
                }
            }
        }
    }
    /// Agents have moved on. What matters most is told, unless the user is looking at T3 Code anyway.
    fn agents(&mut self, now: Option<Vec<Agent>>) {
        let was = std::mem::replace(&mut self.st.agents, now);
        self.dirty |= topic::APPS | topic::PILL;
        let (Some(was), Some(now)) = (was, &self.st.agents) else { return };
        let mut news = smooth_core::agents::news(&was, now);
        news.retain(|a| a.phase.wanted(self.st.cfg.alerts.agents));
        let Some(a) = news.into_iter().max_by_key(|a| (a.phase.waits(), a.phase == Phase::Failed)).cloned() else { return };
        let app = self.st.t3().map_or(String::new(), |a| a.id.clone());
        let looking = !app.is_empty() && self.st.owner.get(&self.st.active) == Some(&app);
        if looking || self.quiet() {
            return;
        }
        let body = [crate::views::bar::doing(a.phase), a.project.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" · ");
        self.say(&a.title, &body);
        if let Some(t) = &mut self.st.toast {
            (t.note.app, t.note.aumid, t.to) = ("T3 Code".into(), app, To::Thread(a.id));
        }
    }
    /// Claude Code is done, or needs the user. Whoever has its window in front sees that it is done, but may be
    /// looking at another tab when it asks.
    fn claude(&mut self, t: Told) {
        let window = t.inside.iter().find_map(|p| self.st.wins.iter().map(|w| w.hwnd).find(|h| wins::pid(util::hwnd(*h)) == *p));
        let project = if t.project.is_empty() { "Claude Code".to_string() } else { t.project };
        // Whatever it asked before has been answered, or it would not have gone on.
        let before = self.st.asks.len();
        self.st.asks.retain(|a| a.project != project || a.window != window);
        if self.st.asks.len() != before {
            self.dirty |= topic::PILL;
        }
        if !t.phase.wanted(self.st.claude_tells) || self.quiet() {
            return;
        }
        let front = t.inside.contains(&wins::pid(util::hwnd(self.st.active)));
        if t.phase.waits() {
            // A question can be announced a second time as one for permission.
            let again = self.claude_asked.as_ref().is_some_and(|(p, at)| *p == project && at.elapsed() < Duration::from_secs(15));
            self.claude_asked = Some((project.clone(), Instant::now()));
            if again {
                if before != self.st.asks.len() {
                    self.st.asks.push(Ask { phase: t.phase, project, window });
                }
                return;
            }
        } else if front {
            return;
        }
        // In front there is no telling when it has been answered, so it is only said.
        if t.phase.waits() && !front {
            let out = Instant::now() + RING;
            self.st.ringing = Some(self.st.ringing.map_or(out, |t| t.max(out)));
            crate::uia::announce(self, &format!("{project} {}", crate::views::bar::doing(t.phase)));
            self.st.asks.push(Ask { phase: t.phase, project, window });
            self.dirty |= topic::PILL;
        } else {
            let icon = self.st.window_icon(window);
            self.notice(icon, &project, &format!("Claude Code · {}", crate::views::bar::doing(t.phase)), window.map_or(Act::None, Act::Window));
        }
    }
    /// The user looks at this window, so what Claude Code asks in there has been seen.
    pub fn seen(&mut self, h: isize) {
        let before = self.st.asks.len();
        self.st.asks.retain(|a| a.window != Some(h));
        if self.st.asks.len() != before {
            self.dirty |= topic::PILL;
        }
    }
    /// Say something for as long as the settings have messages stay, in the island at the top or else in the pill. An island that is hidden
    /// comes out for it. It takes the place of the one before.
    pub fn notice(&mut self, icon: IconRef, title: &str, body: &str, act: Act) {
        let until = Instant::now() + Duration::from_secs(self.st.cfg.alerts.seconds as u64);
        self.tell(Notice { icon, title: title.into(), body: body.into(), act, until, tint: None, urgent: false });
    }
    fn tell(&mut self, n: Notice) {
        self.st.ringing = Some(self.st.ringing.map_or(n.until, |t| t.max(n.until)));
        if n.urgent {
            self.st.volume_until = None;
        }
        crate::uia::announce(self, &format!("{} {}", n.title, n.body));
        self.st.notice = Some(n);
        self.dirty |= topic::PILL;
    }
    /// Let the island come out if the time of something has come. It stays there until it is answered.
    pub fn remind(&mut self) {
        let due = remind::waiting(&self.st.own, self.st.now).map(|i| &self.st.own[i]);
        let due = due.and_then(|e| Some((e.title.clone(), remind::due(e)?)));
        if due == self.rang {
            return;
        }
        self.st.ringing = due.as_ref().map(|_| Instant::now() + RING).or(self.st.notice.as_ref().map(|n| n.until));
        if let Some((title, _)) = &due {
            if !self.quiet() {
                unsafe {
                    let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK);
                }
            }
            crate::uia::announce(self, &format!("{}: {title}", tr("Reminder")));
        }
        self.rang = due;
        self.dirty |= topic::PILL;
    }
    fn timer_done(&mut self) {
        let Some(t) = self.st.timer.take() else { return };
        self.timer_changed();
        unsafe {
            let _ = windows::Win32::System::Diagnostics::Debug::MessageBeep(MB_ICONASTERISK);
        }
        let len = smooth_core::date::exact(t.total);
        let (icon, title) = if t.focus { (g::FOCUS, tr("Focus is over")) } else { (g::TIMER, tr("Time is up")) };
        self.notice(IconRef::Glyph(icon), title, &len, Act::Toggle(What::Home));
    }

    // Settings and files.

    /// Change the settings and do whatever follows from the change.
    pub fn set(&mut self, f: impl FnOnce(&mut Config)) {
        let was = self.st.cfg.clone();
        f(&mut self.st.cfg);
        self.st.cfg.repair();
        let now = self.st.cfg.clone();
        if was == now {
            return;
        }
        self.unsaved.config = true;
        self.after(Tick::Save, 400);
        if was.look != now.look || was.general.language != now.general.language {
            if was.look.font != now.look.font {
                self.gfx.shared.set_family(&now.look.font);
            }
            self.look();
            if was.look.glass != now.look.glass {
                self.wallpaper();
            }
            self.after(Tick::Restyle, 25);
        }
        if was.general.size != now.general.size || was.bar.edge(Island::Apps) != now.bar.edge(Island::Apps) || !self.settled() {
            let open = self.shown.panel.clone();
            self.start_over();
            if let Some(p) = open {
                self.open(p.what, Some(p.monitor), None);
            } else if let Some(m) = self.desk().map(|p| p.monitor) {
                // The windows are new ones, and the settings had the keyboard.
                self.take_keyboard(m);
            }
        }
        let g = |c: &Config| {
            let g = &c.general;
            (g.replace_taskbar, g.win_key, g.alt_tab, g.media_keys, g.clips_key && c.feeds.clipboard, c.bar.reserve_space, c.bar.hide)
        };
        if g(&was) != g(&now) {
            self.take_over();
            self.look_around();
        }
        if was.general.mic_key != now.general.mic_key {
            self.mic_key();
        }
        if was.bar.layout != now.bar.layout {
            self.st.drafts.insert(Field::LayoutName, TextBox::new(&now.bar.layout));
            self.dirty |= topic::VIEW | topic::EDIT;
        }
        if was.bar.music != now.bar.music {
            self.dirty |= topic::MEDIA;
        }
        if !was.bar.has(Island::Gpu) && now.bar.has(Island::Gpu) {
            self.gpu_asked = false;
        }
        if was.companion.on() != now.companion.on() || was.companion.iphone_folder != now.companion.iphone_folder {
            self.want_mate();
            if !now.companion.iphone {
                (self.st.leaving, self.st.phone_qr, self.st.phone_battery) = (None, None, None);
                self.st.phones.clear();
            }
        }
        if was.companion.claude && !now.companion.claude {
            let _ = self.to.stats.send(jobs::Ask::Unshare);
        }
        if !was.watch.any() && now.watch.any() || !was.companion.claude && now.companion.claude {
            self.later(Tick::Watch, 0);
        }
        if !was.bar.has(Island::Updates) && now.bar.has(Island::Updates) {
            self.later(Tick::Updates, 0);
        }
        if was.bar.follow_page != now.bar.follow_page || was.bar.reserve_space != now.bar.reserve_space {
            self.follow();
            self.after(Tick::Look, 60);
        }
        if was.bar.groups != now.bar.groups {
            self.sharpen();
            let stays = |c: &Config, m: isize| [Edge::Bottom, Edge::Top].map(|e| c.kept(e, |g| self.st.on(g, m)));
            if self.screens.iter().any(|s| stays(&was, s.m.id) != stays(&now, s.m.id)) {
                self.reserve();
            } else {
                self.follow();
            }
            self.dirty |= topic::ALL;
            self.after(Tick::Look, 60);
        }
        if !now.alerts.shots || !now.feeds.clipboard {
            self.drop_shot();
        }
        if was.weather.town != now.weather.town {
            let was = self.st.says(Island::Weather);
            self.st.weather = None;
            self.came_or_went(Island::Weather, was);
            self.st.towns.clear();
            self.later(Tick::Weather, 0);
        }
        if was.feeds.calendars != now.feeds.calendars {
            self.st.open_calendars();
            self.st.events.clear();
            self.later(Tick::Calendars, 0);
        }
        if was.feeds.clipboard_days != now.feeds.clipboard_days {
            self.expire();
        }
        if was.alerts.agents != now.alerts.agents {
            self.after(Tick::Agents, 0);
        }
        if was.ai != now.ai {
            self.after(Tick::Limits, 0);
        }
        if was.feeds.github != now.feeds.github {
            self.st.github.clear();
            self.later(Tick::Github, 0);
        }
        if was.general.updates != now.general.updates {
            self.later(Tick::Releases, 0);
            self.dirty |= topic::RELEASES;
        }
        if was.bar.pins != now.bar.pins || was.bar.hidden_apps != now.bar.hidden_apps {
            self.windows();
        }
        if was.bar.pins != now.bar.pins || was.bar.start_pins != now.bar.start_pins {
            crate::search::pins_changed(&mut self.st);
        }
        if was.bar.icons != now.bar.icons || was.bar.magnify != now.bar.magnify {
            self.after(Tick::Restyle, 0);
        }
        self.dirty = topic::ALL;
    }

    pub fn save(&mut self) {
        let u = std::mem::take(&mut self.unsaved);
        let st = &self.st;
        let mut ok = true;
        if u.config {
            let mut cfg = st.cfg.clone();
            if let Some(e) = &st.edit {
                // A draft is nobody's business yet.
                cfg.bar.groups = e.was.clone();
            }
            ok &= cfg.save(&file("config.toml")).is_ok();
        }
        if u.todos {
            ok &= store::save(&file("todos.json"), &st.todos).is_ok();
        }
        if u.own {
            ok &= store::save(&file("events.json"), &st.own).is_ok();
        }
        if u.timer {
            ok &= store::save(&file("timer.json"), &st.timer.as_ref().map(|t| t.keep(util::now()))).is_ok();
        }
        if u.stash {
            ok &= store::save(&file("stash.json"), &st.stash).is_ok();
        }
        if u.shelf {
            ok &= store::save(&file("shelf.json"), &st.shelf).is_ok();
        }
        if u.screen {
            ok &= store::save(&file("screen.json"), &st.screen).is_ok();
        }
        if !ok {
            // The disk may be full or busy; what is not written yet is not forgotten.
            self.unsaved = u;
            self.later(Tick::Save, 30_000);
        }
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }
    fn leave(&mut self) {
        self.screen_time();
        self.save();
        audio::stop_listening();
        keys::stop();
        tray::stop();
        self.screens.clear();
        if !self.run.trial {
            taskbar::give_back(Duration::from_secs(2));
        }
    }

    // For the parts of the program that live in other files.

    pub fn link_host(&self) -> isize {
        self.host
    }
    /// Whose keyboard it was before a panel took it, or 0.
    pub fn before(&self) -> isize {
        self.before
    }
}

/// Start the interface and stay in it until the end.
pub fn start(run: Run) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    // Animations need it for as long as the thread runs.
    let _queue =
        unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    // For dragging things onto the bar.
    unsafe { windows::Win32::System::Ole::OleInitialize(None)? };
    App::new(run)?.main_loop();
    Ok(())
}
