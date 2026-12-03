//! Tables: CODATA physical constants widget for Grimoire.

pub mod data;
pub mod number;
pub mod settings;
pub mod search;
pub mod state_io;
pub mod symbol;
pub mod ui;

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn widget_draw(_width: i32, _height: i32, _scale_milli: i32) {}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn widget_tap(_hit_id: i32) {}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn kit_event(_kind: i32, _id: i32, _a: i32, _b: i32, _c: i32) -> i32 {
    0
}
