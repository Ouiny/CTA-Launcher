//! The card shown over the game when it unlocks an achievement: a small
//! window of its own at the top of the screen, always on top, that never
//! takes the keyboard from the game and lets the mouse through.

use std::ffi::c_void;
use tao::dpi::{PhysicalPosition, PhysicalSize};
use tao::event_loop::EventLoopWindowTarget;
use tao::monitor::MonitorHandle;
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{Window, WindowBuilder};

/// The card's page.
pub const HTML: &str = include_str!("../ui/toast.html");

/// The window's size at 100 % scaling: the card and the room its shadow needs.
const SIZE: (f64, f64) = (520.0, 124.0);

const GWL_EXSTYLE: i32 = -20;
const WS_EX_NOACTIVATE: isize = 0x0800_0000;
const WS_EX_TOOLWINDOW: isize = 0x80;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
/// `HWND_TOPMOST`.
const TOPMOST: isize = -1;
const SWP_NOSIZE: u32 = 0x1;
const SWP_NOMOVE: u32 = 0x2;
const SWP_NOACTIVATE: u32 = 0x10;

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetWindowLongPtrW(window: *mut c_void, index: i32) -> isize;
    fn SetWindowLongPtrW(window: *mut c_void, index: i32, value: isize) -> isize;
    fn ShowWindow(window: *mut c_void, how: i32) -> i32;
    fn SetWindowPos(window: *mut c_void, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn SetWindowDisplayAffinity(window: *mut c_void, affinity: u32) -> i32;
}

/// Left out of every copy of the screen (Windows 10 2004 and later): a
/// picture of the game taken while a card shows does not have the card in it.
const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;
const DWMWCP_DONOTROUND: u32 = 1;

#[link(name = "dwmapi", kind = "raw-dylib")]
extern "system" {
    fn DwmSetWindowAttribute(window: *mut c_void, attribute: u32, value: *const c_void, size: u32) -> i32;
}

/// Where the window goes on a screen at `at` of `size` pixels, scaled by
/// `scale`: its size, and its place at the top, in the middle.
fn place(at: (i32, i32), size: (u32, u32), scale: f64) -> ((u32, u32), (i32, i32)) {
    let w = ((SIZE.0 * scale).round() as u32).min(size.0);
    let h = ((SIZE.1 * scale).round() as u32).min(size.1);
    let x = at.0 + (size.0 as i32 - w as i32) / 2;
    let y = at.1 + (f64::from(size.1) * 0.04).round() as i32;
    ((w, h), (x, y))
}

/// The window, hidden: without a frame, see-through, on top, off the
/// taskbar, never the active one, the mouse passing through it.
pub fn window<T>(target: &EventLoopWindowTarget<T>) -> Option<Window> {
    let window = WindowBuilder::new()
        .with_title("Claude Theft Auto")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top(true)
        .with_resizable(false)
        .with_visible(false)
        .with_focused(false)
        .with_skip_taskbar(true)
        .with_undecorated_shadow(false)
        .build(target)
        .ok()?;
    let _ = window.set_ignore_cursor_events(true);
    let hwnd = window.hwnd() as *mut c_void;
    // SAFETY: the window just made, on its own thread.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW);
        // No line around the window (Windows 11 draws one) and square corners
        // of its own: only the card shows.
        DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, std::ptr::from_ref(&DWMWA_COLOR_NONE).cast(), 4);
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, std::ptr::from_ref(&DWMWCP_DONOTROUND).cast(), 4);
        SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
    }
    Some(window)
}

/// Shown at the top of `screen`, over everything, without becoming the
/// active window: the game keeps the keyboard and the pad.
pub fn show(window: &Window, screen: Option<MonitorHandle>) {
    if let Some(m) = screen {
        let ((w, h), (x, y)) = place((m.position().x, m.position().y), (m.size().width, m.size().height), m.scale_factor());
        window.set_inner_size(PhysicalSize::new(w, h));
        window.set_outer_position(PhysicalPosition::new(x, y));
    }
    let hwnd = window.hwnd() as *mut c_void;
    // SAFETY: plain calls on the launcher's own window.
    unsafe {
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetWindowPos(hwnd, TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

/// Put away once the card has left.
pub fn hide(window: &Window) {
    // SAFETY: a plain call on the launcher's own window.
    unsafe {
        ShowWindow(window.hwnd() as *mut c_void, SW_HIDE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_sits_at_the_top_in_the_middle_of_its_screen() {
        // His screen, 100 %: centred, 4 % down.
        assert_eq!(place((0, 0), (3440, 1440), 1.0), ((520, 124), (1460, 58)));
        // A second screen to the left, at 150 %.
        assert_eq!(place((-1920, 0), (1920, 1080), 1.5), ((780, 186), (-1350, 43)));
        // Never wider than a small screen.
        assert_eq!(place((0, 0), (400, 300), 1.0).0, (400, 124));
    }
}
