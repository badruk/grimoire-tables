//! Tables: CODATA physical constants widget for Grimoire.

pub mod data;
pub mod kit;
pub mod number;
pub mod settings;
pub mod search;
pub mod state_io;
pub mod symbol;
pub mod ui;

#[cfg(target_arch = "wasm32")]
mod host;

use ui::model::{Model, Screen};

/// The line the headless probe reads: `<screen> <results> <query>`.
pub fn status_line(m: &Model) -> String {
    let screen = match m.screen {
        Screen::List => "list",
        Screen::Detail(_) => "detail",
        Screen::TopicPicker => "topics",
    };
    format!("{screen} {} {}", m.results.len(), m.query)
}

#[cfg(target_arch = "wasm32")]
mod app {
    use crate::host::{self, HostKit};
    use crate::settings::settings_from;
    use crate::ui::draw::{draw, metrics};
    use crate::ui::layout::{layout, Layout};
    use crate::ui::model::Model;

    const TAP: i32 = 1;
    const PRESS: i32 = 2;
    const DRAG_START: i32 = 3;
    const DRAG_MOVE: i32 = 4;
    const DRAG_END: i32 = 5;
    const SETTINGS: i32 = 9;

    struct App {
        model: Model,
        size: (i32, i32),
        /// The last layout and the (width, height, keyboard) it was made for.
        layout: Option<((i32, i32, bool), Layout)>,
        drag_y: Option<i32>,
    }

    static mut APP: Option<App> = None;

    fn app() -> &'static mut App {
        // Single-threaded: the host calls one export at a time.
        unsafe {
            (*core::ptr::addr_of_mut!(APP)).get_or_insert_with(|| App {
                model: Model::new(settings_from(host::setting), &host::state_get()),
                size: (0, 0),
                layout: None,
                drag_y: None,
            })
        }
    }

    impl App {
        /// The layout for the last drawn size and the current keyboard; `None` before a draw.
        fn layout(&mut self) -> Option<&Layout> {
            let (w, h) = self.size;
            if w <= 0 || h <= 0 {
                return None;
            }
            let key = (w, h, self.model.keyboard);
            if self.layout.as_ref().map(|(k, _)| *k) != Some(key) {
                let met = metrics(&mut HostKit);
                self.layout = Some((key, layout(w, h, &met, self.model.keyboard)));
            }
            self.layout.as_ref().map(|(_, l)| l)
        }

        fn tap(&mut self, id: i32) -> bool {
            let Some(l) = self.layout().cloned() else { return false };
            self.model.tap(id, &l)
        }

        fn drag_to(&mut self, y: i32) -> bool {
            let Some(last) = self.drag_y else { return false };
            self.drag_y = Some(y);
            let Some(l) = self.layout().cloned() else { return false };
            self.model.drag(y - last, &l)
        }

        /// Saves the state when it changed, and updates the status line.
        fn after(&mut self) {
            if let Some(bytes) = self.model.saved_state() {
                host::state_set(&bytes);
            }
            host::status(&crate::status_line(&self.model));
        }
    }

    #[no_mangle]
    pub extern "C" fn widget_draw(width: i32, height: i32, _scale_milli: i32) {
        let a = app();
        a.size = (width, height);
        draw(&mut HostKit, &a.model, width, height);
        a.after();
    }

    #[no_mangle]
    pub extern "C" fn widget_tap(hit_id: i32) {
        let a = app();
        a.tap(hit_id);
        a.after();
    }

    #[no_mangle]
    pub extern "C" fn kit_event(kind: i32, id: i32, _a: i32, b: i32, _c: i32) -> i32 {
        let a = app();
        let changed = match kind {
            // a pen held past the long-press time on e-ink is still a tap
            TAP | PRESS => a.tap(id),
            DRAG_START => {
                a.drag_y = Some(b);
                false
            }
            DRAG_MOVE => {
                let y = host::newest_drag_y().unwrap_or(b);
                a.drag_to(y)
            }
            DRAG_END => {
                a.drag_y = None;
                false
            }
            SETTINGS => a.model.set_settings(settings_from(host::setting)),
            _ => return 0,
        };
        a.after();
        changed as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn status_reports_screen_results_query() {
        let mut m = Model::new(Settings::default(), &[]);
        let n = m.results.len();
        assert_eq!(status_line(&m), format!("list {n} "));
        m.query = "planck".into();
        m.results = search::search("planck", None);
        assert_eq!(status_line(&m), format!("list {} planck", m.results.len()));
        m.screen = Screen::Detail(0);
        assert!(status_line(&m).starts_with("detail "));
        m.screen = Screen::TopicPicker;
        assert!(status_line(&m).starts_with("topics "));
    }

    /// The headless scenario (tests/headless/tables.qs) expects this many results for "planck".
    #[test]
    fn planck_count() {
        assert_eq!(search::search("planck", None).len(), 6);
    }
}
