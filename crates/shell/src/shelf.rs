//! Files put aside on an island: taking them in, and seeing whether they are still there.
use crate::app::{App, Tick};
use crate::jobs;
use crate::state::*;
use crate::views::topic;
use smooth_core::config::Island;
use smooth_core::i18n::tr;
use smooth_core::stash::StashKind;

impl App {
    /// Files are over an island of screen `n`, or were let go somewhere on it.
    pub fn show_shelf(&mut self, n: usize, on: Island) {
        let (m, from) = (self.screens[n].m.id, self.screens[n].island(on).or_else(|| self.screens[n].island(Island::Pill)));
        if let Some(r) = from {
            self.open_soft(What::Shelf(on), m, r);
            self.look_at_shelf();
        }
    }
    /// Another program drags something, or has let go of it. If it ends in the middle of that nobody says so, so look at
    /// the mouse now and then, for as long as it lasts.
    pub fn drag_seen(&mut self, on: bool) {
        self.cancel(Tick::Drag);
        if on {
            self.after(Tick::Drag, 500);
        }
        if on != self.st.dragging {
            self.st.dragging = on;
            self.dirty |= topic::PILL;
            // A hidden island comes out for it.
            self.after(Tick::Look, 0);
        }
    }
    pub fn shelve(&mut self, n: usize, files: &[String]) {
        let left = self.st.shelf.add(files);
        self.shelf_changed();
        match self.panel() {
            Some(What::Shelf(_)) => self.look_at_shelf(),
            // These ask for an answer of their own.
            Some(What::Switcher | What::Welcome(_)) => {}
            _ => {
                self.close(false);
                self.show_shelf(n, self.st.shelf_at());
            }
        }
        if left > 0 {
            self.say(tr("The shelf is full"), tr("Take something off to make room"));
        }
    }
    pub fn shelf_changed(&mut self) {
        self.unsaved.shelf = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    /// Files come and go without telling us, so look whenever somebody is about to use them, and only then.
    pub fn look_at_shelf(&mut self) {
        let paths = self.st.shelf.paths();
        if !paths.is_empty() {
            jobs::missing(&self.link, paths);
        }
    }
    /// Put one of them, or all, on the clipboard.
    pub fn copy_shelved(&mut self, id: Option<u64>) {
        if self.put(&StashKind::Files(self.st.shelf.take(id))) {
            self.close(true);
            self.say(tr("Copied"), "");
        }
    }
}
