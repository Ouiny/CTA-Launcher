//! What the System section tells about the player and the PC: the time played
//! through this launcher, kept in a small file of its own, and the machine
//! (processor, graphics cards with their memory, RAM, Windows, screen).

use serde_json::{json, Value};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

// --- Time played ---

fn played_path(root: &Path) -> PathBuf {
    crate::backend::store_dir(root).join("playtime.json")
}

/// The seconds played so far, 0 with no file or one that cannot be read.
pub fn played(root: &Path) -> u64 {
    fs::read_to_string(played_path(root))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["seconds"].as_u64())
        .unwrap_or(0)
}

/// Adds a run that just ended, and gives the new total.
pub fn add_played(root: &Path, seconds: u64) -> u64 {
    let total = played(root).saturating_add(seconds);
    let _ = fs::write(played_path(root), json!({"seconds": total}).to_string());
    total
}

// --- The machine ---

const HKLM: isize = 0x8000_0002u32 as i32 as isize;
const RRF_RT_REG_SZ: u32 = 0x2;
const RRF_RT_REG_DWORD: u32 = 0x10;
const RRF_RT_QWORD: u32 = 0x40;
const INVALID: isize = -1;
const DIGCF_PRESENT: u32 = 2;
const KEY_READ: u32 = 0x20019;

#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
/// The class of display adapters.
const DISPLAY: Guid = Guid(0x4d36e968, 0xe325, 0x11ce, [0xbf, 0xc1, 0x08, 0x00, 0x2b, 0xe1, 0x03, 0x18]);

/// `SP_DEVINFO_DATA`.
#[repr(C)]
struct DeviceData {
    size: u32,
    class: Guid,
    instance: u32,
    reserved: usize,
}

#[link(name = "advapi32", kind = "raw-dylib")]
extern "system" {
    fn RegGetValueW(key: isize, sub: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetLogicalProcessorInformationEx(relation: u32, buffer: *mut u8, size: *mut u32) -> i32;
    fn GetPhysicallyInstalledSystemMemory(kilobytes: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(status: *mut u64) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn EnumDisplaySettingsW(device: *const u16, mode: u32, devmode: *mut u32) -> i32;
}

#[link(name = "setupapi", kind = "raw-dylib")]
extern "system" {
    fn SetupDiGetClassDevsW(class: *const Guid, enumerator: *const u16, parent: *mut c_void, flags: u32) -> *mut c_void;
    fn SetupDiEnumDeviceInfo(set: *mut c_void, index: u32, data: *mut DeviceData) -> i32;
    fn SetupDiOpenDevRegKey(set: *mut c_void, data: *const DeviceData, scope: u32, profile: u32, kind: u32, access: u32) -> isize;
    fn SetupDiDestroyDeviceInfoList(set: *mut c_void) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn text(w: &[u16]) -> String {
    String::from_utf16_lossy(&w[..w.iter().position(|&c| c == 0).unwrap_or(w.len())]).trim().to_string()
}

fn key_text(key: isize, sub: &str, value: &str) -> Option<String> {
    let mut buf = [0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    let res = unsafe { RegGetValueW(key, wide(sub).as_ptr(), wide(value).as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size) };
    (res == 0).then(|| text(&buf)).filter(|t| !t.is_empty())
}

fn reg_text(sub: &str, value: &str) -> Option<String> {
    key_text(HKLM, sub, value)
}

fn reg_number(sub: &str, value: &str) -> Option<u32> {
    let (mut n, mut size) = (0u32, 4u32);
    let res = unsafe { RegGetValueW(HKLM, wide(sub).as_ptr(), wide(value).as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut n as *mut u32).cast(), &mut size) };
    (res == 0).then_some(n)
}

/// The processor's physical cores (one record per core), 0 when not told.
fn cores() -> usize {
    let mut size = 0u32;
    unsafe { GetLogicalProcessorInformationEx(0, std::ptr::null_mut(), &mut size) };
    let mut buf = vec![0u8; size as usize];
    if size == 0 || unsafe { GetLogicalProcessorInformationEx(0, buf.as_mut_ptr(), &mut size) } == 0 {
        return 0;
    }
    let (mut at, mut n) = (0usize, 0usize);
    while at + 8 <= size as usize {
        let len = u32::from_le_bytes([buf[at + 4], buf[at + 5], buf[at + 6], buf[at + 7]]) as usize;
        if len == 0 {
            break;
        }
        n += 1;
        at += len;
    }
    n
}

/// The installed memory in megabytes (what the modules hold; what Windows can
/// use when the firmware does not say).
fn ram_mb() -> u64 {
    let mut kb = 0u64;
    if unsafe { GetPhysicallyInstalledSystemMemory(&mut kb) } != 0 && kb > 0 {
        return kb / 1024;
    }
    // MEMORYSTATUSEX: its length, then the total of physical memory in bytes.
    let mut status = [0u64; 8];
    status[0] = 64;
    if unsafe { GlobalMemoryStatusEx(status.as_mut_ptr()) } != 0 {
        return status[1] / (1024 * 1024);
    }
    0
}

/// The graphics cards plugged in now and their own memory in megabytes
/// (`None` when the driver wrote none), from each card's driver key: the
/// whole figure is there, where the display adapter's WMI property stops at
/// 4 GB, and a card whose driver is in trouble is listed too. Only cards on
/// the PCI bus count, which leaves out the virtual screens and the software
/// renderer.
fn gpus() -> Vec<(String, Option<u64>)> {
    let mut found = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(&DISPLAY, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT);
        if set as isize == INVALID {
            return found;
        }
        for i in 0..32 {
            let mut data = DeviceData { size: std::mem::size_of::<DeviceData>() as u32, class: Guid(0, 0, 0, [0; 8]), instance: 0, reserved: 0 };
            if SetupDiEnumDeviceInfo(set, i, &mut data) == 0 {
                break;
            }
            // The driver's key of this device, the same on every hardware profile.
            let key = SetupDiOpenDevRegKey(set, &data, 1, 0, 2, KEY_READ);
            if key == INVALID {
                continue;
            }
            let on_pci = key_text(key, "", "MatchingDeviceId").is_some_and(|id| id.to_lowercase().starts_with("pci\\"));
            if let Some(name) = key_text(key, "", "DriverDesc").filter(|_| on_pci) {
                let (mut bytes, mut size) = (0u64, 8u32);
                let res = RegGetValueW(key, wide("").as_ptr(), wide("HardwareInformation.qwMemorySize").as_ptr(), RRF_RT_QWORD, std::ptr::null_mut(), (&mut bytes as *mut u64).cast(), &mut size);
                found.push((name, (res == 0 && bytes > 0).then_some(bytes / (1024 * 1024))));
            }
            RegCloseKey(key);
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    // The card with the most memory first.
    found.sort_by(|a, b| b.1.cmp(&a.1));
    found
}

/// The main screen's size and refresh rate now.
fn screen() -> Option<(u32, u32, u32)> {
    // DEVMODEW, 220 bytes: its size at byte 68, the width, height and
    // frequency at bytes 172, 176 and 184.
    let mut mode = [0u32; 55];
    mode[17] = 220;
    const CURRENT: u32 = u32::MAX;
    (unsafe { EnumDisplaySettingsW(std::ptr::null(), CURRENT, mode.as_mut_ptr()) } != 0).then_some((mode[43], mode[44], mode[46]))
}

/// Windows' name with its version, and its build. Windows 11 still names
/// itself Windows 10 in the registry: the build number tells them apart.
fn windows() -> (String, String) {
    const KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = reg_text(KEY, "CurrentBuildNumber").unwrap_or_default();
    let mut name = reg_text(KEY, "ProductName").unwrap_or_else(|| "Windows".into());
    if build.parse::<u32>().is_ok_and(|b| b >= 22000) {
        name = name.replace("Windows 10", "Windows 11");
    }
    if let Some(v) = reg_text(KEY, "DisplayVersion") {
        name = format!("{name} {v}");
    }
    let build = match reg_number(KEY, "UBR") {
        Some(patch) if !build.is_empty() => format!("{build}.{patch}"),
        _ => build,
    };
    (name, build)
}

/// The PC as the page shows it, read once (a few milliseconds, off the
/// interface's thread all the same).
pub fn machine() -> Value {
    static FOUND: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    FOUND
        .get_or_init(|| {
            let (os, build) = windows();
            json!({
                "cpu": reg_text(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString").unwrap_or_default(),
                "cores": cores(),
                "threads": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
                "gpus": gpus().into_iter().map(|(name, mb)| json!({"name": name, "vram_mb": mb})).collect::<Vec<_>>(),
                "ram_mb": ram_mb(),
                "os": os,
                "build": build,
                "screen": screen().map(|(w, h, hz)| json!({"w": w, "h": h, "hz": hz})),
            })
        })
        .clone()
}

#[cfg(test)]
mod tests {
    #[test]
    fn play_time_adds_up_and_survives_a_bad_file() {
        let root = std::env::temp_dir().join(format!("cta-played-{}", std::process::id()));
        assert_eq!(super::played(&root), 0);
        assert_eq!(super::add_played(&root, 90), 90);
        assert_eq!(super::add_played(&root, 3600), 3690);
        assert_eq!(super::played(&root), 3690);
        std::fs::write(super::played_path(&root), b"{not json").unwrap();
        assert_eq!(super::played(&root), 0);
        assert_eq!(super::add_played(&root, 5), 5);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Run with `--nocapture` to read what was found on this PC.
    #[test]
    fn machine_is_read() {
        let m = super::machine();
        println!("{}", serde_json::to_string_pretty(&m).unwrap());
        assert!(!m["cpu"].as_str().unwrap().is_empty());
        assert!(m["cores"].as_u64().unwrap() >= 1 && m["threads"].as_u64().unwrap() >= m["cores"].as_u64().unwrap());
        assert!(m["ram_mb"].as_u64().unwrap() >= 1024);
        assert!(m["os"].as_str().unwrap().starts_with("Windows"));
        assert!(m["gpus"].as_array().unwrap().iter().all(|g| !g["name"].as_str().unwrap().contains("Basic Render")));
    }
}
