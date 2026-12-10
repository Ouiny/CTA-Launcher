//! The pad the console mode shows in its top bar: which kind it is, how full
//! its battery is, whether it charges or runs on its cable. A PS5 pad is read
//! from HID (one report, then closed: the game opens it itself), any other
//! pad is asked of XInput.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

use serde_json::{json, Value};

type HANDLE = *mut c_void;
const INVALID: HANDLE = -1isize as HANDLE;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);

#[repr(C)]
struct InterfaceData {
    size: u32,
    class: Guid,
    flags: u32,
    reserved: usize,
}

#[repr(C)]
struct Attributes {
    size: u32,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
struct XState([u8; 16]);

#[repr(C)]
struct XBattery {
    kind: u8,
    level: u8,
}

#[link(name = "hid", kind = "raw-dylib")]
extern "system" {
    fn HidD_GetHidGuid(guid: *mut Guid);
    fn HidD_GetAttributes(device: HANDLE, attributes: *mut Attributes) -> u8;
    fn HidD_GetFeature(device: HANDLE, buffer: *mut c_void, length: u32) -> u8;
}

#[link(name = "setupapi", kind = "raw-dylib")]
extern "system" {
    fn SetupDiGetClassDevsW(class: *const Guid, enumerator: *const u16, parent: HANDLE, flags: u32) -> HANDLE;
    fn SetupDiEnumDeviceInterfaces(
        set: HANDLE,
        info: *const c_void,
        class: *const Guid,
        index: u32,
        data: *mut InterfaceData,
    ) -> i32;
    fn SetupDiGetDeviceInterfaceDetailW(
        set: HANDLE,
        data: *const InterfaceData,
        detail: *mut c_void,
        size: u32,
        needed: *mut u32,
        info: *mut c_void,
    ) -> i32;
    fn SetupDiDestroyDeviceInfoList(set: HANDLE) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        security: *const c_void,
        creation: u32,
        flags: u32,
        template: HANDLE,
    ) -> HANDLE;
    fn ReadFile(file: HANDLE, buffer: *mut u8, length: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: HANDLE) -> i32;
}

#[link(name = "xinput1_4", kind = "raw-dylib")]
extern "system" {
    fn XInputGetState(index: u32, state: *mut XState) -> u32;
    fn XInputGetBatteryInformation(index: u32, device: u8, battery: *mut XBattery) -> u32;
    #[link_ordinal(100)]
    fn XInputGetStateEx(index: u32, state: *mut c_void) -> u32;
}

/// The paths of the HID devices present.
fn hid_paths() -> Vec<Vec<u16>> {
    let mut paths = Vec::new();
    // SAFETY: the documented walk over present device interfaces, every
    // buffer ours and sized as the calls ask.
    unsafe {
        let mut guid = Guid(0, 0, 0, [0; 8]);
        HidD_GetHidGuid(&mut guid);
        // Present devices, by interface.
        let set = SetupDiGetClassDevsW(&guid, std::ptr::null(), std::ptr::null_mut(), 0x02 | 0x10);
        if set == INVALID {
            return paths;
        }
        for index in 0.. {
            let mut data = InterfaceData {
                size: size_of::<InterfaceData>() as u32,
                class: Guid(0, 0, 0, [0; 8]),
                flags: 0,
                reserved: 0,
            };
            if SetupDiEnumDeviceInterfaces(set, std::ptr::null(), &guid, index, &mut data) == 0 {
                break;
            }
            let mut needed = 0u32;
            SetupDiGetDeviceInterfaceDetailW(set, &data, std::ptr::null_mut(), 0, &mut needed, std::ptr::null_mut());
            if needed < 8 {
                continue;
            }
            // The detail: its size field (8 on 64-bit), then the path.
            let mut detail = vec![0u16; (needed as usize).div_ceil(2) + 2];
            *detail.as_mut_ptr().cast::<u32>() = 8;
            if SetupDiGetDeviceInterfaceDetailW(
                set,
                &data,
                detail.as_mut_ptr().cast(),
                needed,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != 0
            {
                let path: Vec<u16> = detail[2..].iter().copied().take_while(|&c| c != 0).chain([0]).collect();
                paths.push(path);
            }
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    paths
}

/// The PS5 pad as its reader thread last saw it.
#[derive(Clone, Copy)]
struct Ps5 {
    /// The status byte: level in tenths below, state above.
    status: u8,
    wired: bool,
    /// The PS button is held.
    home: bool,
    seen: std::time::Instant,
}

static PS5: std::sync::Mutex<Option<Ps5>> = std::sync::Mutex::new(None);

fn ps5_now() -> Option<Ps5> {
    let pad = *PS5.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    pad.filter(|p| p.seen.elapsed() < std::time::Duration::from_secs(2))
}

/// Reads the PS5 pad's reports for as long as there is one (shared with the
/// game, which opens it too), looking for it every two seconds otherwise.
fn ps5_reader() {
    loop {
        for path in hid_paths() {
            // SAFETY: a path from the system, read and write shared with the game.
            let handle = unsafe {
                CreateFileW(path.as_ptr(), 0x8000_0000 | 0x4000_0000, 1 | 2, std::ptr::null(), 3, 0, std::ptr::null_mut())
            };
            if handle == INVALID {
                continue;
            }
            let mut attributes = Attributes { size: size_of::<Attributes>() as u32, vendor: 0, product: 0, version: 0 };
            // SAFETY: a live handle and a sized struct.
            let known = unsafe { HidD_GetAttributes(handle, &mut attributes) } != 0
                && attributes.vendor == 0x054C
                && [0x0CE6, 0x0DF2].contains(&attributes.product);
            if known {
                // Over Bluetooth the pad sends its full reports (0x31) only once
                // its calibration (feature report 5) has been read.
                let mut feature = [0u8; 41];
                feature[0] = 0x05;
                let mut buffer = [0u8; 128];
                // SAFETY: buffers of ours, larger than the pad's reports.
                unsafe {
                    HidD_GetFeature(handle, feature.as_mut_ptr().cast(), feature.len() as u32);
                    loop {
                        let mut read = 0u32;
                        if ReadFile(handle, buffer.as_mut_ptr(), buffer.len() as u32, &mut read, std::ptr::null_mut()) == 0 {
                            break;
                        }
                        // Where the buttons' third byte and the status byte are.
                        let at = match (buffer[0], read) {
                            (0x31, 55..) => Some((11, 54, false)),
                            (0x01, 64) => Some((10, 53, true)),
                            _ => None,
                        };
                        if let Some((buttons, status, wired)) = at {
                            *PS5.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Ps5 {
                                status: buffer[status],
                                wired,
                                home: buffer[buttons] & 1 != 0,
                                seen: std::time::Instant::now(),
                            });
                        }
                    }
                }
                *PS5.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
            }
            // SAFETY: ours, closed once.
            unsafe { CloseHandle(handle) };
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
}

/// Starts the PS5 pad's reader, once.
fn start() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(ps5_reader);
    });
}

/// A PS5 pad's battery: (percent, charging, on its cable).
fn ps5() -> Option<(u32, bool, bool)> {
    start();
    let pad = ps5_now()?;
    let level = u32::from(pad.status & 0x0F).min(10) * 10;
    let state = pad.status >> 4;
    Some((if state == 2 { 100 } else { level }, state == 1, pad.wired || state == 2))
}

/// A press of the pad's home button (Xbox, PS), as [`watch`] tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Pressed and let go.
    Short,
    /// Held.
    Long,
}

/// The home button of any pad is held.
fn home_down() -> bool {
    if ps5_now().is_some_and(|p| p.home) {
        return true;
    }
    (0..4).any(|index| {
        let mut state = [0u8; 32];
        // SAFETY: more room than the state takes. The guide button is the
        // bit XInputGetState leaves out.
        unsafe { XInputGetStateEx(index, state.as_mut_ptr().cast()) == 0 && state[5] & 0x04 != 0 }
    })
}

/// Tells every press of a home button, for as long as the launcher runs.
pub fn watch(tell: impl Fn(Press) + Send + 'static) {
    start();
    std::thread::spawn(move || {
        let mut since: Option<std::time::Instant> = None;
        let mut told = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(25));
            match (home_down(), since) {
                (true, None) => {
                    since = Some(std::time::Instant::now());
                    told = false;
                }
                (true, Some(at)) if !told && at.elapsed() >= std::time::Duration::from_millis(600) => {
                    told = true;
                    tell(Press::Long);
                }
                (false, Some(_)) => {
                    if !told {
                        tell(Press::Short);
                    }
                    since = None;
                }
                _ => {}
            }
        }
    });
}

/// The first XInput pad's battery: (percent if it has one, on its cable).
fn xinput() -> Option<(Option<u32>, bool)> {
    for index in 0..4 {
        let mut state = XState([0; 16]);
        // SAFETY: a sized struct for each call.
        unsafe {
            if XInputGetState(index, &mut state) != 0 {
                continue;
            }
            let mut battery = XBattery { kind: 0, level: 0 };
            if XInputGetBatteryInformation(index, 0, &mut battery) != 0 {
                return Some((None, false));
            }
            return Some(match battery.kind {
                1 => (None, true),
                2 | 3 => (Some([5, 35, 70, 100][usize::from(battery.level.min(3))]), false),
                _ => (None, false),
            });
        }
    }
    None
}

/// What the top bar shows: `kind` "ps", "xbox" or null; `level` in percent or
/// null when the pad does not tell; `charging`; `wired`.
pub fn status() -> Value {
    // Every pad there is: the interface shows the one last used.
    let mut pads = Vec::new();
    if let Some((level, charging, wired)) = ps5() {
        pads.push(json!({"kind": "ps", "level": level, "charging": charging, "wired": wired}));
    }
    if let Some((level, wired)) = xinput() {
        pads.push(json!({"kind": "xbox", "level": level, "charging": false, "wired": wired}));
    }
    json!({"type": "pad", "pads": pads})
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn EnumWindows(each: extern "system" fn(HANDLE, isize) -> i32, param: isize) -> i32;
    fn GetWindowThreadProcessId(window: HANDLE, process: *mut u32) -> u32;
    fn IsWindowVisible(window: HANDLE) -> i32;
    fn GetWindow(window: HANDLE, which: u32) -> HANDLE;
    fn SetForegroundWindow(window: HANDLE) -> i32;
}

/// Brings the game's window (the topmost visible one of process `pid`) to the front.
pub fn focus_process(pid: u32) {
    struct Find {
        pid: u32,
        window: HANDLE,
    }
    extern "system" fn each(window: HANDLE, param: isize) -> i32 {
        // SAFETY: `param` is the `Find` of the call below, alive for the walk.
        unsafe {
            let find = &mut *(param as *mut Find);
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, &mut pid);
            // Visible, and not owned by another window.
            if pid == find.pid && IsWindowVisible(window) != 0 && GetWindow(window, 4).is_null() {
                find.window = window;
                return 0;
            }
        }
        1
    }
    let mut find = Find { pid, window: std::ptr::null_mut() };
    // SAFETY: the callback only writes `find`, which outlives the walk.
    unsafe {
        EnumWindows(each, &raw mut find as isize);
        if !find.window.is_null() {
            SetForegroundWindow(find.window);
        }
    }
}
