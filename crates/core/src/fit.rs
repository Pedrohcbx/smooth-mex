//! Shapes that windows can be fitted into, side by side on one screen.
use crate::layout::Sides;
use crate::{rect, Rect};

/// Parts of a screen, as fractions of it. On a tall one they lie on top of each other instead.
pub fn shapes(tall: bool) -> Vec<Vec<Rect>> {
    let columns = |w: &[f32]| {
        let mut x = 0.0;
        w.iter()
            .map(|w| {
                x += w;
                rect(x - w, 0.0, *w, 1.0)
            })
            .collect::<Vec<_>>()
    };
    let (half, third) = (0.5, 1.0 / 3.0);
    let mut all = vec![
        columns(&[half, half]),
        columns(&[third * 2.0, third]),
        columns(&[third; 3]),
        vec![rect(0.0, 0.0, half, 1.0), rect(half, 0.0, half, half), rect(half, half, half, half)],
        vec![rect(0.0, 0.0, half, half), rect(half, 0.0, half, half), rect(0.0, half, half, half), rect(half, half, half, half)],
        columns(&[0.25, half, 0.25]),
    ];
    if tall {
        for r in all.iter_mut().flatten() {
            *r = rect(r.y, r.x, r.h, r.w);
        }
    }
    all
}

/// That part of `work`, in whole pixels. Neighbours meet: neither a gap nor anything twice.
pub fn part(work: Rect, r: Rect) -> Rect {
    let x = |f: f32| (work.x + work.w * f).round();
    let y = |f: f32| (work.y + work.h * f).round();
    let (l, t) = (x(r.x), y(r.y));
    rect(l, t, x(r.right()) - l, y(r.bottom()) - t)
}

/// Whether a window that was taken at that point is being moved. At its rim it changes its size; a maximised one has none.
pub fn by_the_title((l, t, r, b): Sides, (x, y): (i32, i32), rim: i32, maximized: bool) -> bool {
    let inside = |rim: i32| x >= l + rim && x < r - rim && y >= t + rim && y < b - rim;
    inside(if maximized { 0 } else { rim })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_shape_fills_the_screen() {
        for work in [rect(0.0, 0.0, 1920.0, 1032.0), rect(-1366.0, 17.0, 1366.0, 701.0), rect(1920.0, -300.0, 1080.0, 1871.0)] {
            for shape in shapes(work.h > work.w) {
                let v: Vec<_> = shape.iter().map(|r| part(work, *r)).collect();
                assert_eq!(v.iter().map(|r| r.w * r.h).sum::<f32>(), work.w * work.h, "{v:?}");
                for (i, a) in v.iter().enumerate() {
                    assert!(a.x >= work.x && a.y >= work.y && a.right() <= work.right() && a.bottom() <= work.bottom());
                    assert!(v[i + 1..].iter().all(|b| a.right() <= b.x || b.right() <= a.x || a.bottom() <= b.y || b.bottom() <= a.y), "{v:?}");
                }
            }
        }
    }
    #[test]
    fn a_tall_screen_is_cut_the_other_way() {
        assert_eq!(shapes(false)[0][1], rect(0.5, 0.0, 0.5, 1.0));
        assert_eq!(shapes(true)[0][1], rect(0.0, 0.5, 1.0, 0.5));
        assert_eq!(shapes(true).len(), shapes(false).len());
    }
    #[test]
    fn a_window_taken_at_its_rim_is_not_moved() {
        let w = (100, 100, 900, 700);
        let by = |x, y| by_the_title(w, (x, y), 6, false);
        assert!(by(500, 115) && by(500, 106));
        assert!(!by(500, 101) && !by(103, 115) && !by(897, 115) && !by(500, 698) && !by(500, 90));
        assert!(by_the_title(w, (500, 100), 6, true));
    }
}
