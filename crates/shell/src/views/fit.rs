//! The shapes that a window can be let go on.
use crate::ui::*;
use smooth_core::fit::shapes;
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;
const GAP: f32 = 14.0;
/// Below the edge, where letting go still means what it always did: maximise.
const TOP: f32 = 34.0;

/// Which shape, and which part of it.
pub type Spot = (usize, usize);

fn tall(ctx: Ctx) -> bool {
    ctx.h > ctx.w
}
fn tile(ctx: Ctx) -> (f32, f32) {
    let n = shapes(false).len() as f32;
    let room = (ctx.w - 24.0 - 2.0 * PAD - (n - 1.0) * GAP) / n;
    let (w, k) = if tall(ctx) { (74.0, 1.5) } else { (132.0, 0.6) };
    let w = room.min(w).floor();
    (w, (w * k).round())
}
pub fn size(ctx: Ctx) -> (f32, f32) {
    let ((w, h), n) = (tile(ctx), shapes(false).len() as f32);
    (n * w + (n - 1.0) * GAP + 2.0 * PAD, h + 2.0 * PAD)
}
/// Around that place along the top, all of it on the screen.
pub fn place(ctx: Ctx, cx: f32) -> Rect {
    let (w, h) = size(ctx);
    rect((cx - w / 2.0).clamp(12.0, (ctx.w - w - 12.0).max(12.0)).round(), TOP, w, h)
}
fn parts(ctx: Ctx) -> impl Iterator<Item = (Spot, Rect)> {
    let (w, h) = tile(ctx);
    shapes(tall(ctx)).into_iter().enumerate().flat_map(move |(n, s)| {
        let x = PAD + n as f32 * (w + GAP);
        s.into_iter().enumerate().map(move |(k, r)| ((n, k), rect(x + r.x * w, PAD + r.y * h, r.w * w, r.h * h)))
    })
}
/// What is at a point of the panel.
pub fn at(ctx: Ctx, x: f32, y: f32) -> Option<Spot> {
    parts(ctx).find(|p| p.1.contains(x, y)).map(|p| p.0)
}
/// That part, as a fraction of the screen.
pub fn part(ctx: Ctx, (n, k): Spot) -> Option<Rect> {
    shapes(tall(ctx)).get(n)?.get(k).copied()
}

pub fn draw(ui: &mut Ui, over: Option<Spot>) {
    for (s, r) in parts(ui.ctx) {
        ui.p.fill(r.inset(1.5, 1.5), 6.0, if over == Some(s) { ui.c.accent } else { ui.c.track });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_part_can_be_pointed_at() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (800.0, 600.0)] {
            let ctx = Ctx::new(0, 0, w, h);
            for (s, r) in parts(ctx) {
                assert_eq!(at(ctx, r.cx(), r.cy()), Some(s));
                assert!(part(ctx, s).is_some());
            }
            assert_eq!(at(ctx, 2.0, 2.0), None);
            for x in [0.0, w / 2.0, w] {
                let p = place(ctx, x);
                assert!(p.x >= 12.0 && p.right() <= w - 12.0 && p.y > 20.0, "{p:?} on {w}x{h}");
            }
        }
    }
}
