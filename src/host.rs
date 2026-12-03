//! Grimoire's imports (`grimoire_kit`, `grimoire`) and the `Kit` they make.

use crate::kit::Kit;

mod kit_ffi {
    #[link(wasm_import_module = "grimoire_kit")]
    extern "C" {
        pub fn metric(id: i32) -> i32;
        pub fn text(x: i32, y: i32, w: i32, h: i32, ptr: i32, len: i32, role: i32, flags: i32) -> i32;
        pub fn measure_width(ptr: i32, len: i32, role: i32) -> i32;
        pub fn button(id: i32, x: i32, y: i32, w: i32, h: i32, lp: i32, ll: i32, ip: i32, il: i32, style: i32) -> i32;
        pub fn row(id: i32, x: i32, y: i32, w: i32, h: i32, ip: i32, il: i32, lp: i32, ll: i32, style: i32, switch: i32) -> i32;
        pub fn field(id: i32, x: i32, y: i32, w: i32, h: i32, ip: i32, il: i32, tp: i32, tl: i32, hp: i32, hl: i32, flags: i32) -> i32;
        pub fn select(id: i32, x: i32, y: i32, w: i32, h: i32, cp: i32, cl: i32, vp: i32, vl: i32) -> i32;
        pub fn divider(x: i32, y: i32, w: i32);
        pub fn clip(x: i32, y: i32, w: i32, h: i32);
        pub fn clip_clear();
        pub fn hit(id: i32, x: i32, y: i32, w: i32, h: i32);
        pub fn event_points(ptr: i32, cap: i32) -> i32;
    }
}

mod host_ffi {
    #[link(wasm_import_module = "grimoire")]
    extern "C" {
        pub fn status(ptr: i32, len: i32);
        pub fn setting(key_ptr: i32, key_len: i32, out_ptr: i32, out_cap: i32) -> i32;
        pub fn state_get(ptr: i32, cap: i32) -> i32;
        pub fn state_set(ptr: i32, len: i32);
    }
}

fn ptr(s: &str) -> (i32, i32) {
    (s.as_ptr() as i32, s.len() as i32)
}

pub struct HostKit;

impl Kit for HostKit {
    fn metric(&mut self, id: i32) -> i32 {
        unsafe { kit_ffi::metric(id) }
    }
    fn text(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, role: i32, flags: i32) -> i32 {
        let (p, l) = ptr(s);
        unsafe { kit_ffi::text(x, y, w, h, p, l, role, flags) }
    }
    fn measure_width(&mut self, s: &str, role: i32) -> i32 {
        let (p, l) = ptr(s);
        unsafe { kit_ffi::measure_width(p, l, role) }
    }
    fn select(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, caption: &str, value: &str) -> i32 {
        let ((cp, cl), (vp, vl)) = (ptr(caption), ptr(value));
        unsafe { kit_ffi::select(id, x, y, w, h, cp, cl, vp, vl) }
    }
    fn field(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, icon: &str, text: &str, hint: &str, flags: i32) -> i32 {
        let ((ip, il), (tp, tl), (hp, hl)) = (ptr(icon), ptr(text), ptr(hint));
        unsafe { kit_ffi::field(id, x, y, w, h, ip, il, tp, tl, hp, hl, flags) }
    }
    fn button(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, label: &str, icon: &str, style: i32) -> i32 {
        let ((lp, ll), (ip, il)) = (ptr(label), ptr(icon));
        unsafe { kit_ffi::button(id, x, y, w, h, lp, ll, ip, il, style) }
    }
    fn row(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32, icon: &str, label: &str, style: i32) -> i32 {
        let ((ip, il), (lp, ll)) = (ptr(icon), ptr(label));
        unsafe { kit_ffi::row(id, x, y, w, h, ip, il, lp, ll, style, -1) }
    }
    fn divider(&mut self, x: i32, y: i32, w: i32) {
        unsafe { kit_ffi::divider(x, y, w) }
    }
    fn clip(&mut self, x: i32, y: i32, w: i32, h: i32) {
        unsafe { kit_ffi::clip(x, y, w, h) }
    }
    fn clip_clear(&mut self) {
        unsafe { kit_ffi::clip_clear() }
    }
    fn hit(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32) {
        unsafe { kit_ffi::hit(id, x, y, w, h) }
    }
}

/// The newest y of the DRAG_MOVE being handled, if it has points.
pub fn newest_drag_y() -> Option<i32> {
    static mut POINTS: [i32; 512] = [0; 512];
    unsafe {
        let buf = core::ptr::addr_of_mut!(POINTS);
        let n = kit_ffi::event_points(buf as i32, 512 * 4);
        if n <= 0 {
            return None;
        }
        let n = (n as usize).min(256);
        Some((*buf)[2 * (n - 1) + 1])
    }
}

/// One saved setting's value.
pub fn setting(key: &str) -> Option<String> {
    let mut out = [0u8; 64];
    let (kp, kl) = ptr(key);
    let n = unsafe { host_ffi::setting(kp, kl, out.as_mut_ptr() as i32, out.len() as i32) };
    if n <= 0 {
        return None;
    }
    let n = (n as usize).min(out.len());
    core::str::from_utf8(&out[..n]).ok().map(str::to_string)
}

pub fn state_get() -> Vec<u8> {
    let mut buf = vec![0u8; 256];
    let n = unsafe { host_ffi::state_get(buf.as_mut_ptr() as i32, buf.len() as i32) };
    buf.truncate(n.clamp(0, 256) as usize);
    buf
}

pub fn state_set(bytes: &[u8]) {
    unsafe { host_ffi::state_set(bytes.as_ptr() as i32, bytes.len() as i32) }
}

pub fn status(s: &str) {
    let s = &s[..floor_char_boundary(s, 256)];
    let (p, l) = ptr(s);
    unsafe { host_ffi::status(p, l) }
}

fn floor_char_boundary(s: &str, max: usize) -> usize {
    let mut i = s.len().min(max);
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}
