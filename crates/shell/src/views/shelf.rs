//! The files that were put aside, to be dragged out again.
use super::clips::{about, tile, title};
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::{plural, tr};
use smooth_core::rect;
use smooth_core::stash::{StashItem, StashKind};

const W: f32 = 380.0;
const PAD: f32 = 14.0;
const HEAD: f32 = 40.0;
const FOOT: f32 = 36.0;
const ROW: f32 = 50.0;
/// How many rows are seen without scrolling.
const ROWS: usize = 6;
const EMPTY: f32 = 130.0;

/// Files the way the list of copied things has them, so that both look the same.
pub fn as_item(files: Vec<String>) -> StashItem {
    StashItem { id: 0, at: 0, pinned: false, kind: StashKind::Files(files), picture: None }
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let list = match st.shelf.items.len() {
        0 => EMPTY,
        n => n.min(ROWS) as f32 * ROW + 8.0 + FOOT,
    };
    (W.min(ctx.w - 24.0), (PAD + HEAD + 4.0 + list + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let n = st.shelf.items.len();
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(HEAD);
    a.cut_top(4.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    head.cut_left(6.0);
    ui.text(tr("Shelf"), rect(head.x, head.y, head.w, 22.0), 15.0, 600, c.text);
    if n == 0 {
        return ui.empty(a, g::FILE, tr("Drop files here"), tr("They stay where they are. Only the place is remembered."));
    }
    let count = plural(n as u64, "file", "files", ["arquivo", "arquivos"]);
    ui.text(&format!("{count} · {}", tr("Drag it anywhere")), rect(head.x, head.y + 21.0, head.w, 17.0), 11.5, 400, c.dim);
    let mut foot = a.cut_bottom(FOOT);
    a.cut_bottom(8.0);
    ui.out.body = Some((a, n as f32 * ROW));
    ui.icon_button(foot.cut_right(36.0).center(34.0, 34.0), g::DELETE, tr("Empty the shelf"), Act::ShelfClear).tip = Some(tr("Empty the shelf").into());
    foot.cut_right(6.0);
    if st.shelf.take(None).len() > 1 {
        let s = ui.button(foot, Some(g::COPY), tr("Drag all of them"), Kind::Normal, Act::ShelfCopy(None));
        s.take = Some(Take::Shelf(None));
        s.tip = Some(tr("Click to copy them").into());
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for f in &st.shelf.items {
        let r = a.cut_top(ROW);
        let q = r.inset(1.0, 1.0);
        let i = as_item(vec![f.path.clone()]);
        let name = title(&i);
        let s =
            if f.gone { ui.spot(q, &format!("{name}: {}", tr("It is no longer there")), 12.0, Act::None) } else { ui.spot(q, &format!("{}: {name}", tr("Copy")), 12.0, Act::ShelfCopy(Some(f.id))) };
        s.alt = Act::Open(What::Menu(Menu::Shelved(f.id)));
        s.take = (!f.gone).then_some(Take::Shelf(Some(f.id)));
        let mut r = q.inset(6.0, 0.0);
        let face = r.cut_left(36.0).center(36.0, 36.0);
        r.cut_left(11.0);
        ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Take off the shelf"), Act::ShelfRemove(f.id));
        r.cut_right(6.0);
        if !ui.p.sees(q) {
            continue;
        }
        if f.gone {
            ui.p.fill(face, 9.0, c.track);
            ui.p.icon(g::FILE, face, 15.0, c.faint);
        } else {
            tile(ui, &i, face, 9.0);
        }
        ui.text(&name, rect(r.x, r.y + 6.0, r.w, 20.0), 13.0, 600, if f.gone { c.faint } else { c.text });
        let sub = if f.gone { tr("It is no longer there").to_string() } else { about(&i) };
        ui.text(&sub, rect(r.x, r.y + 25.0, r.w, 17.0), 11.5, 400, if f.gone { c.warn } else { c.dim });
    }
}
