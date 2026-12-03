//! Geometry of the list screen and the on-screen keyboard.

use super::HIT_KEY_BASE;

pub const KEY_ROWS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl", "zxcvbnm"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key {
    Char(char),
    Backspace,
    Space,
    Done,
}

const N_CHARS: i32 = 36;

pub fn key_for_hit(id: i32) -> Option<Key> {
    let i = id - HIT_KEY_BASE;
    match i {
        0..=35 => KEY_ROWS.iter().flat_map(|r| r.chars()).nth(i as usize).map(Key::Char),
        36 => Some(Key::Backspace),
        37 => Some(Key::Space),
        38 => Some(Key::Done),
        _ => None,
    }
}

pub fn hit_for_key(k: Key) -> i32 {
    match k {
        Key::Char(c) => {
            let i = KEY_ROWS.iter().flat_map(|r| r.chars()).position(|x| x == c).unwrap_or(0);
            HIT_KEY_BASE + i as i32
        }
        Key::Backspace => HIT_KEY_BASE + N_CHARS,
        Key::Space => HIT_KEY_BASE + N_CHARS + 1,
        Key::Done => HIT_KEY_BASE + N_CHARS + 2,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub margin: i32,
    pub gap: i32,
    pub select_h: i32,
    pub field_h: i32,
    pub line_body: i32,
    pub line_mono: i32,
    pub touch_min: i32,
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub topic: Rect,
    pub field: Rect,
    pub list: Rect,
    pub keyboard: Option<Rect>,
    pub keys: Vec<(Key, Rect)>,
    pub row_h: i32,
}

pub fn layout(w: i32, h: i32, m: &Metrics, keyboard: bool) -> Layout {
    let row_h = m.line_body + m.line_mono + m.gap;
    let inner_w = w - 2 * m.margin;
    let topic = Rect { x: m.margin, y: m.margin, w: inner_w, h: m.select_h };
    let field = Rect { x: m.margin, y: topic.y + topic.h + m.gap, w: inner_w, h: m.field_h };
    let list_y = field.y + field.h + m.gap;

    if !keyboard {
        let list_h = (h - m.margin - list_y).max(0);
        let list = Rect { x: m.margin, y: list_y, w: inner_w, h: list_h };
        return Layout { topic, field, list, keyboard: None, keys: Vec::new(), row_h };
    }

    let kg = m.gap / 2;
    let kw = (inner_w - 9 * kg) / 10;
    let kh_max = 60.max(m.touch_min.min(kw));
    // Shrink keys toward the 60 px floor until the list keeps one row; if
    // still short, the list shrinks (rows are clipped) rather than overlap.
    let list_h_for = |kh: i32| h - m.margin - (4 * kh + 3 * kg) - 2 * m.gap - list_y;
    let mut kh = kh_max;
    while kh > 60 && list_h_for(kh) < row_h {
        kh -= 1;
    }
    let kb_h = 4 * kh + 3 * kg;
    let kb = Rect { x: m.margin, y: h - m.margin - kb_h, w: inner_w, h: kb_h };
    let list_h = list_h_for(kh).max(0);
    let list = Rect { x: m.margin, y: list_y, w: inner_w, h: list_h };

    let mut keys = Vec::new();
    for (r, row) in KEY_ROWS.iter().enumerate() {
        let y = kb.y + r as i32 * (kh + kg);
        let mut x = kb.x;
        for c in row.chars() {
            keys.push((Key::Char(c), Rect { x, y, w: kw, h: kh }));
            x += kw + kg;
        }
        let rest = kb.x + inner_w - x;
        match r {
            2 => keys.push((Key::Backspace, Rect { x, y, w: rest, h: kh })),
            3 => {
                let done_w = (kw * 3 / 2).min(rest);
                let space_w = rest - done_w - kg;
                keys.push((Key::Space, Rect { x, y, w: space_w, h: kh }));
                keys.push((Key::Done, Rect { x: x + space_w + kg, y, w: done_w, h: kh }));
            }
            _ => {}
        }
    }
    Layout { topic, field, list, keyboard: Some(kb), keys, row_h }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn metrics() -> Metrics {
        Metrics { margin: 50, gap: 24, select_h: 88, field_h: 112, line_body: 52, line_mono: 52, touch_min: 90 }
    }

    fn inside(r: &Rect, w: i32, h: i32) -> bool {
        r.x >= 0 && r.y >= 0 && r.x + r.w <= w && r.y + r.h <= h && r.w > 0 && r.h > 0
    }

    fn overlap(a: &Rect, b: &Rect) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }

    #[test]
    fn layout_fits_at_min_and_max() {
        let mut cases = Vec::new();
        for lb in [40, 52, 60, 70] {
            for lm in [40, 52, 60, 70] {
                for sh in [88, 110] {
                    for fh in [112, 130] {
                        let m = Metrics { select_h: sh, field_h: fh, line_body: lb, line_mono: lm, ..metrics() };
                        cases.push((m, lb == 52 && lm == 52 && sh == 88 && fh == 112));
                    }
                }
            }
        }
        for (m, default) in cases {
            for (w, h) in [(732, 814), (1274, 1650)] {
                for kb in [false, true] {
                    let l = layout(w, h, &m, kb);
                    let mut rects = vec![l.topic, l.field, l.list];
                    rects.extend(l.keys.iter().map(|(_, r)| *r));
                    assert_eq!(l.keyboard.is_some(), kb);
                    assert_eq!(l.keys.is_empty(), !kb);
                    let ctx = format!("{m:?} {w}x{h} kb={kb}");
                    for r in &rects {
                        assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= w && r.y + r.h <= h && r.w >= 0 && r.h >= 0, "{r:?} {ctx}");
                    }
                    if let Some(k) = l.keyboard {
                        assert!(inside(&k, w, h), "{ctx}");
                        assert!(l.keys.iter().all(|(_, r)| r.x >= k.x && r.y >= k.y && r.x + r.w <= k.x + k.w && r.y + r.h <= k.y + k.h), "{ctx}");
                        assert!(k.y - (l.list.y + l.list.h) >= 2 * m.gap, "{ctx}");
                        rects.push(k);
                    }
                    let n_flat = if kb { rects.len() - 1 } else { rects.len() };
                    for i in 0..n_flat {
                        for j in i + 1..rects.len() {
                            // the keyboard rect contains the keys by design
                            if j == n_flat && i >= 3 {
                                continue;
                            }
                            let (a, b) = (&rects[i], &rects[j]);
                            if a.w == 0 || a.h == 0 || b.w == 0 || b.h == 0 {
                                continue;
                            }
                            assert!(!overlap(a, b), "{a:?} {b:?} {ctx}");
                        }
                    }
                    assert!(l.keys.iter().all(|(_, r)| r.h >= 60), "{ctx}");
                    if default {
                        assert!(l.list.h >= l.row_h, "{ctx}");
                    }
                }
            }
        }
    }

    #[test]
    fn keyboard_separated() {
        for (w, h) in [(732, 814), (1274, 1650)] {
            let l = layout(w, h, &metrics(), true);
            assert!(l.keyboard.unwrap().y - (l.list.y + l.list.h) >= 48);
        }
    }

    #[test]
    fn key_hits_roundtrip() {
        assert_eq!(key_for_hit(100), Some(Key::Char('1')));
        assert_eq!(key_for_hit(135), Some(Key::Char('m')));
        assert_eq!(key_for_hit(136), Some(Key::Backspace));
        assert_eq!(key_for_hit(137), Some(Key::Space));
        assert_eq!(key_for_hit(138), Some(Key::Done));
        assert_eq!(key_for_hit(139), None);
        assert_eq!(key_for_hit(99), None);
        for id in 100..=138 {
            assert_eq!(hit_for_key(key_for_hit(id).unwrap()), id);
        }
        let l = layout(732, 814, &metrics(), true);
        assert_eq!(l.keys.len(), 39);
    }
}
