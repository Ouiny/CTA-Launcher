//! A Windows notification from the launcher: an icon in the taskbar's corner
//! for the time its message shows, which Windows 10 and 11 display as a toast.

use std::ffi::c_void;

type Handle = *mut c_void;

#[repr(C)]
struct IconData {
    size: u32,
    window: Handle,
    id: u32,
    flags: u32,
    callback: u32,
    icon: Handle,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid: [u8; 16],
    balloon_icon: Handle,
}

#[link(name = "shell32", kind = "raw-dylib")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const IconData) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn SendMessageW(window: Handle, message: u32, w: usize, l: isize) -> isize;
    fn GetClassLongPtrW(window: Handle, index: i32) -> usize;
    fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
}

const ADD: u32 = 0;
const DELETE: u32 = 2;
/// This launcher's one icon in the corner.
const ID: u32 = 0x4354;
/// How long the icon stays: Windows withdraws the message with it.
const SHOWN: std::time::Duration = std::time::Duration::from_secs(12);

fn put(into: &mut [u16], text: &str) {
    let room = into.len() - 1;
    for (slot, unit) in into.iter_mut().zip(text.encode_utf16().take(room)) {
        *slot = unit;
    }
}

/// Shows `text` under `title` as a notification of the window `window`.
pub fn show(window: isize, title: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    let window = window as Handle;
    // SAFETY: plain calls on this process's own window; the structure is
    // whole, sized as its first field says, and outlives each call.
    unsafe {
        // The window's own icon (WM_GETICON, the big one), else its class's, else Windows' default.
        let mut icon = SendMessageW(window, 0x7F, 1, 0) as Handle;
        if icon.is_null() {
            icon = GetClassLongPtrW(window, -14) as Handle;
        }
        if icon.is_null() {
            icon = LoadIconW(std::ptr::null_mut(), 32512 as *const u16);
        }
        let mut data: IconData = std::mem::zeroed();
        data.size = std::mem::size_of::<IconData>() as u32;
        data.window = window;
        data.id = ID;
        // An icon, a tip, a message.
        data.flags = 0x2 | 0x4 | 0x10;
        data.icon = icon;
        data.balloon_icon = icon;
        // The message's picture is the icon given, in its large size.
        data.info_flags = 0x4 | 0x20;
        put(&mut data.tip, title);
        put(&mut data.info_title, title);
        put(&mut data.info, text);
        // One left by an earlier message still showing.
        Shell_NotifyIconW(DELETE, &data);
        Shell_NotifyIconW(ADD, &data);
    }
    let window = window as isize;
    std::thread::spawn(move || {
        std::thread::sleep(SHOWN);
        // SAFETY: as above; only the window and the id are read to remove it.
        unsafe {
            let mut data: IconData = std::mem::zeroed();
            data.size = std::mem::size_of::<IconData>() as u32;
            data.window = window as Handle;
            data.id = ID;
            Shell_NotifyIconW(DELETE, &data);
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_structure_is_the_size_windows_expects() {
        assert_eq!(std::mem::size_of::<super::IconData>(), 976);
    }
}
