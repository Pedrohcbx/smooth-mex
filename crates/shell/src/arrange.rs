//! Arranging the bar on the screen itself: whole groups are dragged, with lines to guide them. The settings hold the draft
//! meanwhile, but what is written to the file is how things were, until the user says that it stays.
use crate::app::{App, Tick};
use crate::input::Grab;
use crate::layout::{shelf, GAP, MARGIN};
use crate::overlay::{Moved, Panel};
use crate::state::*;
use crate::views::{bar, topic};
use crate::win;
use smooth_core::config::{Align, Bar, Edge, Island};
use smooth_core::layout::{aim, lines, settle, snap, start};
use smooth_core::rect;

/// From how far away a line draws a group.
const PULL: f32 = 22.0;

impl App {
    pub fn arrange(&mut self, a: Arrange, monitor: isize) {
        match a {
            Arrange::Start => self.arrange_on(monitor),
            Arrange::Save => self.arranged(true),
            Arrange::Cancel => self.arranged(false),
            Arrange::Reset => self.set(|c| c.bar.groups = Bar::default().groups),
        }
        let main = self.st.cfg.bar.main();
        if let Some(e) = self.st.edit.as_mut().filter(|e| a == Arrange::Reset || e.group >= self.st.cfg.bar.groups.len()) {
            e.group = main;
        }
    }
    fn arrange_on(&mut self, monitor: isize) {
        if self.st.edit.is_some() || self.game {
            return;
        }
        self.leave_panels();
        self.set_field(None);
        let monitor = if self.screen(monitor).is_some() { monitor } else { self.here() };
        self.st.edit = Some(Draft { was: self.st.cfg.bar.groups.clone(), group: self.st.cfg.bar.main(), monitor });
        self.show_draft();
        self.take_keyboard(monitor);
    }
    /// It is over: keep what was done, or have everything back where it was.
    pub fn arranged(&mut self, keep: bool) {
        let Some(e) = self.st.edit.take() else { return };
        if matches!(self.grab, Grab::Group { .. }) {
            self.grab = Grab::None;
            win::capture(None);
        }
        self.shown.moved = None;
        self.show_focus(None);
        if keep {
            self.unsaved.config = true;
            self.save();
        } else {
            self.set(|c| c.bar.groups = e.was);
        }
        // A screen may have been left without a group, and was there for this only.
        if !self.settled() {
            self.start_over();
        }
        self.show_draft();
        if self.shown.panel.is_none() && self.shown.settings.is_none() {
            self.return_keyboard();
        }
    }
    fn show_draft(&mut self) {
        self.dirty = topic::ALL;
        self.aside();
        self.after(Tick::Look, 60);
    }
    /// The group that the panel is about.
    pub fn choose_group(&mut self, i: Island) {
        if let (Some(e), Some(k)) = (&mut self.st.edit, self.st.cfg.bar.home(i)) {
            if std::mem::replace(&mut e.group, k) != k {
                self.dirty |= topic::VIEW;
            }
        }
    }
    /// The window of ours that lies under everything else: the settings, or the buttons for arranging, which take their place.
    pub fn desk(&self) -> Option<Panel> {
        self.st.edit.as_ref().map(|e| e.panel()).or(self.shown.settings.clone())
    }

    /// A group on the pointer, which has gone that far since it took it. `from`: where the group was.
    pub fn drag_group(&mut self, n: usize, k: usize, from: (f32, f32), by: (f32, f32), y: f32) {
        let s = &self.screens[n];
        let Some(g) = self.st.cfg.bar.groups.get(k) else { return };
        let edge = if y < s.ctx.h / 2.0 { Edge::Top } else { Edge::Bottom };
        let (w, wide) = (from.1 - from.0, s.ctx.w);
        let others = (0..self.st.cfg.bar.groups.len()).filter(|o| *o != k && self.st.cfg.bar.groups[*o].edge == edge);
        let taken: Vec<_> = others.filter_map(|o| s.span(&self.st, o, None)).collect();
        let (align, off, line) = aim((from.0 + from.1) / 2.0 + by.0, w, &taken, wide, GAP, MARGIN, PULL);
        let x = start(align, off, w, wide, MARGIN);
        // The others make way for the bar itself.
        let free = if k == self.st.cfg.bar.main() { Some(x) } else { settle(x, w, &taken, wide, GAP, MARGIN) };
        let zoom = self.st.cfg.zoom(g);
        let place = free.map(|x| rect(x - 5.0, shelf(s.ctx, edge, Island::Pill, zoom) - 5.0, w + 10.0, bar::PILL_H * zoom + 10.0));
        let lines = lines(&taken, wide, GAP, MARGIN).into_iter().map(|x| (x, line == Some(x))).collect();
        self.shown.moved = Some(Moved { group: k, by, monitor: s.m.id, place, lines });
        if let Grab::Group { to, .. } = &mut self.grab {
            *to = free.map(|_| (edge, align, off));
        }
        self.dirty |= topic::VIEW;
    }
    pub fn place_group(&mut self, k: usize, (edge, align, off): (Edge, Align, f32)) {
        self.set(|c| c.bar.shift(k, edge, align, off));
    }
    /// The same without a mouse: along the edge, or to the other one.
    pub fn nudge_group(&mut self, along: f32, to: Option<Edge>) {
        let Some(e) = &self.st.edit else { return };
        let k = e.group;
        let Some(g) = self.st.cfg.bar.groups.get(k) else { return };
        if let Some(edge) = to {
            let at = (edge, g.align, g.offset);
            return self.place_group(k, at);
        }
        let mine = self.screens.iter().filter(|s| s.m.id == e.monitor).chain(&self.screens);
        let Some((a, b, wide)) = mine.filter_map(|s| s.span(&self.st, k, None).map(|(a, b)| (a, b, s.ctx.w))).next() else { return };
        let (align, off) = snap((a + b) / 2.0 + along, b - a, wide, MARGIN, 0.0);
        let edge = g.edge;
        self.place_group(k, (edge, align, off));
    }
}
