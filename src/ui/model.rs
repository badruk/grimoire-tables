//! UI state machine: screens, query, topic, scroll.

use super::layout::{key_for_hit, Key, Layout};
use super::*;
use crate::data::TOPICS;
use crate::search::{search, QUERY_MAX};
use crate::settings::Settings;
use crate::state_io::{decode_state, encode_state};

/// Rows of room below the last result for the disclaimer, so a long list
/// can be scrolled far enough to show it.
pub const FOOTER_ROWS: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    List,
    Detail(usize),
    TopicPicker,
}

pub struct Model {
    pub screen: Screen,
    pub topic: Option<usize>,
    pub query: String,
    pub keyboard: bool,
    pub scroll: i32,
    pub results: Vec<usize>,
    pub settings: Settings,
    pub dirty_state: bool,
}

impl Model {
    pub fn new(settings: Settings, saved: &[u8]) -> Model {
        let topic = decode_state(saved);
        Model {
            screen: Screen::List,
            topic,
            query: String::new(),
            keyboard: false,
            scroll: 0,
            results: search("", topic),
            settings,
            dirty_state: false,
        }
    }

    fn refresh(&mut self) {
        self.results = search(&self.query, self.topic);
        self.scroll = 0;
    }

    pub fn tap(&mut self, hit: i32, _layout: &Layout) -> bool {
        match self.screen {
            Screen::Detail(_) => {
                if hit == HIT_BACK {
                    self.screen = Screen::List;
                    true
                } else {
                    false
                }
            }
            Screen::TopicPicker => {
                let i = hit - HIT_TOPIC_ITEM_BASE;
                if i < 0 || i as usize > TOPICS.len() {
                    return false;
                }
                self.topic = if i == 0 { None } else { Some(i as usize - 1) };
                self.dirty_state = true;
                self.screen = Screen::List;
                self.refresh();
                true
            }
            Screen::List => self.tap_list(hit),
        }
    }

    fn tap_list(&mut self, hit: i32) -> bool {
        match hit {
            HIT_TOPIC => {
                self.keyboard = false;
                self.screen = Screen::TopicPicker;
                true
            }
            HIT_FIELD => {
                let changed = !self.keyboard;
                self.keyboard = true;
                changed
            }
            HIT_CLEAR => {
                if self.query.is_empty() {
                    return false;
                }
                self.query.clear();
                self.refresh();
                true
            }
            h if h >= HIT_ROW_BASE && h < HIT_TOPIC_ITEM_BASE => {
                if self.keyboard {
                    self.keyboard = false;
                    return true;
                }
                match self.results.get((h - HIT_ROW_BASE) as usize) {
                    Some(&e) => {
                        self.screen = Screen::Detail(e);
                        true
                    }
                    None => false,
                }
            }
            h if self.keyboard => match key_for_hit(h) {
                Some(Key::Char(c)) => {
                    if self.query.chars().count() >= QUERY_MAX {
                        return false;
                    }
                    self.query.push(c);
                    self.refresh();
                    true
                }
                Some(Key::Space) => {
                    if self.query.is_empty() || self.query.chars().count() >= QUERY_MAX {
                        return false;
                    }
                    self.query.push(' ');
                    self.refresh();
                    true
                }
                Some(Key::Backspace) => {
                    if self.query.pop().is_none() {
                        return false;
                    }
                    self.refresh();
                    true
                }
                Some(Key::Done) => {
                    self.keyboard = false;
                    true
                }
                None => false,
            },
            _ => false,
        }
    }

    /// The farthest the list scrolls: its rows and the footer's room past the list's height.
    pub fn max_scroll(&self, layout: &Layout) -> i32 {
        let n = self.results.len() as i32;
        let content = if n == 0 { 0 } else { (n + FOOTER_ROWS) * layout.row_h };
        (content - layout.list.h).max(0)
    }

    pub fn drag(&mut self, dy: i32, layout: &Layout) -> bool {
        if self.screen != Screen::List {
            return false;
        }
        let max = self.max_scroll(layout);
        // (a stale scroll from a taller list, keyboard just closed: start from the real end)
        let from = self.scroll.min(max);
        let new = (from - dy).clamp(0, max);
        let changed = new != self.scroll;
        self.scroll = new;
        changed
    }

    pub fn set_settings(&mut self, s: Settings) -> bool {
        if s == self.settings {
            return false;
        }
        self.settings = s;
        true
    }

    pub fn saved_state(&mut self) -> Option<Vec<u8>> {
        if !self.dirty_state {
            return None;
        }
        self.dirty_state = false;
        Some(encode_state(self.topic))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::layout::{hit_for_key, layout, Metrics};

    fn lay() -> Layout {
        let m = Metrics { margin: 50, gap: 24, select_h: 88, field_h: 112, line_body: 52, line_mono: 52, touch_min: 90 };
        layout(732, 814, &m, false)
    }

    fn model() -> Model {
        Model::new(Settings::default(), &[])
    }

    fn type_str(m: &mut Model, s: &str) {
        let l = lay();
        for c in s.chars() {
            m.tap(hit_for_key(Key::Char(c)), &l);
        }
    }

    #[test]
    fn typing_filters() {
        let l = lay();
        let mut m = model();
        assert!(m.tap(HIT_FIELD, &l));
        assert!(m.keyboard);
        type_str(&mut m, "planck");
        assert_eq!(m.query, "planck");
        let planck = crate::data::ENTRIES.iter().position(|e| e.id == "planck");
        assert!(planck.is_some_and(|p| m.results.contains(&p)));
        assert!(m.results.len() < crate::data::ENTRIES.len());
        let c = crate::data::ENTRIES.iter().position(|e| e.id == "speed_of_light").unwrap();
        assert!(!m.results.contains(&c));
        m.tap(hit_for_key(Key::Backspace), &l);
        assert_eq!(m.query, "planc");
        m.tap(hit_for_key(Key::Done), &l);
        assert!(!m.keyboard);
        assert_eq!(m.query, "planc");
    }

    #[test]
    fn no_results_shows_message_and_resets_scroll() {
        let l = lay();
        let mut m = model();
        m.tap(HIT_FIELD, &l);
        m.scroll = 500;
        type_str(&mut m, "zzzz");
        assert!(m.results.is_empty());
        assert_eq!(m.scroll, 0);
    }

    #[test]
    fn row_tap_with_keyboard_only_closes() {
        let l = lay();
        let mut m = model();
        m.tap(HIT_FIELD, &l);
        m.tap(HIT_ROW_BASE, &l);
        assert!(!m.keyboard);
        assert_eq!(m.screen, Screen::List);
        m.tap(HIT_ROW_BASE, &l);
        assert_eq!(m.screen, Screen::Detail(m.results[0]));
        m.tap(HIT_BACK, &l);
        assert_eq!(m.screen, Screen::List);
    }

    #[test]
    fn drag_clamps_and_does_not_open_detail() {
        let l = lay();
        let mut m = model();
        // room for the disclaimer below the last row
        let max = ((m.results.len() as i32 + FOOTER_ROWS) * l.row_h - l.list.h).max(0);
        assert!(max > 0);
        m.drag(-100000, &l);
        assert_eq!(m.scroll, max);
        m.drag(100000, &l);
        assert_eq!(m.scroll, 0);
        assert_eq!(m.screen, Screen::List);
    }

    #[test]
    fn upward_drag_works_after_keyboard_closes() {
        let m_ = Metrics { margin: 50, gap: 24, select_h: 88, field_h: 112, line_body: 52, line_mono: 52, touch_min: 90 };
        let with_kb = layout(732, 814, &m_, true);
        let without = lay();
        let mut m = model();
        m.tap(HIT_FIELD, &without);
        m.drag(-1_000_000, &with_kb);
        assert_eq!(m.scroll, m.max_scroll(&with_kb));
        assert!(m.max_scroll(&with_kb) > m.max_scroll(&without));
        m.tap(HIT_ROW_BASE, &without); // closes the keyboard
        assert!(!m.keyboard);
        assert!(m.drag(30, &without), "upward drag must move the content");
        assert_eq!(m.scroll, m.max_scroll(&without) - 30);
    }

    #[test]
    fn clear_empties_query() {
        let l = lay();
        let mut m = model();
        m.tap(HIT_FIELD, &l);
        type_str(&mut m, "planck");
        assert!(m.tap(HIT_CLEAR, &l));
        assert_eq!(m.query, "");
        assert_eq!(m.results.len(), crate::data::ENTRIES.len());
        assert!(!m.tap(HIT_CLEAR, &l));
    }

    #[test]
    fn topic_pick_saves_state() {
        let l = lay();
        let mut m = model();
        assert_eq!(m.saved_state(), None);
        m.scroll = 40;
        assert!(m.tap(HIT_TOPIC, &l));
        assert_eq!(m.screen, Screen::TopicPicker);
        assert!(m.tap(HIT_TOPIC_ITEM_BASE + 3, &l));
        assert_eq!(m.topic, Some(2));
        assert_eq!(m.screen, Screen::List);
        assert_eq!(m.scroll, 0);
        assert_eq!(m.saved_state(), Some(encode_state(Some(2))));
        assert_eq!(m.saved_state(), None);
        let m2 = Model::new(Settings::default(), &encode_state(Some(2)));
        assert_eq!(m2.topic, Some(2));
        assert!(m2.results.len() < model().results.len());
    }

    #[test]
    fn query_capped() {
        let l = lay();
        let mut m = model();
        m.tap(HIT_FIELD, &l);
        type_str(&mut m, &"a".repeat(40));
        assert_eq!(m.query.chars().count(), 32);
    }

    #[test]
    fn unknown_hits_ignored() {
        let l = lay();
        let mut m = model();
        assert!(!m.tap(9999, &l));
        assert!(!m.tap(hit_for_key(Key::Char('a')), &l)); // keyboard closed
        m.tap(HIT_TOPIC, &l);
        assert!(!m.tap(HIT_BACK, &l));
        assert!(!m.tap(HIT_TOPIC_ITEM_BASE + 9999, &l));
        assert_eq!(m.screen, Screen::TopicPicker);
    }
}
