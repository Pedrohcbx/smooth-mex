//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::Island;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;
use std::rc::Rc;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
    /// For what can be on or off; a tick stands for on.
    on: Option<Role>,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';

/// What the menu for clearing the list asks.
pub fn clear() -> &'static str {
    tr("Forget everything you copied, also what you keep?")
}

/// The first layout has no name until it is given one.
pub fn layout_name(name: &str) -> &str {
    if name.is_empty() {
        tr("Standard")
    } else {
        name
    }
}
pub fn delete_layout(name: &str) -> String {
    tr("Delete the layout {}?").replace("{}", layout_name(name))
}

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false, on: None });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true, on: None });
    let tick = |on, label: &str, act| Some(Item { glyph: g::CHECK, label: label.into(), act, bad: false, on: Some(on) });
    match m {
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let open = t.is_some_and(|t| !t.windows.is_empty());
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if t.is_some_and(|t| t.windows.len() > 1) {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                let many = t.is_some_and(|t| t.windows.len() > 1);
                v.push(i(g::CLOSE, if many { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false, on: None };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Island(which) => {
            let (which, bar) = (*which, &st.cfg.bar);
            let mut v = vec![];
            if which == smooth_core::config::Island::Music {
                if st.track.as_ref().is_some_and(|t| t.players.len() > 1) {
                    v.extend(items(st, &Menu::Player));
                    v.push(None);
                }
                v.push(tick(Role::Toggle(st.cfg.look.album_colour), tr("Colour from the album cover"), Act::Set(Rc::new(|c| c.look.album_colour ^= true))));
            }
            if bar.home(which).is_some_and(|k| bar.groups[k].can_tuck()) {
                let on = bar.tucked(which);
                v.push(i(if on { g::DOWN } else { g::HIDE }, if on { tr("Show the island") } else { tr("Leave only a mark") }, Act::Set(Rc::new(move |c| c.bar.tuck(which, !on)))));
            }
            if !v.is_empty() {
                v.push(None);
            }
            if which == Island::Music && st.sound.devices.len() > 1 {
                // Where the music comes out, one click from the music.
                v.extend(items(st, &Menu::Output));
                v.push(None);
            }
            v.extend(items(st, &Menu::Bar));
            v
        }
        Menu::Output => {
            let kind = |on, headphones| {
                if on {
                    g::CHECK
                } else if headphones {
                    g::HEADPHONES
                } else {
                    g::SPEAKER
                }
            };
            let mut v: Vec<_> = st.sound.devices.iter().map(|d| i(kind(d.id == st.sound.device, d.headphones), &d.name, Act::Output(d.id.clone()))).collect();
            v.push(i(g::SETTINGS, tr("Sound settings of Windows"), Act::Url("ms-settings:sound".into())));
            v
        }
        Menu::Layouts => {
            let bar = &st.cfg.bar;
            let mut v: Vec<_> = bar
                .layout_names()
                .into_iter()
                .map(|n| {
                    let to = n.to_string();
                    tick(Role::Radio(n == bar.layout), layout_name(n), Act::Set(Rc::new(move |c| c.bar.use_layout(&to))))
                })
                .collect();
            v.extend([None, i(g::SETTINGS, tr("Change them"), Act::Open(What::Settings(Page::Bar)))]);
            v
        }
        Menu::LayoutDelete(name) => {
            let first = Item { glyph: QUESTION, label: delete_layout(name), act: Act::None, bad: false, on: None };
            let name = name.clone();
            vec![Some(first), None, bad(g::DELETE, tr("Delete"), Act::Set(Rc::new(move |c| c.bar.drop_layout(&name)))), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::Player => {
            use smooth_platform::media::Cmd;
            let Some(t) = &st.track else { return vec![] };
            let picked = t.picked.as_ref().filter(|p| t.players.contains(p));
            let mut v = vec![tick(Role::Radio(picked.is_none()), tr("Whichever plays"), Act::Media(Cmd::Pick(None)))];
            v.extend(t.players.iter().map(|p| tick(Role::Radio(picked == Some(p)), &st.app_name(p), Act::Media(Cmd::Pick(Some(p.clone()))))));
            v
        }
        Menu::Bar => {
            let mut v = vec![
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                i(g::EDIT, tr("Arrange the bar"), Act::Arrange(Arrange::Start)),
                None,
                i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ];
            if !st.cfg.bar.layouts.is_empty() {
                v.insert(2, i(g::SCREEN, tr("Layouts"), Act::Open(What::Menu(Menu::Layouts))));
            }
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid) => vec![bad(g::STOP, tr("End task"), Act::EndProcess(*pid))],
        Menu::StashClear => {
            let first = Item { glyph: QUESTION, label: clear().into(), act: Act::None, bad: false, on: None };
            vec![Some(first), None, bad(g::DELETE, tr("Clear everything"), Act::StashClear), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::Shelved(id) => {
            let Some(f) = st.shelf.get(*id) else { return vec![] };
            let mut v = vec![];
            if !f.gone {
                v.push(i(g::COPY, tr("Copy"), Act::ShelfCopy(Some(*id))));
                v.push(i(g::WINDOW, tr("Open"), Act::Url(f.path.clone())));
                v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())));
            }
            v.push(i(g::LINK, tr("Copy the path"), Act::Copy(f.path.clone())));
            v.push(None);
            // The file itself stays, so this is not the red one.
            v.push(i(g::CLOSE, tr("Take off the shelf"), Act::ShelfRemove(*id)));
            v
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, m: &Menu) -> (f32, f32) {
    let v = items(st, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    (w.ceil() + 68.0, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        let s = ui.spot(r, &i.label, 11.0, i.act);
        if let Some(on) = i.on {
            s.role = on;
        }
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        let place = q.cut_left(16.0);
        if !matches!(i.on, Some(Role::Radio(false) | Role::Toggle(false))) {
            ui.p.icon(i.glyph, place, 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
