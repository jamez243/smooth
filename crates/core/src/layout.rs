//! Where the islands go: side by side, the whole row in the middle of the screen.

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

/// The part of the bar an island is kept in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    Left,
    #[default]
    Center,
    Right,
}
impl Side {
    pub const ALL: [Side; 3] = [Side::Left, Side::Center, Side::Right];
}

/// The same, but some islands are kept in the corners. The others stay in the middle and only move
/// over when they would touch.
pub fn split<K: Copy>(items: &[(Item<K>, Side)], width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let of = |side: Side| row(&items.iter().filter(|i| i.1 == side).map(|i| i.0).collect::<Vec<_>>(), width, gap);
    let [mut left, mut rest, mut right] = Side::ALL.map(of);
    let (mut from, mut to) = (margin, width - margin);
    if let (Some(first), Some(last)) = (left.first().copied(), left.last().copied()) {
        left.iter_mut().for_each(|p| p.x += margin - first.x);
        from += last.x + last.w - first.x + gap;
    }
    if let (Some(first), Some(last)) = (right.first().copied(), right.last().copied()) {
        let by = to - last.x - last.w;
        right.iter_mut().for_each(|p| p.x += by);
        to = first.x + by - gap;
    }
    if let (Some(first), Some(last)) = (rest.first().copied(), rest.last().copied()) {
        let by = if left.is_empty() && right.is_empty() { 0.0 } else { (to - last.x - last.w).min(0.0).max(from - first.x) };
        rest.iter_mut().for_each(|p| p.x += by);
    }
    left.extend(rest);
    left.extend(right);
    left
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
    use super::Side::*;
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
    fn some_stay_in_the_corner() {
        let v = [(it('s', 200.0), Right), (it('p', 200.0), Center), (it('a', 300.0), Center), (it('t', 50.0), Right)];
        let p = split(&v, 1920.0, 8.0, 8.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "past");
        assert_eq!(p[3].x + p[3].w, 1912.0);
        assert_eq!(p[2].x + p[2].w + 8.0, p[3].x);
        assert_eq!((p[0].x, p[1].x + p[1].w), (706.0, 1214.0), "the middle does not care");
        // Too narrow for that: it moves over, and still nothing overlaps.
        let p = split(&v, 900.0, 8.0, 8.0);
        assert!(even(&p) && p[0].x >= 8.0, "{p:?}");
        assert_eq!(split(&v.map(|i| (i.0, Center)), 1920.0, 8.0, 8.0), row(&v.map(|i| i.0), 1920.0, 8.0));
        assert_eq!(split(&v.map(|i| (i.0, Right)), 1920.0, 8.0, 8.0).last().map(|p| p.x + p.w), Some(1912.0));
    }
    #[test]
    fn three_parts_never_touch() {
        let v = [(it('l', 300.0), Left), (it('m', 100.0), Left), (it('p', 400.0), Center), (it('r', 60.0), Right)];
        let p = split(&v, 1920.0, 8.0, 8.0);
        assert_eq!((p[0].x, p[1].x, p[2].x, p[3].x), (8.0, 316.0, 760.0, 1852.0));
        // The left part reaches the middle: that one steps to the right, and only as far as it must.
        let p = split(&v, 1000.0, 8.0, 8.0);
        assert_eq!((p[1].x + p[1].w + 8.0, p[2].x, p[3].x), (424.0, 424.0, 932.0));
        let alone = split(&[(it('l', 300.0), Left)], 1920.0, 8.0, 8.0);
        assert_eq!((alone.len(), alone[0].x), (1, 8.0));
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
