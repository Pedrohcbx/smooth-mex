//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::{Ctx, TIGHTEST};
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, settle, stand, start, Item};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for a bar that large.
pub fn strip(zoom: f32) -> f32 {
    bar::PILL_H * zoom + MARGIN * 2.0 - 4.0
}
/// The largest there is at that edge of the screen.
pub fn largest(st: &State, ctx: Ctx, edge: Edge) -> f32 {
    st.cfg.bar.groups.iter().filter(|g| g.edge == edge && st.on(g, ctx.monitor)).map(|g| st.cfg.zoom(g)).reduce(f32::max).unwrap_or(1.0)
}

/// The top of an island at rest, at that edge.
pub fn shelf(ctx: Ctx, edge: Edge, i: Island, zoom: f32) -> f32 {
    let mid = MARGIN + bar::PILL_H * zoom / 2.0;
    (if edge == Edge::Bottom { ctx.h - mid } else { mid }) - bar::rest(i) * zoom / 2.0
}

/// What of the bar itself fits. The islands say less before one of them is left out. Next to a panel of the browser none
/// is: what still does not fit there takes more of the edge.
fn fitting_bar(st: &State, sh: &Shared, ctx: &mut Ctx, order: &[Island]) -> Vec<Item<Island>> {
    let room = ctx.room.1 - ctx.room.0;
    let beside = room < ctx.w;
    for tight in 0..=TIGHTEST {
        ctx.tight = tight;
        let items = fitting(st, sh, ctx, order, room);
        let apps = !beside || !order.contains(&Island::Apps) || ctx.apps >= st.tasks.len().min(APPS);
        if items.len() == order.len() && apps && items.iter().map(|i| i.w + GAP).sum::<f32>() - GAP <= room - MARGIN * 2.0 {
            return items;
        }
    }
    fitting(st, sh, ctx, order, ctx.w)
}
/// So many apps are worth making the islands smaller for.
const APPS: usize = 10;

/// What of a group fits into that much of an edge. For the apps it fills in `ctx.apps`.
fn fitting(st: &State, sh: &Shared, ctx: &mut Ctx, order: &[Island], width: f32) -> Vec<Item<Island>> {
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    let apps = order.contains(&Island::Apps);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // The apps take what the others leave.
    let n = st.tasks.len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (10.0 + bar::SLOT, width - MARGIN * 2.0 - others);
        if apps {
            ctx.apps = fit_apps(n, bar::SLOT, least, room);
        }
        if if apps { ctx.apps >= n.min(4) && room >= least } else { room + GAP >= 0.0 } {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    items
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others of its group make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let bar = &st.cfg.bar;
    let main = bar.main();
    let mut all = vec![];
    let mut taken: Vec<(Edge, (f32, f32))> = vec![];
    // The bar itself comes first, the others take what is left of its edge.
    for k in std::iter::once(main).chain((0..bar.groups.len()).filter(|k| *k != main)) {
        let g = &bar.groups[k];
        if !st.on(g, ctx.monitor) {
            continue;
        }
        let order: Vec<_> = g.islands.iter().copied().filter(|i| st.present(*i)).collect();
        // What it holds is measured in its own units, and placed in those of the screen.
        let zoom = st.cfg.zoom(g);
        let mut inner = ctx.at(zoom);
        let mut items = if k == main {
            fitting_bar(st, sh, &mut inner, &order)
        } else {
            let w = inner.w;
            fitting(st, sh, &mut inner, &order, w)
        };
        (ctx.apps, ctx.tight) = (inner.apps, inner.tight);
        items.iter_mut().for_each(|i| i.w *= zoom);
        let mut placed = row(&items, ctx.w, GAP);
        let (Some(first), Some(last)) = (placed.first().copied(), placed.last().copied()) else { continue };
        let w = last.x + last.w - first.x;
        let there: Vec<_> = taken.iter().filter(|t| t.0 == g.edge).map(|t| t.1).collect();
        let Some(x) = (if k == main { Some(stand(g.align, g.offset, w, ctx.room, ctx.w, MARGIN)) } else { settle(start(g.align, g.offset, w, ctx.w, MARGIN), w, &there, ctx.w, GAP, MARGIN) }) else {
            continue;
        };
        taken.push((g.edge, (x, x + w)));
        for p in &mut placed {
            p.x += x - first.x;
        }
        if let Some((i, s)) = grown.filter(|g| order.contains(&g.0)) {
            // A panel stays over its island, and one from the side opens away from the pill.
            let at = |i: Island| order.iter().position(|o| *o == i);
            let hold = match (at(i), at(Island::Pill)) {
                (Some(a), Some(b)) => match a.cmp(&b) {
                    Ordering::Less => 1.0,
                    Ordering::Equal => 0.5,
                    Ordering::Greater => 0.0,
                },
                _ => 0.5,
            };
            placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
        }
        for p in placed {
            let h = match grown {
                Some((i, s)) if i == p.kind => s.1,
                _ => bar::size(st, sh, ctx.at(zoom), p.kind).1 * zoom,
            };
            // A mark lies right at the edge, unless its island is open.
            let y = match shelf(*ctx, g.edge, p.kind, zoom) {
                _ if g.tucked && h == bar::MARK.1 * zoom => {
                    if g.edge == Edge::Bottom {
                        ctx.h - bar::MARK_GAP - h
                    } else {
                        bar::MARK_GAP
                    }
                }
                // Panels grow away from the edge.
                y if g.edge == Edge::Bottom => y + bar::rest(p.kind) * zoom - h,
                y => y,
            };
            all.push((p.kind, rect(p.x, y, p.w, h)));
        }
    }
    all
}

/// A panel of size `s` that floats next to `from`, away from the edge, where the islands are that large.
pub fn above(edge: Edge, ctx: Ctx, zoom: f32, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let tall = MARGIN + bar::PILL_H * zoom;
    let bottom = ctx.h - tall;
    let y = if edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(tall - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(edge: Edge, ctx: Ctx, zoom: f32, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let (bottom, strip) = (edge == Edge::Bottom, strip(zoom));
    if if bottom { y > ctx.h - strip } else { y < strip } {
        return above(edge, ctx, zoom, rect(x, if bottom { ctx.h - strip } else { strip }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A window of ours at the place it was dragged to, all of it on the screen.
pub fn put(ctx: Ctx, at: Option<(f32, f32)>, s: (f32, f32)) -> Rect {
    let Some((x, y)) = at else { return middle(ctx, s) };
    let inside = |v: f32, room: f32| v.clamp(MARGIN, (room - MARGIN).max(MARGIN)).round();
    rect(inside(x, ctx.w - s.0), inside(y, ctx.h - s.1), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    use smooth_core::config::Align;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true };
        (Ctx::new(0, 0, w, h), State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn in_a_corner_it_still_fits() {
        let sh = shared();
        for (w, h) in [(2560.0, 1440.0), (1366.0, 768.0)] {
            for align in [Align::Left, Align::Right] {
                for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0))), Some((Island::Ai, (404.0, 400.0)))] {
                    let (mut ctx, mut st) = screen(w, h);
                    st.cfg.bar.set_align(align);
                    let v = islands(&st, &sh, &mut ctx, grown);
                    let (l, r) = v.iter().fold((w, 0.0f32), |m, i| (m.0.min(i.1.x), m.1.max(i.1.right())));
                    assert!(l >= 0.0 && r <= w, "{l}..{r} of {w}");
                    if grown.is_none() {
                        assert_eq!(if align == Align::Left { l } else { w - r }, MARGIN);
                    }
                }
            }
        }
    }
    #[test]
    fn beside_a_panel_nothing_is_lost() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // Only the bar itself keeps out of the way.
        st.cfg.bar.switch(Island::Music, false);
        st.cfg.bar.groups[0].islands = vec![Island::Disk, Island::Memory, Island::Cpu, Island::Apps, Island::Pill, Island::Status, Island::Ai];
        let whole = {
            let mut ctx = screen(2048.0, 1152.0).0;
            islands(&st, &sh, &mut ctx, None)
        };
        let width = |v: &[(Island, Rect)]| v[v.len() - 1].1.right() - v[0].1.x;
        let mut last = f32::MAX;
        for from in [0.0, 600.0, 848.0, 1200.0, 1400.0, 1700.0] {
            let mut ctx = screen(2048.0, 1152.0).0;
            ctx.room = (from, 2048.0);
            let v = islands(&st, &sh, &mut ctx, None);
            assert_eq!(v.len(), whole.len(), "from {from}");
            let (l, r) = (v[0].1.x, v[v.len() - 1].1.right());
            assert!(l >= MARGIN && r <= 2048.0 - MARGIN, "{l}..{r}");
            assert!(width(&v) <= last, "it never grows with less room");
            last = width(&v);
            if last + MARGIN * 2.0 <= 2048.0 - from {
                assert!(((l + r) / 2.0 - (from + 2048.0) / 2.0).abs() <= 1.0, "{l}..{r} from {from}");
            } else {
                assert!(ctx.tight == TIGHTEST && r == 2048.0 - MARGIN, "{l}..{r} from {from}");
            }
        }
        assert!(last < width(&whole) * 0.8, "{last} of {}", width(&whole));
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.groups.truncate(1);
        st.cfg.bar.groups[0].islands = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn the_music_has_a_place_of_its_own() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let find = |v: &[(Island, Rect)], i| v.iter().find(|x| x.0 == i).map(|x| x.1);
        // Nothing plays, and it is there all the same; at another edge only while the bar is arranged.
        let r = find(&islands(&st, &sh, &mut ctx, None), Island::Music).unwrap();
        assert!(r.w > 60.0 && r.y == MARGIN, "{r:?}");
        st.cfg.bar.groups[1].edge = Edge::Bottom;
        assert!(find(&islands(&st, &sh, &mut ctx, None), Island::Music).is_none(), "nothing plays");
        st.cfg.bar.groups[1].edge = Edge::Top;
        st.edit = Some(crate::state::Draft { was: vec![], group: 0, monitor: 0 });
        let r = find(&islands(&st, &sh, &mut ctx, None), Island::Music).unwrap();
        assert!(r.w > 60.0 && r.y == MARGIN, "{r:?}");
        st.edit = None;
        st.track = Some(smooth_platform::media::Track {
            app: String::new(),
            title: "Song".into(),
            artist: "Band".into(),
            cover: None,
            playing: true,
            position: 0.0,
            duration: 60.0,
            at: std::time::Instant::now(),
            can_next: true,
            can_prev: true,
            can_seek: true,
            shuffle: None,
            repeat: None,
            players: vec![],
            picked: None,
        });
        let v = islands(&st, &sh, &mut ctx, None);
        let r = find(&v, Island::Music).unwrap();
        assert!(r.y == MARGIN && (r.cx() - 960.0).abs() <= 1.0, "{r:?}");
        assert!(find(&v, Island::Pill).unwrap().y > 1000.0);
        // Opened, it grows downwards and moves nobody.
        let w = islands(&st, &sh, &mut ctx, Some((Island::Music, (400.0, 136.0))));
        let g = find(&w, Island::Music).unwrap();
        assert_eq!((g.y, g.w, g.h), (MARGIN, 400.0, 136.0));
        assert_eq!(find(&v, Island::Apps), find(&w, Island::Apps));
        // Tucked away, only a mark is left, right at the edge.
        st.cfg.bar.tuck(Island::Music, true);
        let r = find(&islands(&st, &sh, &mut ctx, None), Island::Music).unwrap();
        assert!((r.w, r.h) == bar::MARK && r.bottom() < 10.0 && (r.cx() - 960.0).abs() <= 1.0, "{r:?}");
        st.cfg.bar.groups[1].edge = Edge::Bottom;
        let r = find(&islands(&st, &sh, &mut ctx, None), Island::Music).unwrap();
        assert!(r.y > 1070.0 && r.bottom() < 1080.0, "{r:?}");
        st.cfg.bar.tuck(Island::Music, false);
        // On the edge of the bar it goes next to it, not over it.
        st.cfg.bar.part(Island::Music, Edge::Bottom, smooth_core::config::Align::Center, 0.0);
        let v = islands(&st, &sh, &mut ctx, None);
        let r = find(&v, Island::Music).unwrap();
        assert!(r.y > 1000.0 && v.iter().filter(|x| x.0 != Island::Music).all(|x| x.1.right() < r.x || x.1.x > r.right()), "{v:?}");
    }
    #[test]
    fn a_dragged_window_stays_on_the_screen() {
        let (ctx, s) = (screen(1920.0, 1080.0).0, (880.0, 620.0));
        assert_eq!(put(ctx, None, s), middle(ctx, s));
        assert_eq!(put(ctx, Some((100.0, 200.0)), s), rect(100.0, 200.0, 880.0, 620.0));
        for at in [(-500.0, -500.0), (5000.0, 5000.0)] {
            let r = put(ctx, Some(at), s);
            assert!(r.x >= MARGIN && r.y >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h - MARGIN, "{r:?}");
        }
        // Too large for the screen, it starts where it can be read.
        assert_eq!(put(screen(800.0, 600.0).0, Some((300.0, 300.0)), s).x, MARGIN);
    }
    #[test]
    fn every_screen_shows_its_own_groups() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let display =
            |id: isize, key: &str| smooth_platform::util::Monitor { id, name: String::new(), x: 0, y: 0, w: 1920, h: 1080, scale: 1.0, primary: id == 1, key: key.into(), label: String::new() };
        st.displays = vec![display(1, "A:1"), display(2, "B:2")];
        st.cfg.bar.part(Island::Cpu, Edge::Top, smooth_core::config::Align::Left, 0.0);
        let k = st.cfg.bar.home(Island::Cpu).unwrap();
        st.cfg.bar.groups[k].monitor = Some("B:2".into());
        let mut on = |st: &State, m: isize| {
            ctx.monitor = m;
            islands(st, &sh, &mut ctx, None).into_iter().map(|i| i.0).collect::<Vec<_>>()
        };
        assert!(!on(&st, 1).contains(&Island::Cpu) && on(&st, 2).contains(&Island::Cpu) && on(&st, 2).contains(&Island::Apps));
        let main = st.cfg.bar.main();
        st.cfg.bar.groups[main].monitor = Some(smooth_core::config::MAIN.into());
        assert_eq!(on(&st, 2), [Island::Music, Island::Cpu]);
        // Unplugged, what was there comes to the main one.
        st.displays.pop();
        assert!(on(&st, 1).contains(&Island::Cpu) && on(&st, 1).contains(&Island::Apps));
    }
    #[test]
    fn a_group_can_be_larger() {
        use smooth_core::config::Size;
        let sh = shared();
        let (mut ctx, mut st) = screen(1366.0, 768.0);
        st.cfg.bar.part(Island::Cpu, Edge::Top, smooth_core::config::Align::Left, 0.0);
        let find = |v: &[(Island, Rect)], i| v.iter().find(|x| x.0 == i).map(|x| x.1).unwrap();
        let was = islands(&st, &sh, &mut ctx, None);
        for (size, zoom) in [(Size::Small, 0.88), (Size::Larger, 1.3)] {
            st.cfg.bar.groups.last_mut().unwrap().size = Some(size);
            let v = islands(&st, &sh, &mut ctx, None);
            let (a, b) = (find(&was, Island::Cpu), find(&v, Island::Cpu));
            assert!((b.w - a.w * zoom).abs() < 0.01 && (b.h - a.h * zoom).abs() < 0.01 && b.x == MARGIN, "{a:?} {b:?}");
            assert_eq!(find(&was, Island::Apps), find(&v, Island::Apps));
            // The music is up there too, as large as the rest.
            assert!(b.bottom() <= strip(zoom) && largest(&st, ctx, Edge::Top) == zoom.max(1.0));
        }
        // The bar itself, too: whatever its size, it stays on the screen.
        let main = st.cfg.bar.main();
        st.cfg.bar.groups[main].size = Some(Size::Larger);
        for (i, r) in islands(&st, &sh, &mut ctx, Some((Island::Pill, (456.0 * 1.3, 700.0)))) {
            assert!(r.x >= 0.0 && r.right() <= 1366.0 && r.y >= 0.0 && r.bottom() <= 768.0, "{i:?} {r:?}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let ctx = screen(1366.0, 768.0).0;
        for x in [0.0, 700.0, 1366.0] {
            let r = above(Edge::Bottom, ctx, 1.0, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(Edge::Bottom, ctx, 1.0, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
