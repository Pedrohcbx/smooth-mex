//! Fitting windows into a part of the screen: a window that is dragged to the top finds the shapes there, and goes where it is
//! let go. Nothing here runs unless a window is on the pointer.
use crate::app::{App, Tick};
use crate::overlay::Fitting;
use crate::views::{fit, topic};
use smooth_core::fit::part;
use smooth_core::i18n::tr;
use smooth_core::Rect;
use smooth_platform::{util, wins};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

/// So close to the edge the shapes come out.
const NEAR: f32 = 20.0;
/// So far from them they leave.
const AWAY: f32 = 60.0;
/// How often to look where the pointer is, in ms.
const STEP: u64 = 30;

impl App {
    /// Somebody has taken hold of a window.
    pub fn window_taken(&mut self, h: isize) {
        let ours = self.st.wins.iter().any(|w| w.hwnd == h);
        if !self.st.cfg.general.fit_windows || self.game || self.st.edit.is_some() || !ours || !wins::moving(h) {
            return;
        }
        // An earlier press does not count.
        util::pressed(VK_ESCAPE);
        self.fitted = Some(h);
        self.later(Tick::Fit, STEP);
    }
    /// See where it is now.
    pub fn window_dragged(&mut self) {
        let Some(h) = self.fitted else { return };
        if !wins::exists(h) || util::pressed(VK_ESCAPE) {
            return self.window_gone();
        }
        self.look_for_shapes();
        self.later(Tick::Fit, STEP);
    }
    fn look_for_shapes(&mut self) {
        let (x, y) = self.pointer();
        let now = self.screens.iter().filter(|s| !self.covered.contains(&s.m.id)).find_map(|s| {
            let (px, py) = (x - s.m.x, y - s.m.y);
            if px < 0 || py < 0 || px >= s.m.w || py >= s.m.h {
                return None;
            }
            let (px, py) = s.point(px, py);
            let was = self.shown.fit.as_ref().filter(|f| f.monitor == s.m.id);
            let around = |cx: f32| {
                let r = fit::place(s.ctx, cx);
                (px > r.x - AWAY && px < r.right() + AWAY && py < r.bottom() + AWAY).then_some((cx, r))
            };
            let (cx, r) = was.and_then(|f| around(f.x)).or_else(|| around(px).filter(|_| py < NEAR))?;
            let over = fit::at(s.ctx, px - r.x, py - r.y);
            let to = over.and_then(|o| Some(part(wins::work(s.m.id)?, fit::part(s.ctx, o)?)));
            Some(Fitting { monitor: s.m.id, x: cx, over, to })
        });
        if now != self.shown.fit {
            self.shown.fit = now;
            self.dirty |= topic::VIEW;
            self.aside();
        }
    }
    /// It was let go.
    pub fn window_dropped(&mut self, h: isize) {
        if self.fitted != Some(h) {
            return;
        }
        // Since the last look the pointer may have gone further. After Esc nothing goes anywhere.
        if util::pressed(VK_ESCAPE) {
            return self.window_gone();
        }
        self.look_for_shapes();
        let to = self.shown.fit.as_ref().and_then(|f| f.to);
        self.window_gone();
        if let Some(to) = to {
            self.fit_later = Some((h, to));
            // Its own program is still busy with letting go.
            self.later(Tick::Fitted, 40);
        }
    }
    pub fn fit_window(&mut self) {
        let Some((h, to)): Option<(isize, Rect)> = self.fit_later.take() else { return };
        if wins::fit(h, to) {
            self.after(Tick::Windows, 200);
        } else {
            self.say(tr("This window stays where it is"), tr("It runs as administrator, so Windows does not let others move it."));
        }
    }
    fn window_gone(&mut self) {
        self.fitted = None;
        self.cancel(Tick::Fit);
        if self.shown.fit.take().is_some() {
            self.dirty |= topic::VIEW;
            self.aside();
        }
    }
}
