//! The buttons for arranging the bar, and what can be chosen for the group that was clicked.
use super::settings::{group_name, group_rows, group_rows_height};
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const W: f32 = 580.0;
const PAD: f32 = 22.0;

pub fn size(st: &State) -> (f32, f32) {
    (W, PAD + 28.0 + 44.0 + 32.0 + group_rows_height(st, picked(st)) + 16.0 + 36.0 + PAD)
}
fn picked(st: &State) -> usize {
    st.edit.as_ref().map(|e| e.group).filter(|k| *k < st.cfg.bar.groups.len()).unwrap_or(st.cfg.bar.main())
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let k = picked(st);
    ui.text(tr("Arrange the bar"), a.cut_top(28.0), 18.0, 600, c.text);
    ui.para(tr("Drag a group to its place. Lines show the middle, the corners and the groups next to it. Click a group to choose its size here."), a.cut_top(44.0), 12.5, c.dim);
    ui.text(&group_name(st, k), a.cut_top(32.0).inset(4.0, 0.0), 13.0, 600, c.text);
    group_rows(ui, &mut a, k);
    a.cut_top(16.0);
    let mut row = a.cut_top(36.0);
    let wide = |ui: &Ui, s: &str| ui.p.measure(s, 13.0, 600) + 36.0;
    let (save, cancel, reset) = (tr("Save"), tr("Cancel"), tr("Restore the default"));
    let w = wide(ui, reset);
    ui.button(row.cut_left(w), None, reset, Kind::Normal, Act::Arrange(Arrange::Reset));
    let w = wide(ui, save);
    let r = row.cut_right(w);
    let w = wide(ui, cancel);
    ui.button(rect(r.x - 8.0 - w, r.y, w, r.h), None, cancel, Kind::Normal, Act::Arrange(Arrange::Cancel));
    ui.button(r, None, save, Kind::Primary, Act::Arrange(Arrange::Save));
}
