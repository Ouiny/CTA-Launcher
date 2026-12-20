//! Pictures of the game taken by the launcher: the screen the game is on,
//! copied as Windows shows it (GDI), kept as a JPEG in `captures` under the
//! game's folder. Asked by a key (F4), at an achievement when the player
//! wants it, and when the game itself asks the console for a screenshot.

use serde::Serialize;
use std::ffi::c_void;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

type Handle = *mut c_void;

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
}

#[repr(C)]
struct BitmapInfoHeader {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image: u32,
    x_per_meter: i32,
    y_per_meter: i32,
    used: u32,
    important: u32,
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> Handle;
    fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    fn GetDC(window: Handle) -> Handle;
    fn ReleaseDC(window: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateCompatibleBitmap(dc: Handle, width: i32, height: i32) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn BitBlt(to: Handle, x: i32, y: i32, width: i32, height: i32, from: Handle, from_x: i32, from_y: i32, how: u32) -> i32;
    fn GetDIBits(dc: Handle, bitmap: Handle, start: u32, lines: u32, bits: *mut c_void, info: *mut BitmapInfoHeader, usage: u32) -> i32;
    fn DeleteObject(object: Handle) -> i32;
    fn DeleteDC(dc: Handle) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> Handle;
    fn SetEvent(event: Handle) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
}

/// Asks the engine running as process `pid` for a photo: the game's own
/// picture, without the engine's panel nor anything Windows draws over it.
/// The engine makes the event when it was given a folder for its photos
/// (larp-gpu `capture.rs`); false when there is none, as with an engine
/// from before, and the launcher then copies the screen itself.
pub fn ask_engine(pid: u32) -> bool {
    const EVENT_MODIFY_STATE: u32 = 0x2;
    let name: Vec<u16> = format!("Local\\CTA-Larp-Photo-{pid}").encode_utf16().chain([0]).collect();
    // SAFETY: plain calls; the name is a terminated string that outlives them, the handle is closed here.
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr());
        if event.is_null() {
            return false;
        }
        let set = SetEvent(event) != 0;
        CloseHandle(event);
        set
    }
}

/// The photos asked of the engine and not yet seen: a number and why.
static ASKED: std::sync::Mutex<(u64, Vec<(u64, &'static str)>)> = std::sync::Mutex::new((0, Vec::new()));

/// Notes a photo asked of the engine; the number to [`give_up`] with.
pub fn asked(why: &'static str) -> u64 {
    let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    a.0 += 1;
    let id = a.0;
    a.1.push((id, why));
    id
}

/// Whether that photo never came: it is then no longer waited for.
pub fn give_up(id: u64) -> bool {
    let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    let before = a.1.len();
    a.1.retain(|(i, _)| *i != id);
    a.1.len() != before
}

/// Why the photo that just came was asked: the oldest one waited for, or
/// the game itself (its photo mode).
fn came() -> &'static str {
    let mut a = ASKED.lock().unwrap_or_else(|e| e.into_inner());
    if a.1.is_empty() { "game" } else { a.1.remove(0).1 }
}

/// Where the pictures are kept.
pub fn dir(root: &Path) -> PathBuf {
    root.join("captures")
}

/// Vodka and the engines made from it write a frame on demand, taken before their own panels
/// (the performance overlay, their menu) are drawn: with a capture folder named at their start
/// (`LARP_CAPTURE`), a file named `now` put in it has a frame written there as `frame-<n>.png`.
/// They also write the frames whose number is a power of two, which nobody asked for.
///
/// The folder of the run, the frames waited for (until when; the launcher's own with their
/// number of [`asked`], the game's with none) and how many were kept.
struct Frames {
    dir: PathBuf,
    waited: Vec<(std::time::Instant, Option<u64>)>,
    kept: u32,
    /// The launcher's requests in a row that no frame answered.
    missed: u8,
}

/// What our file in an engine's mods folder says in its log when the game asks for a photo.
pub const ASKED_BY_GAME: &str = "photo: asked by the game";

static FRAMES: std::sync::Mutex<Option<Frames>> = std::sync::Mutex::new(None);

/// How long a frame asked for is waited for.
const FRAME_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// The capture folder for a run that starts, emptied: named to the engine at its start.
pub fn frames_start(root: &Path) -> PathBuf {
    let dir = dir(root).join(".frames");
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::create_dir_all(&dir);
    *FRAMES.lock().unwrap_or_else(|e| e.into_inner()) = Some(Frames { dir: dir.clone(), waited: Vec::new(), kept: 0, missed: 0 });
    dir
}

/// The run is over, or its engine writes no frame on demand: none is asked for any more.
pub fn frames_stop() {
    if let Some(f) = FRAMES.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = fs::remove_dir_all(&f.dir);
    }
}

/// Asks the running engine for a frame, for the launcher (`why`): the number to [`give_up`]
/// with. None when no run has a capture folder.
pub fn ask_frame(why: &'static str) -> Option<u64> {
    let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let f = frames.as_mut()?;
    fs::write(f.dir.join("now"), b"").ok()?;
    let id = asked(why);
    f.waited.push((std::time::Instant::now() + FRAME_WAIT, Some(id)));
    Some(id)
}

/// A frame the launcher asked for never came. After two in a row the engine is taken to write
/// none (a picture in HDR, an engine from before) and is not asked again in this run.
pub fn frame_missed() {
    let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(f) = frames.as_mut() else { return };
    let _ = fs::remove_file(f.dir.join("now"));
    f.missed += 1;
    if f.missed >= 2 {
        let _ = fs::remove_dir_all(&f.dir);
        *frames = None;
    }
}

/// The game asked for a photo and the engine was asked for a frame in its name (our file in
/// its mods folder did): that frame is waited for. False when no run has a capture folder.
pub fn expect_frame() -> bool {
    let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    frames.as_mut().map(|f| f.waited.push((std::time::Instant::now() + FRAME_WAIT, None))).is_some()
}

/// Whether a file is a whole PNG: it ends as one does.
fn whole_png(path: &Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let mut end = [0u8; 8];
    fs::File::open(path).and_then(|mut f| f.seek(SeekFrom::End(-8)).and_then(|_| f.read_exact(&mut end))).is_ok() && end == [0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82]
}

/// The frames the engine wrote since the last look: one waited for is moved beside the pictures
/// as a photo for [`keep_photos`] (true in the list when it is the game's own), the others are
/// removed. Oldest first.
pub fn frames_take(root: &Path) -> Vec<bool> {
    let mut frames = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(f) = frames.as_mut() else { return Vec::new() };
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = fs::read_dir(&f.dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("frame-") && n.ends_with(".png")) && whole_png(p))
        .filter_map(|p| Some((p.metadata().ok()?.modified().ok()?, p))).collect();
    found.sort();
    let now = std::time::Instant::now();
    f.waited.retain(|(until, _)| *until > now);
    let mut taken = Vec::new();
    for (_, frame) in found {
        if f.waited.is_empty() {
            let _ = fs::remove_file(&frame);
            continue;
        }
        let (_, id) = f.waited.remove(0);
        f.kept += 1;
        f.missed = 0;
        if fs::rename(&frame, dir(root).join(format!(".photo_f{}.png", f.kept))).is_ok() {
            taken.push(id.is_none());
        }
    }
    taken
}

/// The photos an engine keeps itself in `folder` (Vodka's photo mode: `photo-*.png`, taken
/// before its panels are drawn) that are not in `seen` yet: moved beside the pictures as
/// photos for [`keep_photos`]. How many.
pub fn engine_photos(root: &Path, folder: &Path, seen: &mut std::collections::HashSet<std::ffi::OsString>) -> usize {
    let new: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) && p.file_name().is_some_and(|n| !seen.contains(n)) && whole_png(p)).collect();
    let mut moved = 0;
    for (i, photo) in new.iter().enumerate() {
        seen.extend(photo.file_name().map(|n| n.to_owned()));
        let to = dir(root);
        let _ = fs::create_dir_all(&to);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let aside = to.join(format!(".photo_v{stamp}_{i}.png"));
        // Another disk: copied, then removed.
        if fs::rename(photo, &aside).is_ok() || (fs::copy(photo, &aside).is_ok() && fs::remove_file(photo).is_ok()) {
            moved += 1;
        }
    }
    moved
}

/// The photos our file left beside the pictures (`.photo_<n>.bmp`) removed: the engine's own
/// frame of the same moment was kept in their place.
pub fn drop_ours(root: &Path) {
    for p in fs::read_dir(dir(root)).into_iter().flatten().flatten().map(|e| e.path()) {
        if p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(".photo_") && n.ends_with(".bmp")) {
            let _ = fs::remove_file(p);
        }
    }
}

/// The screen the window in front is on (the game's, while it is played), as
/// a 24-bit BMP file's bytes with its width and height.
fn screen() -> Result<(Vec<u8>, i32, i32), String> {
    const SRCCOPY: u32 = 0x00CC_0020;
    const MONITOR_DEFAULTTOPRIMARY: u32 = 1;
    // SAFETY: plain calls on handles made here and released here; the buffer
    // given to GetDIBits holds the rows it is asked for.
    unsafe {
        let mut info = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect { left: 0, top: 0, right: 0, bottom: 0 }, work: Rect { left: 0, top: 0, right: 0, bottom: 0 }, flags: 0 };
        if GetMonitorInfoW(MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY), &mut info) == 0 {
            return Err("écran introuvable".into());
        }
        let (w, h) = (info.monitor.right - info.monitor.left, info.monitor.bottom - info.monitor.top);
        if w <= 0 || h <= 0 {
            return Err("écran introuvable".into());
        }
        let desk = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(desk);
        let bitmap = CreateCompatibleBitmap(desk, w, h);
        let before = SelectObject(mem, bitmap);
        let copied = BitBlt(mem, 0, 0, w, h, desk, info.monitor.left, info.monitor.top, SRCCOPY) != 0;
        SelectObject(mem, before);
        let row = ((w as usize * 3) + 3) & !3;
        let mut head = BitmapInfoHeader { size: 40, width: w, height: h, planes: 1, bits: 24, compression: 0, image: (row * h as usize) as u32, x_per_meter: 0, y_per_meter: 0, used: 0, important: 0 };
        let mut file = vec![0u8; 54 + row * h as usize];
        let read = copied && GetDIBits(mem, bitmap, 0, h as u32, file[54..].as_mut_ptr().cast(), &mut head, 0) == h;
        DeleteObject(bitmap);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), desk);
        if !read {
            return Err("l'écran n'a pas pu être copié".into());
        }
        file[0..2].copy_from_slice(b"BM");
        let len = file.len() as u32;
        file[2..6].copy_from_slice(&len.to_le_bytes());
        file[10..14].copy_from_slice(&54u32.to_le_bytes());
        file[14..18].copy_from_slice(&40u32.to_le_bytes());
        file[18..22].copy_from_slice(&w.to_le_bytes());
        file[22..26].copy_from_slice(&h.to_le_bytes());
        file[26..28].copy_from_slice(&1u16.to_le_bytes());
        file[28..30].copy_from_slice(&24u16.to_le_bytes());
        file[34..38].copy_from_slice(&((row * h as usize) as u32).to_le_bytes());
        Ok((file, w, h))
    }
}

/// A BMP file made into a JPEG beside it (Windows draws it, as it does the
/// achievements' pictures), the BMP removed.
fn to_jpeg(bmp: &Path, jpg: &Path) -> Result<(), String> {
    let script = "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Drawing; $i=[System.Drawing.Image]::FromFile($env:CTA_FROM); \
        try { $c=[System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' } | Select-Object -First 1; \
          $p=[System.Drawing.Imaging.EncoderParameters]::new(1); $p.Param[0]=[System.Drawing.Imaging.EncoderParameter]::new([System.Drawing.Imaging.Encoder]::Quality,[long]92); \
          $i.Save($env:CTA_TO,$c,$p) } finally { $i.Dispose() }";
    let out = Command::new("powershell").args(["-NoProfile", "-Command", script]).env("CTA_FROM", bmp).env("CTA_TO", jpg).creation_flags(CREATE_NO_WINDOW).output();
    let _ = fs::remove_file(bmp);
    match out {
        Ok(o) if o.status.success() && jpg.is_file() => Ok(()),
        Ok(o) => Err(String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("image non écrite").to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// Takes a picture now; `why` (letters only: `key`, `ach`, `game`) is kept in
/// its name. The picture's file name.
pub fn take(root: &Path, why: &str) -> Result<String, String> {
    let (bytes, ..) = screen().map_err(|e| format!("Capture non faite : {e}"))?;
    let to = dir(root);
    fs::create_dir_all(&to).map_err(|e| format!("Capture non faite : {e}"))?;
    let name = free_name(&to, why);
    let bmp = to.join(format!(".{name}.bmp"));
    fs::write(&bmp, bytes).map_err(|e| format!("Capture non faite : {e}"))?;
    to_jpeg(&bmp, &to.join(&name)).map_err(|e| format!("Capture non faite : {e}"))?;
    Ok(name)
}

/// A name no picture of `to` has: the time now, then `why`.
fn free_name(to: &Path, why: &str) -> String {
    let why: String = why.chars().filter(char::is_ascii_lowercase).take(8).collect();
    let base = format!("{}_{why}", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
    (1..).map(|n| if n == 1 { format!("{base}.jpg") } else { format!("{base}_{n}.jpg") }).find(|n| !to.join(n).exists()).unwrap_or_default()
}

/// The photos the engine left in the pictures' folder (`.photo_<n>.png`, or
/// `.photo_<n>.bmp` from our file in another engine's mods folder: the
/// game's own picture without the engine's panel), each made a JPEG named as
/// the launcher's own (`…_game.jpg`, or `…_key.jpg` and `…_ach.jpg` when the
/// launcher asked for it). Why each was taken, its name or what went wrong.
pub fn keep_photos(root: &Path) -> Vec<(&'static str, Result<String, String>)> {
    let to = dir(root);
    let mut found: Vec<PathBuf> = fs::read_dir(&to).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(".photo_") && (n.ends_with(".png") || n.ends_with(".bmp")))).collect();
    found.sort();
    found.iter().map(|png| {
        let why = came();
        let name = free_name(&to, why);
        (why, to_jpeg(png, &to.join(&name)).map(|()| name).map_err(|e| format!("Capture non faite : {e}")))
    }).collect()
}

/// Draws on a kept picture the card of the achievement it was taken for, as
/// a postcard in its lower left corner: the achievement's picture when the
/// player has it (a star otherwise), `head`, the achievement's name and when
/// it was unlocked. Windows does the drawing (`System.Drawing`).
pub fn postcard(root: &Path, name: &str, pic: Option<&Path>, head: &str, title: &str, when: &str) -> Result<(), String> {
    if !sound(name) {
        return Err(format!("Capture introuvable : {name}"));
    }
    let file = dir(root).join(name);
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", include_str!("postcard.ps1")])
        .env("CTA_IMG", &file)
        .env("CTA_TO", &file)
        .env("CTA_PIC", pic.map(|p| p.as_os_str().to_os_string()).unwrap_or_default())
        .env("CTA_HEAD", head)
        .env("CTA_TITLE", title)
        .env("CTA_WHEN", when)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => Ok(()),
        Ok(o) => Err(format!("Carte non dessinée : {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("?"))),
        Err(e) => Err(format!("Carte non dessinée : {e}")),
    }
}

/// One kept picture.
#[derive(Debug, PartialEq, Serialize)]
pub struct Shot {
    pub name: String,
    pub size: u64,
    /// Milliseconds since 1970.
    pub at: u64,
}

/// A picture's file name as [`take`] makes them, and nothing else: no path.
pub fn sound(name: &str) -> bool {
    name.strip_suffix(".jpg").is_some_and(|n| !n.is_empty() && n.len() <= 60 && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

/// The kept pictures, the newest first.
pub fn list(root: &Path) -> Vec<Shot> {
    let mut all: Vec<Shot> = fs::read_dir(dir(root))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let md = e.metadata().ok()?;
            (sound(&name) && md.is_file()).then(|| Shot { name, size: md.len(), at: md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64) })
        })
        .collect();
    all.sort_by(|a, b| b.name.cmp(&a.name));
    all
}

/// A kept picture's bytes, for the page.
pub fn picture(root: &Path, name: &str) -> Option<Vec<u8>> {
    sound(name).then(|| fs::read(dir(root).join(name)).ok()).flatten()
}

/// Removes a kept picture.
pub fn delete(root: &Path, name: &str) -> Result<(), String> {
    if !sound(name) {
        return Err(format!("Capture introuvable : {name}"));
    }
    fs::remove_file(dir(root).join(name)).map_err(|e| format!("Suppression non faite : {e}"))
}

/// What the engine writes in its log once it has kept the photo the game
/// asked for (its photo mode), in the folder `LARP_PHOTO_DIR` names.
pub const SAVED: &str = "photo: saved ";

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> Handle;
        fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
    }

    /// The engine's side of the request, as larp-gpu `capture.rs` makes it.
    #[test]
    fn the_engine_is_asked_by_its_event_and_only_when_it_made_one() {
        let pid = std::process::id();
        assert!(!ask_engine(pid), "no event yet: the screen is copied");
        let name: Vec<u16> = format!("Local\\CTA-Larp-Photo-{pid}").encode_utf16().chain([0]).collect();
        // SAFETY: a plain creation and waits of no time on our own event.
        unsafe {
            let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
            assert!(!event.is_null());
            assert_eq!(WaitForSingleObject(event, 0), 0x102, "not set before anyone asked");
            assert!(ask_engine(pid));
            assert_eq!(WaitForSingleObject(event, 0), 0, "set by the request");
            assert_eq!(WaitForSingleObject(event, 0), 0x102, "and reset once seen");
            CloseHandle(event);
        }
    }

    /// Draws the card on the picture `CTA_CARD_ROOT\captures\card_test.jpg`, to be looked at.
    #[test]
    #[ignore]
    fn postcard_by_eye() {
        let root = PathBuf::from(std::env::var("CTA_CARD_ROOT").unwrap());
        let pic = std::env::var("CTA_CARD_PIC").ok().map(PathBuf::from);
        postcard(&root, "card_test.jpg", pic.as_deref(), "Succès débloqué", "Vice Got a Brand New Bag of Tricks", "13 décembre 2026 à 15:02").unwrap();
    }

    #[test]
    fn a_photo_that_came_is_named_for_who_asked_first() {
        let (a, b) = (asked("key"), asked("ach"));
        assert_eq!(came(), "key");
        assert!(!give_up(a), "it came: nothing to give up");
        assert!(give_up(b), "that one never came");
        assert_eq!(came(), "game", "nobody waits: the game's own photo");
    }

    #[test]
    fn only_the_launchers_own_pictures_are_listed_served_and_removed() {
        let root = std::env::temp_dir().join(format!("cta-shots-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(dir(&root)).unwrap();
        for n in ["2026-12-12_23-00-01_key.jpg", "2026-12-13_08-00-00_ach.jpg", "notes.txt", ".2026-12-13_08-00-00_ach.jpg.bmp"] {
            fs::write(dir(&root).join(n), "x").unwrap();
        }
        let names: Vec<String> = list(&root).into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["2026-12-13_08-00-00_ach.jpg", "2026-12-12_23-00-01_key.jpg"]);
        assert_eq!(picture(&root, "2026-12-12_23-00-01_key.jpg").as_deref(), Some(&b"x"[..]));
        for bad in ["..\\settings.json", "a/b.jpg", "notes.txt", ".jpg", "x.jpg.exe", "C:\\x.jpg"] {
            assert!(!sound(bad) && picture(&root, bad).is_none() && delete(&root, bad).is_err(), "{bad}");
        }
        delete(&root, "2026-12-12_23-00-01_key.jpg").unwrap();
        assert_eq!(list(&root).len(), 1);
        assert!(dir(&root).join("notes.txt").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    /// The screen copied and written as a JPEG Windows reads back at the
    /// screen's size. Needs a desktop: run by hand (`cargo test -- --ignored`).
    #[test]
    #[ignore]
    fn the_screen_is_kept_as_a_jpeg() {
        let root = std::env::temp_dir().join(format!("cta-shot-take-{}", std::process::id()));
        let (_, w, h) = screen().unwrap();
        let name = take(&root, "key").unwrap();
        assert!(sound(&name) && name.ends_with("_key.jpg"));
        let read = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Add-Type -AssemblyName System.Drawing; $i=[System.Drawing.Image]::FromFile($env:CTA_FROM); \"$($i.Width)x$($i.Height)\"; $i.Dispose()"])
            .env("CTA_FROM", dir(&root).join(&name))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&read.stdout).trim(), format!("{w}x{h}"));
        assert_eq!(list(&root).len(), 1, "the BMP is gone");
        let _ = fs::remove_dir_all(&root);
    }

    /// The engine's frames on demand: one asked for is kept as a photo, one nobody asked for is
    /// removed, half a file waits; the engine's own photos are moved once.
    #[test]
    fn engine_frames_and_photos_are_taken_in() {
        let root = std::env::temp_dir().join(format!("cta-frames-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let png = |name: &std::path::Path, whole: bool| fs::write(name, if whole { &b"\x89PNG....IEND\xae\x42\x60\x82"[..] } else { &b"\x89PNG...."[..] }).unwrap();
        assert!(ask_frame("key").is_none() && !expect_frame());
        let frames = frames_start(&root);
        assert!(frames.is_dir() && frames_take(&root).is_empty());
        // Nobody asked: removed.
        png(&frames.join("frame-64.png"), true);
        assert!(frames_take(&root).is_empty() && !frames.join("frame-64.png").exists());
        // The launcher asks: the file `now`, then the frame is a photo of the launcher's.
        let id = ask_frame("key").unwrap();
        assert!(frames.join("now").is_file());
        png(&frames.join("frame-100.png"), false);
        assert!(frames_take(&root).is_empty() && frames.join("frame-100.png").is_file());
        png(&frames.join("frame-100.png"), true);
        assert_eq!(frames_take(&root), vec![false]);
        assert!(dir(&root).join(".photo_f1.png").is_file() && !frames.join("frame-100.png").exists());
        assert_eq!(came(), "key");
        assert!(!give_up(id));
        // The game's own, asked by our file.
        assert!(expect_frame());
        png(&frames.join("frame-200.png"), true);
        assert_eq!(frames_take(&root), vec![true]);
        // Two requests in a row that nothing answers: the engine writes none, not asked again.
        for _ in 0..2 {
            let id = ask_frame("key").unwrap();
            assert!(give_up(id));
            frame_missed();
        }
        assert!(ask_frame("key").is_none() && !frames.exists());
        frames_start(&root);
        frames_stop();
        assert!(ask_frame("key").is_none());
        // The photos an engine keeps itself: the new whole ones, once.
        let theirs = root.join("screenshots");
        fs::create_dir_all(&theirs).unwrap();
        png(&theirs.join("photo-old.png"), true);
        let mut seen: std::collections::HashSet<std::ffi::OsString> = fs::read_dir(&theirs).unwrap().flatten().map(|e| e.file_name()).collect();
        png(&theirs.join("photo-new.png"), true);
        png(&theirs.join("photo-half.png"), false);
        assert_eq!(engine_photos(&root, &theirs, &mut seen), 1);
        assert!(theirs.join("photo-old.png").is_file() && theirs.join("photo-half.png").is_file() && !theirs.join("photo-new.png").exists());
        assert_eq!(engine_photos(&root, &theirs, &mut seen), 0);
        let aside = |end: &str| fs::read_dir(dir(&root)).unwrap().flatten().filter(|e| { let n = e.file_name().to_string_lossy().into_owned(); n.starts_with(".photo_") && n.ends_with(end) }).count();
        assert_eq!(aside(".png"), 3);
        fs::write(dir(&root).join(".photo_1.bmp"), b"x").unwrap();
        drop_ours(&root);
        assert_eq!((aside(".bmp"), aside(".png")), (0, 3));
        let _ = fs::remove_dir_all(&root);
    }
}
