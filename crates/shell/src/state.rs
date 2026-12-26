//! Everything the interface can show, and everything it can ask for.
use crate::companion::Mate;
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, Config, Group, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Sky, Town, Weather};
use smooth_core::gear::{self, Charge, Gear};
use smooth_core::ics::Event;
use smooth_core::release::{self, Release, Version};
use smooth_core::remind::{self, Coming};
use smooth_core::shelf::Shelf;
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{KeptTimer, OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    /// The player that the music grows into.
    Music,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// Files that were put aside, and the island they grow out of.
    Shelf(Island),
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    /// The buttons for arranging the bar.
    Arrange,
    /// Shapes for the window on the pointer, and the part it is over.
    Fit(Option<crate::views::fit::Spot>),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    /// The same, with what can be done with that island.
    Island(Island),
    /// The apps that have something to play.
    Player,
    /// Where the sound comes out.
    Output,
    Power,
    Stash(u64),
    /// Asks before the whole list goes.
    StashClear,
    /// A file on the shelf.
    Shelved(u64),
    Layouts,
    /// Asks before one goes.
    LayoutDelete(String),
    /// A program that may have nothing but its icon in the notification area.
    Tray(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    Updates,
    About,
}
impl Page {
    pub const ALL: [Page; 12] = [Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Ai, Page::Feeds, Page::Privacy, Page::Updates, Page::About];
}

/// How the last question for new versions went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Looked {
    Never,
    Now,
    Failed,
    At(i64),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

/// The parts of the open island, each with what goes together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Sound,
    Day,
    Tools,
}
impl Section {
    pub const ALL: [Section; 3] = [Section::Sound, Section::Day, Section::Tools];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    /// The client id of the user's app there.
    Spotify,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    /// What the layout in use is called.
    LayoutName,
    /// One more of them.
    LayoutNew,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// Something that can be dragged into other programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    Stash(u64),
    /// A file on the shelf, or all of them.
    Shelf(Option<u64>),
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    /// Remind again in a while.
    Snooze(usize),
    EventDone(usize),
    Tab(Tab),
    Section(Section),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    /// Copy a file on the shelf, or all of them.
    ShelfCopy(Option<u64>),
    ShelfRemove(u64),
    ShelfClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    /// Sign in to Spotify, or out and forget the sign-in.
    Spotify(bool),
    /// Put the song into the library of Spotify, or take it out again.
    Like,
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mute,
    /// The microphone, for every program.
    Mic,
    /// Choose the keys for that.
    MicKey,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    /// Ask an integration of the companion for one of its actions.
    Mate(&'static str, &'static str),
    Phone(PhoneAct),
    MateAgain,
    Set(Change),
    Arrange(Arrange),
    Autostart(bool),
    /// Ask for the list of versions now.
    Releases,
    /// Hand over to the script that puts this version in place.
    Update(Version),
    ClaudeSetup,
    /// Which news Claude Code should send.
    ClaudeTells(Agents),
    /// Take away what Claude Code asks, by its place in `State::asks`.
    AskDrop(usize),
    ColorPicker,
    Quit,
    RestartExplorer,
}

/// Arranging the bar on the screen, see `arrange.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrange {
    Start,
    Save,
    Cancel,
    /// Everything where it is at first, as part of the draft.
    Reset,
}
/// While that goes on, `cfg` has the draft.
pub struct Draft {
    /// How it was before.
    pub was: Vec<Group>,
    /// The group that was clicked last.
    pub group: usize,
    /// Where the buttons are.
    pub monitor: isize,
}
impl Draft {
    pub fn panel(&self) -> crate::overlay::Panel {
        crate::overlay::Panel { what: What::Arrange, monitor: self.monitor, from: Default::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
    /// For the file that lets it go on after a restart; `now` is UTC.
    pub fn keep(&self, now: i64) -> KeptTimer {
        let left = self.left().as_secs_f64().ceil() as i64;
        KeptTimer { total: self.total, ends: now + left, paused: self.paused.map(|_| left), focus: self.focus }
    }
    pub fn kept(k: &KeptTimer, now: i64) -> Option<Timer> {
        let left = Duration::from_secs(k.left(now)? as u64);
        Some(Timer { total: k.total, ends: Instant::now() + left, paused: k.paused.map(|_| left), focus: k.focus })
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
/// What the user does about paired phones.
#[derive(Clone, Debug, PartialEq)]
pub enum PhoneAct {
    Pair,
    StopPairing,
    Forget(String),
    Folder,
    /// Neither sleep nor shut down after all.
    Stay,
}
/// A phone has asked for it, and there is still time to say no.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaving {
    pub what: Session,
    pub at: Instant,
}

#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Folder(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// Something that goes on or has to be told, with the most important first. It has its place in the island at the top, next to
/// the music, or in the pill if there is no such island. See `State::live`.
#[derive(Clone, Debug, PartialEq)]
pub enum Live {
    /// Another program drags something, and here is a place for it.
    Drop,
    /// `State::notice`.
    Notice,
    /// An event of one's own whose time has come.
    Reminder(usize),
    /// Claude Code waits for the user: the last of `State::asks`.
    Ask,
    Timer,
    Next(Coming),
    /// The hour, what is falling then, and how likely that is.
    Rain(u8, Sky, u8),
    /// Files wait on the shelf. Only for the island at the top, where a small button says so.
    Shelf,
}
impl Live {
    /// It takes the whole island, and the music waits.
    pub fn alone(&self) -> bool {
        matches!(self, Live::Drop | Live::Notice | Live::Reminder(_) | Live::Ask)
    }
}
/// Something Smooth itself says for a moment. Post it with `App::notice`.
#[derive(Clone)]
pub struct Notice {
    pub icon: IconRef,
    pub title: String,
    /// May be empty.
    pub body: String,
    /// What a click does.
    pub act: Act,
    pub until: Instant,
    /// The colour of a glyph, if not the usual one.
    pub tint: Option<Color>,
    /// Shown even over what is full screen, and before anything else but the volume.
    pub urgent: bool,
}
/// Is the microphone on or off now? Only for a moment, as it is said on every press of the keys.
pub fn mic_notice(st: &State) -> Notice {
    use crate::ui::g;
    use smooth_core::i18n::tr;
    let c = &st.pal;
    let (icon, tint, title, body) = match st.mic {
        m if !m.there => (g::MIC, c.dim, tr("No microphone"), ""),
        m if m.muted => (g::MIC_OFF, c.bad, tr("Microphone off"), tr("In every app")),
        _ => (g::MIC, c.good, tr("Microphone on"), ""),
    };
    Notice { icon: IconRef::Glyph(icon), title: title.into(), body: body.into(), act: Act::Mic, until: Instant::now() + Duration::from_secs(2), tint: Some(tint), urgent: true }
}

/// Claude Code waits for an answer or a permission. It stays until its window is looked at, it goes on, or it is taken away.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub phase: Phase,
    /// The name of the folder, or of the program if there is none.
    pub project: String,
    /// Where it runs, if that has a window.
    pub window: Option<isize>,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// The computer goes to sleep or off in a moment.
    Leaving(Session),
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Live(Live),
    Media,
    Later(Coming),
    Idle,
}

/// The sign-in to Spotify.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    Off,
    /// The browser is open for it.
    Waiting,
    On,
}

pub struct State {
    pub cfg: Config,
    /// The screens there are, the main one first. Some may have nothing on them.
    pub displays: Vec<os::util::Monitor>,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub updates: os::updates::Found,
    pub mate: Mate,
    /// Where Node.js is, as of when the settings were opened.
    pub node: Option<String>,
    /// How the integrations of the companion are doing.
    pub parts: HashMap<String, (smooth_core::companion::Phase, Option<String>)>,
    /// The last answer of the one that is there for trying.
    pub mate_time: String,
    /// Paired iPhones: what the companion calls them, and their names.
    pub phones: Vec<(String, String)>,
    /// To be scanned by a new one.
    pub phone_qr: Option<smooth_core::phone::Qr>,
    /// Percent, and when it said so.
    pub phone_battery: Option<(u8, i64)>,
    pub leaving: Option<Leaving>,
    /// What Windows Update says at its own icon, with how long it is going to take.
    pub update_says: String,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub spotify: Account,
    /// The song put into the library last: title, artist, and what Spotify calls it.
    pub liked: Option<(String, String, String)>,
    /// Spotify has been asked to and has not answered yet.
    pub liking: bool,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    pub mic: os::mic::Mic,
    /// Another program has the keys for the microphone.
    pub mic_key_taken: bool,
    /// The next keys pressed are the new ones for it.
    pub recording: bool,
    pub pads: Vec<Option<Charge>>,
    /// Headphones and controllers.
    pub gear: Vec<Gear>,
    /// What the island says for a moment, and until when.
    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub gpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub shelf: Shelf,
    /// Another program is dragging something that could be dropped here.
    pub dragging: bool,
    /// The addresses of the calendars in the settings, where this account can read them.
    pub calendars: Vec<Option<String>>,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub releases: Vec<Release>,
    pub looked: Looked,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,
    pub notice: Option<Notice>,
    /// The latest one last.
    pub asks: Vec<Ask>,
    /// Until when an island that is hidden comes out for something new.
    pub ringing: Option<Instant>,

    // The interface itself.
    pub tab: Tab,
    pub section: Section,
    pub day: Date,
    pub month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    pub edit: Option<Draft>,
    pub claude_ready: bool,
    /// Which news Claude Code sends here, as its own settings say.
    pub claude_tells: Agents,
    pub autostart: bool,
    /// Windows shows its own shapes for windows at the top as well.
    pub snap_bar: bool,
}

impl State {
    /// The newest published version, if this one is older.
    pub fn newer(&self) -> Option<Version> {
        release::newer(&self.releases, Version::own())
    }
    pub fn open_calendars(&mut self) {
        self.calendars = self.cfg.feeds.calendars.iter().map(|c| smooth_platform::secret::open(c).ok()).collect();
    }
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            updates: Default::default(),
            mate: Mate::Off,
            node: None,
            parts: Default::default(),
            mate_time: String::new(),
            phones: vec![],
            phone_qr: None,
            phone_battery: None,
            leaving: None,
            update_says: String::new(),
            cover: None,
            spotify: Account::Off,
            liked: None,
            liking: false,
            levels: Default::default(),
            sound: Default::default(),
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            mic: Default::default(),
            mic_key_taken: false,
            recording: false,
            pads: vec![],
            gear: vec![],
            stats: Default::default(),
            cpu: Default::default(),
            gpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            shelf: Default::default(),
            dragging: false,
            calendars: vec![],
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            releases: vec![],
            looked: Looked::Never,
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            notice: None,
            asks: vec![],
            ringing: None,
            tab: Tab::Stash,
            section: Section::Sound,
            day: Date::of(now),
            month: false,
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            edit: None,
            displays: vec![],
            claude_ready: false,
            claude_tells: Agents::Off,
            autostart: false,
            snap_bar: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Headphones and controllers, from everything that knows about them.
    pub fn find_gear(&self) -> Vec<Gear> {
        let on = self.net.devices.iter().filter(|d| d.connected);
        let bluetooth = on.map(|d| Gear { name: d.name.clone(), kind: d.kind, charge: d.battery.map(Charge::Percent) }).collect();
        let worn: Vec<&str> = self.sound.devices.iter().filter(|d| d.headphones).map(|d| d.name.as_str()).collect();
        gear::merge(bluetooth, &self.pads, smooth_core::i18n::tr("Controller"), &worn)
    }
    /// The sound of the app that plays, apart from that of everything else.
    pub fn player_sound(&self) -> Option<&os::audio::Session> {
        let app = &self.track.as_ref()?.app;
        let exes: Vec<&str> = self.sound.sessions.iter().map(|s| s.exe.as_str()).collect();
        let i = smooth_core::player::sound_of(app, self.app(app).map_or("", |a| &a.target), &exes)?;
        self.sound.sessions.get(i)
    }
    /// Can the song on show be put into the library of Spotify? `Some(true)`: it was, a moment ago. Whether it had been there
    /// before is not known, as the library is never read.
    pub fn likes(&self) -> Option<bool> {
        let t = self.track.as_ref().filter(|t| self.spotify == Account::On && smooth_core::spotify::is_app(&t.app))?;
        Some(self.liked.as_ref().is_some_and(|l| l.0 == t.title && l.1 == t.artist))
    }
    /// Does this group belong on that screen?
    pub fn on(&self, g: &Group, monitor: isize) -> bool {
        let keys: Vec<_> = self.displays.iter().map(|d| d.key.as_str()).collect();
        let at = smooth_core::layout::screen_of(g.monitor.as_deref(), &keys);
        at.and_then(|k| self.displays.get(k)).is_none_or(|d| d.id == monitor)
    }
    /// The same for the group of an island. The apps stand in for one that is nowhere.
    pub fn island_on(&self, i: Island, monitor: isize) -> bool {
        let bar = &self.cfg.bar;
        bar.groups.get(bar.home(i).unwrap_or(bar.main())).is_none_or(|g| self.on(g, monitor))
    }
    /// Is an island there? One without anything to show is not, but while the bar is arranged no group goes without any.
    pub fn present(&self, i: Island) -> bool {
        let bar = &self.cfg.bar;
        let alone = || bar.home(i).map(|k| &bar.groups[k].islands).is_some_and(|v| v.first() == Some(&i) && !v.iter().any(|o| self.says(*o)));
        self.says(i) || self.edit.is_some() && alone()
    }
    /// Has an island anything to show?
    pub fn says(&self, i: Island) -> bool {
        match i {
            Island::Music => self.track.is_some() || self.cfg.bar.at_top(),
            Island::Updates => self.updates.restart || !self.updates.list.is_empty() || !self.update_says.is_empty(),
            Island::Gpu => self.stats.gpu.is_some(),
            Island::Weather => self.weather.is_some(),
            _ => true,
        }
    }
    /// What goes on right now; the first that applies.
    pub fn live(&self) -> Option<Live> {
        let now = Instant::now();
        if self.notice.as_ref().is_some_and(|n| n.until > now) {
            Some(Live::Notice)
        } else if let Some(i) = remind::waiting(&self.own, self.now) {
            Some(Live::Reminder(i))
        } else if !self.asks.is_empty() {
            Some(Live::Ask)
        } else if self.timer.is_some() {
            Some(Live::Timer)
        } else if let Some(c) = remind::soon(&self.events, &self.own, self.now) {
            Some(Live::Next(c))
        } else {
            let w = self.weather.as_ref().filter(|_| self.cfg.alerts.rain)?;
            w.ahead((minutes(self.now) / 60) as u8).map(|(h, sky, p)| Live::Rain(h, sky, p))
        }
    }
    /// The icon of the program a window belongs to.
    pub fn window_icon(&self, h: Option<isize>) -> IconRef {
        h.and_then(|h| self.owner.get(&h)).map_or(IconRef::Glyph(crate::ui::g::CODE), |id| IconRef::App(id.clone()))
    }
    pub fn live_on_top(&self) -> Option<Live> {
        if !self.cfg.bar.on_top() {
            return None;
        }
        let shelf = || (!self.shelf.items.is_empty()).then_some(Live::Shelf);
        self.dragging.then_some(Live::Drop).or_else(|| self.live()).or_else(shelf)
    }
    /// Which section the island opens with: the one of what it shows, or else the last one.
    pub fn section_first(&self) -> Section {
        match self.live() {
            Some(Live::Reminder(_)) => Section::Day,
            _ if self.track.is_some() => Section::Sound,
            Some(Live::Timer | Live::Next(_) | Live::Rain(..)) => Section::Day,
            Some(Live::Ask) => Section::Tools,
            _ if !self.shelf.items.is_empty() => Section::Tools,
            _ => self.section,
        }
    }
    /// Does something go on there that is worth a sign while another section is open?
    pub fn busy(&self, s: Section) -> bool {
        match s {
            Section::Sound => self.track.as_ref().is_some_and(|t| t.playing) || self.mic.there && self.mic.muted,
            Section::Day => self.timer.is_some() || remind::waiting(&self.own, self.now).is_some() || remind::soon(&self.events, &self.own, self.now).is_some(),
            Section::Tools => !self.asks.is_empty() || !self.shelf.items.is_empty(),
        }
    }
    /// The island the shelf opens from, if nobody pointed at one.
    pub fn shelf_at(&self) -> Island {
        if self.cfg.bar.on_top() {
            Island::Music
        } else {
            Island::Pill
        }
    }
    pub fn pill(&self) -> Pill {
        // The pill does not repeat what has an island of its own.
        let music = self.track.as_ref().filter(|_| !self.cfg.bar.has(Island::Music));
        let top = self.cfg.bar.on_top();
        let mut live = self.live().filter(|_| !top);
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if let Some(l) = self.leaving {
            Pill::Leaving(l.what)
        } else if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if let Some(l) = live.take_if(|l| *l == Live::Notice && self.notice.as_ref().is_some_and(|n| n.urgent)) {
            Pill::Live(l)
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if let Some(l) = live.take_if(|l| l.alone() || *l == Live::Timer) {
            Pill::Live(l)
        } else if music.is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some(l) = live.take_if(|l| matches!(l, Live::Next(_))) {
            Pill::Live(l)
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if music.is_some() {
            Pill::Media
        } else if let Some(l) = live {
            Pill::Live(l)
        } else if let Some(c) = remind::later(&self.events, &self.own, self.now).filter(|c| self.cfg.alerts.later && !(top && c.start <= self.now + 3600)) {
            Pill::Later(c)
        } else {
            Pill::Idle
        }
    }
    /// How large an island is, compared with everything else.
    pub fn zoom(&self, i: Island) -> f32 {
        self.cfg.bar.home(i).map_or(1.0, |k| self.cfg.zoom(&self.cfg.bar.groups[k]))
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_heart_is_for_spotify_alone() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let track = crate::render::track;
        st.track = Some(os::media::Track { app: "Spotify.exe".into(), ..track(None) });
        assert_eq!(st.likes(), None, "none without a sign-in");
        st.spotify = Account::On;
        assert_eq!(st.likes(), Some(false));
        st.liked = Some(("Northern Lights".into(), "The Quiet Hours".into(), "spotify:track:a".into()));
        assert_eq!(st.likes(), Some(true));
        st.track = Some(os::media::Track { title: "Another".into(), ..st.track.take().unwrap() });
        assert_eq!(st.likes(), Some(false));
        st.track = Some(os::media::Track { app: "MSEdge".into(), ..track(None) });
        assert_eq!(st.likes(), None);
    }
    #[test]
    fn a_reminder_goes_before_the_timer() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let d = Date::new(2026, 12, 24);
        st.cfg.bar.switch(Island::Music, false);
        (st.now, st.own) = (d.at(600), vec![OwnEvent::new("Call".into(), d.at(720))]);
        assert!(matches!(st.pill(), Pill::Later(_)));
        st.cfg.alerts.later = false;
        assert_eq!(st.pill(), Pill::Idle);
        st.now = d.at(700);
        assert!(matches!(st.pill(), Pill::Live(Live::Next(_))));
        st.timer = Some(Timer { total: 60, ends: Instant::now() + Duration::from_secs(60), paused: None, focus: true });
        assert_eq!(st.pill(), Pill::Live(Live::Timer));
        st.now = d.at(720);
        assert_eq!(st.pill(), Pill::Live(Live::Reminder(0)));
        st.own[0].done = true;
        assert_eq!(st.pill(), Pill::Live(Live::Timer));
    }
    #[test]
    fn what_goes_on_is_shown_once() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let d = Date::new(2026, 12, 24);
        (st.now, st.own) = (d.at(700), vec![OwnEvent::new("Call".into(), d.at(720))]);
        assert!(st.present(Island::Music) && matches!(st.live_on_top(), Some(Live::Next(_))), "the island is there without music");
        assert_eq!(st.pill(), Pill::Idle);
        st.now = d.at(600);
        assert!(st.present(Island::Music) && st.live_on_top().is_none() && matches!(st.pill(), Pill::Later(_)), "it stays without anything to tell");
        st.now = d.at(720);
        assert_eq!((st.live_on_top(), st.pill()), (Some(Live::Reminder(0)), Pill::Idle));
        // Only a mark is left of it, so the pill takes over.
        st.cfg.bar.tuck(Island::Music, true);
        assert_eq!((st.live_on_top(), st.pill()), (None, Pill::Live(Live::Reminder(0))));
        st.notice = Some(Notice { icon: IconRef::Glyph('x'), title: "Now".into(), body: String::new(), act: Act::None, until: Instant::now() + Duration::from_secs(60), tint: None, urgent: false });
        assert_eq!(st.live(), Some(Live::Notice));
        // The microphone has the island to itself, and without the island it waits for nothing else in the pill.
        st.mic = os::mic::Mic { there: true, muted: true };
        st.notice = Some(mic_notice(&st));
        st.cfg.bar.tuck(Island::Music, false);
        assert_eq!(st.live_on_top(), Some(Live::Notice));
        st.code = Some(Code { digits: "123456".into(), from: String::new(), copied: false, until: Instant::now() + Duration::from_secs(60) });
        st.cfg.bar.tuck(Island::Music, true);
        assert_eq!(st.pill(), Pill::Live(Live::Notice));
    }
    #[test]
    fn the_island_opens_with_what_it_shows() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let d = Date::new(2026, 12, 24);
        st.now = d.at(600);
        st.section = Section::Tools;
        assert_eq!(st.section_first(), Section::Tools, "the last one, if nothing goes on");
        st.timer = Some(Timer { total: 60, ends: Instant::now() + Duration::from_secs(60), paused: None, focus: false });
        assert_eq!(st.section_first(), Section::Day);
        // The timer is only beside the music, but a reminder takes its place.
        st.track = Some(crate::render::track(None));
        assert_eq!(st.section_first(), Section::Sound);
        assert!(st.busy(Section::Day) && !st.busy(Section::Tools));
        st.own = vec![OwnEvent::new("Call".into(), d.at(600))];
        assert_eq!(st.section_first(), Section::Day);
    }
    #[test]
    fn a_question_waits_behind_a_reminder() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let d = Date::new(2026, 12, 24);
        (st.now, st.own) = (d.at(720), vec![OwnEvent::new("Call".into(), d.at(720))]);
        st.timer = Some(Timer { total: 60, ends: Instant::now() + Duration::from_secs(60), paused: None, focus: false });
        st.asks.push(Ask { phase: Phase::Question, project: "site".into(), window: Some(7) });
        assert_eq!(st.live_on_top(), Some(Live::Reminder(0)));
        st.own.clear();
        assert_eq!((st.live_on_top(), st.pill()), (Some(Live::Ask), Pill::Idle));
        st.cfg.bar.tuck(Island::Music, true);
        assert_eq!(st.pill(), Pill::Live(Live::Ask));
        st.asks.clear();
        assert_eq!(st.pill(), Pill::Live(Live::Timer));
    }
    #[test]
    fn the_shelf_calls_the_island_at_the_top() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        st.dragging = true;
        assert_eq!((st.live_on_top(), st.pill()), (Some(Live::Drop), Pill::Idle));
        st.dragging = false;
        st.shelf.add(&["C:\\a".into()]);
        assert_eq!((st.live_on_top(), st.shelf_at()), (Some(Live::Shelf), Island::Music));
        st.timer = Some(Timer { total: 60, ends: Instant::now() + Duration::from_secs(60), paused: None, focus: true });
        assert_eq!(st.live_on_top(), Some(Live::Timer));
        // Without that island the pill has a button for it, and goes on saying what it said.
        st.cfg.bar.tuck(Island::Music, true);
        st.timer = None;
        assert_eq!((st.live_on_top(), st.pill(), st.shelf_at()), (None, Pill::Idle, Island::Pill));
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
}
