//! Where the islands go: side by side, each group at its place along an edge of the screen.

use crate::config::{Align, MAIN};
use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// What a screen is called in the settings: its model and where it is plugged in. The path is what Windows calls it, such as
/// `\\?\DISPLAY#DELA0B1#5&2e1c1f5&0&UID4352#{…}`. The number of a screen would be another one after the next start.
pub fn screen_key(path: &str) -> Option<String> {
    let mut parts = path.split('#').skip(1);
    let (model, place) = (parts.next()?, parts.next()?);
    let place = place.rsplit('&').next()?;
    (!model.is_empty() && !place.is_empty()).then(|| format!("{model}:{place}"))
}
/// Which of these screens, the main one first, a group belongs to; `None`: every one. A screen that is plugged in elsewhere is
/// known by its model, if there is only one like it. One that is not there is stood in for by the main one.
pub fn screen_of(monitor: Option<&str>, keys: &[&str]) -> Option<usize> {
    let m = monitor?;
    if m == MAIN {
        return Some(0);
    }
    let model = |k: &str| k.split(':').next().unwrap_or("").to_lowercase();
    let mut like = keys.iter().enumerate().filter(|(_, k)| !model(k).is_empty() && model(k) == model(m)).map(|k| k.0);
    let one = like.next().filter(|_| like.next().is_none());
    Some(keys.iter().position(|k| k.eq_ignore_ascii_case(m)).or(one).unwrap_or(0))
}

/// Where a group that wide starts, if it is alone on its edge.
pub fn start(align: Align, offset: f32, w: f32, width: f32, margin: f32) -> f32 {
    let x = match align {
        Align::Center => (width - w) / 2.0 + offset,
        Align::Left => margin + offset,
        Align::Right => width - margin - w - offset,
    };
    x.clamp(margin, (width - margin - w).max(margin)).round()
}
/// Where a group that wide starts when only the part `from..to` of its edge is meant for it. If it is wider than that, it
/// keeps to the side away from what took the rest.
pub fn stand(align: Align, offset: f32, w: f32, (from, to): (f32, f32), width: f32, margin: f32) -> f32 {
    if w + margin * 2.0 <= to - from {
        return from + start(align, offset, w, to - from, margin);
    }
    let x = if from > width - to { to - margin - w } else { from + margin };
    x.clamp(margin, (width - margin - w).max(margin)).round()
}

/// Left, top, right and bottom, in pixels.
pub type Sides = (i32, i32, i32, i32);
/// The widest part of the strip along the edge of the screen that lies over one page only, when a window shows several: a
/// messenger at the side of the browser, for example, next to the page or on top of it. `None`: all of the strip.
pub fn beside(pages: &[Sides], strip: Sides) -> Option<(i32, i32)> {
    let (l, t, r, b) = strip;
    let width = r - l;
    let mut cuts = vec![l, r];
    for p in pages.iter().filter(|p| p.1 <= t && p.3 >= (t + b) / 2) {
        let (from, to) = (p.0.clamp(l, r), p.2.clamp(l, r));
        if (to - from) * 100 > width * 15 {
            cuts.extend([from, to]);
        }
    }
    cuts.sort();
    let (from, to) = cuts.windows(2).map(|c| (c[0], c[1])).max_by_key(|c| c.1 - c.0)?;
    // A narrow row of buttons, or a scroll bar, is no reason to leave the middle.
    let near = |gap: i32| gap * 100 <= width * 8;
    let (from, to) = (if near(from - l) { l } else { from }, if near(r - to) { r } else { to });
    ((from, to) != (l, r) && (to - from) * 100 > width * 30).then_some((from, to))
}

/// The free place nearest to `x`, next to what has its place already (`from, to`). `None`: there is no room.
pub fn settle(x: f32, w: f32, taken: &[(f32, f32)], width: f32, gap: f32, margin: f32) -> Option<f32> {
    let fits = |x: &f32| *x >= margin && x + w <= width - margin && taken.iter().all(|(a, b)| x + w + gap <= *a || *x >= b + gap);
    let sides = taken.iter().flat_map(|(a, b)| [a - gap - w, b + gap]);
    [x].into_iter().chain(sides).filter(fits).min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()))
}
/// Where along the edge something that wide belongs when it is let go around `cx`: it is drawn to the middle and the
/// corners, and elsewhere stays where it is.
pub fn snap(cx: f32, w: f32, width: f32, margin: f32, pull: f32) -> (Align, f32) {
    let at = |a| start(a, 0.0, w, width, margin);
    let last = at(Align::Right);
    let x = (cx - w / 2.0).clamp(margin, last.max(margin));
    let from = [(Align::Center, x - at(Align::Center)), (Align::Left, x - margin), (Align::Right, last - x)];
    let (align, off) = from.into_iter().min_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).unwrap();
    (align, if off.abs() < pull.max(0.5) { 0.0 } else { off.round() })
}

/// Where the lines are that help to place a group: at both corners, in the middle, and beside what is at that edge.
pub fn lines(taken: &[(f32, f32)], width: f32, gap: f32, margin: f32) -> Vec<f32> {
    let beside = taken.iter().flat_map(|(a, b)| [a - gap / 2.0, b + gap / 2.0]);
    [margin, width / 2.0, width - margin].into_iter().chain(beside).collect()
}
/// Like `snap`, but only a line draws it, and the neighbours have some too. The last thing is that line.
pub fn aim(cx: f32, w: f32, taken: &[(f32, f32)], width: f32, gap: f32, margin: f32, pull: f32) -> (Align, f32, Option<f32>) {
    let l = lines(taken, width, gap, margin);
    let last = width - margin - w;
    let own = [margin, start(Align::Center, 0.0, w, width, margin), last];
    let beside = taken.iter().flat_map(|(a, b)| [a - gap - w, b + gap]);
    let x = (cx - w / 2.0).clamp(margin, last.max(margin));
    let near = own.into_iter().chain(beside).zip(l).filter(|(to, _)| *to >= margin && *to <= last && (to - x).abs() < pull);
    let to = near.min_by(|a, b| (a.0 - x).abs().total_cmp(&(b.0 - x).abs()));
    let (align, off) = snap(to.map_or(x, |t| t.0) + w / 2.0, w, width, margin, 0.0);
    (align, off, to.map(|t| t.1))
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn groups_keep_to_their_place() {
        let at = |a, o| start(a, o, 200.0, 1000.0, 8.0);
        assert_eq!([at(Align::Center, 0.0), at(Align::Left, 0.0), at(Align::Right, 0.0)], [400.0, 8.0, 792.0]);
        assert_eq!([at(Align::Center, -100.0), at(Align::Left, 30.0), at(Align::Right, 30.0)], [300.0, 38.0, 762.0]);
        assert_eq!([at(Align::Center, 9000.0), at(Align::Left, -50.0), start(Align::Right, 0.0, 2000.0, 1000.0, 8.0)], [792.0, 8.0, 8.0]);
    }
    #[test]
    fn next_to_a_panel_it_takes_the_middle_of_the_page() {
        let at = |w, from, to| stand(Align::Center, 0.0, w, (from, to), 1000.0, 8.0);
        assert_eq!((at(200.0, 0.0, 1000.0), at(200.0, 400.0, 1000.0), at(200.0, 0.0, 600.0)), (400.0, 600.0, 200.0));
        assert_eq!(stand(Align::Left, 0.0, 200.0, (400.0, 1000.0), 1000.0, 8.0), 408.0);
        // Too wide for the page: it keeps off the panel as far as it can, and stays on the screen.
        assert_eq!((at(700.0, 400.0, 1000.0), at(700.0, 0.0, 600.0), at(2000.0, 400.0, 1000.0)), (292.0, 8.0, 8.0));
    }
    #[test]
    fn the_page_beside_a_panel() {
        let strip = (0, 1380, 2560, 1440);
        let page = |l, r| (l, 80, r, 1440);
        assert_eq!(beside(&[], strip), None);
        assert_eq!(beside(&[page(50, 2560)], strip), None, "only the buttons of the browser");
        assert_eq!(beside(&[page(50, 1060), page(1064, 2560)], strip), Some((1064, 2560)));
        assert_eq!(beside(&[page(1064, 2560)], strip), Some((1064, 2560)), "the panel may not be known");
        assert_eq!(beside(&[page(50, 1700), page(1704, 2560)], strip), Some((0, 1700)), "tools at the right");
        assert_eq!(beside(&[page(50, 2560), page(50, 1060)], strip), Some((1060, 2560)), "a panel on top of the page");
        // What Edge says of a page with its tools at the side.
        assert_eq!(beside(&[(4, 80, 465, 716), (4, 80, 1020, 716)], (0, 670, 1024, 720)), Some((465, 1024)));
        // Tools below the page reach the edge, the page does not.
        assert_eq!(beside(&[(50, 80, 2560, 900), (50, 904, 2560, 1440)], strip), None);
        assert_eq!(beside(&[(1064, 80, 2560, 1360)], strip), None, "the window ends above the bar");
        // On a screen to the left of the main one.
        assert_eq!(beside(&[(-1900, 0, -1200, 1080), (-1200, 0, 0, 1080)], (-1920, 1020, 0, 1080)), Some((-1200, 0)));
    }
    #[test]
    fn screens_are_known_again() {
        assert_eq!(screen_key(r"\\?\DISPLAY#DELA0B1#5&2e1c1f5&0&UID4352#{e6f07b5f-ee97-4a90-b076-33f57bf4eaa7}").as_deref(), Some("DELA0B1:UID4352"));
        assert_eq!([screen_key(""), screen_key("DISPLAY1"), screen_key("a#b"), screen_key("a##c")], [None, None, None, None]);
        let keys = ["DELA0B1:UID1", "GSM5B09:UID2", "GSM5B09:UID3", ""];
        let of = |m| screen_of(m, &keys);
        assert_eq!([of(None), of(Some(MAIN)), of(Some("GSM5B09:UID3")), of(Some("gsm5b09:uid2"))], [None, Some(0), Some(2), Some(1)]);
        // In another socket; which of two alike it was, nobody knows; and one that is not there.
        assert_eq!([screen_of(Some("GSM5B09:UID9"), &keys[..2]), of(Some("GSM5B09:UID9")), of(Some("ACR0001:UID1")), of(Some(":"))], [Some(1), Some(0), Some(0), Some(0)]);
        assert_eq!(screen_of(Some("x"), &[]), Some(0));
    }
    #[test]
    fn groups_make_room_for_each_other() {
        let free = |x, w, t: &[(f32, f32)]| settle(x, w, t, 1000.0, 8.0, 8.0);
        assert_eq!(free(400.0, 200.0, &[]), Some(400.0));
        assert_eq!(free(400.0, 200.0, &[(300.0, 600.0)]), Some(608.0));
        assert_eq!(free(310.0, 200.0, &[(300.0, 600.0)]), Some(92.0));
        assert_eq!(free(310.0, 200.0, &[(300.0, 600.0), (8.0, 150.0)]), Some(608.0));
        assert_eq!(free(400.0, 400.0, &[(300.0, 600.0)]), None);
    }
    #[test]
    fn what_is_let_go_is_drawn_to_the_middle_and_the_corners() {
        let go = |cx| snap(cx, 200.0, 1000.0, 8.0, 40.0);
        assert_eq!([go(530.0), go(470.0)], [(Align::Center, 0.0); 2]);
        assert_eq!((go(-20.0), go(140.0), go(990.0)), ((Align::Left, 0.0), (Align::Left, 0.0), (Align::Right, 0.0)));
        assert_eq!((go(200.0), go(800.0), go(400.0)), ((Align::Left, 92.0), (Align::Right, 92.0), (Align::Center, -100.0)));
        // It lands where it was let go.
        for cx in [200.0, 330.0, 400.0, 610.0, 800.0] {
            let (a, o) = go(cx);
            assert_eq!(start(a, o, 200.0, 1000.0, 8.0) + 100.0, cx);
        }
    }
    #[test]
    fn lines_draw_a_group() {
        let go = |cx, t: &[(f32, f32)]| aim(cx, 200.0, t, 1000.0, 8.0, 8.0, 20.0);
        assert_eq!([go(510.0, &[]), go(120.0, &[]), go(5000.0, &[])], [(Align::Center, 0.0, Some(500.0)), (Align::Left, 0.0, Some(8.0)), (Align::Right, 0.0, Some(992.0))]);
        // Out of their reach it stays where it is.
        assert_eq!(go(540.0, &[]), (Align::Center, 40.0, None));
        // Beside a neighbour, with the usual gap, on either side of it.
        let bar = [(400.0, 600.0)];
        assert_eq!(go(300.0, &bar), (Align::Left, 184.0, Some(396.0)));
        assert_eq!(go(700.0, &bar), (Align::Right, 184.0, Some(604.0)));
        assert_eq!(start(Align::Right, 184.0, 200.0, 1000.0, 8.0), 608.0);
        // There is no line where it would not fit.
        assert_eq!(go(108.0, &[(150.0, 400.0)]), (Align::Left, 0.0, Some(8.0)));
        assert_eq!(lines(&bar, 1000.0, 8.0, 8.0), [8.0, 500.0, 992.0, 396.0, 604.0]);
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
}
