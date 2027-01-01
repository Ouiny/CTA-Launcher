//! A test menu over the game, whatever engine runs it on this PC.
//!
//! An engine loads every `.asi` of its mods folder into the game's process. Loaded there, this file waits for the
//! game's image, checks that it is build 1.0.2.1 (its size and its date), finds what it needs in its code by the bytes
//! around it, and makes one call the game does in each update a call of its own. With any other image, or if that call
//! is not there exactly once, it changes nothing and says so in its log. It opens no connection.
//!
//! Beside it: `cta-trainer.ini` (its settings), `cta-trainer.log` (what it did), `cta-trainer-positions.txt`.
//!
//! Free software, GPL-3.0-or-later; where each part comes from is said at the top of its file and in `CREDITS.txt`.

pub mod config;
pub mod data;
pub mod flight;
pub mod game;
pub mod hook;
pub mod mem;
pub mod menu;
pub mod names;
pub mod natives;
pub mod pad;
pub mod pattern;
pub mod places;
pub mod ui;

use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN,
};
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};

use game::{Game, GAME};
use mem::Head;
use places::{Site, Sites};

const LOG_MOST: u64 = 512 * 1024;

/// A line of the log, written at once.
fn log_in(folder: &Path, line: &str) {
    let path = folder.join("cta-trainer.log");
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_MOST) {
        let _ = std::fs::rename(&path, folder.join("cta-trainer.old.log"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
        let _ = writeln!(f, "{:02}:{:02}:{:02} UTC  {line}", s / 3600 % 24, s / 60 % 60, s % 60);
    }
}

/// What was found in the game's image, from copies of its code and of its unwind table.
pub struct Found {
    pub sites: Sites,
    pub natives: natives::Natives,
}

pub fn search(head: &Head, copy: impl Fn(&mem::Section) -> Vec<u8>) -> Found {
    let code: Vec<(usize, Vec<u8>)> = head.sections.iter().filter(|s| s.code).map(|s| (s.rva, copy(s))).collect();
    let unwind = head.sections.iter().find(|s| s.name.starts_with(b".pdata")).map(copy).unwrap_or_default();
    Found { sites: places::resolve(&code, head.size as usize), natives: natives::scan(&code, &natives::functions_of(&unwind)) }
}

/// Without these there is no menu.
const NEEDED: [Site; 3] = [Site::HookCall, Site::Defer, Site::PlayerPed];

impl Found {
    fn enough(&self) -> bool {
        NEEDED.iter().all(|s| self.sites.get(*s).is_some()) && self.natives.find(natives::PLAYER_PED_ID).is_some()
    }
}

/// Finds the game and takes our place in its update; the lines say what was found or why nothing was done.
pub fn settle(log: &impl Fn(&str)) -> Result<(), String> {
    const PATIENCE: Duration = Duration::from_secs(600);
    let began = Instant::now();
    let (base, head) = loop {
        match mem::find_game() {
            Some(found) => break found,
            None if began.elapsed() > PATIENCE => return Err("le jeu 1.0.2.1 n'a pas été trouvé en dix minutes : rien n'a été changé".into()),
            None => std::thread::sleep(Duration::from_millis(250)),
        }
    };
    log(&format!("jeu 1.0.2.1 trouvé en {base:#x}"));
    // The engine may still be filling the image: looked at until what is needed is there, and once more.
    let mut found = search(&head, |s| mem::copy_of(base, s));
    while !found.enough() {
        if began.elapsed() > PATIENCE {
            return Err(format!("ce qu'il faut n'est pas dans le code du jeu ({}) : rien n'a été changé", found.sites.missing.join(" ; ")));
        }
        std::thread::sleep(Duration::from_secs(1));
        found = search(&head, |s| mem::copy_of(base, s));
    }
    std::thread::sleep(Duration::from_secs(1));
    let found = search(&head, |s| mem::copy_of(base, s));
    if !found.enough() {
        return Err("le code du jeu a changé pendant la lecture : rien n'a été changé".into());
    }
    for line in &found.sites.missing {
        log(&format!("pas trouvé : {line}"));
    }
    let lost: Vec<&str> = natives::USED.iter().filter(|(_, h)| found.natives.find(*h).is_none()).map(|(name, _)| *name).collect();
    log(&format!("{} endroits sur {}, {} fonctions du jeu lues, manquantes : {}", found.sites.count(), places::SITES, found.natives.len(), if lost.is_empty() { "aucune".into() } else { lost.join(", ") }));
    let at = base + found.sites.get(Site::HookCall).ok_or("l'appel du jeu n'est plus là")?;
    let was: [u8; 5] = mem::read(at).ok_or("l'appel du jeu ne se lit pas")?;
    let named = hook::target(at, was).ok_or("l'appel du jeu n'en est plus un : rien n'a été changé")?;
    if !(base..base + head.size as usize).contains(&named) {
        log("un autre menu (ou le moteur) est déjà à cet endroit : il garde son tour, le nôtre s'ajoute");
    }
    let game = Game::new(base, head.size as usize, found.sites, found.natives, named);
    if let Err(why) = game.spawn_function() {
        log(&why);
    }
    GAME.set(game).map_err(|_| "le menu est déjà en place")?;
    let check = GAME.get().and_then(|g| g.sites.get(Site::ControlRead)).map(|rva| base + rva);
    // SAFETY: the call of `Site::HookCall`, which passes what `frame_hook` takes; this file is never unloaded.
    unsafe { hook::install(at, was, game::frame_hook as *const () as usize) }.map_err(|e| format!("{e} : rien n'a été changé"))?;
    // SAFETY: the game's control check, found once by its bytes; the byte it reads is a static of ours.
    match check.map(|at| unsafe { hook::detour(at, &places::CONTROL_READ_BEGINS, game::BLOCKED.as_ptr() as usize) }) {
        Some(Ok(())) => log("les commandes du jeu sont coupées pendant que le menu est ouvert"),
        Some(Err(why)) => log(&format!("les commandes du jeu ne seront pas coupées pendant le menu : {why}")),
        None => log("les commandes du jeu ne seront pas coupées pendant le menu : l'endroit n'a pas été trouvé"),
    }
    Ok(())
}

fn start(folder: PathBuf) {
    let log = |line: &str| log_in(&folder, line);
    let ini = folder.join("cta-trainer.ini");
    let text = std::fs::read(&ini).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_else(|_| {
        let _ = std::fs::write(&ini, config::DEFAULT);
        config::DEFAULT.into()
    });
    let (config, bad) = config::parse(&text);
    log(&format!("---- cta-trainer {} ----", env!("CARGO_PKG_VERSION")));
    bad.iter().for_each(|l| log(&format!("cta-trainer.ini, ligne pas comprise : {l}")));
    if !config.on {
        return log("éteint par actif=non : rien n'a été changé");
    }
    if let Err(why) = settle(&log) {
        return log(&why);
    }
    log(&format!("en place : {} ouvre le menu", config::key_name(config.open)));
    let kept = folder.join("cta-trainer-positions.txt");
    let menu = menu::Menu::new(config::places_of(&std::fs::read_to_string(&kept).unwrap_or_default()), config.line);
    ui::run(&config, menu, log, |places| {
        if let Err(e) = std::fs::write(&kept, config::places_text(places)) {
            log(&format!("les positions n'ont pas pu être écrites : {e}"));
        }
    });
}

/// The folder this file is in; the file stays loaded from then on.
unsafe fn folder() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    let mut module = std::ptr::null_mut();
    if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN, folder as *const () as *const u16, &mut module) == 0 {
        return None;
    }
    let mut name = vec![0u16; 32768];
    let n = GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize;
    let path = PathBuf::from(std::ffi::OsString::from_wide(name.get(..n)?));
    path.parent().map(Path::to_path_buf)
}

/// Whether this is the first copy of the menu in this process (it may be there as `.asi` and as `.dll`).
unsafe fn first() -> bool {
    let name = ui::wide(&format!("Local\\CTA-Trainer-{}", GetCurrentProcessId()));
    !CreateMutexW(std::ptr::null(), 0, name.as_ptr()).is_null() && GetLastError() != ERROR_ALREADY_EXISTS
}

/// # Safety
/// Called by the system's loader.
#[no_mangle]
#[allow(non_snake_case)]
pub unsafe extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
    if reason == 1 {
        DisableThreadLibraryCalls(module);
        std::thread::spawn(|| {
            // SAFETY: questions to the system on this file and this process.
            if let (true, Some(folder)) = unsafe { (first(), folder()) } {
                start(folder);
            }
        });
    }
    1
}
