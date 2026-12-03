//! Draws the model with the kit.

use super::layout::{hit_for_key, layout, Key, Layout, Metrics};
use super::model::{Model, Screen};
use super::*;
use crate::data::{ui, Entry, Lang, UiKey, ENTRIES, TOPICS};
use crate::kit::*;
use crate::number::{format, parse, round_sig};
use crate::settings::Settings;
use crate::symbol::{segments, Seg};

/// The layout's sizes, from the kit's metrics.
pub fn metrics(k: &mut impl Kit) -> Metrics {
    Metrics {
        margin: k.metric(M_MARGIN),
        gap: k.metric(M_GAP),
        select_h: k.metric(M_SELECT_H),
        field_h: k.metric(M_FIELD_H),
        line_body: k.metric(M_LINE_BODY),
        line_mono: k.metric(M_LINE_MONO),
        touch_min: k.metric(M_TOUCH_MIN),
    }
}

/// `v` when the kit answered a size, else `d`.
fn or(v: i32, d: i32) -> i32 {
    if v > 0 {
        v
    } else {
        d
    }
}

pub fn draw(k: &mut impl Kit, m: &Model, w: i32, h: i32) {
    let met = metrics(k);
    match m.screen {
        Screen::List => {
            let l = layout(w, h, &met, m.keyboard);
            draw_list(k, m, &met, &l);
        }
        Screen::Detail(e) => draw_detail(k, m, &met, &ENTRIES[e], w, h),
        Screen::TopicPicker => draw_topics(k, m, &met, w, h),
    }
}

fn topic_name(topic: Option<usize>, lang: Lang) -> &'static str {
    match topic {
        Some(t) => TOPICS[t].names[lang as usize],
        None => ui(UiKey::All, lang),
    }
}

/// The list's second line: the value rounded to the settings' figures, and the unit.
fn value_line(e: &Entry, s: &Settings) -> String {
    let mut out = String::new();
    if let Some(d) = parse(e.value) {
        let (r, approx) = round_sig(&d, s.sig);
        if approx || e.truncated {
            out.push_str("≈ ");
        }
        out.push_str(&format(&r, s.notation, s.lang, false));
    }
    if !e.unit.is_empty() {
        out.push(' ');
        out.push_str(e.unit);
    }
    out
}

/// Draws a symbol's runs from `x`, the subscripts lower by `sub_dy`, within `room`.
#[allow(clippy::too_many_arguments)]
fn draw_symbol(k: &mut impl Kit, markup: &str, x: i32, y: i32, h: i32, room: i32, roles: (i32, i32), sub_dy: i32) {
    let mut cx = x;
    for seg in segments(markup) {
        let (s, role, dy) = match seg {
            Seg::Normal(s) => (s, roles.0, 0),
            Seg::Sub(s) => (s, roles.1, sub_dy),
        };
        let left = x + room - cx;
        if s.is_empty() {
            continue;
        }
        if left <= 0 {
            break;
        }
        let sw = k.measure_width(s, role).min(left);
        if sw <= 0 {
            continue;
        }
        k.text(cx, y + dy, sw, h, s, role, 0);
        cx += sw;
    }
}

fn draw_list(k: &mut impl Kit, m: &Model, met: &Metrics, l: &Layout) {
    let lang = m.settings.lang;
    let t = l.topic;
    k.select(HIT_TOPIC, t.x, t.y, t.w, t.h, ui(UiKey::Topic, lang), topic_name(m.topic, lang));

    // The field draws itself; its hit regions are ours: the clearing square at its right end.
    let f = l.field;
    k.field(-1, f.x, f.y, f.w, f.h, "search", &m.query, ui(UiKey::SearchHint, lang), 0);
    let sq = f.h.min(f.w);
    if m.query.is_empty() {
        k.hit(HIT_FIELD, f.x, f.y, f.w, f.h);
    } else {
        k.hit(HIT_FIELD, f.x, f.y, f.w - sq, f.h);
        k.hit(HIT_CLEAR, f.x + f.w - sq, f.y, sq, f.h);
    }

    let list = l.list;
    if m.results.is_empty() {
        let flags = ALIGN_CENTER | TONE_MUTED;
        k.text(list.x, list.y, list.w, l.row_h.min(list.h), ui(UiKey::NoResults, lang), ROLE_BODY, flags);
    } else if list.h > 0 {
        draw_rows(k, m, met, l);
    }

    if let Some(kb) = l.keyboard {
        k.divider(kb.x, kb.y - met.gap, kb.w);
        for (key, r) in &l.keys {
            let mut buf = [0u8; 4];
            let label: &str = match key {
                Key::Char(c) => c.encode_utf8(&mut buf),
                Key::Backspace => "←",
                Key::Space => ui(UiKey::Space, lang),
                Key::Done => "✓",
            };
            k.button(hit_for_key(*key), r.x, r.y, r.w, r.h, label, "", STYLE_PLAIN);
        }
    }
}

fn draw_rows(k: &mut impl Kit, m: &Model, met: &Metrics, l: &Layout) {
    let list = l.list;
    let bottom = list.y + list.h;
    let lb = met.line_body;
    let col = 4 * lb;
    k.clip(list.x, list.y, list.w, list.h);
    // (the list grows when the keyboard closes: never show past its end)
    let scroll = m.scroll.min(m.max_scroll(l));
    let first = (scroll / l.row_h).max(0) as usize;
    for (i, &e) in m.results.iter().enumerate().skip(first) {
        let ry = list.y + i as i32 * l.row_h - scroll;
        if ry >= bottom {
            break;
        }
        if ry + l.row_h <= list.y {
            continue;
        }
        let e = &ENTRIES[e];
        let y1 = ry + met.gap / 2;
        draw_symbol(k, e.symbol, list.x, y1, lb, col - met.gap / 2, (ROLE_BODY, ROLE_SMALL), lb / 3);
        k.text(list.x + col, y1, list.w - col, lb, e.names[m.settings.lang as usize], ROLE_BODY, FIT);
        k.text(list.x, y1 + lb, list.w, met.line_mono, &value_line(e, &m.settings), ROLE_MONO, 0);
        let top = ry.max(list.y);
        let bot = (ry + l.row_h).min(bottom);
        k.hit(HIT_ROW_BASE + i as i32, list.x, top, list.w, bot - top);
    }
    let fy = list.y + m.results.len() as i32 * l.row_h - scroll;
    if fy < bottom {
        let disc = ui(UiKey::Disclaimer, m.settings.lang);
        k.text(list.x, fy + met.gap / 2, list.w, 0, disc, ROLE_SMALL, WRAP | TONE_MUTED);
    }
    k.clip_clear();
}

fn draw_detail(k: &mut impl Kit, m: &Model, met: &Metrics, e: &Entry, w: i32, h: i32) {
    let s = &m.settings;
    let lang = s.lang;
    let (x, gap) = (met.margin, met.gap);
    let inner = w - 2 * met.margin;
    let bh = or(k.metric(M_BUTTON_H), met.touch_min);
    let lt = or(k.metric(M_LINE_TITLE), met.line_body * 3 / 2);
    let ls = or(k.metric(M_LINE_SMALL), met.line_body * 3 / 4);

    // Back, and the symbol beside it.
    let mut y = met.margin;
    let bw = k.button(HIT_BACK, x, y, 0, bh, ui(UiKey::Back, lang), "", STYLE_PLAIN).max(0);
    let sx = x + bw + gap;
    draw_symbol(k, e.symbol, sx, y, bh, x + inner - sx, (ROLE_LABEL, ROLE_SMALL), met.line_body / 3);
    y += bh + gap;

    let name = e.names[lang as usize];
    y += k.text(x, y, inner, 0, name, ROLE_BODY, WRAP);
    if name != e.names[0] {
        y += k.text(x, y, inner, 0, e.names[0], ROLE_SMALL, 0);
    }
    y += gap;

    let mut value = String::new();
    if e.truncated {
        value.push_str("≈ ");
    }
    if let Some(d) = parse(e.value) {
        value.push_str(&format(&d, s.notation, lang, true));
    }
    y += k.text(x, y, inner, 0, ui(UiKey::Value, lang), ROLE_CAPTION, 0);
    y += k.text(x, y, inner, 0, &value, ROLE_MONO, WRAP) + gap / 2;

    y += k.text(x, y, inner, 0, ui(UiKey::Uncertainty, lang), ROLE_CAPTION, 0);
    y += match parse(e.uncertainty) {
        Some(u) if !e.exact => k.text(x, y, inner, 0, &format(&u, s.notation, lang, true), ROLE_MONO, WRAP),
        _ => k.text(x, y, inner, 0, ui(UiKey::Exact, lang), ROLE_BODY, 0),
    } + gap / 2;

    // Unit and topic side by side (a dimensionless constant shows the topic alone).
    let half = (inner - gap) / 2;
    let mut cols: Vec<(&str, &str)> = Vec::new();
    if !e.unit.is_empty() {
        cols.push((ui(UiKey::Unit, lang), e.unit));
    }
    cols.push((ui(UiKey::Topic, lang), TOPICS[e.topic].names[lang as usize]));
    let mut y_end = y;
    for (i, (caption, text)) in cols.into_iter().enumerate() {
        let cx = x + i as i32 * (half + gap);
        let mut cy = y;
        cy += k.text(cx, cy, half, 0, caption, ROLE_CAPTION, 0);
        cy += k.text(cx, cy, half, 0, text, ROLE_BODY, FIT);
        y_end = y_end.max(cy);
    }
    y = y_end + gap;

    // The disclaimer at the foot: its lines estimated from its width, one spare for
    // the breaks; when the content reaches lower, it follows the content.
    let disc = ui(UiKey::Disclaimer, lang);
    let lines = k.measure_width(disc, ROLE_SMALL) / inner.max(1) + 2;
    let dy = y.max(h - met.margin - lines * ls);
    let dh = (h - met.margin - dy).max(ls);
    k.text(x, dy, inner, dh, disc, ROLE_SMALL, WRAP | TONE_MUTED);
}

fn draw_topics(k: &mut impl Kit, m: &Model, met: &Metrics, w: i32, h: i32) {
    let lang = m.settings.lang;
    let n = TOPICS.len() as i32 + 1;
    let rg = met.gap / 2;
    let rh = ((h - 2 * met.margin - (n - 1) * rg) / n).min(118).max(met.touch_min);
    let inner = w - 2 * met.margin;
    let mut y = met.margin;
    for i in 0..n {
        let topic = if i == 0 { None } else { Some(i as usize - 1) };
        let style = if topic == m.topic { STYLE_SELECTED } else { STYLE_PLAIN };
        k.row(HIT_TOPIC_ITEM_BASE + i, met.margin, y, inner, rh, "", topic_name(topic, lang), style);
        y += rh + rg;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::Notation;
    use crate::search::search;

    #[derive(Default)]
    struct Rec {
        cmds: usize,
        hits: usize,
        text_bytes: usize,
        texts: Vec<String>,
        /// Every `text` call: (string, top, bottom).
        boxes: Vec<(String, i32, i32)>,
        hit_ids: Vec<i32>,
        /// (string, role) of every `text` call.
        roles: Vec<(String, i32)>,
    }

    impl Rec {
        fn line(&self, role: i32) -> i32 {
            match role {
                ROLE_SMALL | ROLE_CAPTION | ROLE_MONO_SMALL => 42,
                ROLE_TITLE => 80,
                _ => 52,
            }
        }
        fn read(&mut self, s: &str) {
            assert!(s.len() <= 1024, "text over 1024 bytes: {s:?}");
            self.text_bytes += s.len();
        }
        fn draw_cmd(&mut self, id: i32) {
            self.cmds += 1;
            if id >= 0 {
                self.hits += 1;
            }
        }
    }

    impl Kit for Rec {
        fn metric(&mut self, id: i32) -> i32 {
            match id {
                M_LINE_BODY | M_LINE_MONO => 52,
                M_LINE_SMALL => 42,
                M_LINE_TITLE => 80,
                M_BUTTON_H => 96,
                M_FIELD_H => 112,
                M_TOUCH_MIN => 90,
                M_SELECT_H => 88,
                M_MARGIN => 50,
                M_GAP => 24,
                _ => -1,
            }
        }
        fn text(&mut self, _x: i32, y: i32, w: i32, h: i32, s: &str, role: i32, flags: i32) -> i32 {
            self.draw_cmd(-1);
            self.roles.push((s.to_string(), role));
            self.read(s);
            self.texts.push(s.to_string());
            let need = 24 * s.chars().count() as i32;
            let lines = if flags & WRAP != 0 { (need + w.max(1) - 1) / w.max(1) } else { 1 };
            let took = if h > 0 { h } else { lines.max(1) * self.line(role) };
            self.boxes.push((s.to_string(), y, y + took));
            took
        }
        fn measure_width(&mut self, s: &str, _role: i32) -> i32 {
            self.read(s);
            24 * s.chars().count() as i32
        }
        fn select(&mut self, id: i32, _x: i32, _y: i32, _w: i32, h: i32, caption: &str, value: &str) -> i32 {
            self.draw_cmd(id);
            self.read(caption);
            self.read(value);
            h
        }
        fn field(&mut self, id: i32, _x: i32, _y: i32, _w: i32, h: i32, _icon: &str, text: &str, hint: &str, _flags: i32) -> i32 {
            self.draw_cmd(id);
            self.read(text);
            self.read(hint);
            h
        }
        fn button(&mut self, id: i32, _x: i32, _y: i32, w: i32, _h: i32, label: &str, _icon: &str, _style: i32) -> i32 {
            self.draw_cmd(id);
            self.read(label);
            self.texts.push(label.to_string());
            if w > 0 { w } else { 24 * label.chars().count() as i32 + 60 }
        }
        fn row(&mut self, id: i32, _x: i32, _y: i32, _w: i32, h: i32, _icon: &str, label: &str, _style: i32) -> i32 {
            self.draw_cmd(id);
            self.read(label);
            self.texts.push(label.to_string());
            if h > 0 { h } else { 118 }
        }
        fn divider(&mut self, _x: i32, _y: i32, _w: i32) {
            self.draw_cmd(-1);
        }
        fn clip(&mut self, _x: i32, _y: i32, _w: i32, _h: i32) {
            self.draw_cmd(-1);
        }
        fn clip_clear(&mut self) {
            self.draw_cmd(-1);
        }
        fn hit(&mut self, id: i32, _x: i32, _y: i32, _w: i32, _h: i32) {
            // counted as a command too, to stay on the safe side
            self.draw_cmd(0);
            self.hit_ids.push(id);
        }
    }

    fn settings(lang: Lang, sig: Option<usize>) -> Settings {
        Settings { lang, notation: Notation::Power, sig }
    }

    fn model(s: Settings, query: &str) -> Model {
        let mut m = Model::new(s, &[]);
        m.query = query.to_string();
        m.results = search(query, None);
        m
    }

    fn idx(id: &str) -> usize {
        ENTRIES.iter().position(|e| e.id == id).unwrap()
    }

    fn rec(m: &Model, w: i32, h: i32) -> Rec {
        let mut r = Rec::default();
        draw(&mut r, m, w, h);
        r
    }

    fn check_limits(r: &Rec, ctx: &str) {
        assert!(r.cmds <= 512, "{} commands: {ctx}", r.cmds);
        assert!(r.hits <= 512, "{} hits: {ctx}", r.hits);
        assert!(r.text_bytes <= 16384, "{} text bytes: {ctx}", r.text_bytes);
        assert!(r.cmds > 0, "nothing drawn: {ctx}");
    }

    #[test]
    fn list_draws_planck() {
        let m = model(settings(Lang::It, Some(4)), "planck");
        let r = rec(&m, 1000, 1300);
        assert!(r.texts.iter().any(|t| t == "costante di Planck"), "{:?}", r.texts);
        assert!(r.texts.iter().any(|t| t.contains("6,626 × 10⁻³⁴")), "{:?}", r.texts);
    }

    #[test]
    fn limits_at_max_body() {
        for (w, h) in [(1274, 1650), (732, 814)] {
            for lang in Lang::ALL {
                let s = settings(lang, None);
                let mut m = model(s, "");
                for kb in [false, true] {
                    m.keyboard = kb;
                    for scroll in [0, 1000, 3000, 100000] {
                        m.scroll = scroll;
                        check_limits(&rec(&m, w, h), &format!("list kb={kb} scroll={scroll} {w}x{h}"));
                    }
                }
                m.keyboard = false;
                m.scroll = 0;
                for e in 0..ENTRIES.len() {
                    m.screen = Screen::Detail(e);
                    check_limits(&rec(&m, w, h), &format!("detail {} {w}x{h}", ENTRIES[e].id));
                }
                m.screen = Screen::TopicPicker;
                let r = rec(&m, w, h);
                check_limits(&r, &format!("topics {w}x{h}"));
                assert_eq!(r.hits, TOPICS.len() + 1);
            }
        }
    }

    fn planck_value(r: &Rec) -> String {
        // the row's value line follows its name
        let i = r.texts.iter().position(|t| t == "Planck constant").expect("planck row");
        r.texts[i + 1].clone()
    }

    #[test]
    fn approx_prefix() {
        let r = rec(&model(settings(Lang::En, Some(3)), "planck"), 1000, 1300);
        assert!(planck_value(&r).starts_with("≈ "), "{:?}", r.texts);
        let r = rec(&model(settings(Lang::En, None), "planck"), 1000, 1300);
        let v = planck_value(&r);
        assert!(v.starts_with("6.62607015 × 10⁻³⁴"), "{v:?}");
    }

    #[test]
    fn detail_exact() {
        let mut m = model(settings(Lang::En, Some(4)), "");
        m.screen = Screen::Detail(idx("planck"));
        let r = rec(&m, 1000, 1300);
        assert!(r.texts.iter().any(|t| t.contains("exact")), "{:?}", r.texts);
        assert!(r.texts.iter().any(|t| t.contains("6.626 070 15 × 10⁻³⁴")), "{:?}", r.texts);
    }

    #[test]
    fn clear_region_only_with_a_query() {
        let r = rec(&model(settings(Lang::En, Some(4)), ""), 1000, 1300);
        assert!(r.hit_ids.contains(&HIT_FIELD));
        assert!(!r.hit_ids.contains(&HIT_CLEAR), "{:?}", r.hit_ids);
        let r = rec(&model(settings(Lang::En, Some(4)), "planck"), 1000, 1300);
        assert!(r.hit_ids.contains(&HIT_FIELD));
        assert!(r.hit_ids.contains(&HIT_CLEAR));
    }

    #[test]
    fn detail_symbol_never_title_role() {
        let mut m = model(settings(Lang::En, Some(4)), "");
        for e in 0..ENTRIES.len() {
            m.screen = Screen::Detail(e);
            let r = rec(&m, 1000, 1300);
            assert!(r.roles.iter().all(|(_, role)| *role != ROLE_TITLE), "{}", ENTRIES[e].id);
        }
        m.screen = Screen::Detail(idx("planck"));
        let r = rec(&m, 1000, 1300);
        assert!(r.roles.iter().any(|(s, role)| s == "h" && *role == ROLE_LABEL), "{:?}", r.roles);
    }

    #[test]
    fn empty_results_message() {
        let r = rec(&model(settings(Lang::En, Some(4)), "zzzz"), 1000, 1300);
        assert!(r.texts.iter().any(|t| t == "No results"), "{:?}", r.texts);
    }

    #[test]
    fn detail_disclaimer_below_content() {
        for lang in Lang::ALL {
            let mut m = model(settings(lang, None), "");
            for e in 0..ENTRIES.len() {
                m.screen = Screen::Detail(e);
                let r = rec(&m, 1000, 1300);
                let disc = crate::data::ui(crate::data::UiKey::Disclaimer, lang);
                let d = r.boxes.iter().find(|b| b.0 == disc).expect("disclaimer drawn");
                let bottom = r.boxes.iter().filter(|b| b.0 != disc).map(|b| b.2).max().unwrap();
                assert!(bottom <= d.1, "{}: content to {bottom}, disclaimer at {}", ENTRIES[e].id, d.1);
                assert!(d.2 <= 1300, "{}", ENTRIES[e].id);
            }
        }
    }

    #[test]
    fn overscroll_still_draws_rows() {
        let mut m = model(settings(Lang::En, Some(4)), "");
        m.scroll = 1_000_000;
        let r = rec(&m, 1000, 1300);
        let disc = crate::data::ui(crate::data::UiKey::Disclaimer, Lang::En);
        assert!(r.texts.iter().any(|t| t == disc), "footer shown at the end");
        assert!(r.hits > 3, "rows drawn: {} hits", r.hits);
    }
}
