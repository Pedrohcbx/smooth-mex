//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use crate::shortcut::Shortcut;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which part of its edge a group of islands keeps to.
    Align { Center, Left, Right }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(
    /// Not taken from Windows: English until the user chooses.
    Lang { En, Pt }
);
choice!(Size { Normal, Small, Large, Larger });
choice!(
    /// What the music shows while it is closed.
    Tune { Cover, Title, Artist, Wave, Buttons }
);
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Music,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Updates,
    Gpu,
    Weather,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Music,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Updates,
        Island::Gpu,
        Island::Weather,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

/// Islands that stay together, side by side. The group with the apps is the bar itself.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub edge: Edge,
    pub align: Align,
    /// How far from there, in units of the interface: to the right from the middle, otherwise away from the corner.
    pub offset: f32,
    /// `None`: like the bar.
    pub hide: Option<Hide>,
    /// It lies over the windows, and nothing is kept free for it.
    pub float: bool,
    /// Only a mark at the edge is left of it. For the music on its own, see `can_tuck`.
    pub tucked: bool,
    /// The screen it is on: `MAIN`, or one by its `layout::screen_key`. `None`: on every one.
    pub monitor: Option<String>,
    /// `None`: like everything else, see `Config::zoom`.
    pub size: Option<Size>,
    pub islands: Vec<Island>,
}
/// A whole arrangement of islands that waits for its turn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub name: String,
    pub hide: Hide,
    pub groups: Vec<Group>,
}
/// Whichever screen is the main one.
pub const MAIN: &str = "main";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub watch: crate::watch::Rules,
    pub games: Games,
    pub feeds: Feeds,
    pub companion: Companion,
    pub ai: Ai,
}

/// What the Node.js companion does. All of it is off until somebody switches it on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Companion {
    /// Says what time it is, to see whether the companion works.
    pub test: bool,
    /// Write down how the computer is doing, for Claude to read. Claude starts the companion itself for this.
    pub claude: bool,
    /// Let paired iPhones in, over the user's own Tailscale network.
    pub iphone: bool,
    /// Where its files go. Empty: "iPhone" among the downloads.
    pub iphone_folder: String,
    /// It may also lock, sleep, restart and shut down.
    pub iphone_power: bool,
}
impl Companion {
    /// The names of what is switched on.
    pub fn on(&self) -> Vec<String> {
        [(self.test, "test"), (self.iphone, "iphone")].iter().filter(|x| x.0).map(|x| x.1.to_string()).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// A window that is dragged to the top finds shapes to be fitted into.
    pub fit_windows: bool,
    /// Switches the microphone off and on, as `shortcut` writes it; empty for none.
    pub mic_key: String,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// The user has chosen to run instead of the Windows taskbar. Until then a start asks first.
    pub full_mode: bool,
    /// Ask GitHub now and then whether there is a new version. It is only fetched after a click.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    /// What the layout in use is called. `groups` and `hide` are that layout; it is not among the `layouts`.
    pub layout: String,
    pub groups: Vec<Group>,
    pub hide: Hide,
    pub layouts: Vec<Layout>,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub music: Vec<Tune>,
    /// Keep to the page while a panel stands beside it in the browser; only where the bar lies over the windows.
    pub follow_page: bool,
    pub magnify: bool,
    pub labels: bool,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// Headphones and controllers say hello on the island, with their battery.
    pub gear: bool,
    /// With nothing else to tell, the pill shows what comes later today.
    pub later: bool,
    /// Or that rain is on its way.
    pub rain: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    /// Addresses as `secret::seal` writes them: whoever has one can read the calendar.
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// After how many days a copied thing is forgotten, unless it is pinned. 0: never.
    pub clipboard_days: u32,
    /// The client id of the user's own app at Spotify. The sign-in itself is in a file of its own, sealed.
    pub spotify: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

const MIC_KEY: &str = "Ctrl+Alt+M";
impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::En,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            fit_windows: true,
            mic_key: MIC_KEY.into(),
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            full_mode: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            groups: vec![Group { islands: vec![Disk, Memory, Cpu, Gpu, Weather, Status, Pill, Apps, Ai, Updates], ..Default::default() }, Group::music()],
            layout: String::new(),
            hide: Hide::Never,
            layouts: vec![],
            reserve_space: true,
            music: vec![Tune::Cover, Tune::Title, Tune::Artist, Tune::Wave],
            follow_page: true,
            magnify: true,
            labels: true,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
        }
    }
}
impl Group {
    /// The music on its own, in the middle of the top and over the windows.
    fn music() -> Self {
        Self { edge: Edge::Top, hide: Some(Hide::Never), float: true, islands: vec![Island::Music], ..Default::default() }
    }
    pub fn can_tuck(&self) -> bool {
        self.islands == [Island::Music]
    }
    fn read(v: &toml::Value) -> Self {
        let mut g = Group { islands: v.get("islands").and_then(|i| i.as_array()).map_or(vec![], |i| each(i)), ..salvage(v) };
        // Before islands could lie over the windows, the music left when one was in its place, or kept a strip free.
        if v.get("float").is_none() && g.can_tuck() {
            g.float = true;
            g.hide = g.hide.filter(|h| *h == Hide::Always).or(Some(Hide::Never));
        }
        g
    }
}
impl Bar {
    /// Which group is the bar itself.
    pub fn main(&self) -> usize {
        self.home(Island::Apps).unwrap_or(0)
    }
    pub fn home(&self, i: Island) -> Option<usize> {
        self.groups.iter().position(|g| g.islands.contains(&i))
    }
    pub fn has(&self, i: Island) -> bool {
        self.home(i).is_some()
    }
    /// The edge an island is at; for one that is nowhere, that of the bar.
    pub fn edge(&self, i: Island) -> Edge {
        self.groups.get(self.home(i).unwrap_or(self.main())).map_or(Edge::Bottom, |g| g.edge)
    }
    pub fn hides(&self, g: &Group) -> Hide {
        g.hide.unwrap_or(self.hide)
    }
    /// What at that edge never hides, so that windows should end at it. `on` says what counts.
    fn staying(&self, e: Edge, on: impl Fn(&Group) -> bool) -> impl Iterator<Item = &Group> {
        self.groups.iter().filter(move |g| on(g) && g.edge == e && self.hides(g) == Hide::Never && !g.float && !g.tucked)
    }
    pub fn stays(&self, e: Edge, on: impl Fn(&Group) -> bool) -> bool {
        self.staying(e, on).next().is_some()
    }
    /// Show or leave out a part of the closed music. Something has to be left to click at.
    pub fn show_tune(&mut self, t: Tune, on: bool) {
        self.music.retain(|x| *x != t);
        if on {
            self.music.push(t);
        }
        self.mend_tunes();
    }
    fn mend_tunes(&mut self) {
        // They have their places, whatever order they are named in.
        self.music = Tune::ALL.iter().copied().filter(|t| self.music.contains(t)).collect();
        if self.music.iter().all(|t| *t == Tune::Wave) {
            self.music.insert(0, Tune::Cover);
        }
    }
    /// Is only the mark left of that island?
    pub fn tucked(&self, i: Island) -> bool {
        self.home(i).is_some_and(|k| self.groups[k].tucked)
    }
    /// Is the music at the top, outside the bar? It is always there then, or its mark is.
    pub fn at_top(&self) -> bool {
        self.home(Island::Music).is_some_and(|k| self.groups[k].edge == Edge::Top && !self.groups[k].islands.contains(&Island::Apps))
    }
    /// Is it on its own and whole, too? What goes on is shown there then, and not in the pill.
    pub fn on_top(&self) -> bool {
        self.at_top() && self.home(Island::Music).is_some_and(|k| self.groups[k].can_tuck() && !self.groups[k].tucked)
    }
    /// Leave only the mark of an island, or bring it back.
    pub fn tuck(&mut self, i: Island, on: bool) {
        if let Some(k) = self.home(i) {
            self.groups[k].tucked = on && self.groups[k].can_tuck();
        }
    }
    /// Take the bar itself to that edge.
    pub fn set_edge(&mut self, e: Edge) {
        let k = self.main();
        if let Some(g) = self.groups.get_mut(k) {
            g.edge = e;
        }
    }
    /// Take a whole group to another place.
    pub fn shift(&mut self, group: usize, edge: Edge, align: Align, offset: f32) {
        if let Some(g) = self.groups.get_mut(group) {
            (g.edge, g.align, g.offset) = (edge, align, offset);
        }
    }
    /// Take the bar itself to the middle of its edge or to a corner.
    pub fn set_align(&mut self, a: Align) {
        let k = self.main();
        if let Some(g) = self.groups.get_mut(k) {
            (g.align, g.offset) = (a, 0.0);
        }
    }
    /// Switch an island on or off. The music comes back where it is at first, anything else at the end of the bar.
    pub fn switch(&mut self, i: Island, on: bool) {
        self.take(i);
        let k = self.main();
        if !on {
        } else if i == Island::Music {
            self.groups.push(Group::music());
        } else if let Some(g) = self.groups.get_mut(k) {
            g.islands.push(i);
        }
        self.tidy();
    }
    /// Put an island into group `to`, before the one at `at` once it is out of there itself.
    pub fn join(&mut self, i: Island, to: usize, at: usize) {
        if to < self.groups.len() {
            self.take(i);
            let v = &mut self.groups[to].islands;
            v.insert(at.min(v.len()), i);
            self.tidy();
        }
    }
    /// Give an island a place of its own.
    pub fn part(&mut self, i: Island, edge: Edge, align: Align, offset: f32) {
        // Alone already, it keeps how it behaves.
        let was = self.home(i).map(|k| self.groups[k].clone()).filter(|g| g.islands.len() == 1);
        // From a row it only takes along the screen and the size.
        let (monitor, size) = self.home(i).map_or((None, None), |k| (self.groups[k].monitor.clone(), self.groups[k].size));
        let was = was.unwrap_or_else(|| Group { monitor, size, ..if i == Island::Music { Group::music() } else { Group::default() } });
        self.take(i);
        self.groups.push(Group { edge, align, offset, islands: vec![i], ..was });
        self.tidy();
    }
    fn take(&mut self, i: Island) {
        for g in &mut self.groups {
            g.islands.retain(|x| *x != i);
        }
    }
    fn tidy(&mut self) {
        self.groups.retain(|g| !g.islands.is_empty());
    }
    /// What all layouts are called, in an order that stays when another one is used.
    pub fn layout_names(&self) -> Vec<&str> {
        let mut v: Vec<_> = self.layouts.iter().map(|l| l.name.as_str()).chain([self.layout.as_str()]).collect();
        v.sort_by_key(|n| n.to_lowercase());
        v
    }
    /// The name as it can be used: short, and with a number if another layout has it.
    fn free_name(&self, name: &str) -> String {
        let name: String = name.trim().chars().take(40).collect();
        let taken = |n: &str| self.layout_names().iter().any(|x| x.to_lowercase() == n.to_lowercase());
        if !taken(&name) {
            return name;
        }
        (2..).map(|n| format!("{name} {n}").trim().to_string()).find(|n| !taken(n)).unwrap()
    }
    /// Keep the layout as it is and go on with a copy of it.
    pub fn new_layout(&mut self, name: &str) {
        let name = self.free_name(name);
        let was = Layout { name: std::mem::replace(&mut self.layout, name), hide: self.hide, groups: self.groups.clone() };
        self.layouts.push(was);
    }
    pub fn rename_layout(&mut self, name: &str) {
        let was = std::mem::take(&mut self.layout);
        // Its own name is no reason for a number. Without layouts beside it, it needs none.
        let others: Vec<_> = self.layouts.iter().map(|l| l.name.to_lowercase()).collect();
        self.layout = if name.trim().to_lowercase() == was.to_lowercase() || !others.contains(&name.trim().to_lowercase()) { name.trim().chars().take(40).collect() } else { self.free_name(name) };
    }
    /// Change places with that layout.
    pub fn use_layout(&mut self, name: &str) {
        if let Some(l) = self.layouts.iter_mut().find(|l| l.name == name) {
            std::mem::swap(&mut l.name, &mut self.layout);
            std::mem::swap(&mut l.hide, &mut self.hide);
            std::mem::swap(&mut l.groups, &mut self.groups);
        }
    }
    /// The one in use cannot go.
    pub fn drop_layout(&mut self, name: &str) {
        self.layouts.retain(|l| l.name != name);
    }
    /// Every island once, and those that must be there.
    fn mend(&mut self) {
        let mut seen = std::collections::HashSet::new();
        for g in &mut self.groups {
            g.islands.retain(|i| seen.insert(*i));
            g.offset = if g.offset.is_finite() { g.offset.clamp(-10_000.0, 10_000.0).round() } else { 0.0 };
        }
        self.tidy();
        for g in &mut self.groups {
            g.monitor = g.monitor.take().filter(|m| !m.trim().is_empty());
            g.tucked &= g.can_tuck();
        }
        // What is missing goes to the others of its kind.
        let with = [Island::Apps, Island::Pill, Island::Status].into_iter().find_map(|i| self.home(i));
        let k = with.unwrap_or_else(|| {
            self.groups.insert(0, Group::default());
            0
        });
        for (must, at) in [(Island::Pill, self.groups[k].islands.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.has(must) {
                let v = &mut self.groups[k].islands;
                v.insert(at.min(v.len()), must);
            }
        }
    }
    fn repair(&mut self) {
        self.mend();
        self.mend_tunes();
        self.layout = self.layout.trim().chars().take(40).collect();
        for mut l in std::mem::take(&mut self.layouts) {
            l.name = self.free_name(&l.name);
            std::mem::swap(&mut l.groups, &mut self.groups);
            self.mend();
            std::mem::swap(&mut l.groups, &mut self.groups);
            self.layouts.push(l);
        }
    }
    /// Before there were groups: one row at one edge, and the music in the pill.
    fn from_row(t: &toml::Table) -> Option<Vec<Group>> {
        if !t.contains_key("order") && !t.contains_key("edge") {
            return None;
        }
        let mut all = Bar::default().groups;
        if let Some(v) = t.get("order").and_then(|v| v.as_array()) {
            all[0].islands = each(v);
        }
        if t.get("edge").and_then(|v| v.as_str()) == Some("top") {
            // Two things in the middle of one edge would be in each other's way.
            all.pop();
            all[0].edge = Edge::Top;
            let v = &mut all[0].islands;
            v.retain(|i| *i != Island::Music);
            let at = v.iter().position(|i| *i == Island::Pill).map_or(v.len(), |k| k + 1);
            v.insert(at, Island::Music);
        }
        Some(all)
    }
}
/// The values of a list that mean something.
fn each<T: for<'a> Deserialize<'a>>(v: &[toml::Value]) -> Vec<T> {
    v.iter().filter_map(|x| x.clone().try_into().ok()).collect()
}
/// Everything of a section that parses.
fn salvage<T: for<'a> Deserialize<'a> + Default>(v: &toml::Value) -> T {
    if let Ok(x) = v.clone().try_into() {
        return x;
    }
    // Drop the keys that do not parse, keep the rest.
    let mut good = toml::Table::new();
    for (key, val) in v.as_table().into_iter().flatten() {
        let mut one = toml::Table::new();
        one.insert(key.clone(), val.clone());
        if toml::Value::Table(one).try_into::<T>().is_ok() {
            good.insert(key.clone(), val.clone());
        }
    }
    toml::Value::Table(good).try_into().unwrap_or_default()
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, gear: true, later: true, rain: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, clipboard_days: 7, spotify: String::new() }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default>(t: &toml::Table, k: &str) -> T {
            t.get(k).map_or_else(T::default, salvage)
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            watch: section(&t, "watch"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            companion: section(&t, "companion"),
            ai: section(&t, "ai"),
        };
        if let Some(bar) = t.get("bar").and_then(|b| b.as_table()) {
            if let Some(v) = bar.get("groups").and_then(|v| v.as_array()) {
                c.bar.groups = v.iter().map(Group::read).collect();
            } else if let Some(g) = Bar::from_row(bar) {
                c.bar.groups = g;
            }
            if let Some(v) = bar.get("music").and_then(|v| v.as_array()) {
                c.bar.music = each(v);
            }
            if let Some(v) = bar.get("layouts").and_then(|v| v.as_array()) {
                let groups = |l: &toml::Value| l.get("groups").and_then(|v| v.as_array()).map_or(vec![], |v| v.iter().map(Group::read).collect());
                // Without an island it was nothing anybody arranged.
                c.bar.layouts = v.iter().map(|l| Layout { groups: groups(l), ..salvage(l) }).filter(|l| l.groups.iter().any(|g| !g.islands.is_empty())).collect();
            }
            // Before every group had a screen of its own, all were on every one or on the main one.
            if bar.get("all_screens").and_then(|v| v.as_bool()) == Some(false) {
                for g in &mut c.bar.groups {
                    g.monitor.get_or_insert(MAIN.into());
                }
            }
        }
        c.repair();
        c
    }
    /// How large a group is, compared with everything else.
    pub fn zoom(&self, g: &Group) -> f32 {
        g.size.map_or(1.0, |s| s.factor() / self.general.size.factor())
    }
    /// The largest of what windows should end at on that edge; `None` if there is nothing.
    pub fn kept(&self, e: Edge, on: impl Fn(&Group) -> bool) -> Option<f32> {
        self.bar.staying(e, on).map(|g| self.zoom(g)).reduce(f32::max)
    }
    pub fn repair(&mut self) {
        self.bar.repair();
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        if !self.look.accent.is_empty() && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        if !crate::spotify::is_client(&self.feeds.spotify) {
            self.feeds.spotify.clear();
        }
        if !self.general.mic_key.is_empty() {
            self.general.mic_key = Shortcut::parse(&self.general.mic_key).map_or(MIC_KEY.into(), |k| k.to_string());
        }
        self.watch.repair();
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.feeds.clipboard_days = self.feeds.clipboard_days.min(3650);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        match t.parse::<toml::Table>() {
            // A slip made by hand would otherwise be lost for good with the next change.
            Err(_) => drop(std::fs::copy(path, path.with_extension("broken.toml"))),
            Ok(t) => {
                // The next change writes what an older version does not understand, so there is a way back.
                let old = |k| t.get("bar").and_then(|b| b.get(k)).is_some();
                let copy = path.with_extension("before.toml");
                if ["edge", "order", "all_screens"].into_iter().any(old) && !copy.exists() {
                    let _ = std::fs::copy(path, copy);
                }
            }
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn older_files_get_the_careful_defaults() {
        // `updates` is from the time when the program updated itself.
        let c = Config::parse("[general]\nupdates = true\nwelcomed = true\n[feeds]\nclipboard = true\n");
        assert_eq!((c.general.welcomed, c.general.full_mode, c.feeds.clipboard, c.feeds.clipboard_days), (true, false, true, 7));
        assert_eq!(Config::parse("[feeds]\nclipboard_days = 4000000000\n").feeds.clipboard_days, 3650);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.groups.iter().flat_map(|g| &g.islands).filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn english_until_told_otherwise() {
        let lang = |s: &str| Config::parse(&format!("[general]\nlanguage = \"{s}\"\nname = \"Ana\"\n")).general;
        // `auto` and `pl` are from the time when there was Polish.
        for old in ["auto", "pl", "en"] {
            assert_eq!((lang(old).language, lang(old).name.as_str()), (Lang::En, "Ana"), "{old}");
        }
        assert_eq!((lang("pt").language, Config::default().general.language), (Lang::Pt, Lang::En));
    }
    #[test]
    fn one_row_becomes_groups() {
        use Island::*;
        let old = |s: &str| Config::parse(&format!("[bar]\nhide = \"always\"\n{s}\n")).bar;
        let b = old("order = [\"cpu\", \"what\", \"pill\", \"apps\", \"status\"]");
        assert_eq!((b.groups[0].edge, &b.groups[0].islands, b.hide), (Edge::Bottom, &vec![Cpu, Pill, Apps, Status], Hide::Always));
        assert_eq!((b.groups.len(), b.edge(Music), b.groups[1].align, b.hides(&b.groups[1])), (2, Edge::Top, Align::Center, Hide::Never));
        let b = old("edge = \"top\"\norder = [\"status\", \"pill\", \"apps\"]");
        assert_eq!((b.groups.len(), b.groups[0].edge, &b.groups[0].islands), (1, Edge::Top, &vec![Status, Pill, Music, Apps]));
        assert_eq!(old("").groups, Bar::default().groups);
        // What is put somewhere stays in sight, as the bar does.
        let mut b = Bar::default();
        b.part(Cpu, Edge::Top, Align::Left, 0.0);
        assert!(b.groups.iter().all(|g| b.hides(g) == Hide::Never) && b.stays(Edge::Top, |_| true));
    }
    #[test]
    fn the_music_lies_over_the_windows() {
        let b = Bar::default();
        assert!(b.groups[1].float && b.hides(&b.groups[1]) == Hide::Never && !b.stays(Edge::Top, |_| true) && b.stays(Edge::Bottom, |_| true));
        assert!(!b.stays(Edge::Bottom, |g| g.can_tuck()), "on a screen with only the music");
        // Files from before that was possible.
        let old = |s: &str| Config::parse(&format!("[bar]\n[[bar.groups]]\nislands = [\"status\", \"pill\", \"apps\"]\n[[bar.groups]]\nedge = \"top\"\n{s}\n")).bar.groups[1].clone();
        for s in ["hide = \"covered\"\nislands = [\"music\"]", "hide = \"never\"\nislands = [\"music\"]", "islands = [\"music\"]"] {
            assert_eq!(old(s), Group::music(), "{s}");
        }
        assert_eq!(old("hide = \"always\"\nislands = [\"music\"]").hide, Some(Hide::Always));
        // What was chosen since, and what is not about the music alone, stays.
        let g = old("float = false\nhide = \"covered\"\nislands = [\"music\"]");
        assert_eq!((g.float, g.hide), (false, Some(Hide::Covered)));
        let g = old("hide = \"covered\"\nislands = [\"music\", \"cpu\"]");
        assert_eq!((g.float, g.hide), (false, Some(Hide::Covered)));
    }
    #[test]
    fn the_island_at_the_top_is_alone_there() {
        use Island::*;
        let changed = |f: fn(&mut Bar)| {
            let mut b = Bar::default();
            f(&mut b);
            b.on_top()
        };
        assert!(Bar::default().on_top());
        assert!(!changed(|b| b.tuck(Music, true)));
        assert!(!changed(|b| b.switch(Music, false)));
        assert!(!changed(|b| b.join(Cpu, 1, 0)));
        // With company it stays all the same, but not as a part of the bar.
        let stays = |f: fn(&mut Bar)| {
            let mut b = Bar::default();
            f(&mut b);
            b.at_top()
        };
        assert!(stays(|b| b.join(Cpu, 1, 0)) && stays(|b| b.tuck(Music, true)));
        assert!(!stays(|b| b.join(Music, 0, 0)) && !stays(|b| b.switch(Music, false)));
        assert!(!changed(|b| b.join(Music, 0, 0)));
        assert!(!changed(|b| b.part(Music, Edge::Bottom, Align::Left, 0.0)));
    }
    #[test]
    fn every_group_has_its_screens() {
        use Island::*;
        let of = |s: &str| Config::parse(s).bar.groups.into_iter().map(|g| g.monitor).collect::<Vec<_>>();
        let main = || Some(MAIN.to_string());
        assert_eq!(of("[bar]\nall_screens = true\n"), [None, None]);
        assert_eq!(of("[bar]\nall_screens = false\n"), [main(), main()]);
        assert_eq!(of("[bar]\nall_screens = false\nedge = \"top\"\n"), [main()]);
        let two = "[[bar.groups]]\nislands = [\"apps\"]\nmonitor = \"DELA0B1:UID1\"\n[[bar.groups]]\nislands = [\"cpu\"]\nmonitor = 7\n";
        assert_eq!(of(two), [Some("DELA0B1:UID1".into()), None]);
        assert_eq!(of(&format!("[bar]\nall_screens = false\n{two}")), [Some("DELA0B1:UID1".into()), main()]);
        // It is kept, and goes along when an island leaves its row.
        let mut c = Config::parse(two);
        c.bar.part(Pill, Edge::Top, Align::Left, 0.0);
        assert_eq!(c.bar.groups.last().unwrap().monitor.as_deref(), Some("DELA0B1:UID1"));
        c.bar.part(Cpu, Edge::Top, Align::Left, 0.0);
        assert_eq!(c.bar.groups.last().unwrap().monitor, None);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn layouts_change_places() {
        use Island::*;
        let mut b = Bar::default();
        b.new_layout(" Games ");
        assert_eq!((b.layout.as_str(), b.layouts[0].name.as_str(), b.layouts[0].groups == b.groups), ("Games", "", true));
        b.switch(Cpu, false);
        b.hide = Hide::Always;
        b.groups[1].monitor = Some(MAIN.into());
        let games = b.clone();
        b.use_layout("");
        assert_eq!((b.groups.clone(), b.hide, b.layout.as_str()), (Bar::default().groups, Hide::Never, ""));
        assert_eq!(b.layout_names(), ["", "Games"]);
        b.use_layout("what");
        b.use_layout("Games");
        assert_eq!(b, games, "there and back changes nothing");
        // Names are what they are known by.
        b.new_layout("games");
        assert_eq!(b.layout, "games 2");
        b.rename_layout("Games");
        assert_eq!(b.layout, "Games 2");
        b.rename_layout("GAMES 2");
        assert_eq!(b.layout, "GAMES 2");
        b.drop_layout("GAMES 2");
        b.drop_layout("");
        assert_eq!(b.layout_names(), ["Games", "GAMES 2"]);
        let c = Config { bar: b, ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn a_bad_layout_costs_little() {
        use Island::*;
        let l = "[[bar.layouts]]\nname = \"A\"\nhide = \"what\"\n[[bar.layouts.groups]]\nislands = [\"cpu\", \"cpu\", \"clock\"]\n[[bar.layouts.groups]]\nedge = \"top\"\nislands = [\"music\"]\n";
        let b = Config::parse(&format!("[bar]\nlayout = \"a\"\n{l}{l}[[bar.layouts]]\nname = \"empty\"\n")).bar;
        assert_eq!(b.layout_names(), ["a", "A 2", "A 3"]);
        assert_eq!((b.layouts[0].hide, b.groups.clone()), (Hide::Never, Bar::default().groups));
        let g = &b.layouts[0].groups;
        assert_eq!((g.len(), &g[0].islands, &g[1].islands, g[2].float), (3, &vec![Status, Pill, Apps], &vec![Cpu], true));
        assert_eq!(Config::parse("[bar]\nlayouts = 3\n").bar, Bar::default());
    }
    #[test]
    fn groups_have_a_size() {
        use Island::*;
        let mut c =
            Config::parse("[general]\nsize = \"large\"\n[[bar.groups]]\nislands = [\"apps\"]\nsize = \"huge\"\n[[bar.groups]]\nedge = \"top\"\nsize = \"larger\"\nislands = [\"cpu\", \"disk\"]\n");
        assert_eq!((c.bar.groups[0].size, c.zoom(&c.bar.groups[0])), (None, 1.0));
        assert!((c.zoom(&c.bar.groups[1]) * Size::Large.factor() - Size::Larger.factor()).abs() < 1e-5);
        // The largest one decides where windows end.
        c.bar.groups.push(Group { edge: Edge::Top, size: Some(Size::Small), islands: vec![Ai], ..Default::default() });
        assert_eq!(c.kept(Edge::Top, |_| true), Some(c.zoom(&c.bar.groups[1])));
        assert_eq!((c.kept(Edge::Bottom, |_| true), c.kept(Edge::Bottom, |_| false)), (Some(1.0), None));
        c.bar.part(Cpu, Edge::Bottom, Align::Left, 0.0);
        assert_eq!(c.bar.groups.last().unwrap().size, Some(Size::Larger), "it stays as it was seen");
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn the_closed_music_always_shows_something() {
        use Tune::*;
        let of = |s: &str| Config::parse(&format!("[bar]\nmusic = {s}\n")).bar.music;
        assert_eq!(of("[\"wave\", \"title\", \"title\"]"), [Title, Wave]);
        assert_eq!((of("[]"), of("[\"wave\"]")), (vec![Cover], vec![Cover, Wave]));
        assert_eq!(of("[\"lyrics\", \"title\"]"), [Title]);
        let mut b = Bar::default();
        for t in [Cover, Title, Artist, Wave] {
            b.show_tune(t, false);
        }
        assert_eq!(b.music, [Cover]);
        b.show_tune(Buttons, true);
        b.show_tune(Cover, false);
        assert_eq!(b.music, [Buttons]);
    }
    #[test]
    fn older_settings_are_kept_once() {
        let dir = std::env::temp_dir().join(format!("smooth-before-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let (p, copy) = (dir.join("config.toml"), dir.join("config.before.toml"));
        std::fs::write(&p, toml::to_string_pretty(&Config::default()).unwrap()).unwrap();
        Config::load(&p);
        assert!(!copy.exists(), "nothing old in it");
        let first = "[bar]\nall_screens = false\n";
        std::fs::write(&p, first).unwrap();
        Config::load(&p).save(&p).unwrap();
        assert!(!std::fs::read_to_string(&p).unwrap().contains("all_screens"));
        std::fs::write(&p, "[bar]\nall_screens = true\n").unwrap();
        Config::load(&p);
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), first);
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn only_the_music_alone_leaves_a_mark() {
        use Island::*;
        let mut c = Config::default();
        c.bar.tuck(Music, true);
        c.bar.tuck(Apps, true);
        assert!(c.bar.tucked(Music) && !c.bar.tucked(Apps));
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(c.bar.tucked(Music), "it is still a mark after a restart");
        // Nothing is kept free for a mark, whatever the island itself would get.
        c.bar.groups[1].float = false;
        assert!(!c.bar.stays(Edge::Top, |_| true));
        c.bar.tuck(Music, false);
        assert!(c.bar.stays(Edge::Top, |_| true));
        c.bar.tuck(Music, true);
        c.bar.join(Cpu, 1, 0);
        c.repair();
        assert!(!c.bar.tucked(Music), "with company it is whole again");
    }
    #[test]
    fn a_bad_group_costs_little() {
        use Island::*;
        let text = "[[bar.groups]]\nedge = \"left\"\nalign = \"right\"\nislands = [\"apps\", \"clock\", \"apps\"]\n[[bar.groups]]\nislands = []\n[[bar.groups]]\noffset = nan\nedge = \"top\"\nislands = [\"pill\", \"apps\"]\n";
        let b = Config::parse(text).bar;
        assert_eq!(b.groups.len(), 2);
        assert_eq!((b.groups[0].align, &b.groups[0].islands), (Align::Right, &vec![Status, Apps]));
        assert_eq!((b.groups[1].edge, b.groups[1].offset, &b.groups[1].islands), (Edge::Top, 0.0, &vec![Pill]));
        assert_eq!(Config::parse("[bar]\ngroups = 7\n").bar, Bar::default());
        let b = Config::parse("[[bar.groups]]\nislands = [\"music\"]\n").bar;
        assert_eq!((b.main(), b.groups.len(), &b.groups[0].islands), (0, 2, &vec![Status, Pill, Apps]));
    }
    #[test]
    fn islands_move_between_groups() {
        use Island::*;
        let mut b = Bar::default();
        b.join(Music, 0, 5);
        assert_eq!((b.groups.len(), b.groups[0].islands[5]), (1, Music));
        b.part(Music, Edge::Top, Align::Left, 40.0);
        b.groups[1].hide = Some(Hide::Never);
        b.part(Music, Edge::Bottom, Align::Right, 0.0);
        assert_eq!((b.groups.len(), b.groups[1].align, b.groups[1].hide), (2, Align::Right, Some(Hide::Never)), "it keeps how it hides");
        b.join(Cpu, 1, 0);
        assert_eq!(b.groups[1].islands, [Cpu, Music]);
        b.switch(Music, false);
        b.switch(Cpu, false);
        assert!(!b.has(Music) && b.groups.len() == 1);
        b.switch(Music, true);
        b.switch(Cpu, true);
        assert_eq!((b.edge(Music), b.groups[b.main()].islands.last()), (Edge::Top, Some(&Cpu)));
        b.set_edge(Edge::Top);
        assert_eq!(b.edge(Apps), Edge::Top);
    }
    #[test]
    fn the_bar_goes_to_a_corner() {
        let mut c = Config::default();
        c.bar.groups[0].offset = 40.0;
        c.bar.set_align(Align::Right);
        let c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.bar.groups[0].align, c.bar.groups[0].offset), (Align::Right, 0.0));
        assert_eq!(c.bar.groups[1..], Bar::default().groups[1..], "the music stays where it is");
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn only_a_client_id_stays() {
        let id = "0123456789abcdef0123456789abcdef";
        let at = |s: &str| Config::parse(&format!("[feeds]\nspotify = \"{s}\"\n")).feeds.spotify;
        assert_eq!((at(id).as_str(), at("a password").as_str()), (id, ""));
    }
    #[test]
    fn the_key_for_the_microphone() {
        let key = |s: &str| Config::parse(s).general.mic_key;
        assert_eq!((key(""), key("[general]\nmic_key = \"\"\n")), ("Ctrl+Alt+M".into(), String::new()));
        assert_eq!(key("[general]\nmic_key = \"shift+ctrl+f9\"\n"), "Ctrl+Shift+F9");
        // Ctrl+C would be gone from every program.
        assert_eq!(key("[general]\nmic_key = \"Ctrl+C\"\n"), "Ctrl+Alt+M");
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
    }
}
