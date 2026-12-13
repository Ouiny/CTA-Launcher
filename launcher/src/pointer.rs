//! Windows' arrow drawn again over the launcher. After a trip of the pointer
//! to another screen, a picture of the arrow could stay at one place on the
//! launcher's screen while the pointer itself still moved (the page now draws
//! its own pointer by default, `display.own_pointer`). On a change only, the
//! launcher taking the front or the pointer coming back onto its screen, the
//! pointer is moved one pixel and back, so the window under it is asked for
//! its pointer again and the screen's driver is given a new position.
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;

type HANDLE = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetCursorPos(at: *mut Point) -> i32;
    fn MonitorFromPoint(at: Point, flags: u32) -> HANDLE;
    fn MonitorFromWindow(window: HANDLE, flags: u32) -> HANDLE;
    fn SetCursorPos(x: i32, y: i32) -> i32;
}

/// The launcher's window, set by [`start`].
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Whether the pointer is over the launcher's screen, and where it is.
fn on_launcher(window: HANDLE) -> Option<Point> {
    let mut at = Point::default();
    // SAFETY: plain queries; `at` outlives the call. MONITOR_DEFAULTTONEAREST.
    unsafe { (!window.is_null() && GetCursorPos(&mut at) != 0 && MonitorFromPoint(at, 2) == MonitorFromWindow(window, 2)).then_some(at) }
}

/// The arrow drawn again where the pointer is, when it is over the launcher's screen.
pub fn refresh_pointer() {
    let Some(at) = on_launcher(WINDOW.load(Ordering::SeqCst) as HANDLE) else { return };
    let (x, y) = nudge(at);
    // SAFETY: plain moves of the pointer.
    unsafe {
        SetCursorPos(x, y);
        SetCursorPos(at.x, at.y);
    }
}

/// The place one pixel away the pointer is moved to: up, or down at the top.
fn nudge(at: Point) -> (i32, i32) {
    (at.x, if at.y > 0 { at.y - 1 } else { at.y + 1 })
}

/// Keeps `window` for [`refresh_pointer`], and looks four times a second
/// (two queries) whether the pointer came back onto its screen.
pub fn start(window: isize) {
    WINDOW.store(window, Ordering::SeqCst);
    std::thread::spawn(move || {
        let mut was = on_launcher(window as HANDLE).is_some();
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let now = on_launcher(window as HANDLE).is_some();
            if now && !was {
                refresh_pointer();
            }
            was = now;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nudge_stays_on_the_screen() {
        assert_eq!(nudge(Point { x: 5, y: 0 }), (5, 1));
        assert_eq!(nudge(Point { x: 5, y: 900 }), (5, 899));
        assert_eq!(nudge(Point { x: -1920, y: -10 }), (-1920, -9));
    }
}
