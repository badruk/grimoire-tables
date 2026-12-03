//! Widget UI: pure state (`model`) and geometry (`layout`), no drawing.

pub mod draw;
pub mod layout;
pub mod model;

pub const HIT_TOPIC: i32 = 1;
pub const HIT_FIELD: i32 = 2;
pub const HIT_CLEAR: i32 = 3;
pub const HIT_BACK: i32 = 4;
pub const HIT_KEY_BASE: i32 = 100;
pub const HIT_ROW_BASE: i32 = 1000;
pub const HIT_TOPIC_ITEM_BASE: i32 = 2000;
