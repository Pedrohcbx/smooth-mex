//! One screen: its two windows, the islands and whatever is open above them.
use crate::clips::Flight;
use crate::layout;
use crate::state::*;
use crate::surface::{px, Cx, Place, Surface};
use crate::ui::{Ctx, Spot};
use crate::views;
use crate::win;
use smooth_compose::painter::Shared;
use smooth_compose::parts::{Frame, Lens};
use smooth_compose::play::{Away, Carrier, Held, Touch};
use smooth_compose::{Backdrop, Bitmap, Gfx, GlassStyle, Layer, Thumbs};
use smooth_core::config::{Align, Edge, Island};
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::taskbar::Strip;
use smooth_platform::util::Monitor;
use smooth_platform::wins::Landing;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;

/// Something open on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    /// What it belongs to: an island, a button, the point of a click.
    pub from: Rect,
}

/// A window taken from the bar by its picture, on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub win: isize,
    /// The pointer, on the desktop, and where on the picture it holds it, in units of the interface.
    pub at: (i32, i32),
    pub grip: (f32, f32),
    /// The part of the desktop where letting go puts it back.
    pub home: Rect,
    /// Where it goes when it is let go now, if anywhere.
    pub to: Option<Landing>,
}

/// Which island a panel grows out of, if it does.
pub fn grows_from(w: &What) -> Option<Island> {
    match w {
        What::Home | What::Start | What::Code | What::Clips | What::Shot => Some(Island::Pill),
        What::Quick(_) => Some(Island::Status),
        What::Music => Some(Island::Music),
        What::Shelf(i) => Some(*i),
        _ => None,
    }
}
pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Welcome(_) | What::Switcher)
}

/// The island whose group a panel belongs to.
pub fn belongs_to(w: &What) -> Island {
    match w {
        What::Widget(i) => *i,
        What::Weather | What::Quick(_) => Island::Status,
        What::Windows(_) => Island::Apps,
        What::Music => Island::Music,
        What::Shelf(i) => *i,
        _ => Island::Pill,
    }
}

/// How large something is, compared with the rest: what opens is as large as its island.
fn zoom_of(st: &State, w: &What) -> f32 {
    match w {
        What::Island(i) => st.zoom(*i),
        What::Widget(_) | What::Weather | What::Windows(_) => st.zoom(belongs_to(w)),
        _ => grows_from(w).map_or(1.0, |i| st.zoom(i)),
    }
}
fn size_of(st: &State, sh: &Shared, ctx: Ctx, w: &What) -> (f32, f32) {
    let z = zoom_of(st, w);
    let s = views::size(st, sh, ctx.at(z), w);
    (s.0 * z, s.1 * z)
}

/// How much of a group of islands a screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Here,
    /// Only the pill, because it has something to say.
    Pill,
    Gone,
}

/// What decides about that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The group is not wanted right now.
    pub away: bool,
    /// The pointer called it back.
    pub revealed: bool,
    /// Something belonging to it is open.
    pub used: bool,
    pub news: bool,
}
impl Side {
    pub fn of(s: Scene) -> Side {
        match s {
            _ if !s.away || s.revealed || s.used => Side::Here,
            _ if s.news => Side::Pill,
            _ => Side::Gone,
        }
    }
    pub fn shows(self, i: Island) -> bool {
        self == Side::Here || self == Side::Pill && i == Island::Pill
    }
}

/// What a screen shows of the bar, group by group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sides {
    /// Those with anything in them, by their number in the settings.
    pub groups: Vec<(usize, Vec<Island>, Side)>,
    /// There is something else to show, such as a panel in the middle of the screen.
    pub more: bool,
    /// The settings are open here, and nothing is full screen in front of them.
    pub window: bool,
}
impl Sides {
    pub fn all(st: &State, monitor: isize) -> Sides {
        Sides { groups: st.cfg.bar.groups.iter().enumerate().filter(|(_, g)| st.on(g, monitor)).map(|(k, g)| (k, g.islands.clone(), Side::Here)).collect(), more: false, window: false }
    }
    pub fn of(&self, group: usize) -> Side {
        self.groups.iter().find(|g| g.0 == group).map_or(Side::Gone, |g| g.2)
    }
    pub fn shows(&self, i: Island) -> bool {
        self.groups.iter().any(|g| g.1.contains(&i) && g.2.shows(i))
    }
    /// Nothing at all, and the window is gone too.
    pub fn gone(&self) -> bool {
        !self.more && !self.window && self.groups.iter().all(|g| g.2 == Side::Gone)
    }
}

/// An island on the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carried {
    pub island: Island,
    pub x: f32,
    /// `None` while it only moves along its group.
    pub y: Option<f32>,
    pub monitor: isize,
    /// The place it would take now.
    pub place: Option<Rect>,
}

/// A whole group on the pointer, while the bar is arranged.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub group: usize,
    /// How far it has come from its place.
    pub by: (f32, f32),
    pub monitor: isize,
    /// The place it would take now.
    pub place: Option<Rect>,
    /// The lines that help, and whether it is drawn to them.
    pub lines: Vec<(f32, bool)>,
}

/// The shapes for the window on the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitting {
    pub monitor: isize,
    /// Around this place along the top.
    pub x: f32,
    pub over: Option<views::fit::Spot>,
    /// Where on the desktop the window goes when it is let go now.
    pub to: Option<Rect>,
}

#[derive(Default, Clone)]
pub struct Shown {
    pub panel: Option<Panel>,
    pub menu: Option<Panel>,
    pub tip: Option<Panel>,
    /// The settings are a window of their own: they stay until they are closed.
    pub settings: Option<Panel>,
    /// The corner they were dragged to; `None` in the middle.
    pub at: Option<(f32, f32)>,
    /// The colour preview outlives hover and the bar itself.
    pub picker: Option<Panel>,
    pub held: Option<Carried>,
    pub moved: Option<Moved>,
    pub fit: Option<Fitting>,
    pub cargo: Option<Cargo>,
}

/// The layers of a screen, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Menu,
    Sheet,
    Pop,
    Bar(Island),
    /// The settings, under all the others.
    Window,
}

pub struct Overlay {
    pub m: Monitor,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    pub input: isize,
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    /// The islands, and what opens above them.
    bars: ContainerVisual,
    /// Under the islands: the settings.
    desk: ContainerVisual,
    panels: ContainerVisual,
    /// Under the islands while they are arranged: outlines of the groups, and lines.
    plan: ContainerVisual,
    rims: Vec<(usize, Frame)>,
    lines: Vec<Frame>,
    touch: Touch,
    style: GlassStyle,
    wall: Option<Layer>,
    lens: Lens,
    thumbs: Thumbs,
    thumbs_at: Option<Instant>,
    /// Kept free at the bottom and at the top. An app bar is a window, and there are just enough of them.
    strips: [Option<Strip>; 2],
    pub bar: Vec<(Island, Surface)>,
    /// What takes each of them over the edge and back.
    carriers: Vec<(Island, Carrier)>,
    pop: Option<Surface>,
    /// The edge it belongs to.
    pop_edge: Edge,
    sheet: Option<Surface>,
    window: Option<Surface>,
    menu: Option<Surface>,
    tip: Option<Surface>,
    /// The picture under the pointer, and the outline and the shade of the place the window goes to.
    cargo: Option<Surface>,
    target: Option<[Frame; 2]>,
    leaving: Vec<(Surface, Option<Carrier>)>,
    /// Drag previews fading out after a drop, and when to remove them.
    fading_drags: Vec<(ContainerVisual, Instant)>,
    /// Only one screenshot can own the pill. Fading clipboard drags are independent.
    shot_flight: Option<ContainerVisual>,
    /// Where an island would go if it was let go.
    place: Option<Rect>,
    /// What is being dragged out of the stash.
    held: Option<Held>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    pub sides: Sides,
    /// The pill is out without the others, so it takes the middle of the screen.
    alone: bool,
    /// What was out of sight goes to its new place unseen.
    unseen: bool,
    /// Something is full screen here, and the edge belongs to it.
    kept_off: bool,
    hide_at: Option<Instant>,
}

impl Overlay {
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor) -> Result<Overlay> {
        let (show, input) = win::pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, show, input).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }
    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, show: isize, input: isize) -> Result<Overlay> {
        let scale = m.scale * st.cfg.general.size.factor();
        let c = &gfx.compositor;
        // Not the topmost layer: live pictures of windows go above it.
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let (plan, desk, bars, panels) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?, c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let glow = st.pal.accent;
        let touch = Touch::new(gfx, (620.0 * scale, 150.0 * scale), glow.alpha(0.55))?;
        root.Children()?.InsertAtTop(&desk)?;
        root.Children()?.InsertAtTop(&touch.visual)?;
        root.Children()?.InsertAtTop(&plan)?;
        root.Children()?.InsertAtTop(&bars)?;
        root.Children()?.InsertAtTop(&panels)?;
        let o = Overlay {
            ctx: Ctx::new(0, m.id, m.w as f32 / scale, m.h as f32 / scale),
            m: m.clone(),
            scale,
            show,
            input,
            gfx: gfx.clone(),
            _target: target,
            bars,
            desk,
            panels,
            plan,
            rims: vec![],
            lines: vec![],
            touch,
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, Self::shadow(st))?,
            wall: None,
            lens: Lens::new(gfx)?,
            thumbs: Thumbs::new(show),
            thumbs_at: None,
            strips: [None, None],
            bar: vec![],
            carriers: vec![],
            pop: None,
            pop_edge: Edge::Bottom,
            sheet: None,
            window: None,
            menu: None,
            tip: None,
            cargo: None,
            target: None,
            leaving: vec![],
            fading_drags: vec![],
            shot_flight: None,
            place: None,
            held: None,
            region: vec![],
            sides: Sides::all(st, m.id),
            alone: false,
            unseen: false,
            kept_off: false,
            hide_at: None,
        };
        win::visible(show, true);
        win::visible(input, true);
        Ok(o)
    }
    fn shadow(st: &State) -> f32 {
        if st.pal.dark {
            1.0
        } else {
            0.55
        }
    }
    /// Pixels of the window as units of the interface.
    pub fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.scale, y as f32 / self.scale)
    }

    /// Glass made of a blurred picture of the wallpaper; `None` for live blur or a plain colour.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        let backdrop = match wall {
            _ if solid => Backdrop::Solid,
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                Backdrop::Wallpaper(brush)
            }
            None => Backdrop::Live,
        };
        self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, Self::shadow(st))?;
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.window, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            s.redo(&cx.at(s.zoom), &self.style)?;
        }
        self.target = None;
        Ok(())
    }

    /// Keep maximised windows off the bar, at the edges where that is wanted.
    /// `wanted` says how large the largest one there is.
    pub fn reserve(&mut self, wanted: impl Fn(Edge) -> Option<f32>) {
        for (strip, (edge, window)) in self.strips.iter_mut().zip([(Edge::Bottom, self.show), (Edge::Top, self.input)]) {
            if let Some(zoom) = wanted(edge) {
                let height = (layout::strip(zoom) * self.scale).round() as i32;
                strip.get_or_insert_with(|| Strip::new(window, win::STRIP)).set(&self.m, edge == Edge::Top, height);
            } else {
                *strip = None;
            }
        }
    }
    /// The part of its edge that a group answers to: `from, to`. The bar itself has all of it.
    pub fn reach(&self, st: &State, group: usize) -> Option<(f32, f32)> {
        if group == st.cfg.bar.main() {
            return Some((0.0, self.ctx.w));
        }
        self.span(st, group, None)
    }
    /// From the first island of a group to the last, leaving one out.
    pub fn span(&self, st: &State, group: usize, but: Option<Island>) -> Option<(f32, f32)> {
        let g = st.cfg.bar.groups.get(group)?;
        let all = self.bar.iter().filter(|b| Some(b.0) != but && g.islands.contains(&b.0)).map(|b| b.1.rect);
        all.map(|r| (r.x, r.right())).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
    }
    /// The part of the monitor a group needs, down to the edge: `left, top, right, bottom`.
    pub fn area(&self, st: &State, group: usize) -> Option<(i32, i32, i32, i32)> {
        let zoom = st.cfg.zoom(st.cfg.bar.groups.get(group)?);
        let (m, h) = (&self.m, ((layout::strip(zoom) + 4.0 - layout::MARGIN) * self.scale).round() as i32);
        let (l, r) = self.reach(st, group).map(|(a, b)| (m.x + (a * self.scale) as i32, m.x + (b * self.scale).ceil() as i32))?;
        Some(match st.cfg.bar.groups.get(group)?.edge {
            Edge::Bottom => (l, m.y + m.h - h, r, m.y + m.h),
            Edge::Top => (l, m.y, r, m.y + h),
        })
    }
    /// Keep the bar to this part of the monitor, in pixels; `None` for all of it. Says whether that is something new.
    pub fn keep_to(&mut self, part: Option<(i32, i32)>) -> bool {
        let at = |x: i32| (x - self.m.x) as f32 / self.scale;
        let room = part.map_or((0.0, self.ctx.w), |(a, b)| (at(a).max(0.0), at(b).min(self.ctx.w)));
        std::mem::replace(&mut self.ctx.room, room) != room
    }
    pub fn forget_strips(&mut self) {
        self.strips = [None, None];
    }
    /// The edge of the thing that a panel, a menu or a tooltip is about.
    fn edge_of(&self, st: &State, p: &Panel) -> Edge {
        let on = |s: &Surface| s.rect.contains(p.from.cx(), p.from.cy());
        match &p.what {
            What::Menu(_) | What::Tip(_) => match &self.pop {
                Some(s) if on(s) => self.pop_edge,
                _ => st.cfg.bar.edge(self.bar.iter().find(|b| on(&b.1)).map_or(Island::Apps, |b| b.0)),
            },
            What::Fit(_) => Edge::Top,
            w => st.cfg.bar.edge(belongs_to(w)),
        }
    }

    /// Bring everything on this screen in line with the state.
    pub fn refresh(&mut self, st: &State, motion: Motion, shown: &Shown, dirty: u32) -> Result<()> {
        let sh = self.gfx.shared.clone();
        let mine = |p: &Option<Panel>| p.clone().filter(|p| p.monitor == self.m.id);
        let fit = shown.fit.filter(|f| f.monitor == self.m.id);
        let shapes = fit.map(|f| Panel { what: What::Fit(f.over), monitor: f.monitor, from: rect(f.x, 0.0, 0.0, 0.0) });
        let (panel, menu, tip) = (mine(&shown.panel), mine(&shown.menu), shapes.or_else(|| mine(&shown.picker)).or_else(|| mine(&shown.tip)));
        let grown = panel.as_ref().and_then(|p| Some((grows_from(&p.what)?, size_of(st, &sh, self.ctx, &p.what))));
        let mut places = layout::islands(st, &sh, &mut self.ctx, grown);
        if self.alone {
            if let Some(p) = places.iter_mut().find(|p| p.0 == Island::Pill) {
                p.1.x = smooth_core::layout::stand(Align::Center, 0.0, p.1.w, self.ctx.room, self.ctx.w, layout::MARGIN);
            }
        }
        let held = shown.held.filter(|h| h.monitor == self.m.id);
        if let Some(h) = held {
            if let Some(p) = places.iter_mut().find(|p| p.0 == h.island) {
                p.1.x = h.x - p.1.w / 2.0;
                p.1.y = h.y.map_or(p.1.y, |y| y - p.1.h / 2.0);
            }
        }
        let moved = shown.moved.as_ref().filter(|m| m.monitor == self.m.id);
        let along = |i: Island| moved.is_some_and(|m| st.cfg.bar.groups.get(m.group).is_some_and(|g| g.islands.contains(&i)));
        if let Some(m) = moved {
            for p in places.iter_mut().filter(|p| along(p.0)) {
                p.1 = p.1.offset(m.by.0, m.by.1);
            }
        }
        self.place = held.and_then(|h| h.place).or(moved.and_then(|m| m.place));
        let to = fit.and_then(|f| f.to).map(|r| r.offset(-self.m.x as f32, -self.m.y as f32));
        self.place = self.place.or(to.map(|r| rect(r.x / self.scale, r.y / self.scale, r.w / self.scale, r.h / self.scale).inset(4.0, 4.0)));
        let anchor = |e: Edge| if e == Edge::Bottom { (0.5, 1.0) } else { (0.5, 0.0) };
        let edges = [&panel, &menu, &tip].map(|p| p.as_ref().map_or(Edge::Bottom, |p| self.edge_of(st, p)));
        if panel.is_some() {
            self.pop_edge = edges[0];
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let first = self.bar.is_empty();
        let unseen = std::mem::take(&mut self.unseen);

        let mut old = std::mem::take(&mut self.bar);
        for (i, r) in &places {
            let what = panel.as_ref().map(|p| &p.what).filter(|w| grows_from(w) == Some(*i)).cloned().unwrap_or(What::Island(*i));
            let edge = anchor(st.cfg.bar.edge(*i));
            let cx = cx.at(st.zoom(*i));
            // The shadow of an island would be a smudge around so thin a line.
            let mark = st.cfg.bar.tucked(*i) && matches!(what, What::Island(_));
            match old.iter().position(|b| b.0 == *i) {
                Some(k) => {
                    let (_, mut s) = old.remove(k);
                    let held = held.is_some_and(|h| h.island == *i) || along(*i);
                    // It may have gone to the other edge.
                    s.glass.set_anchor(edge.0, edge.1)?;
                    let opens = matches!(s.what, What::Island(_)) && !matches!(what, What::Island(_));
                    // Growing swings a little, going back does not.
                    let spring = match panel {
                        _ if held || unseen => None,
                        None if r.w <= s.rect.w && r.h <= s.rect.h => motion.retreat(),
                        _ => motion.panel(),
                    };
                    s.update(&cx, &what, *r, dirty, spring)?;
                    s.glass.shade(!mark)?;
                    if opens || held {
                        s.glass.lift(0.0, motion.feedback())?;
                        // Panels lie above the other islands.
                        if let Some((_, c)) = self.carriers.iter().find(|c| c.0 == *i) {
                            self.bars.Children()?.Remove(&c.visual)?;
                            self.bars.Children()?.InsertAtTop(&c.visual)?;
                        }
                    }
                    if *i == Island::Apps {
                        s.page.turn(&cx, panel.as_ref().is_some_and(|p| p.what == What::Start))?;
                    }
                    self.bar.push((*i, s));
                }
                None => {
                    let s = Surface::new(&cx, &self.style, size, &what, *r, edge)?;
                    s.glass.shade(!mark)?;
                    let c = Carrier::new(&self.gfx, &s.glass)?;
                    self.bars.Children()?.InsertAtTop(&c.visual)?;
                    if first || !self.sides.shows(*i) {
                        c.stow()?;
                        s.glass.show()?;
                    } else {
                        s.glass.pop_in(px(*r, self.scale).center_point(), motion.popover())?;
                    }
                    self.carriers.push((*i, c));
                    self.bar.push((*i, s));
                }
            }
        }
        for (i, s) in old {
            s.glass.pop_out(motion.popover())?;
            let c = self.carriers.iter().position(|c| c.0 == i).map(|k| self.carriers.remove(k).1);
            self.leaving.push((s, c));
        }

        if first {
            self.carry(st, motion, None, |i| self.sides.shows(i).then_some(true));
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };

        // What floats: at most one popover, one sheet, one menu, one tooltip.
        let floating = |p: &Option<Panel>, sheet: bool| p.clone().filter(|p| grows_from(&p.what).is_none() && in_the_middle(&p.what) == sheet);
        let apps = places.iter().find(|i| i.0 == Island::Apps && st.cfg.bar.magnify).map(|i| i.1);
        let rect_of = |p: &Panel, edge: Edge| {
            let s = size_of(st, &sh, cx.ctx, &p.what);
            let zoom = layout::largest(st, cx.ctx, edge);
            match &p.what {
                What::Settings(_) => layout::put(cx.ctx, shown.at, s),
                w if in_the_middle(w) || *w == What::Arrange => layout::middle(cx.ctx, s),
                What::Fit(_) => views::fit::place(cx.ctx, p.from.x),
                What::Menu(_) => layout::at(edge, cx.ctx, zoom, p.from.x, p.from.y, s),
                // Magnified apps reach above the bar.
                What::Tip(_) => layout::above(edge, cx.ctx, zoom, p.from, s, if apps.is_some_and(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
                _ => layout::above(edge, cx.ctx, zoom, p.from, s, 10.0),
            }
        };
        let desk = st.edit.as_ref().map(|e| e.panel()).or(shown.settings.clone());
        let settings = mine(&desk).filter(|_| self.sides.window);
        let slots = [
            (&mut self.window, settings, Edge::Bottom, (0.5, 0.5)),
            (&mut self.pop, floating(&panel, false), edges[0], anchor(edges[0])),
            (&mut self.sheet, floating(&panel, true), edges[0], (0.5, 0.5)),
            (&mut self.menu, menu, edges[1], (0.0, 0.0)),
            (&mut self.tip, tip, edges[2], anchor(edges[2])),
        ];
        for (slot, want, edge, anchor) in slots {
            let cx = cx.at(want.as_ref().map_or(1.0, |p| zoom_of(st, &p.what)));
            match (slot.as_mut(), want) {
                (Some(s), Some(p)) => {
                    let r = rect_of(&p, edge);
                    s.glass.set_anchor(anchor.0, anchor.1)?;
                    let jump = matches!(p.what, What::Settings(_) | What::Arrange) || matches!(p.what, What::Menu(_)) && s.what != p.what;
                    s.update(&cx, &p.what, r, dirty, if jump { None } else { motion.follow().filter(|_| s.what == p.what).or(motion.panel()) })?;
                }
                (None, Some(p)) => {
                    let r = rect_of(&p, edge);
                    let s = Surface::new(&cx, &self.style, size, &p.what, r, anchor)?;
                    let layer = if matches!(p.what, What::Settings(_) | What::Arrange) { &self.desk } else { &self.panels };
                    layer.Children()?.InsertAtTop(&s.glass.root)?;
                    let at = match &p.what {
                        What::Menu(_) => (p.from.x, p.from.y),
                        _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
                        _ => (p.from.cx(), if edge == Edge::Bottom { r.bottom() } else { r.y }),
                    };
                    let time = if p.what == What::Switcher { motion.popover().mul_f32(0.6) } else { motion.popover() };
                    s.glass.pop_in((at.0 * self.scale, at.1 * self.scale), time)?;
                    *slot = Some(s);
                }
                (Some(_), None) => {
                    let s = slot.take().unwrap();
                    s.glass.pop_out(motion.popover().mul_f32(0.8))?;
                    self.leaving.push((s, None));
                }
                (None, None) => {}
            }
        }
        self.haul(st, motion, shown.cargo.as_ref(), dirty)?;
        if self.cargo.is_none() {
            self.pictures(motion);
        }
        self.outline(st, motion, moved)?;
        self.mask(st);
        Ok(())
    }
    /// While the bar is arranged, show which islands belong together, and where a group can go.
    fn outline(&mut self, st: &State, motion: Motion, moved: Option<&Moved>) -> Result<()> {
        let Some(e) = &st.edit else {
            if !self.rims.is_empty() || !self.lines.is_empty() {
                self.plan.Children()?.RemoveAll()?;
                (self.rims, self.lines) = (vec![], vec![]);
            }
            return Ok(());
        };
        let (k, size) = (self.scale, (self.m.w as f32, self.m.h as f32));
        let wide = (2.0 * k).round();
        for (n, g) in st.cfg.bar.groups.iter().enumerate() {
            let all = self.bar.iter().filter(|b| g.islands.contains(&b.0)).map(|b| b.1.rect);
            let around = all.reduce(|a, b| {
                let (x, y) = (a.x.min(b.x), a.y.min(b.y));
                rect(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
            });
            let at = self.rims.iter().position(|r| r.0 == n);
            let Some(r) = around else {
                if let Some(at) = at {
                    self.rims[at].1.hide(motion.popover())?;
                }
                continue;
            };
            let at = match at {
                Some(at) => at,
                None => {
                    let f = Frame::new(&self.gfx, size, wide, st.pal.dim)?;
                    self.plan.Children()?.InsertAtTop(&f.visual)?;
                    self.rims.push((n, f));
                    self.rims.len() - 1
                }
            };
            let f = &self.rims[at].1;
            f.color(&self.gfx, if n == e.group { st.pal.accent } else { st.pal.dim.alpha(0.6) })?;
            let r = rect(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0);
            f.go(px(r, k), r.h.min(56.0) / 2.0 * k, if moved.is_some_and(|m| m.group == n) { None } else { motion.follow() }, motion.popover())?;
        }
        for (_, f) in self.rims.iter().filter(|r| r.0 >= st.cfg.bar.groups.len()) {
            f.hide(motion.popover())?;
        }
        let lines = moved.map_or(&[][..], |m| &m.lines);
        while self.lines.len() < lines.len() {
            let f = Frame::new(&self.gfx, size, 0.0, st.pal.accent)?;
            self.plan.Children()?.InsertAtBottom(&f.visual)?;
            self.lines.push(f);
        }
        for (i, f) in self.lines.iter().enumerate() {
            match lines.get(i) {
                Some((x, on)) => {
                    f.color(&self.gfx, st.pal.accent.alpha(if *on { 1.0 } else { 0.35 }))?;
                    let w = if *on { wide } else { k.round().max(1.0) };
                    f.go(rect((x * k - w / 2.0).round(), 0.0, w, size.1), 0.0, None, motion.popover())?;
                }
                None => f.hide(motion.popover())?,
            }
        }
        Ok(())
    }

    /// The picture of a carried window, if any of it is on this screen.
    fn card(&self, c: &Cargo) -> Option<Rect> {
        let (x, y) = self.point(c.at.0 - self.m.x, c.at.1 - self.m.y);
        let (w, h) = views::widgets::PREVIEW;
        let r = rect(x - c.grip.0, y - c.grip.1, w, h);
        (r.right() > 0.0 && r.x < self.ctx.w && r.bottom() > 0.0 && r.y < self.ctx.h).then_some(r)
    }
    pub fn concerns(&self, c: &Cargo) -> bool {
        c.to.is_some_and(|l| l.monitor == self.m.id) || self.card(c).is_some()
    }
    /// The pointer moves with a window, or without one again. Screens next to each other each show
    /// their part of the picture.
    pub fn haul(&mut self, st: &State, motion: Motion, cargo: Option<&Cargo>, dirty: u32) -> Result<()> {
        if cargo.is_none() && self.cargo.is_none() && self.target.is_none() && self.place.is_none() {
            return Ok(());
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let card = cargo.and_then(|c| Some((What::Carried(c.win), self.card(c)?)));
        match (self.cargo.as_mut(), &card) {
            (Some(s), Some((what, r))) => s.update(&cx, what, *r, dirty, None)?,
            (None, Some((what, r))) => {
                // At once: it takes the place of what the pointer was on.
                let s = Surface::new(&cx, &self.style, size, what, *r, (0.0, 0.0))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.show()?;
                self.cargo = Some(s);
            }
            (Some(_), None) => {
                let s = self.cargo.take().unwrap();
                s.glass.pop_out(motion.popover())?;
                self.leaving.push((s, None));
                self.thumbs.clear();
            }
            (None, None) => {}
        }
        if self.cargo.is_some() {
            self.thumbs_at = None;
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }

        let k = self.scale;
        let to = cargo.and_then(|c| c.to).filter(|l| l.monitor == self.m.id).map(|l| l.seen.offset(-self.m.x as f32, -self.m.y as f32).inset(3.0 * k, 3.0 * k));
        // The place of a window, or of an island.
        let to = to.map(|r| (r, 11.0 * k)).or(self.place.map(|r| (px(r, k), r.h.min(48.0) / 2.0 * k)));
        match (to, &self.target) {
            (Some((to, round)), t) => {
                if t.is_none() {
                    let accent = st.pal.accent;
                    let f = [Frame::new(&self.gfx, size, (2.0 * k).round(), accent)?, Frame::new(&self.gfx, size, 0.0, accent.alpha(0.12))?];
                    for f in &f {
                        self.panels.Children()?.InsertAtBottom(&f.visual)?;
                    }
                    self.target = Some(f);
                }
                for f in self.target.iter().flatten() {
                    // It opens out of the picture.
                    if let (None, Some((_, r))) = (f.at(), &card) {
                        f.go(px(*r, k), 15.0 * k, None, motion.popover())?;
                    }
                    f.go(to, round, motion.follow(), motion.popover())?;
                }
            }
            (None, Some(t)) => {
                for f in t {
                    f.hide(motion.popover())?;
                }
            }
            (None, None) => {}
        }
        Ok(())
    }
    /// The open popover and what is between it and the edge, on the desktop.
    pub fn nest(&self) -> Option<Rect> {
        let r = self.pop.as_ref()?.rect;
        let r = if self.pop_edge == Edge::Bottom { rect(r.x, r.y, r.w, self.ctx.h - r.y) } else { rect(r.x, 0.0, r.w, r.bottom()) };
        Some(px(r, self.scale).offset(self.m.x as f32, self.m.y as f32))
    }
    /// Live pictures of windows belong to the compositor, not to our glass, so they are placed by hand.
    fn pictures(&mut self, motion: Motion) {
        let list = self.wanted_pictures();
        if list.is_empty() {
            self.thumbs.clear();
            self.thumbs_at = None;
        } else {
            self.thumbs_at = Some(Instant::now() + if self.sheet.is_some() { motion.content_out() / 2 } else { motion.popover() });
        }
    }
    fn wanted_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        [&self.sheet, &self.pop, &self.cargo].into_iter().flatten().flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(s.outward(*r), k)))).collect()
    }

    /// Take clicks exactly where there is glass.
    fn mask(&mut self, st: &State) {
        let k = self.scale;
        let mut v: Vec<_> = vec![];
        if !self.kept_off {
            // A thread at the edge brings back what is away.
            let strip = (2.0 * k).round().max(2.0) as i32;
            for (n, _, _) in self.sides.groups.iter().filter(|g| g.2 != Side::Here) {
                let (Some((l, r)), Some(g)) = (self.reach(st, *n), st.cfg.bar.groups.get(*n)) else { continue };
                let y = if g.edge == Edge::Bottom { self.m.h - strip } else { 0 };
                v.push(((l * k) as i32, y, ((r * k).ceil() as i32).min(self.m.w), y + strip, 0));
            }
        }
        for b in self.bar.iter().filter(|b| self.sides.shows(b.0) && matches!(b.1.what, What::Island(_))) {
            let r = px(self.to_the_edge(st, b.0, b.1.rect), k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        for s in self.bar.iter().filter(|b| self.sides.shows(b.0)).map(|b| &b.1).chain([&self.pop, &self.sheet, &self.window, &self.menu].into_iter().flatten()) {
            let r = px(s.rect, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(&s.what, s.rect.h) * k) as i32));
        }
        if v != self.region {
            win::region(self.input, &v);
            self.region = v;
        }
    }

    /// The part between the middle of an island and the edge of the screen. It belongs to the island
    /// too: the edge is easy to hit, and the pointer is there when it has called the bar.
    fn to_the_edge(&self, st: &State, i: Island, r: Rect) -> Rect {
        match st.cfg.bar.edge(i) {
            Edge::Bottom => rect(r.x, r.cy(), r.w, self.ctx.h - r.cy()),
            Edge::Top => rect(r.x, 0.0, r.w, r.cy()),
        }
    }

    /// The places whose list changed under its chrome since anyone asked.
    pub fn swapped(&mut self) -> Vec<Slot> {
        let mut out = vec![];
        for (i, s) in &mut self.bar {
            if std::mem::take(&mut s.swapped) {
                out.push(Slot::Bar(*i));
            }
        }
        for (slot, s) in [(Slot::Pop, &mut self.pop), (Slot::Sheet, &mut self.sheet), (Slot::Window, &mut self.window), (Slot::Menu, &mut self.menu)] {
            if let Some(s) = s {
                if std::mem::take(&mut s.swapped) {
                    out.push(slot);
                }
            }
        }
        for s in [&mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.swapped = false;
        }
        out
    }
    pub fn surface(&self, s: Slot) -> Option<&Surface> {
        match s {
            Slot::Menu => self.menu.as_ref(),
            Slot::Sheet => self.sheet.as_ref(),
            Slot::Pop => self.pop.as_ref(),
            Slot::Window => self.window.as_ref(),
            Slot::Bar(i) => self.bar.iter().find(|b| b.0 == i).map(|b| &b.1),
        }
    }
    /// Do something to a surface that may paint.
    pub fn with<R>(&mut self, st: &State, motion: Motion, s: Slot, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };
        let surface = match s {
            Slot::Menu => self.menu.as_mut(),
            Slot::Sheet => self.sheet.as_mut(),
            Slot::Pop => self.pop.as_mut(),
            Slot::Window => self.window.as_mut(),
            Slot::Bar(i) => self.bar.iter_mut().find(|b| b.0 == i).map(|b| &mut b.1),
        }?;
        Some(f(&cx.at(surface.zoom), surface))
    }
    /// The settings follow the pointer. Nothing in them is painted again.
    pub fn shift(&mut self, st: &State, motion: Motion, at: (f32, f32)) -> bool {
        let ctx = self.ctx;
        let done = self.with(st, motion, Slot::Window, |cx, s| s.update(cx, &s.what.clone(), layout::put(ctx, Some(at), (s.rect.w, s.rect.h)), 0, None).is_ok());
        self.mask(st);
        done == Some(true)
    }
    /// What is at a point, from the top layer down.
    pub fn hit(&self, st: &State, x: f32, y: f32) -> Option<(Slot, Option<Place>)> {
        let mut slots = vec![Slot::Menu, Slot::Sheet, Slot::Pop];
        // An open panel covers its neighbours.
        let (open, rest): (Vec<_>, Vec<_>) = self.bar.iter().filter(|b| self.sides.shows(b.0)).partition(|b| !matches!(b.1.what, What::Island(_)));
        slots.extend(open.into_iter().chain(rest).map(|b| Slot::Bar(b.0)));
        slots.push(Slot::Window);
        slots.into_iter().find_map(|s| {
            let f = self.surface(s)?;
            let island = if let What::Island(i) = f.what { Some(i) } else { None };
            let below = || island.map(|i| self.to_the_edge(st, i, f.rect)).filter(|e| e.contains(x, y)).map(|_| f.inward(x, f.rect.cy()));
            let (lx, ly) = f.local(x, y).or_else(below)?;
            Some((s, f.page.hit(lx, ly)))
        })
    }
    pub fn spot(&self, s: Slot, p: Place) -> Option<(&Spot, Rect)> {
        let f = self.surface(s)?;
        Some((f.page.spot(p)?, f.outward(f.page.place(p)?)))
    }
    pub fn island(&self, i: Island) -> Option<Rect> {
        self.bar.iter().find(|b| b.0 == i).map(|b| b.1.rect)
    }

    /// The pointer is over the apps, at `x` in units of the interface, or no longer there.
    pub fn magnify(&self, x: Option<f32>, motion: Motion) {
        let _ = match x {
            Some(x) => {
                let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
                self.lens.follow((x - left) * self.scale)
            }
            None => Ok(()),
        }
        .and_then(|_| self.lens.strength(x.is_some() as u8 as f32, motion.popover()));
    }
    pub fn lens_to(&self, x: f32) {
        let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
        let _ = self.lens.follow((x - left) * self.scale);
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        for (_, s) in &self.bar {
            s.page.levels(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.bar.iter().any(|b| self.sides.shows(b.0) && b.1.page.has_wave())
    }

    /// Send islands over the edge (`false`) or bring them back (`true`), in a wave that starts at
    /// `from`, a place along the bar, or ends there. Returns how long the last one is on its way.
    fn carry(&self, st: &State, motion: Motion, from: Option<f32>, which: impl Fn(Island) -> Option<bool>) -> Duration {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, zoom: 1.0, lens: &self.lens };
        let x = from.unwrap_or(self.ctx.w / 2.0);
        // The pill alone comes out from below itself.
        let far = |r: Rect| if self.alone { 0.0 } else { (r.x - x).max(x - r.right()).max(0.0) };
        let list: Vec<_> = self.bar.iter().filter_map(|(i, s)| Some((*i, s, &self.carriers.iter().find(|c| c.0 == *i)?.1, which(*i)?))).collect();
        let (first, last) = list.iter().map(|l| far(l.1.rect)).fold((f32::MAX, 0.0f32), |a, f| (a.0.min(f), a.1.max(f)));
        let mut longest = Duration::ZERO;
        for (i, s, c, on) in list {
            let dy = if st.cfg.bar.edge(i) == Edge::Bottom { 76.0 } else { -76.0 } * self.scale;
            let f = far(s.rect);
            // Gathered under the pointer, from where they spread out.
            let pull = if self.alone { 0.0 } else { ((x - s.rect.cx()) * 0.24).clamp(-150.0, 150.0) * self.scale };
            let _ = if on {
                let after = motion.wave(f - first);
                if i == Island::Apps {
                    let _ = s.page.emerge(&cx.at(s.zoom), s.inward(x, 0.0).0, after);
                }
                // What grows from less swings further, so the place of the pointer stands out.
                let near = (1.0 - f / 600.0).max(0.0);
                c.enter(Away { x: pull, y: dy, scale: 0.66 - 0.36 * near }, motion.emerge(near), after, motion.content_out())
            } else {
                // The furthest go first, the last one is where the pointer was.
                let after = motion.wave((last - f) * 0.4);
                longest = longest.max(after);
                c.leave(Away { x: pull * 0.6, y: dy, scale: 0.72 }, motion.sink(), after, motion.popover())
            };
        }
        longest + motion.popover()
    }

    /// Step aside, or come back. `from`: where along the bar the pointer is, if it is on this screen.
    pub fn step_aside(&mut self, st: &State, motion: Motion, sides: Sides, from: Option<f32>) {
        let was = std::mem::replace(&mut self.sides, sides);
        if was == self.sides {
            return;
        }
        if self.sides.shows(Island::Pill) {
            let alone = self.sides.groups.iter().any(|g| g.2 == Side::Pill);
            self.unseen |= !was.shows(Island::Pill) && self.alone != alone;
            self.alone = alone;
        }
        let time = self.carry(st, motion, from, |i| Some(self.sides.shows(i)).filter(|on| *on != was.shows(i)));
        if self.sides.gone() {
            // Gone from the screen altogether, so the system can hand it to the video or the game.
            self.hide_at = Some(Instant::now() + time + Duration::from_millis(60));
            if !self.kept_off {
                win::raise(self.input);
            }
        } else if was.gone() {
            self.wake();
        }
        self.mask(st);
    }
    fn wake(&mut self) {
        self.hide_at = None;
        win::visible(self.show, true);
        win::raise(self.show);
        win::raise(self.input);
    }
    /// Leave the edge to what is full screen: neither the pointer nor clicks end up with us there.
    pub fn keep_off(&mut self, st: &State, on: bool) {
        if std::mem::replace(&mut self.kept_off, on) != on {
            self.mask(st);
        }
    }
    /// The pointer touches an edge where something is hidden: answer at once.
    pub fn touched(&mut self, motion: Motion, x: f32, edge: Edge) {
        let time = motion.bloom();
        if time.is_zero() {
            return;
        }
        if self.sides.gone() {
            self.wake();
            self.hide_at = Some(Instant::now() + time);
        }
        let _ = self.touch.at(x * self.scale, if edge == Edge::Bottom { self.m.h as f32 } else { 0.0 }, time);
    }
    /// An island rises to meet the pointer.
    pub fn lift(&self, st: &State, i: Island, up: bool, motion: Motion) {
        let Some(s) = self.surface(Slot::Bar(i)).filter(|s| i != Island::Apps && (!up || matches!(s.what, What::Island(_)))) else { return };
        let dy = if st.cfg.bar.edge(i) == Edge::Bottom { -3.0 } else { 3.0 } * self.scale;
        let _ = s.glass.lift(if up && !motion.reduced { dy.round() } else { 0.0 }, motion.follow());
    }
    /// Would something of this size show here, with the pointer there on the desktop?
    pub fn touches(&self, (w, h): (f32, f32), at: (i32, i32)) -> bool {
        // As it leans, it takes a little more.
        let (x, y, r) = (at.0 - self.m.x, at.1 - self.m.y, (w.max(h) * self.scale) as i32 + 40);
        x > -r && x < self.m.w + r && y > -r && y < self.m.h + r
    }
    /// Something of the stash hangs on the pointer. Screens next to each other show their part of it.
    pub fn hold(&mut self, motion: Motion, b: &Bitmap, size: (f32, f32), at: (i32, i32), lean: f32) -> Result<()> {
        let k = self.scale;
        if self.held.is_none() {
            if !self.touches(size, at) {
                return Ok(());
            }
            let (w, h) = ((size.0 * k).round(), (size.1 * k).round());
            // By its lower part, so that the place it goes to can be seen.
            let v = Held::new(&self.gfx, b, (w, h), (w / 2.0, h * 0.86), k, motion.follow())?;
            self.panels.Children()?.InsertAtTop(&v.root)?;
            self.held = Some(v);
            // Over windows that stay on top as well.
            self.raise();
        }
        let v = self.held.as_ref().unwrap();
        v.at((at.0 - self.m.x) as f32, (at.1 - self.m.y) as f32)?;
        v.lean(lean, motion.swing())
    }
    /// The button is up. What was held goes into the program below, or is gone at once.
    pub fn let_go(&mut self, motion: Motion, gently: bool) {
        let Some(v) = self.held.take() else { return };
        let time = if gently { motion.popover() } else { Duration::ZERO };
        if !time.is_zero() {
            let _ = v.leave(motion.retreat(), time);
        }
        self.fading_drags.push((v.root, Instant::now() + time));
    }
    pub fn end_flight(&mut self) -> bool {
        let Some(v) = self.shot_flight.take() else { return false };
        let _ = self.panels.Children().and_then(|c| c.Remove(&v));
        true
    }
    /// The picture of a screenshot flies from the pointer into the pill. Says when it is there; `None`
    /// if it cannot go.
    pub fn fly(&mut self, st: &State, motion: Motion, f: &Flight) -> Option<Duration> {
        if st.pill() != Pill::Shot {
            return None;
        }
        let (b, at) = (&f.picture, f.at);
        let time = motion.flight();
        let k = self.scale;
        let pill = self.surface(Slot::Bar(Island::Pill)).filter(|s| !time.is_zero() && self.sides.shows(Island::Pill) && matches!(s.what, What::Island(_)))?;
        let to = px(pill.outward(views::bar::shot_place(st)?), k);
        // As large as the pointer can hold, and all of it on the screen.
        let w = (f.width * k).min(self.m.w as f32 / 3.0);
        let h = w * to.h / to.w;
        let on = |at: i32, size: f32, all: i32| (at as f32 - size / 2.0).clamp(12.0 * k, (all as f32 - size - 12.0 * k).max(12.0 * k));
        let from = rect(on(at.0 - self.m.x, w, self.m.w), on(at.1 - self.m.y, h, self.m.h), w, h);
        let v = smooth_compose::play::fly(&self.gfx, b, k, from, to, views::bar::SHOT_ROUND * k * pill.zoom, f.fresh, time).ok()?;
        self.panels.Children().and_then(|c| c.InsertAtTop(&v)).ok()?;
        self.shot_flight = Some(v);
        Some(time)
    }
    /// Something has landed in an island: it gives way for a moment.
    pub fn land(&self, i: Island, motion: Motion) {
        if let Some(s) = self.surface(Slot::Bar(i)).filter(|_| !motion.reduced && self.sides.shows(i)) {
            let _ = s.glass.press(true, None).and_then(|_| s.glass.press(false, motion.bounce()));
        }
    }
    /// For games: not even the thread at the edge stays.
    pub fn vanish(&self, gone: bool) {
        win::visible(self.input, !gone);
    }

    /// Finish what was scheduled. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut soon = |t: Option<Instant>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.window, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            soon(s.tick(now));
        }
        self.leaving.retain_mut(|(s, c)| {
            let t = s.tick(now);
            soon(t);
            // A surface on its way out lives until its glass is hidden.
            let keep = s.glass.leaving();
            if !keep {
                let _ = match c {
                    Some(c) => self.bars.Children().and_then(|k| k.Remove(&c.visual)),
                    // Only one of them has it.
                    None => self.panels.Children().and_then(|k| k.Remove(&s.glass.root)).or_else(|_| self.desk.Children()?.Remove(&s.glass.root)),
                };
            }
            keep
        });
        if self.thumbs_at.is_some_and(|t| now >= t) {
            self.thumbs_at = None;
            let list = self.wanted_pictures();
            self.thumbs.show(&list, 9.0 * self.scale);
        }
        soon(self.thumbs_at);
        let panels = &self.panels;
        self.fading_drags.retain(|(v, t)| {
            if now >= *t {
                let _ = panels.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        soon(self.fading_drags.iter().map(|f| f.1).min());
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            win::visible(self.show, false);
        }
        soon(self.hide_at);
        next
    }
    pub fn raise(&self) {
        if !self.sides.gone() {
            win::raise(self.show);
            win::raise(self.input);
        } else if !self.kept_off {
            win::raise(self.input);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.thumbs.clear();
        self.strips = [None, None];
        crate::uia::forget(self.input);
        crate::drop::refuse(self.input);
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_bar_leaves_only_when_nobody_needs_it() {
        let away = Scene { away: true, ..Default::default() };
        assert_eq!(Side::of(Scene { news: true, ..Default::default() }), Side::Here);
        assert_eq!(Side::of(away), Side::Gone);
        assert_eq!(Side::of(Scene { revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { used: true, news: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { news: true, ..away }), Side::Pill);
        assert!(Side::Pill.shows(Island::Pill) && !Side::Pill.shows(Island::Apps));
    }
    #[test]
    fn groups_leave_on_their_own() {
        let two = |a, b, more| Sides { groups: vec![(0, vec![Island::Pill, Island::Apps], a), (1, vec![Island::Music], b)], more, window: false };
        let s = two(Side::Here, Side::Gone, false);
        assert!(s.shows(Island::Apps) && !s.shows(Island::Music) && !s.shows(Island::Cpu) && !s.gone());
        assert_eq!((s.of(1), s.of(7)), (Side::Gone, Side::Gone));
        assert!(two(Side::Gone, Side::Gone, false).gone() && !two(Side::Gone, Side::Gone, true).gone() && !two(Side::Pill, Side::Gone, false).gone());
        // The settings stay although every island has left.
        assert!(!Sides { window: true, ..two(Side::Gone, Side::Gone, false) }.gone());
    }
}
