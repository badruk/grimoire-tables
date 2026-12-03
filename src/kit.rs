//! The subset of Grimoire's `grimoire_kit` the widget draws with, as a trait so
//! drawing can be tested off the device.

pub const ROLE_BODY: i32 = 0;
pub const ROLE_SMALL: i32 = 1;
pub const ROLE_LABEL: i32 = 2;
pub const ROLE_CAPTION: i32 = 3;
pub const ROLE_TITLE: i32 = 4;
pub const ROLE_MONO: i32 = 5;
pub const ROLE_MONO_SMALL: i32 = 6;

pub const ALIGN_CENTER: i32 = 1;
pub const WRAP: i32 = 4;
pub const FIT: i32 = 8;
pub const TONE_MUTED: i32 = 1 << 4;

pub const STYLE_PLAIN: i32 = 0;
pub const STYLE_SELECTED: i32 = 1;

// Metric ids (KIT.md, Metrics).
pub const M_LINE_BODY: i32 = 5;
pub const M_LINE_SMALL: i32 = 6;
pub const M_LINE_TITLE: i32 = 7;
pub const M_LINE_MONO: i32 = 9;
pub const M_BUTTON_H: i32 = 12;
pub const M_FIELD_H: i32 = 14;
pub const M_TOUCH_MIN: i32 = 17;
pub const M_SELECT_H: i32 = 19;
pub const M_MARGIN: i32 = 20;
pub const M_GAP: i32 = 21;

pub trait Kit {
    fn metric(&mut self, id: i32) -> i32;
    fn text(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, role: i32, flags: i32) -> i32;
    fn measure_width(&mut self, s: &str, role: i32) -> i32;
    fn select(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, caption: &str, value: &str) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn field(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, icon: &str, text: &str, hint: &str, flags: i32) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn button(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, label: &str, icon: &str, style: i32) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn row(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, icon: &str, label: &str, style: i32) -> i32;
    fn divider(&mut self, x: i32, y: i32, w: i32);
    fn clip(&mut self, x: i32, y: i32, w: i32, h: i32);
    fn clip_clear(&mut self);
    fn hit(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32);
}
