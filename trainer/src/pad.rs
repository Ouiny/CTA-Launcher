//! The controller in the menu: the cross moves, one button says yes, one goes back, both sticks pressed
//! together open and close it. Read beside the game, which goes on reading its own way: an Xbox pad
//! through Windows (`XInputGetState`), a PlayStation one (DualSense, DualSense Edge, DualShock 4) from
//! the reports it sends, by cable or Bluetooth. Nothing is written to a pad.

use std::sync::atomic::{AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::Input::{GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RID_DEVICE_INFO, RIDI_DEVICEINFO, RIDI_DEVICENAME, RIM_TYPEHID};

/// What is held, in the order of the menu's keys: up, down, left, right, yes, back; then open.
pub const UP: u32 = 1;
pub const DOWN: u32 = 2;
pub const LEFT: u32 = 4;
pub const RIGHT: u32 = 8;
pub const YES: u32 = 16;
pub const BACK: u32 = 32;
pub const OPEN: u32 = 64;

/// What the PlayStation pad last said.
static SONY: AtomicU32 = AtomicU32::new(0);
/// The PlayStation pad being read (its product), 0 before one is, `u32::MAX` for one seen that could not be opened.
pub static SONY_READ: AtomicU32 = AtomicU32::new(0);

const SONY_VENDOR: u32 = 0x054C;
const DUALSENSE: [u32; 2] = [0x0CE6, 0x0DF2];
const DUALSHOCK4: [u32; 3] = [0x05C4, 0x09CC, 0x0BA0];

/// The cross of a PlayStation pad: 0 is up, then clockwise by eighths; 8 and over, nothing.
fn hat(h: u8) -> u32 {
    match h & 0x0F {
        0 => UP,
        1 => UP | RIGHT,
        2 => RIGHT,
        3 => DOWN | RIGHT,
        4 => DOWN,
        5 => DOWN | LEFT,
        6 => LEFT,
        7 => UP | LEFT,
        _ => 0,
    }
}

/// The two bytes of buttons: the cross and the four shapes, then the shoulders and the sticks.
fn sony_bytes(b0: u8, b1: u8) -> u32 {
    let mut m = hat(b0);
    if b0 & 0x20 != 0 {
        m |= YES;
    }
    if b0 & 0x40 != 0 {
        m |= BACK;
    }
    if b1 & 0xC0 == 0xC0 {
        m |= OPEN;
    }
    m
}

/// What a report of a PlayStation pad holds, by the pad (`product`) and the report's own number and length:
/// a DualSense by cable (report 1, 64 bytes) or Bluetooth (report 0x31, or the short report 1 it sends at
/// first), a DualShock 4 by cable (report 1) or Bluetooth (report 0x11). None for any other report.
pub fn sony(product: u32, r: &[u8]) -> Option<u32> {
    let at = |i: usize| Some(sony_bytes(*r.get(i)?, *r.get(i + 1)?));
    match (DUALSENSE.contains(&product), *r.first()?) {
        (true, 0x31) => at(9),
        (true, 0x01) if r.len() == 64 => at(8),
        (true, 0x01) => at(5),
        (false, 0x01) => at(5),
        (false, 0x11) => at(7),
        _ => None,
    }
}

/// What an Xbox pad's buttons hold (`XINPUT_GAMEPAD.wButtons`).
pub fn xbox(buttons: u16) -> u32 {
    let b = |bit: u16, what: u32| if buttons & bit != 0 { what } else { 0 };
    b(0x0001, UP) | b(0x0002, DOWN) | b(0x0004, LEFT) | b(0x0008, RIGHT) | b(0x1000, YES) | b(0x2000, BACK) | if buttons & 0x00C0 == 0x00C0 { OPEN } else { 0 }
}

#[repr(C)]
#[derive(Default)]
struct XState {
    packet: u32,
    buttons: u16,
    rest: [u8; 10],
}

type XGet = unsafe extern "system" fn(u32, *mut XState) -> u32;

/// Windows' own reading of Xbox pads, when it is there.
pub struct Xbox(Option<XGet>);

impl Xbox {
    pub fn new() -> Self {
        let name: Vec<u16> = "xinput1_4.dll".encode_utf16().chain([0]).collect();
        // SAFETY: a system library and one of its functions, by their names.
        let get = unsafe {
            let lib = LoadLibraryW(name.as_ptr());
            if lib.is_null() { None } else { GetProcAddress(lib, c"XInputGetState".as_ptr().cast()) }
        };
        // SAFETY: that function's own shape.
        Xbox(get.map(|f| unsafe { std::mem::transmute::<unsafe extern "system" fn() -> isize, XGet>(f) }))
    }

    fn held(&self) -> u32 {
        let Some(get) = self.0 else { return 0 };
        (0..4).fold(0, |m, user| {
            let mut s = XState::default();
            // SAFETY: a state of ours for it to fill.
            if unsafe { get(user, &mut s) } == 0 { m | xbox(s.buttons) } else { m }
        })
    }
}

/// Everything held on the pads now.
pub fn held(x: &Xbox) -> u32 {
    x.held() | SONY.load(Ordering::Relaxed)
}

/// The first PlayStation pad plugged in: its product and its path.
unsafe fn find() -> Option<(u32, Vec<u16>)> {
    let size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut count = 0u32;
    if GetRawInputDeviceList(std::ptr::null_mut(), &mut count, size) != 0 || count == 0 {
        return None;
    }
    let mut list: Vec<RAWINPUTDEVICELIST> = vec![std::mem::zeroed(); count as usize];
    let got = GetRawInputDeviceList(list.as_mut_ptr(), &mut count, size);
    if got == u32::MAX {
        return None;
    }
    for d in list.iter().take(got as usize).filter(|d| d.dwType == RIM_TYPEHID) {
        let mut info: RID_DEVICE_INFO = std::mem::zeroed();
        let mut n = std::mem::size_of::<RID_DEVICE_INFO>() as u32;
        info.cbSize = n;
        if GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICEINFO, (&raw mut info).cast(), &mut n) == u32::MAX {
            continue;
        }
        let hid = info.Anonymous.hid;
        // A pad (page 1, usage 5), not its touch pad's or its sound's own entries.
        if hid.dwVendorId != SONY_VENDOR || hid.usUsagePage != 1 || hid.usUsage != 5 || !(DUALSENSE.contains(&hid.dwProductId) || DUALSHOCK4.contains(&hid.dwProductId)) {
            continue;
        }
        let mut len = 0u32;
        GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICENAME, std::ptr::null_mut(), &mut len);
        let mut path = vec![0u16; len as usize + 1];
        if len > 0 && GetRawInputDeviceInfoW(d.hDevice, RIDI_DEVICENAME, path.as_mut_ptr().cast(), &mut len) != u32::MAX {
            return Some((hid.dwProductId, path));
        }
    }
    None
}

/// Reads the PlayStation pad for as long as the game lives: looked for every two seconds, read until it goes.
pub fn watch() {
    std::thread::spawn(move || {
        loop {
            // SAFETY: questions to the system, a file of ours opened only to read, a buffer of ours.
            unsafe {
                if let Some((product, path)) = find() {
                    let h: HANDLE = CreateFileW(path.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut());
                    if h != INVALID_HANDLE_VALUE && !h.is_null() {
                        SONY_READ.store(product, Ordering::Relaxed);
                        let mut buf = [0u8; 128];
                        loop {
                            let mut n = 0u32;
                            if ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut n, std::ptr::null_mut()) == 0 {
                                break;
                            }
                            if let Some(m) = sony(product, &buf[..n as usize]) {
                                SONY.store(m, Ordering::Relaxed);
                            }
                        }
                        CloseHandle(h);
                        SONY.store(0, Ordering::Relaxed);
                    } else {
                        SONY_READ.store(u32::MAX, Ordering::Relaxed);
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_playstation_report_says_what_is_held() {
        // DualSense by cable: 64 bytes, buttons at 8 and 9. Cross down + the cross button; then both sticks.
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[8] = 0x24;
        assert_eq!(sony(0x0CE6, &usb), Some(DOWN | YES));
        usb[8] = 0x08;
        usb[9] = 0xC0;
        assert_eq!(sony(0x0CE6, &usb), Some(OPEN));
        usb[9] = 0x40;
        assert_eq!(sony(0x0CE6, &usb), Some(0));
        // By Bluetooth: report 0x31, one byte further; and its short first report, as a DualShock 4's.
        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[9] = 0x47;
        assert_eq!(sony(0x0DF2, &bt), Some(UP | LEFT | BACK));
        bt[0] = 0x01;
        bt[5] = 0x02;
        assert_eq!(sony(0x0CE6, &bt), Some(RIGHT));
        // DualShock 4: cable, then Bluetooth.
        let mut ds4 = [0u8; 64];
        ds4[0] = 0x01;
        ds4[5] = 0x28;
        assert_eq!(sony(0x09CC, &ds4), Some(YES));
        ds4[0] = 0x11;
        ds4[7] = 0x06;
        assert_eq!(sony(0x05C4, &ds4), Some(LEFT));
        // Another report, or a cut one: nothing.
        assert_eq!(sony(0x0CE6, &[0x05, 0, 0]), None);
        assert_eq!(sony(0x0CE6, &[0x31, 0]), None);
        assert_eq!(sony(0x0CE6, &[]), None);
    }

    #[test]
    fn an_xbox_pad_says_what_is_held() {
        assert_eq!(xbox(0x0001 | 0x1000), UP | YES);
        assert_eq!(xbox(0x0002 | 0x0008 | 0x2000), DOWN | RIGHT | BACK);
        assert_eq!(xbox(0x00C0), OPEN);
        assert_eq!(xbox(0x0040), 0);
    }
}
