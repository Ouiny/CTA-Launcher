#![windows_subsystem = "windows"]
//! Claude Theft Auto launcher: one window to pick a profile, tune explained settings,
//! play, and read each run's results. The UI is `ui/index.html` in a WebView2.

mod achievements;
mod analyze;
mod backend;
mod bench;
mod bogdy;
mod mandy;
mod mandy_keys;
mod modsreco;
mod modsx;
mod capture;
mod discord;
mod discord_sdk;
mod enginehook;
mod enginehook_keys;
mod friends;

mod ingame;
mod logo;
mod notes;
mod notice;
mod online;
mod pad;
mod pad_options;
mod pointer;
mod quick;
mod stats;
mod saves;
mod session;
mod shortcut;
mod settings_sync;
mod storage;
mod succes;
mod trainer;
mod sysstats;
mod toast;
mod virage;
mod vodka;
mod vodka_keys;
mod attach;
mod detect;
use analyze::RunResult;
use backend::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

const HTML: &str = include_str!("../ui/index.html");
/// The console mode (`--console`, experimental): a rail of tiles for a pad.
const DASH_HTML: &str = include_str!("../ui/dash.html");

/// Whether this run shows the console mode: asked for on the command line
/// (`--console`, or `--classic` for the other one), else the interface the
/// user left through last (`display.ui` in the settings).
/// The cover the pages show, as a data URL: the player's own picture when
/// there is one beside the launcher (`cover.webp`, `.png`, `.jpg`), else a
/// launcher's own drawing (`ui/cover.svg`: a city across the water at dusk).
/// No game artwork is built in.
/// The cover written into the page itself: the player's own one when it is
/// small, else the built-in one, since a page given as text is refused by
/// the web view past 2 MB. A larger one is sent once the page has started.
fn cover_in_page(root: &Path) -> String {
    Some(cover(root)).filter(|c| c.len() <= COVER_IN_PAGE).unwrap_or_else(cover_plain)
}

/// The most a cover may weigh to be written into the page: what the page's own text leaves of
/// [`PAGE_MOST`].
const COVER_IN_PAGE: usize = PAGE_MOST - CITY_IN_PAGE - if DASH_HTML.len() > HTML.len() { DASH_HTML.len() } else { HTML.len() };

/// The built-in city written into the page a second time (`__CITY__`), so the Réglages' « Notre ville »
/// shows it while the player's own picture or video stays kept: the size of [`cover_plain`].
const CITY_IN_PAGE: usize = "data:image/svg+xml;base64,".len() + include_str!("../ui/cover.svg").len().div_ceil(3) * 4;

/// The most a page given as text may weigh with its cover. The web view refuses 2 MiB, counted on
/// a form of the text a third larger than it: 1 572 864 bytes of ours, and a page of 1 613 486 was
/// refused where one of 1 571 975 was taken. Kept well under.
const PAGE_MOST: usize = 1_500_000;

fn cover_plain() -> String {
    format!("data:image/svg+xml;base64,{}", base64(include_str!("../ui/cover.svg").as_bytes()))
}

fn cover(root: &Path) -> String {
    for (name, kind) in backend::COVERS {
        if let Ok(bytes) = fs::read(root.join(name)) {
            return format!("data:image/{kind};base64,{}", base64(&bytes));
        }
    }
    cover_plain()
}

/// A choice of the interface written into the page itself (its colour
/// theme, its opening turned off): the settings' word when it is a plain one, else nothing, which
/// the page takes as its default.
fn page_word(root: &Path, key: &str) -> String {
    backend::display_setting(root, key).filter(|w| w.len() <= 16 && w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())).unwrap_or_default()
}

/// The colour theme written into the page: the one picked since the engines have their own colours
/// (`dash_theme_v` is `2`), else those colours (`engine`), as the page itself decides.
fn theme_word(root: &Path) -> String {
    if page_word(root, "dash_theme_v") == "2" { page_word(root, "dash_theme") } else { "engine".into() }
}

/// The page's sounds (the opening's and the menu's), by name: too large for the
/// page's own text, they are asked through the video's scheme as `/snd/<name>.mp3`.
/// Built in with the `sons` feature, which is on unless asked otherwise;
/// without it there are none and the page plays its own tones.
#[cfg(not(feature = "sons"))]
const SOUNDS: [(&str, &[u8]); 0] = [];
#[cfg(feature = "sons")]
const SOUNDS: [(&str, &[u8]); 11] = [
    ("moteur", include_bytes!("../ui/sons/moteur.mp3")),
    ("impact", include_bytes!("../ui/sons/impact.mp3")),
    ("sirene", include_bytes!("../ui/sons/sirene.mp3")),
    ("ouverture", include_bytes!("../ui/sons/ouverture.mp3")),
    ("signature", include_bytes!("../ui/sons/signature.mp3")),
    ("lancer-jeu", include_bytes!("../ui/sons/lancer-jeu.mp3")),
    ("menu-deplacer", include_bytes!("../ui/sons/menu-deplacer.mp3")),
    ("menu-ouvrir", include_bytes!("../ui/sons/menu-ouvrir.mp3")),
    ("menu-retour", include_bytes!("../ui/sons/menu-retour.mp3")),
    ("menu-choisir", include_bytes!("../ui/sons/menu-choisir.mp3")),
    ("menu-refus", include_bytes!("../ui/sons/menu-refus.mp3")),
];

/// The scheme the page asks the background video through: too large for the
/// page's own text, the file is served from the launcher's data, a piece per
/// request. The web view reaches it as `http://<scheme>.localhost/<name>`.
const VIDEO_SCHEME: &str = "ctavideo";
/// The most bytes one answer carries; the player asks for what follows.
const VIDEO_PIECE: u64 = 4 << 20;

/// The address of the background video for the page (it changes with the
/// file, so that a new one is not taken for the old), or none.
fn video_url(root: &Path) -> Option<String> {
    let (path, _, len) = backend::video_file(root)?;
    let stamp = fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Some(format!("http://{VIDEO_SCHEME}.localhost/{}?v={stamp}-{len}", path.file_name()?.to_str()?))
}

/// The address of the launcher's music for the page, or none.
fn music_url(root: &Path) -> Option<String> {
    let (path, _, len) = backend::music_file(root)?;
    let stamp = fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Some(format!("http://{VIDEO_SCHEME}.localhost/{}?v={stamp}-{len}", path.file_name()?.to_str()?))
}

/// The answer to a request for the background video: the piece of the file
/// its `Range` asks for (206), a refusal for a range the file does not have
/// (416), nothing for any other name or without a video (404).
fn video_reply(root: &Path, path: &str, range: Option<&str>) -> wry::http::Response<std::borrow::Cow<'static, [u8]>> {
    use std::io::{Read, Seek, SeekFrom};
    let reply = |status: u16| wry::http::Response::builder().status(status).header("Accept-Ranges", "bytes").header("Cache-Control", "no-store");
    let none = |status: u16| reply(status).body(std::borrow::Cow::Borrowed(&[][..])).unwrap();
    // An achievement's picture from the player's folder (`/ach/7.png`), whole.
    // A picture of the game the launcher took (`/shot/<name>.jpg`), whole.
    // One of the page's sounds, whole; read by the page's script, which another origin's answer must allow.
    if let Some(name) = path.strip_prefix("/snd/") {
        return match SOUNDS.iter().find(|(n, _)| name.strip_suffix(".mp3") == Some(*n)) {
            Some((_, bytes)) => wry::http::Response::builder().status(200).header("Content-Type", "audio/mpeg").header("Access-Control-Allow-Origin", "*").body(std::borrow::Cow::Borrowed(*bytes)).unwrap(),
            None => none(404),
        };
    }
    if let Some(name) = path.strip_prefix("/shot/") {
        return match capture::picture(root, name) {
            Some(bytes) => reply(200).header("Content-Type", "image/jpeg").body(std::borrow::Cow::Owned(bytes)).unwrap(),
            None => none(404),
        };
    }
    if let Some(name) = path.strip_prefix("/ach/") {
        return match achievements::picture(root, name) {
            Some((bytes, kind)) => reply(200).header("Content-Type", kind).body(std::borrow::Cow::Owned(bytes)).unwrap(),
            None => none(404),
        };
    }
    // The background video or the launcher's music, each under its own name.
    let named = |f: &(std::path::PathBuf, &'static str, u64)| f.0.file_name().and_then(|n| n.to_str()) == Some(path.trim_start_matches('/'));
    let Some((file, kind, total)) = backend::video_file(root).filter(named).or_else(|| backend::music_file(root).filter(named)) else {
        return none(404);
    };
    let Some((first, last)) = backend::video_range(range, total, VIDEO_PIECE) else {
        return reply(416).header("Content-Range", format!("bytes */{total}")).body(std::borrow::Cow::Borrowed(&[][..])).unwrap();
    };
    let mut bytes = vec![0u8; (last - first + 1) as usize];
    let read = fs::File::open(&file).and_then(|mut f| f.seek(SeekFrom::Start(first)).and_then(|_| f.read_exact(&mut bytes)));
    if read.is_err() {
        return none(404);
    }
    reply(if range.is_none() && last + 1 == total { 200 } else { 206 })
        .header("Content-Type", kind)
        .header("Content-Range", format!("bytes {first}-{last}/{total}"))
        .header("Content-Length", bytes.len())
        .body(std::borrow::Cow::Owned(bytes))
        .unwrap()
}

/// The achievements just unlocked that no picture has been told for yet.
static ACH_NEW: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// What the page is told of a picture: its name or why there is none, why it
/// was taken, and for an achievement's which one (the first when several
/// came at once), so the page has its card drawn on it.
fn shot_said(kept: Result<String, String>, why: &str) -> Value {
    let ach = (why == "ach").then(|| std::mem::take(&mut *ACH_NEW.lock().unwrap_or_else(|e| e.into_inner())).into_iter().next()).flatten();
    match kept {
        Ok(name) => json!({"type": "shot", "name": name, "why": why, "ach": ach}),
        Err(e) => json!({"type": "shot", "error": e, "why": why}),
    }
}

/// Takes a picture of the game and tells the page (its name, or why not).
/// The engine is asked first, for the game's own picture without its panel:
/// [`watch_shots`] tells the page when it comes. With an engine that has no
/// such request, or when nothing came in three seconds, the screen is copied.
fn shot(root: &Path, proxy: &EventLoopProxy<UserEvent>, why: &'static str) {
    let (root, proxy) = (root.to_path_buf(), proxy.clone());
    std::thread::spawn(move || {
        let pid = GAME_PID.load(Ordering::SeqCst);
        // Vodka and the engines made from it: a frame of theirs, from before their panels are drawn.
        if let Some(id) = capture::ask_frame(why) {
            std::thread::sleep(std::time::Duration::from_secs(3));
            if !capture::give_up(id) {
                return;
            }
            capture::frame_missed();
        }
        if pid != 0 && capture::ask_engine(pid) {
            let id = capture::asked(why);
            std::thread::sleep(std::time::Duration::from_secs(3));
            if !capture::give_up(id) {
                return;
            }
        }
        send(&proxy, shot_said(capture::take(&root, why), why));
    });
}

/// The kept pictures and where the page reads them.
fn shots_info(root: &Path) -> Value {
    json!({"type": "shots", "items": capture::list(root), "base": format!("http://{VIDEO_SCHEME}.localhost/shot/")})
}

/// While the game runs: a picture at each achievement it unlocks (`at_ach`),
/// and the photos the engine writes, which it says in its log: the game's
/// own (its photo mode) and the ones [`shot`] asked for. Looked at four times
/// a second, by the achievements file's time and the log's size.
///
/// With Vodka and the engines made from it, the frames the engine writes on demand are taken in
/// too (`capture::frames_take`). `engine_photos`: the folder where the engine keeps the game's
/// photos itself. `now_photos`: our file asks the engine for a frame at each photo of the game,
/// and that frame is kept in place of our file's own, which is kept only when none comes.
fn watch_shots(root: &Path, proxy: &EventLoopProxy<UserEvent>, log: PathBuf, at_ach: bool, engine_photos: Option<PathBuf>, now_photos: bool) {
    use std::io::{Read, Seek, SeekFrom};
    let (root, proxy) = (root.to_path_buf(), proxy.clone());
    std::thread::spawn(move || {
        let keep = |root: &Path| {
            for (why, kept) in capture::keep_photos(root) {
                send(&proxy, shot_said(kept, why));
            }
        };
        let mut photos_seen: std::collections::HashSet<std::ffi::OsString> =
            engine_photos.iter().flat_map(|f| fs::read_dir(f).into_iter().flatten().flatten().map(|e| e.file_name())).collect();
        // Our file's photo waiting for the engine's frame of the same moment, and when such a frame last came.
        let (mut ours_since, mut engine_last): (Option<std::time::Instant>, Option<std::time::Instant>) = (None, None);
        let recent = |t: Option<std::time::Instant>, ms: u64| t.is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(ms));
        let file = saves::title_dir(&root).join(achievements::FILE);
        let got = |root: &Path| -> Vec<String> { achievements::list(root).into_iter().filter(|a| a.percent >= 100).map(|a| a.id).collect() };
        let stamp = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
        let (mut seen, mut had, mut read) = (stamp(&file), got(&root), log.metadata().map(|m| m.len()).unwrap_or(0));
        while GAME_PID.load(Ordering::SeqCst) != 0 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if at_ach && stamp(&file) != seen {
                seen = stamp(&file);
                let now = got(&root);
                let new: Vec<String> = now.iter().filter(|id| !had.contains(id)).cloned().collect();
                if !new.is_empty() {
                    ACH_NEW.lock().unwrap_or_else(|e| e.into_inner()).extend(new);
                    shot(&root, &proxy, "ach");
                }
                had = now;
            }
            let len = log.metadata().map(|m| m.len()).unwrap_or(read);
            if len > read {
                let mut new = Vec::new();
                let ok = fs::File::open(&log).and_then(|mut f| f.seek(SeekFrom::Start(read)).and_then(|_| f.read_to_end(&mut new))).is_ok();
                let said = String::from_utf8_lossy(&new).into_owned();
                if ok && now_photos {
                    for _ in said.matches(capture::ASKED_BY_GAME) {
                        capture::expect_frame();
                    }
                }
                if ok && said.contains(capture::SAVED) {
                    if !now_photos {
                        keep(&root);
                    } else if recent(engine_last, 3000) {
                        capture::drop_ours(&root);
                    } else {
                        ours_since = Some(std::time::Instant::now());
                    }
                }
            }
            read = len;
            let frames = capture::frames_take(&root);
            if frames.contains(&true) {
                capture::drop_ours(&root);
                (ours_since, engine_last) = (None, Some(std::time::Instant::now()));
            }
            if !frames.is_empty() {
                keep(&root);
            }
            if ours_since.is_some() && !recent(ours_since, 1500) {
                ours_since = None;
                keep(&root);
            }
            if engine_photos.as_ref().is_some_and(|folder| capture::engine_photos(&root, folder, &mut photos_seen) > 0) {
                keep(&root);
            }
        }
    });
}

/// The achievements the engine has kept and the pictures there are for them.
fn achievements_info(root: &Path) -> Value {
    json!({"type": "achievements", "items": achievements::list(root), "pictures": achievements::pictures(root),
        "base": format!("http://{VIDEO_SCHEME}.localhost/ach/")})
}

/// How many achievements the engine has kept as unlocked (at 100 %).
fn achievements_unlocked(root: &Path) -> u32 {
    achievements::list(root).iter().filter(|a| a.percent >= 100).count() as u32
}

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= c.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// The console mode's window when nothing is over a game: over the whole
/// screen, or a window with its title bar (`WINDOWED`), at the size the
/// window was made with.
fn whole_or_window(window: &tao::window::Window) {
    if WINDOWED.load(Ordering::SeqCst) {
        window.set_fullscreen(None);
        window.set_decorations(true);
        if let Some(m) = window.current_monitor().or_else(|| window.primary_monitor()) {
            // Three quarters of the screen, centred: the quick menu's strip left it narrow.
            let (size, at) = (m.size(), m.position());
            let (w, h) = (size.width * 3 / 4, size.height * 3 / 4);
            window.set_inner_size(tao::dpi::PhysicalSize::new(w, h));
            window.set_outer_position(tao::dpi::PhysicalPosition::new(at.x + (size.width - w) as i32 / 2, at.y + (size.height - h) as i32 / 2));
        }
    } else {
        window.set_decorations(false);
        window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
    }
}

/// What the page shows of the installed engine.
fn engine_info(root: &Path) -> Value {
    let (source, tag) = backend::engine_installed(root);
    let own_warm = backend::engine_warms(root);
    let preload = !own_warm && backend::engine_words(root).preload;
    json!({"type": "engine", "source": source, "tag": tag, "warm": own_warm || preload, "preload": preload, "installed": backend::larp_dir(root).is_some(), "fork": backend::FORK_OFFERED, "city": backend::city_engine(root), "mem": backend::last_run_memory(root), "suggest": backend::engine_for_gpu(), "before": backend::engine_before(root).0, "before_tag": backend::engine_before(root).1, "xess": backend::xess_state(root),
        "vodka": {"installed": vodka::dir(root).is_some(), "tag": vodka::installed(root), "saves": saves::held(root, "vodka"), "prepared": vodka::prepared(root), "pro": backend::ps5_pro_state(root)}, "larp_saves": saves::held(root, "larp"),
        // VIctory Bogdy, the third engine: made for AMD Radeon cards (`amd`: this PC's is one).
        "bogdy": {"adopted": bogdy::adopt_theirs(root), "installed": bogdy::dir(root).is_some(), "tag": bogdy::installed(root), "saves": saves::held(root, "bogdy"), "prepared": bogdy::prepared(root),
            "amd": vodka::card_of(backend::engine_for_gpu()) == "amd"},
        // Mandy, the fourth engine. The engines already on this PC are told apart (`detect`).
        "mandy": {"adopted": mandy::adopt_theirs(root), "installed": mandy::dir(root).is_some(), "tag": mandy::installed(root), "saves": saves::held(root, "mandy"), "prepared": mandy::prepared(root)},
        // EngineHook, the fifth engine: taken from a folder of this PC, in the variant that folder holds.
        "enginehook": {"installed": enginehook::dir(root).is_some(), "tag": enginehook::installed(root), "variant": enginehook::variant(root), "saves": saves::held(root, "enginehook"), "prepared": enginehook::prepared(root), "mods_held": enginehook::mods_held(root), "runs": enginehook::route_runs(root),
            "cache": enginehook::cache_outside(root).map(|(path, size)| json!({"path": path, "size": size}))}})
}

/// The sizes on disk as the UI shows them.
fn storage_info(root: &Path) -> Value {
    let found = storage::scan(root, std::env::current_exe().ok().as_deref());
    // VIctory Bogdy's cache, when it reads the one its own launcher filled: outside the game's folder, shown only.
    let outside = bogdy::cache_outside(root).map(|(path, size)| json!({"path": path, "size": size}));
    // Mandy's, the same way.
    let mandy_outside = mandy::cache_outside(root).map(|(path, size)| json!({"path": path, "size": size}));
    // The space left on the game's disk, for the Diagnostic page's checks (null when Windows does not say).
    json!({"type": "storage", "engine": found.engine, "vodka": found.vodka, "bogdy": found.bogdy, "bogdy_cache": outside, "mandy": found.mandy, "mandy_cache": mandy_outside,
        "enginehook": found.enginehook, "enginehook_cache": enginehook::cache_outside(root).map(|(path, size)| json!({"path": path, "size": size})), "items": found.items, "free": storage::free_space(root)})
}

/// The console interface, the one made for Larp, unless the classic one
/// (it sets the older engine only) is asked for.
fn console_mode() -> bool {
    !std::env::args().any(|a| a == "--classic")
}
/// The window icon, 64x64 RGBA: the player's own beside the launcher
/// (`icon64.rgba`) when there is one of that size, else our mark.
fn icon(root: &Path) -> Vec<u8> {
    match fs::read(root.join("icon64.rgba")) {
        Ok(own) if own.len() == 64 * 64 * 4 => own,
        _ => logo::mark64(),
    }
}

static RUNNING: AtomicBool = AtomicBool::new(false);

enum UserEvent {
    Js(String),
    /// A pad's home button (console mode).
    Home(pad::Press),
    /// One of the launcher's keys over the game, F1 or F2 (console mode).
    Key(ingame::Key),
    /// What the console mode shows over the running game: "home" (the whole
    /// launcher), "guide" (the quick menu, a strip on the left), "none".
    Overlay(String),
    /// The window down to the taskbar (console mode, for a warm-up).
    Minimize,
    /// A warm-up ended: the taskbar button flashes if the player is elsewhere.
    Attention,
    /// A Windows notification with this text (a warm-up ended).
    Notice(String),
    /// The console mode in a window (true) or over the whole screen.
    Windowed(bool),
    /// A card over the game (an achievement unlocked): what its page shows.
    Toast(Value),
    /// The card's page is loaded and takes what waits for it.
    ToastReady,
    /// The last card has left: its window is put away.
    ToastDone,
}

/// This start was asked to join the group's permanent server: its session has no code to say so.
static ON_SERVER: AtomicBool = AtomicBool::new(false);
/// The running game's process id, 0 without one.
static GAME_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Whether the game that runs (or starts) is Mandy's: the launcher's keys over it are others ([`ingame::keys`]).
static GAME_MANDY: AtomicBool = AtomicBool::new(false);
/// Set when the launcher itself closes the game: that end is not a crash.
static STOP_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The start asked is EngineHook's own benchmark (its camera route), not a game.
static EH_ROUTE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The warm-up this launcher started (`larp warm`), 0 with none.
/// The console mode is shown in a window, not over the whole screen.
static WINDOWED: AtomicBool = AtomicBool::new(false);
/// The launcher's window is the active one (told to the page at its start,
/// which may come after the window took the front).
static ACTIVE: AtomicBool = AtomicBool::new(false);
static WARM_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The shader preparation this launcher started with Vodka (`vodka.exe prepare-shaders`), 0 with none.
static VODKA_WARM_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The game is held still while the launcher or the quick menu is shown over
/// it (`display.menu_pause`, on unless "0").
static MENU_PAUSE: AtomicBool = AtomicBool::new(true);
/// The running game's engine reads its settings file again during the game
/// (`backend::engine_rereads`, looked at when the game starts).
static LIVE_SET: AtomicBool = AtomicBool::new(false);
/// For this run only, the quick menu let the game run behind the menus
/// (`menu_hold` off): it is not held, whatever `MENU_PAUSE` says.
static RUN_BEHIND: AtomicBool = AtomicBool::new(false);

/// Takes the player's choice from the settings; turned off, a game held is let go at once.
fn menu_pause_from(s: &Settings) {
    let on = s.display.get("menu_pause").map(String::as_str) != Some("0");
    if MENU_PAUSE.swap(on, Ordering::SeqCst) && !on {
        ingame::resume();
    }
}

/// Back to the game from a menu over it, once the key that asked is let go.
fn back_to_game(proxy: &EventLoopProxy<UserEvent>) {
    let proxy = proxy.clone();
    std::thread::spawn(move || {
        ingame::keys_up();
        let _ = proxy.send_event(UserEvent::Overlay("none".into()));
    });
}

#[derive(Serialize, Deserialize, Clone)]
struct RunEntry {
    id: String,
    date: String,
    profile: String,
    variant: Option<String>,
    framegen: bool,
    safe: bool,
    overrides: BTreeMap<String, Option<String>>,
    log: String,
    imported: bool,
    result: RunResult,
}

fn history_path(root: &Path) -> PathBuf {
    backend::store_dir(root).join("history.json")
}

fn load_history(root: &Path) -> Vec<RunEntry> {
    fs::read_to_string(history_path(root))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_history(root: &Path, h: &[RunEntry]) {
    if let Ok(t) = serde_json::to_string_pretty(h) {
        let _ = fs::write(history_path(root), t);
    }
}

/// First start: earlier runs we saved by hand (`logs/run_*.log`) become history entries.
fn import_old_logs(root: &Path) -> Vec<RunEntry> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root.join("logs")) else { return out };
    let mut files: Vec<_> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            n.starts_with("run_") && n.ends_with(".log")
        })
        .collect();
    files.sort();
    for p in files {
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        let Ok(bytes) = fs::read(&p) else { continue };
        let result = analyze::analyze(&String::from_utf8_lossy(&bytes));
        if result.world_seconds < 10 {
            continue;
        }
        let low = name.to_ascii_lowercase();
        let profile = if low.contains("w16") {
            "W16"
        } else if low.contains("merge") {
            "MERGE"
        } else if low.contains("patch") {
            "PATCH"
        } else {
            "DIAG"
        }
        .to_string();
        let date = name.get(4..14).unwrap_or("").to_string();
        out.push(RunEntry {
            id: name.clone(),
            date,
            profile,
            variant: None,
            framegen: !low.contains("fg_off"),
            safe: false,
            overrides: BTreeMap::new(),
            log: p.display().to_string(),
            imported: true,
            result,
        });
    }
    out
}

fn send(proxy: &EventLoopProxy<UserEvent>, v: Value) {
    let _ = proxy.send_event(UserEvent::Js(format!("window.host({v})")));
}

fn error(proxy: &EventLoopProxy<UserEvent>, msg: impl Into<String>) {
    send(proxy, json!({"type": "error", "message": msg.into()}));
}

/// The game's executable as the UI shows it.
fn game_info(root: &Path) -> Value {
    let (exe, ok) = backend::game_exe(root);
    json!({"type": "game", "exe": exe, "ok": ok})
}

/// True when `config.bat` names a game executable that exists; else asks for
/// one with a file dialog and writes it (false when cancelled).
fn ensure_game(root: &Path, proxy: &EventLoopProxy<UserEvent>) -> bool {
    let (exe, ok) = backend::game_exe(root);
    if ok {
        return true;
    }
    send(proxy, json!({"type": "status", "text": "Exe du jeu introuvable : choisis-le dans la fenêtre qui s'ouvre…"}));
    let Some(picked) = backend::pick_game_exe(exe.as_deref()) else {
        send(proxy, json!({"type": "status", "text": ""}));
        error(proxy, "Exe du jeu introuvable. Clique sur « Changer… » pour le choisir.");
        return false;
    };
    if let Err(e) = backend::set_game_exe(root, &picked) {
        error(proxy, format!("config.bat non écrit : {e}"));
        return false;
    }
    send(proxy, game_info(root));
    send(proxy, json!({"type": "status", "text": ""}));
    true
}

/// Asks the engine, off the interface's thread, how many shaders a warm-up
/// would make, and tells the interface (nothing when it cannot say). Not
/// while the game or a warm-up runs, and one at a time.
fn warm_check(root: &Path, s: Settings, proxy: &EventLoopProxy<UserEvent>) {
    static CHECKING: AtomicBool = AtomicBool::new(false);
    if backend::larp_dir(root).is_none() || RUNNING.load(Ordering::SeqCst) || CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    let (root, proxy) = (root.to_path_buf(), proxy.clone());
    std::thread::spawn(move || {
        if let Some((missing, of)) = backend::warm_check_larp(&root, &s) {
            send(&proxy, json!({"type": "larp_warm_check", "missing": missing, "of": of}));
        }
        CHECKING.store(false, Ordering::SeqCst);
    });
}

/// Whether the game runs, as the Mods pages tell it: a mod being installed also holds `RUNNING`, and is no game.
fn game_runs() -> bool {
    GAME_PID.load(Ordering::SeqCst) != 0 || (RUNNING.load(Ordering::SeqCst) && !modsreco::BUSY.load(Ordering::SeqCst))
}

fn handle(msg: &str, root: &Path, proxy: &EventLoopProxy<UserEvent>) {
    let Ok(v) = serde_json::from_str::<Value>(msg) else { return };
    let cmd = v["cmd"].as_str().unwrap_or("").to_string();
    let settings: Option<Settings> = serde_json::from_value(v["settings"].clone()).ok();
    if let Some(s) = &settings {
        menu_pause_from(s);
    }
    let (root, proxy) = (root.to_path_buf(), proxy.clone());
    match cmd.as_str() {
        "init" => {
            std::thread::spawn(move || {
                let profiles = backend::profiles(&root);
                let settings = backend::load_settings(&root, &profiles);
                let mut history = load_history(&root);
                if history.is_empty() {
                    history = import_old_logs(&root);
                    save_history(&root, &history);
                }
                send(&proxy, json!({
                    "type": "init",
                    "version": env!("CARGO_PKG_VERSION"),
                    "cover_own": backend::COVERS.iter().any(|(n, _)| root.join(n).exists()),
                    "video": video_url(&root),
                    "music": music_url(&root),
                    "root": root.display().to_string(),
                    "profiles": profiles,
                    "settings": settings,
                    "history": history,
                    "running": RUNNING.load(Ordering::Relaxed),
                    "larp": backend::larp_dir(&root).is_some(),
                    "vodka": vodka::dir(&root).is_some(),
                    "played": stats::played(&root),
                    "focused": ACTIVE.load(Ordering::SeqCst),
                }));
                let own = cover(&root);
                if own.len() > COVER_IN_PAGE {
                    send(&proxy, json!({"type": "cover", "url": own, "own": true}));
                }
                send(&proxy, game_info(&root));
                send(&proxy, json!({"type": "hardware", "hw": backend::hardware()}));
                send(&proxy, logo::message(&root, base64));
                warm_check(&root, settings, &proxy);
            });
        }
        "capture" => {
            let Some(s) = settings else { return };
            std::thread::spawn(move || {
                let _ = backend::save_settings(&root, &s);
                if !ensure_game(&root, &proxy) {
                    return;
                }
                match backend::capture(&root, &s) {
                    Ok(cap) => send(&proxy, json!({"type": "captured", "profile": s.profile, "cap": cap})),
                    Err(e) => error(&proxy, e),
                }
            });
        }
        // The game's executable from a file dialog; the interface is told what
        // it is afterwards, the dialog cancelled too.
        "pick_game" => {
            std::thread::spawn(move || {
                let (exe, _) = backend::game_exe(&root);
                if let Some(p) = backend::pick_game_exe(exe.as_deref()) {
                    if let Err(e) = backend::set_game_exe(&root, &p) {
                        return error(&proxy, format!("config.bat non écrit : {e}"));
                    }
                }
                send(&proxy, game_info(&root));
            });
        }
        "engine_info" => {
            std::thread::spawn(move || send(&proxy, engine_info(&root)));
        }
        "engine_check" => {
            let source = v["source"].as_str().unwrap_or("").to_string();
            let beta = settings.as_ref().map_or_else(|| backend::engine_beta(&root), |s| s.display.get("engine_beta").is_some_and(|v| v == "1"));
            std::thread::spawn(move || match backend::engine_latest(&source, beta) {
                Ok((tag, _, size, test)) => send(&proxy, json!({"type": "engine_latest", "source": source, "tag": tag, "size": size, "test": test})),
                Err(e) => send(&proxy, json!({"type": "engine_latest", "source": source, "error": e})),
            });
        }
        // What an engine's releases newer than the installed one changed, in their authors' words (`notes`).
        "engine_notes" => {
            let (engine, source) = (v["engine"].as_str().unwrap_or("").to_string(), v["source"].as_str().unwrap_or("").to_string());
            let beta = settings.as_ref().map_or_else(|| backend::engine_beta(&root), |s| s.display.get("engine_beta").is_some_and(|v| v == "1"));
            std::thread::spawn(move || send(&proxy, notes::of(&root, &engine, &source, beta)));
        }
        "engine_update" => {
            let source = v["source"].as_str().unwrap_or("").to_string();
            let beta = settings.as_ref().map_or_else(|| backend::engine_beta(&root), |s| s.display.get("engine_beta").is_some_and(|v| v == "1"));
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                // The saves as they are before another engine reads them.
                saves_before_start(&root, &proxy, &backend::load_settings(&root, &backend::profiles(&root)));
                let res = backend::engine_update(&root, &source, beta, |step| send(&proxy, json!({"type": "engine_step", "step": step})));
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "engine_done", "tag": tag})),
                    Err(e) => send(&proxy, json!({"type": "engine_done", "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // The engines already on this PC, outside the launcher (`engine`: one of them), told to the page;
        // only a folder told this way is taken back from it (`engine_import`).
        "detect" => {
            let only = v["engine"].as_str().filter(|e| detect::ENGINES.iter().any(|x| x.0 == *e)).map(str::to_string);
            std::thread::spawn(move || {
                let look = detect::look(&root, only.as_deref());
                detect::remember(&look.finds);
                send(&proxy, json!({"type": "detected", "engine": only, "finds": look.finds, "capped": look.capped}));
            });
        }
        // The one import of every engine: a folder detection told (`from`), or the file dialog's choice
        // (`from`: `pick`). `saves`: the player's choice when both hold saves (`keep`, `take`), asked of
        // the page first (`engine_import_ask`). Its steps told, then what it did.
        "engine_import" => {
            let want = v["engine"].as_str().map(str::to_string);
            let from = v["from"].as_str().unwrap_or("").to_string();
            let choice = v["saves"].as_str().unwrap_or("").to_string();
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let found = match from.as_str() {
                    "pick" => match backend::pick_engine_exe() {
                        Some(named) => detect::of_named(&root, &named).map(Some),
                        None => Ok(None),
                    },
                    folder => detect::remembered(want.as_deref(), folder).map(Some).ok_or_else(|| "Ce dossier n'est pas un de ceux proposés.".to_string()),
                };
                let f = match found {
                    Ok(Some(f)) => f,
                    Ok(None) => {
                        RUNNING.store(false, Ordering::SeqCst);
                        return send(&proxy, json!({"type": "engine_imported", "engine": want, "cancelled": true}));
                    }
                    Err(e) => {
                        RUNNING.store(false, Ordering::SeqCst);
                        return send(&proxy, json!({"type": "engine_imported", "engine": want, "error": e}));
                    }
                };
                if detect::needs_choice(&root, &f) && !detect::CHOICES.contains(&choice.as_str()) {
                    detect::remember(std::slice::from_ref(&f));
                    RUNNING.store(false, Ordering::SeqCst);
                    return send(&proxy, json!({"type": "engine_import_ask", "find": f}));
                }
                let engine = f.engine;
                let conflict = detect::needs_choice(&root, &f);
                let res = detect::import(&root, &f, &choice, |step| send(&proxy, json!({"type": "engine_import_step", "engine": engine, "step": step})));
                detect::note(&root, &f, &choice, conflict, &res);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(done) => send(&proxy, json!({"type": "engine_imported", "engine": engine, "tag": done.tag, "brought": done.brought, "kept": done.kept, "console": done.console})),
                    Err(e) => send(&proxy, json!({"type": "engine_imported", "engine": engine, "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Vodka, the second engine: its newest release, then its install or update on the player's click.
        "vodka_check" => {
            std::thread::spawn(move || match vodka::latest() {
                Ok((tag, size)) => send(&proxy, json!({"type": "vodka_latest", "tag": tag, "size": size})),
                Err(e) => send(&proxy, json!({"type": "vodka_latest", "error": e})),
            });
        }
        "vodka_install" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = vodka::install(&root, |step| send(&proxy, json!({"type": "vodka_step", "step": step})));
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "vodka_done", "tag": tag})),
                    Err(e) => send(&proxy, json!({"type": "vodka_done", "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // The vendor files Vodka's release lists for this PC's card, and one set of them downloaded on the player's click.
        "vodka_runtimes" => {
            std::thread::spawn(move || send(&proxy, json!({"type": "vodka_runtimes", "items": vodka::runtimes(&root, vodka::card_of(backend::engine_for_gpu()))})));
        }
        "vodka_runtime_get" => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let card = vodka::card_of(backend::engine_for_gpu());
                let res = vodka::runtime_get(&root, card, &id, |_| {});
                RUNNING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "vodka_runtime_done", "id": id, "error": res.err()}));
                send(&proxy, json!({"type": "vodka_runtimes", "items": vodka::runtimes(&root, card)}));
            });
        }
        // Vodka's shaders prepared ahead of a run, in the mode asked (`full`, `fast`, `balanced`), its
        // output told line by line; held as a warm-up of Larp's is, and stopped the same way.
        "vodka_warm" => {
            let mode = v["mode"].as_str().unwrap_or("").to_string();
            let s = settings.unwrap_or_else(|| backend::load_settings(&root, &backend::profiles(&root)));
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                // Its count as it goes, and what it says it did at the end, kept when it ends well.
                let mut did = None;
                discord::warming(true);
                let res = vodka::prepare(&root, &s, &mode, |pid| VODKA_WARM_PID.store(pid, Ordering::SeqCst), |line| {
                    if let Some((done, total)) = vodka::progress(line) {
                        send(&proxy, json!({"type": "vodka_warm_progress", "done": done, "of": total}));
                    }
                    did = vodka::summary(line).or(did);
                    send(&proxy, json!({"type": "vodka_warm_line", "line": line}));
                });
                if let (Ok(Some(0)), Some(did)) = (&res, did) {
                    vodka::prepared_keep(&root, &mode, did);
                }
                // Stopped by the player when its id was taken back first.
                let stopped = VODKA_WARM_PID.swap(0, Ordering::SeqCst) == 0;
                discord::warming(false);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(code) => send(&proxy, json!({"type": "vodka_warm_done", "mode": mode, "code": code, "error": Value::Null, "stopped": stopped})),
                    Err(e) => send(&proxy, json!({"type": "vodka_warm_done", "mode": mode, "code": Value::Null, "error": e, "stopped": false})),
                }
                send(&proxy, engine_info(&root));
                let _ = proxy.send_event(UserEvent::Attention);
            });
        }
        "vodka_warm_stop" => {
            let pid = VODKA_WARM_PID.swap(0, Ordering::SeqCst);
            if pid != 0 {
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(0x0800_0000)
                    .spawn();
            }
        }
        // Vodka taken off the game's folder, its saves first kept as a copy when asked (`keep_saves`).
        "vodka_remove" => {
            let keep = v["keep_saves"].as_bool().unwrap_or(true);
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = vodka::remove(&root, keep);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(kept) => send(&proxy, json!({"type": "vodka_removed", "error": Value::Null, "kept": kept})),
                    Err(e) => send(&proxy, json!({"type": "vodka_removed", "error": e, "kept": Value::Null})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // VIctory Bogdy, the third engine: its newest release, its install or update on the player's
        // click (the one already on this PC is taken by `engine_import`).
        "bogdy_check" => {
            std::thread::spawn(move || match bogdy::latest() {
                Ok((tag, size)) => send(&proxy, json!({"type": "bogdy_latest", "tag": tag, "size": size})),
                Err(e) => send(&proxy, json!({"type": "bogdy_latest", "error": e})),
            });
        }
        "bogdy_install" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                // A step is told once, and the download again each time its hundredth changes.
                let mut last = (String::new(), u64::MAX);
                let res = bogdy::install(&root, |step, done, of| {
                    let now = (step.to_string(), if of > 0 { done * 100 / of } else { 0 });
                    if now != last {
                        send(&proxy, json!({"type": "bogdy_step", "step": step, "percent": now.1}));
                        last = now;
                    }
                });
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "bogdy_done", "tag": tag})),
                    Err(e) => send(&proxy, json!({"type": "bogdy_done", "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Its shaders and pipelines prepared ahead of a run by its own script (one mode: everything), its
        // count told as it goes; held and stopped as Vodka's is.
        "bogdy_warm" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let mut did = None;
                discord::warming(true);
                let res = bogdy::prepare(&root, |pid| VODKA_WARM_PID.store(pid, Ordering::SeqCst), |line| {
                    if let Some((done, total)) = vodka::progress(line) {
                        send(&proxy, json!({"type": "bogdy_warm_progress", "done": done, "of": total}));
                    }
                    did = vodka::summary(line).or(did);
                });
                if let (Ok(Some(0)), Some(did)) = (&res, did) {
                    bogdy::prepared_keep(&root, did);
                }
                let stopped = VODKA_WARM_PID.swap(0, Ordering::SeqCst) == 0;
                discord::warming(false);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(code) => send(&proxy, json!({"type": "bogdy_warm_done", "code": code, "error": Value::Null, "stopped": stopped})),
                    Err(e) => send(&proxy, json!({"type": "bogdy_warm_done", "code": Value::Null, "error": e, "stopped": false})),
                }
                send(&proxy, engine_info(&root));
                let _ = proxy.send_event(UserEvent::Attention);
            });
        }
        // Taken off the game's folder, its saves first kept as a copy when asked (`keep_saves`).
        "bogdy_remove" => {
            let keep = v["keep_saves"].as_bool().unwrap_or(true);
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = bogdy::remove(&root, keep);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(kept) => send(&proxy, json!({"type": "bogdy_removed", "error": Value::Null, "kept": kept})),
                    Err(e) => send(&proxy, json!({"type": "bogdy_removed", "error": e, "kept": Value::Null})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Mandy, the fourth engine: its newest release, its install or update on the player's click, as
        // VIctory Bogdy's (the one already on this PC is taken by `engine_import`).
        "mandy_check" => {
            std::thread::spawn(move || match mandy::latest() {
                // `newer`: an update to offer, by version, over the one installed.
                Ok((tag, size)) => send(&proxy, json!({"type": "mandy_latest", "newer": mandy::newer(&tag, &mandy::installed(&root)), "tag": tag, "size": size})),
                Err(e) => send(&proxy, json!({"type": "mandy_latest", "error": e})),
            });
        }
        "mandy_install" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                // A step is told once, and the download again each time its hundredth changes.
                let mut last = (String::new(), u64::MAX);
                let res = mandy::install(&root, |step, done, of| {
                    let now = (step.to_string(), if of > 0 { done * 100 / of } else { 0 });
                    if now != last {
                        send(&proxy, json!({"type": "mandy_step", "step": step, "percent": now.1}));
                        last = now;
                    }
                });
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "mandy_done", "tag": tag})),
                    Err(e) => send(&proxy, json!({"type": "mandy_done", "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Its shaders and pipelines prepared ahead of a run (`leonida.exe first-start`), its count told as
        // it goes from its `@progress` lines; held and stopped as Vodka's is (`vodka_warm_stop`).
        "mandy_warm" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let mut did = None;
                discord::warming(true);
                let res = mandy::prepare(&root, |pid| VODKA_WARM_PID.store(pid, Ordering::SeqCst), |line| {
                    if let Some((done, total)) = mandy::progress(line) {
                        send(&proxy, json!({"type": "mandy_warm_progress", "done": done, "of": total}));
                        did = Some(total);
                    }
                });
                if let (Ok(Some(0)), Some(did)) = (&res, did) {
                    mandy::prepared_keep(&root, did);
                }
                let stopped = VODKA_WARM_PID.swap(0, Ordering::SeqCst) == 0;
                discord::warming(false);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(code) => send(&proxy, json!({"type": "mandy_warm_done", "code": code, "error": Value::Null, "stopped": stopped})),
                    Err(e) => send(&proxy, json!({"type": "mandy_warm_done", "code": Value::Null, "error": e, "stopped": false})),
                }
                send(&proxy, engine_info(&root));
                let _ = proxy.send_event(UserEvent::Attention);
            });
        }
        // Taken off the game's folder, its saves first kept as a copy when asked (`keep_saves`).
        "mandy_remove" => {
            let keep = v["keep_saves"].as_bool().unwrap_or(true);
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = mandy::remove(&root, keep);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(kept) => send(&proxy, json!({"type": "mandy_removed", "error": Value::Null, "kept": kept})),
                    Err(e) => send(&proxy, json!({"type": "mandy_removed", "error": e, "kept": Value::Null})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // EngineHook's newest release (the variant installed, else the one for this PC's card), its
        // install or update on the player's click from its own Forgejo, as Mandy's.
        "enginehook_check" => {
            std::thread::spawn(move || match enginehook::latest(&root) {
                Ok((tag, variant, size)) => send(&proxy, json!({"type": "enginehook_latest", "newer": enginehook::newer(&tag, &enginehook::installed(&root)), "tag": tag, "variant": variant, "size": size})),
                Err(e) => send(&proxy, json!({"type": "enginehook_latest", "error": e})),
            });
        }
        "enginehook_install" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let mut last = (String::new(), u64::MAX);
                let res = enginehook::install(&root, |step, done, of| {
                    let now = (step.to_string(), if of > 0 { done * 100 / of } else { 0 });
                    if now != last {
                        send(&proxy, json!({"type": "enginehook_step", "step": step, "percent": now.1}));
                        last = now;
                    }
                });
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "enginehook_done", "tag": tag})),
                    Err(e) => send(&proxy, json!({"type": "enginehook_done", "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Its textures, shaders and pipelines prepared ahead of a run (`enginehook.exe prewarm`), its step and
        // count told as it goes; held and stopped as Vodka's is (`vodka_warm_stop`).
        "enginehook_warm" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let (mut pipelines, mut last) = (0, (String::new(), u64::MAX));
                discord::warming(true);
                let res = enginehook::prepare(&root, |pid| VODKA_WARM_PID.store(pid, Ordering::SeqCst), |line| {
                    if let Some((step, done, total)) = enginehook::progress(line) {
                        if step == "pipelines" {
                            pipelines = total;
                        }
                        // Told when the step or its thousandth changes: its texture step counts a million pieces.
                        let now = (step.to_string(), done * 1000 / total);
                        if now != last {
                            send(&proxy, json!({"type": "enginehook_warm_progress", "step": step, "done": done, "of": total}));
                            last = now;
                        }
                    }
                });
                if let Ok(Some(0)) = &res {
                    enginehook::prepared_keep(&root, pipelines);
                }
                let stopped = VODKA_WARM_PID.swap(0, Ordering::SeqCst) == 0;
                discord::warming(false);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(code) => send(&proxy, json!({"type": "enginehook_warm_done", "code": code, "error": Value::Null, "stopped": stopped})),
                    Err(e) => send(&proxy, json!({"type": "enginehook_warm_done", "code": Value::Null, "error": e, "stopped": false})),
                }
                send(&proxy, engine_info(&root));
                let _ = proxy.send_event(UserEvent::Attention);
            });
        }
        // Its mods let go after it held them off (a run that ended badly): its own `held-off` file removed.
        "enginehook_mods_release" => {
            if let Err(e) = enginehook::mods_release(&root) {
                return error(&proxy, e);
            }
            send(&proxy, engine_info(&root));
        }
        // EngineHook's removal (it is taken from this PC by `engine_import`, or downloaded).
        "enginehook_remove" => {
            let keep = v["keep_saves"].as_bool().unwrap_or(true);
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = enginehook::remove(&root, keep);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(kept) => send(&proxy, json!({"type": "enginehook_removed", "error": Value::Null, "kept": kept})),
                    Err(e) => send(&proxy, json!({"type": "enginehook_removed", "error": e, "kept": Value::Null})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // The saves of one engine put in place of the other's (what was there is copied first).
        "save_transfer" => {
            let (from, to) = (v["from"].as_str().unwrap_or("").to_string(), v["to"].as_str().unwrap_or("").to_string());
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            // Into one engine, or into several one after the other (`also`); the first that fails ends it.
            let also: Vec<String> = v["also"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            std::thread::spawn(move || {
                let mut res = saves::transfer(&root, &from, &to);
                for more in &also {
                    if res.is_ok() {
                        res = saves::transfer(&root, &from, more).and(res);
                    }
                }
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(undo) => send(&proxy, json!({"type": "transfer_done", "from": from, "to": to, "also": also, "undo": undo})),
                    Err(e) => send(&proxy, json!({"type": "transfer_done", "from": from, "to": to, "also": also, "error": e})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // Intel XeSS, downloaded from Intel's GitHub on the player's click only
        // (the page asks first, naming the size, the source and Intel's licence).
        "xess_get" => {
            // Refused in the XeSS reply itself: an `error` would tell the page the game stopped.
            if RUNNING.swap(true, Ordering::SeqCst) {
                return send(&proxy, json!({"type": "xess_done", "error": "Ferme le jeu avant de changer XeSS."}));
            }
            std::thread::spawn(move || {
                let res = backend::xess_install(&root, &mut |step, done| send(&proxy, json!({"type": "xess_step", "step": step, "done": done, "total": backend::XESS_SIZE})));
                RUNNING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "xess_done", "error": res.err()}));
                send(&proxy, engine_info(&root));
            });
        }
        "xess_stop" => backend::XESS_STOP.store(true, Ordering::SeqCst),
        "xess_remove" => {
            if RUNNING.load(Ordering::SeqCst) || GAME_PID.load(Ordering::SeqCst) != 0 {
                return send(&proxy, json!({"type": "xess_done", "removed": true, "error": "Ferme le jeu avant de changer XeSS."}));
            }
            match backend::xess_remove(&root) {
                Ok(back) => send(&proxy, json!({"type": "xess_done", "removed": true, "back": back})),
                Err(e) => send(&proxy, json!({"type": "xess_done", "removed": true, "error": e})),
            }
            send(&proxy, engine_info(&root));
            send(&proxy, settings_msg(&root));
        }
        // The engine the last update kept, put back.
        "engine_back" => {
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = backend::engine_rollback(&root);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(tag) => send(&proxy, json!({"type": "engine_done", "tag": tag, "back": true})),
                    Err(e) => send(&proxy, json!({"type": "engine_done", "error": e, "back": true})),
                }
                send(&proxy, engine_info(&root));
            });
        }
        // The pictures of the game: listed, one removed, one shown in its folder.
        "shots" => {
            std::thread::spawn(move || send(&proxy, shots_info(&root)));
        }
        "shot_card" => {
            let text = |k: &str| v[k].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(120).collect::<String>();
            let (name, id, head, title, when) = (text("name"), text("id"), text("head"), text("title"), text("when"));
            std::thread::spawn(move || {
                let pic = achievements::pictures(&root).get(&id).map(|f| achievements::pictures_dir(&root).join(f));
                if let Err(e) = capture::postcard(&root, &name, pic.as_deref(), &head, &title, &when) {
                    error(&proxy, e);
                }
                send(&proxy, shots_info(&root));
            });
        }
        "achievements_reset" => {
            if GAME_PID.load(Ordering::SeqCst) != 0 {
                return error(&proxy, "Succès non remis à zéro : le jeu tourne.".to_string());
            }
            if let Err(e) = achievements::reset(&root) {
                error(&proxy, format!("Succès non remis à zéro : {e}"));
            }
            send(&proxy, achievements_info(&root));
        }
        "shot_delete" => {
            let name = v["name"].as_str().unwrap_or("").to_string();
            std::thread::spawn(move || {
                if let Err(e) = capture::delete(&root, &name) {
                    error(&proxy, e);
                }
                send(&proxy, shots_info(&root));
            });
        }
        "shot_open" => {
            let name = v["name"].as_str().unwrap_or("");
            let dir = capture::dir(&root);
            let _ = fs::create_dir_all(&dir);
            backend::open_in_explorer(&if capture::sound(name) { dir.join(name) } else { dir });
        }
        // An archive of the logs and settings for whoever helps, shown in its folder.
        "report" => {
            std::thread::spawn(move || {
                let (source, tag) = backend::engine_installed(&root);
                let about = json!({"launcher": env!("CARGO_PKG_VERSION"), "engine": format!("{source} {tag}").trim(), "pc": stats::machine()});
                match session::report(&root, &about) {
                    Ok(zip) => {
                        backend::open_in_explorer(&zip);
                        send(&proxy, json!({"type": "report", "path": zip.display().to_string()}));
                    }
                    Err(e) => send(&proxy, json!({"type": "report", "error": e})),
                }
            });
        }
        "pick_cover" | "reset_cover" => {
            let reset = cmd == "reset_cover";
            std::thread::spawn(move || {
                let picked = if reset { None } else { backend::pick_cover() };
                if reset || picked.is_some() {
                    if let Err(e) = backend::set_cover(&root, picked.as_deref()) {
                        return error(&proxy, e);
                    }
                }
                send(&proxy, json!({"type": "cover", "url": cover(&root), "own": backend::COVERS.iter().any(|(n, _)| root.join(n).exists())}));
            });
        }
        // The player's own background video: picked and copied into the
        // launcher's data, or removed; the page is told the address it has now.
        "pick_video" | "reset_video" => {
            let reset = cmd == "reset_video";
            std::thread::spawn(move || {
                let picked = if reset { None } else { backend::pick_video() };
                if reset || picked.is_some() {
                    if let Err(e) = backend::set_video(&root, picked.as_deref()) {
                        error(&proxy, e);
                    }
                }
                send(&proxy, json!({"type": "video", "url": video_url(&root)}));
            });
        }
        // The player's own music for the launcher: picked and copied, or removed.
        "pick_music" | "reset_music" => {
            let reset = cmd == "reset_music";
            std::thread::spawn(move || {
                let picked = if reset { None } else { backend::pick_music() };
                if reset || picked.is_some() {
                    if let Err(e) = backend::set_music(&root, picked.as_deref()) {
                        error(&proxy, e);
                    }
                }
                send(&proxy, json!({"type": "music", "url": music_url(&root)}));
            });
        }
        "window_mode" => {
            let _ = proxy.send_event(UserEvent::Windowed(v["windowed"].as_bool().unwrap_or(false)));
        }
        "self_check" => {
            std::thread::spawn(move || match backend::launcher_latest(backend::launcher_beta(&root)) {
                Ok((tag, _, newer)) => send(&proxy, json!({"type": "self", "version": backend::launcher_version(), "tag": tag, "newer": newer})),
                Err(e) => send(&proxy, json!({"type": "self", "version": backend::launcher_version(), "error": e})),
            });
        }
        "self_update" => {
            std::thread::spawn(move || match backend::launcher_update(&root) {
                Ok(tag) => send(&proxy, json!({"type": "self_done", "tag": tag})),
                Err(e) => send(&proxy, json!({"type": "self_done", "error": e})),
            });
        }
        "restart" => {
            if RUNNING.load(Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne encore.");
            }
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).args(std::env::args().skip(1)).spawn();
            }
            discord::shutdown();
            discord_sdk::shutdown();
            std::process::exit(0);
        }
        "toast" => {
            // The achievement's picture goes with the card as its own bytes: the
            // card's page has no way to ask the launcher for a file.
            let mut card = v["card"].clone();
            if let Some((bytes, kind)) = card["picture"].as_str().and_then(|name| achievements::picture(&root, name)) {
                card["pic"] = json!(format!("data:{kind};base64,{}", base64(&bytes)));
            } else if let Some(bytes) = card["shot"].as_str().and_then(|name| capture::picture(&root, name)) {
                // A picture of the game just kept: itself in the card's medal.
                card["pic"] = json!(format!("data:image/jpeg;base64,{}", base64(&bytes)));
            }
            let _ = proxy.send_event(UserEvent::Toast(card));
        }
        "notice" => {
            let _ = proxy.send_event(UserEvent::Notice(v["text"].as_str().unwrap_or_default().to_string()));
        }
        "minimize" => {
            let _ = proxy.send_event(UserEvent::Minimize);
        }
        "save" => {
            if let Some(s) = settings {
                if let Err(e) = backend::save_settings(&root, &s) {
                    error(&proxy, e);
                }
                // The language, the presence switch, its application id or its art may have changed.
                discord::configure(&s.display);
                discord_sdk::configure(&s.display);
            }
        }
        // Discord Rich Presence turned on or off (`display.discord`), saved with the
        // settings the page sends (those on disk without them); its status told back.
        "discord_set" => {
            let mut s = settings.unwrap_or_else(|| backend::load_settings(&root, &backend::profiles(&root)));
            s.display.insert("discord".into(), if v["on"].as_bool() == Some(true) { "1" } else { "0" }.into());
            if let Err(e) = backend::save_settings(&root, &s) {
                error(&proxy, e);
            }
            discord::configure(&s.display);
            discord_sdk::configure(&s.display);
            send(&proxy, discord::status());
            // The Friends panel follows the switch: shown or not, and in which state.
            send(&proxy, friends::current(&s.display));
        }
        "discord_status" => {
            send(&proxy, discord::status());
        }
        // The Friends panel of the home screen.
        "friends" => {
            let s = settings.unwrap_or_else(|| backend::load_settings(&root, &backend::profiles(&root)));
            send(&proxy, friends::current(&s.display));
        }
        // The panel's "link my Discord" button: the Social SDK's thread opens Discord's
        // authorization and tells each step (`friends_link`); when it cannot start (the
        // activity off, the SDK's file not there) the error is told here at once.
        "friends_link" => {
            let s = settings.unwrap_or_else(|| backend::load_settings(&root, &backend::profiles(&root)));
            // A launcher that came without Discord's file takes it from its own release first.
            if discord_sdk::on(&s.display) && !discord_sdk::dll_path(&root).is_file() {
                send(&proxy, json!({"type": "friends_link", "step": "fetching"}));
                if let Err(e) = backend::discord_fetch(&root) {
                    return send(&proxy, json!({"type": "friends_link", "step": "error", "error": e}));
                }
                discord_sdk::configure(&s.display);
            }
            if let Some(m) = discord_sdk::link(&s.display) {
                send(&proxy, m);
            }
            send(&proxy, friends::current(&s.display));
        }
        // "Unlink my Discord account" in the settings: disconnected and the stored tokens deleted.
        "friends_unlink" => {
            let s = settings.unwrap_or_else(|| backend::load_settings(&root, &backend::profiles(&root)));
            discord_sdk::unlink();
            send(&proxy, friends::current(&s.display));
        }
        // A friend invited to the running session, or asked to let the player into his; the player's
        // yes to what a friend sent. What comes of it is told by the SDK's thread (`friends_sent`, `discord_join`).
        "friends_invite" | "friends_ask" | "friends_answer" => {
            if let Some(m) = discord_sdk::act(&cmd["friends_".len()..], v["id"].as_str().unwrap_or("")) {
                send(&proxy, m);
            }
        }
        // Whether the Social SDK's file is beside the launcher (`discord\discord_partner_sdk.dll`) and its version.
        "friends_sdk_status" => {
            send(&proxy, discord_sdk::sdk_status());
        }
        "larp_warm" => {
            let Some(s) = settings else { return };
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                discord::warming(true);
                let res = backend::warm_larp(
                    &root,
                    &s,
                    |pid| WARM_PID.store(pid, Ordering::SeqCst),
                    |made, of| send(&proxy, json!({"type": "larp_warm", "made": made, "of": of})),
                );
                // Stopped by the player when its id was taken back first.
                let stopped = WARM_PID.swap(0, Ordering::SeqCst) == 0;
                discord::warming(false);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok((made, of)) => send(&proxy, json!({"type": "larp_warm_done", "made": made, "of": of, "stopped": stopped})),
                    Err(e) => send(&proxy, json!({"type": "larp_warm_done", "error": e})),
                }
                let _ = proxy.send_event(UserEvent::Attention);
            });
        }
        "larp_warm_stop" => {
            let pid = WARM_PID.swap(0, Ordering::SeqCst);
            if pid != 0 {
                use std::os::windows::process::CommandExt;
                STOP_ASKED.store(true, Ordering::SeqCst);
                let _ = std::process::Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(0x0800_0000)
                    .spawn();
            }
        }
        "larp_clear_cache" => {
            if RUNNING.load(Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne.");
            }
            match backend::clear_larp_cache(&root) {
                Ok(()) => {
                    send(&proxy, json!({"type": "cache_cleared"}));
                    if let Some(s) = settings {
                        warm_check(&root, s, &proxy);
                    }
                }
                Err(e) => error(&proxy, e),
            }
        }
        // What the engine recommends for this PC (`larp recommend`, which only prints), asked off the
        // interface's thread and one at a time; not while the game or a warm-up runs. An engine
        // without the command answers `can: false`, and the page then shows nothing of it.
        "larp_recommend" => {
            static ASKING: AtomicBool = AtomicBool::new(false);
            if RUNNING.load(Ordering::SeqCst) || ASKING.swap(true, Ordering::SeqCst) {
                return;
            }
            std::thread::spawn(move || {
                let rec = backend::larp_recommended(&root);
                ASKING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "larp_recommend", "can": rec.is_some(), "rec": rec.unwrap_or_default()}));
            });
        }
        // The Benchmark page: the runs kept (read off the interface's thread), and the timed benchmark the next start runs.
        "bench" => {
            std::thread::spawn(move || send(&proxy, json!({"type": "bench", "runs": bench::history(&root)})));
        }
        // The VIrage benchmark (virage.rs): the tool's state, the runs kept and what stands behind each engine's start.
        "virage_check" => {
            std::thread::spawn(move || send(&proxy, virage_state(&root)));
        }
        // The tool downloaded, asked by the player after the page said what and from where. Not twice at once.
        "virage_get" => {
            if VIRAGE_GET.swap(true, Ordering::SeqCst) {
                return;
            }
            VIRAGE_STOP.store(false, Ordering::SeqCst);
            std::thread::spawn(move || {
                let said = |step: &str, got: u64| send(&proxy, json!({"type": "virage_step", "kind": "get", "step": step, "got": got}));
                let res = virage::install(&root, said, &VIRAGE_STOP);
                VIRAGE_GET.store(false, Ordering::SeqCst);
                if let Err(e) = res {
                    error(&proxy, e);
                }
                send(&proxy, virage_state(&root));
            });
        }
        // A benchmark: the engine asked for, or with `all` every engine installed one after the other, stopping at
        // the first run that did not finish. Refused while the game, a warm-up or anything else holds the launcher.
        "virage_run" => {
            let Some(s) = settings else { return };
            if VIRAGE_GET.load(Ordering::SeqCst) {
                return error(&proxy, "Le téléchargement de VIrage n'est pas fini.");
            }
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            let engine = v["engine"].as_str().unwrap_or("").to_string();
            let track = v["track"].as_str().unwrap_or(virage::TRACKS[0]).to_string();
            let all = v["all"].as_bool().unwrap_or(false);
            // The engine's own performance panel during the run: on unless the page says not.
            let opts = virage::RunOpts { panel: v["stats"].as_bool().unwrap_or(true) };
            std::thread::spawn(move || {
                run_virage(&root, &proxy, &s, &engine, &track, all, opts);
                RUNNING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "idle"}));
                send(&proxy, virage_state(&root));
            });
        }
        // Ends the run under way (the queue with it), or the download.
        "virage_stop" => {
            VIRAGE_STOP.store(true, Ordering::SeqCst);
        }
        // What the engine, its caches and what updates left take on disk, measured off the interface's thread.
        "storage" => {
            std::thread::spawn(move || send(&proxy, storage_info(&root)));
        }
        // Old items removed, the ones named or all of them. Not while the game, a warm-up or an
        // update of the engine runs, and none of them starts meanwhile.
        "storage_delete" => {
            let ids: Vec<String> = v["ids"].as_array().into_iter().flatten().filter_map(|i| i.as_str().map(String::from)).collect();
            let all = v["all"].as_bool().unwrap_or(false);
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne.");
            }
            std::thread::spawn(move || {
                let res = storage::remove(&root, std::env::current_exe().ok().as_deref(), &ids, all);
                RUNNING.store(false, Ordering::SeqCst);
                match res {
                    Ok(freed) => send(&proxy, json!({"type": "storage_deleted", "freed": freed})),
                    Err(e) => send(&proxy, json!({"type": "storage_deleted", "error": e})),
                }
                send(&proxy, storage_info(&root));
            });
        }
        // The game's saves and the launcher's copies of them (`saves.rs`): listed off the interface's thread; each
        // change holds `RUNNING`, so none is made while the game, a warm-up or an update runs, and none starts meanwhile.
        // The achievements our engine has kept, read off the interface's thread.
        "achievements" => {
            std::thread::spawn(move || {
                discord::unlocked(achievements_unlocked(&root));
                if let Some(t) = achievements::story(&root) {
                    discord::story(t);
                }
                send(&proxy, achievements_info(&root))
            });
        }
        // The achievements' pictures brought in from a folder the player names:
        // cut square, made small and kept beside the engine.
        "achievements_import" => {
            std::thread::spawn(move || {
                let Some(from) = saves::pick_folder(v["title"].as_str().unwrap_or("")) else {
                    return send(&proxy, json!({"type": "achievements_imported", "cancelled": true}));
                };
                let done = achievements::import(&root, &from);
                send(&proxy, json!({"type": "achievements_imported", "count": done.as_ref().ok(), "error": done.as_ref().err()}));
                send(&proxy, achievements_info(&root));
            });
        }
        "saves" => {
            std::thread::spawn(move || send(&proxy, saves_info(&root)));
        }
        "save_backup" | "save_restore" | "save_delete" | "save_export" | "save_import" => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let label = v["label"].as_str().unwrap_or("").to_string();
            let keep = saves_keep(settings.as_ref());
            std::thread::spawn(move || {
                // The folder is asked before anything is held: the dialog may stay open long.
                let picked = match cmd.as_str() {
                    "save_export" => saves::pick_folder("Claude Theft Auto : dossier où exporter la sauvegarde"),
                    "save_import" => saves::pick_folder("Claude Theft Auto : dossier de la sauvegarde à importer"),
                    _ => None,
                };
                if cmd.ends_with("port") && picked.is_none() {
                    return send(&proxy, json!({"type": "saves_done", "did": cmd, "cancelled": true}));
                }
                saves_job(&root, &proxy, &cmd, |root| match cmd.as_str() {
                    "save_backup" => saves::backup(root, &label).map(|id| json!({"id": id})),
                    "save_restore" => saves::restore(root, &id, keep).map(|undo| json!({"id": id, "undo": undo})),
                    "save_delete" => saves::delete(root, &id).map(|freed| json!({"freed": freed})),
                    "save_export" => saves::export(root, &id, picked.as_deref().unwrap_or(Path::new(""))).map(|to| json!({"to": to.display().to_string()})),
                    _ => saves::import(root, picked.as_deref().unwrap_or(Path::new(""))).map(|id| json!({"id": id})),
                });
            });
        }
        "save_open" => {
            // The copies' folder made if need be; the saves' never (the engine makes it), the title's folder shown instead.
            let p = match v["what"].as_str() {
                Some("backups") => saves::backups_dir(&root),
                _ if saves::saves_dir(&root).is_dir() => saves::saves_dir(&root),
                _ => saves::title_dir(&root),
            };
            if saves::inside(&root, &p).is_ok() {
                if v["what"] == "backups" {
                    let _ = fs::create_dir_all(&p);
                }
                backend::open_in_explorer(&p);
            }
        }
        "larp_settings" => {
            send(&proxy, settings_msg(&root));
        }
        // The engine whose options the settings pages show (the one the next start uses).
        // While a game runs it stays the running engine.
        // The texts of EngineHook's options (three languages), kept out of the page for its size: sent when its options are first shown.
        "enginehook_texts" => send(&proxy, json!({"type": "enginehook_texts", "data": serde_json::from_str::<Value>(include_str!("../ui/enginehook-texts.json")).unwrap_or(Value::Null)})),
        "settings_engine" => {
            if GAME_PID.load(Ordering::SeqCst) == 0 {
                backend::settings_engine_ask(v["engine"].as_str().unwrap_or(""));
                backend::settings_join(&root);
            }
            send(&proxy, settings_msg(&root));
        }
        // Not written while the game runs: its own menu (F10) then saves the whole
        // file from what it read at the start, and the change would be lost. Kept
        // instead and written when the game ends (`quick`), for the next start.
        // An engine that reads the file again during the game (our fork) gets
        // at once what it can change while the title runs.
        "larp_set" if GAME_PID.load(Ordering::SeqCst) != 0 => {
            let (key, value) = (v["key"].as_str().unwrap_or(""), v["value"].as_str().unwrap_or(""));
            let done = if quick::at_once(&root, key, value, LIVE_SET.load(Ordering::SeqCst)) { backend::set_larp_setting(&root, key, value) } else { quick::queue(&root, key, value) };
            if let Err(e) = done {
                error(&proxy, e);
            }
            send(&proxy, settings_msg(&root));
        }
        // The last frame rate and card memory the running game's log gives.
        "run_now" => send(&proxy, quick::figures()),
        // The quick menu holds the game behind it again (on) or lets it run for
        // the rest of this run (off). Asked while it is shown.
        "menu_hold" => {
            let on = v["on"].as_bool().unwrap_or(true);
            RUN_BEHIND.store(!on, Ordering::SeqCst);
            let pid = GAME_PID.load(Ordering::SeqCst);
            if !on {
                ingame::resume();
            } else if pid != 0 && MENU_PAUSE.load(Ordering::SeqCst) && ingame::online() {
                send(&proxy, json!({"type": "ingame", "online": true}));
            } else if pid != 0 && MENU_PAUSE.load(Ordering::SeqCst) {
                let failed = proxy.clone();
                ingame::pause_soon(
                    pid,
                    move || GAME_PID.load(Ordering::SeqCst) == pid && MENU_PAUSE.load(Ordering::SeqCst) && !RUN_BEHIND.load(Ordering::SeqCst) && !ingame::online(),
                    move || send(&failed, json!({"type": "ingame", "pause": false})),
                );
            }
        }
        // Vodka's PS5 Pro profile, on or back to what it replaced; not while the game runs, which holds the file.
        "vodka_profile" => {
            let res = match v["id"].as_str() {
                _ if GAME_PID.load(Ordering::SeqCst) != 0 => Err("Ferme le jeu avant de changer de profil.".to_string()),
                Some("ps5-pro") => backend::ps5_pro_on(&root),
                Some("back") => backend::ps5_pro_off(&root),
                _ => Err("Profil inconnu".to_string()),
            };
            match res {
                Ok(n) => send(&proxy, json!({"type": "vodka_profile", "changed": n, "id": v["id"]})),
                Err(e) => error(&proxy, e),
            }
            send(&proxy, engine_info(&root));
            send(&proxy, settings_msg(&root));
        }
        "larp_set" => {
            if let Err(e) = backend::set_larp_setting(&root, v["key"].as_str().unwrap_or(""), v["value"].as_str().unwrap_or("")) {
                error(&proxy, e);
            }
            send(&proxy, settings_msg(&root));
        }
        // The engine's mouse and keyboard keys (larp-amd's `bindings.ini`, LarpCity's `controls.ini`). The
        // engine reads the file once a run (LarpCity's menu then writes back what it read), so a change is
        // refused while the game runs: it would only count at the next start, if it survived.
        "larp_bindings" | "larp_bind" | "larp_bind_reset" => {
            // Mandy's keys when Mandy is the engine whose options are shown (or the page names it): its own
            // file, of LarpCity's kind, under the same actions; no other engine's file follows it.
            // EngineHook's the same way: its own file and its own actions (the page's model `hook`).
            if v["engine"] == "enginehook" || (v["engine"].is_null() && backend::settings_engine(&root) == "enginehook") {
                let res = match cmd.as_str() {
                    "larp_bindings" => Ok(()),
                    _ if GAME_PID.load(Ordering::SeqCst) != 0 => Err("Ferme le jeu avant de changer les touches.".to_string()),
                    "larp_bind_reset" => enginehook_keys::reset(&root),
                    _ => {
                        let changes: Vec<(String, Vec<String>)> = v["changes"]
                            .as_array()
                            .map(|a| a.iter().map(|c| (c["control"].as_str().unwrap_or("").to_string(), serde_json::from_value(c["keys"].clone()).unwrap_or_default())).collect())
                            .unwrap_or_default();
                        enginehook_keys::set(&root, &changes)
                    }
                };
                return send(&proxy, json!({"type": "larp_bindings", "data": enginehook_keys::bindings(&root), "done": cmd != "larp_bindings" && res.is_ok(), "both": false, "alone": false,
                                    "reset": cmd == "larp_bind_reset", "error": res.err(), "engine": "enginehook"}));
            }
            if v["engine"] == "mandy" || (v["engine"].is_null() && backend::settings_engine(&root) == "mandy") {
                let res = match cmd.as_str() {
                    "larp_bindings" => Ok(()),
                    _ if GAME_PID.load(Ordering::SeqCst) != 0 => Err("Ferme le jeu avant de changer les touches.".to_string()),
                    "larp_bind_reset" => mandy_keys::reset(&root, v["profile"].as_str().unwrap_or("classic")),
                    _ if v["driving"].is_boolean() => mandy_keys::set_driving(&root, v["driving"] == true),
                    _ => {
                        let changes: Vec<(String, Vec<String>)> = v["changes"]
                            .as_array()
                            .map(|a| a.iter().map(|c| (c["control"].as_str().unwrap_or("").to_string(), serde_json::from_value(c["keys"].clone()).unwrap_or_default())).collect())
                            .unwrap_or_default();
                        mandy_keys::set(&root, &changes)
                    }
                };
                return send(&proxy, json!({"type": "larp_bindings", "data": mandy_keys::bindings(&root), "done": cmd != "larp_bindings" && res.is_ok(), "both": false, "alone": false,
                                    "reset": cmd == "larp_bind_reset", "error": res.err(), "engine": "mandy"}));
            }
            // One list for both engines: LarpCity's actions. With both installed, a change goes to Larp's file
            // and Vodka's follows it; Vodka's own controls go to its file alone. With Vodka alone, its file is
            // shown and changed under the same actions.
            let vod = vodka::dir(&root).is_some();
            let (both, alone) = (vod && backend::city_engine(&root), vod && backend::larp_dir(&root).is_none());
            let follow = || if both { vodka_keys::follow(&root, &backend::larp_bindings(&root)) } else { Ok(()) };
            let res = match cmd.as_str() {
                "larp_bindings" => Ok(()),
                _ if GAME_PID.load(Ordering::SeqCst) != 0 => Err("Ferme le jeu avant de changer les touches.".to_string()),
                "larp_bind_reset" if alone => vodka_keys::reset(&root),
                "larp_bind_reset" => backend::reset_larp_bindings(&root, v["profile"].as_str().unwrap_or("classic"))
                    .and_then(|()| if both { vodka_keys::reset(&root) } else { Ok(()) })
                    .and_then(|()| follow()),
                _ if v["driving"].is_boolean() && alone => vodka_keys::set_driving(&root, v["driving"] == true),
                _ if v["driving"].is_boolean() => backend::set_city_driving(&root, v["driving"] == true).and_then(|()| follow()),
                _ => {
                    let changes: Vec<(String, Vec<String>)> = v["changes"]
                        .as_array()
                        .map(|a| a.iter().map(|c| (c["control"].as_str().unwrap_or("").to_string(), serde_json::from_value(c["keys"].clone()).unwrap_or_default())).collect())
                        .unwrap_or_default();
                    if alone {
                        vodka_keys::set_actions(&root, &changes)
                    } else {
                        let (own, larp): (Vec<_>, Vec<_>) = changes.into_iter().partition(|c| vod && c.0.starts_with(vodka_keys::OWN));
                        let done = if larp.is_empty() { Ok(()) } else { backend::set_larp_binding(&root, &larp).and_then(|()| follow()) };
                        done.and_then(|()| if own.is_empty() { Ok(()) } else { vodka_keys::set_actions(&root, &own) })
                    }
                }
            };
            let mut data = if alone { vodka_keys::as_actions(&root) } else { backend::larp_bindings(&root) };
            if both {
                data.items.extend(vodka_keys::extras(&root));
            }
            // The refusal in the list's own message: an `error` would tell the page the game stopped.
            send(&proxy, json!({"type": "larp_bindings", "data": data, "done": cmd != "larp_bindings" && res.is_ok(), "both": both, "alone": alone,
                                "reset": cmd == "larp_bind_reset", "error": res.err()}));
        }
        // On which engines Menyoo Online is there, for the page's "play together".
        "online_info" => {
            std::thread::spawn(move || send(&proxy, online::info(&root)));
        }
        // The saves of the sessions created or joined on an engine forgotten (a copy kept): the next starts from the solo save.
        "session_reset" => {
            let (engine, who) = (v["engine"].as_str().unwrap_or("").to_string(), saves::session::Who::of(v["who"].as_str().unwrap_or("")));
            if RUNNING.swap(true, Ordering::SeqCst) {
                return error(&proxy, "Le jeu tourne déjà.");
            }
            std::thread::spawn(move || {
                let res = who.ok_or_else(|| "Moteur inconnu".to_string()).and_then(|w| saves::session::reset(&root, &engine, w));
                RUNNING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "session_reset", "error": res.err()}));
                send(&proxy, online::info(&root));
                send(&proxy, saves_info(&root));
            });
        }
        // What the clipboard holds for a session (a friend's room code, a server's address): asked when
        // the player chooses to join, never read otherwise, and nothing else of it is told.
        "online_clip" => {
            let got = online::clipboard().and_then(|t| online::copied(&t));
            send(&proxy, json!({"type": "online_clip", "for": v["for"], "kind": got.as_ref().map(|g| g.0), "value": got.map(|g| g.1)}));
        }
        // The group's password: whether one is kept, a new one, or none any more. Its text only ever comes from the page.
        "online_pw" => send(&proxy, online::group(&root, None)),
        "online_pw_set" => send(&proxy, online::group(&root, Some(online::keep(&root, v["pw"].as_str().unwrap_or(""))))),
        "online_pw_drop" => send(&proxy, online::group(&root, Some(online::forget(&root)))),
        // The code (or the server's address) of the player's session, copied for a friend.
        "online_copy" => {
            let text = online::to_copy(v["text"].as_str().unwrap_or(""));
            let ok = text.as_deref().is_some_and(online::copy);
            send(&proxy, json!({"type": "online_copied", "ok": ok, "text": text}));
        }
        // The sessions open on the group's relay, asked aside so the page never waits.
        "online_list" => {
            let (relay, proxy) = (v["relay"].as_str().unwrap_or("").to_string(), proxy.clone());
            std::thread::spawn(move || {
                let m = match online::list(&relay) {
                    Ok(rows) => json!({"type": "online_list", "relay": relay, "ok": true, "rows": rows}),
                    Err(e) => json!({"type": "online_list", "relay": relay, "ok": false, "error": e, "rows": []}),
                };
                send(&proxy, m);
            });
        }
        "launch" => {
            let Some(s) = settings else { return };
            if RUNNING.swap(true, Ordering::SeqCst) {
                error(&proxy, "Le jeu tourne déjà.");
                return;
            }
            let engine = v["engine"].as_str().unwrap_or("").to_string();
            // A start asked as a timed benchmark (its minutes in `bench`) is measured from its log from now on.
            if let Some(minutes) = v["bench"].as_u64() {
                bench::arm(&engine, minutes);
            }
            bench::launching(&root, { let p = proxy.clone(); move |m| send(&p, m) });
            // The player's answer to the shared save's question, when this start follows one.
            let choice = v["share"].as_str().unwrap_or("").to_string();
            // EngineHook's own benchmark: its route, which saves nothing (no shared save asked before it).
            let route = engine == "enginehook" && v["route"] == true;
            EH_ROUTE.store(route, Ordering::SeqCst);
            let timed = v["bench"].is_u64() || route;
            // This start only, without any mod (`modsx`): the settings' own say is left as it is.
            let mods_off = v["mods"].as_str() == Some("off");
            // A start asked to host or to join a session (`online`): its request left for the mod.
            let together = match online::asked(&v["online"]) {
                Ok(a) => a.map(|a| (a, v["online"]["name"].as_str().unwrap_or("").to_string())),
                Err(e) => {
                    RUNNING.store(false, Ordering::SeqCst);
                    error(&proxy, e);
                    return send(&proxy, json!({"type": "idle"}));
                }
            };
            ON_SERVER.store(matches!(together, Some((online::Ask::Server(_), _))), Ordering::SeqCst);
            std::thread::spawn(move || {
                let after = s.clone();
                // The shared save before the game (not for a timed benchmark); asked first, the start is not made.
                let which = run_engine(&root, &s, &engine);
                // Never a start on the saves of a session that ended badly: the player's own first.
                if let Err(e) = saves::session::settle(&root) {
                    RUNNING.store(false, Ordering::SeqCst);
                    error(&proxy, e);
                    return send(&proxy, json!({"type": "idle"}));
                }
                // A session plays on saves of its own (`saves::session`): nothing to share there.
                if together.is_none() && !timed && !share_before_start(&root, &proxy, &s, which, &choice) {
                    RUNNING.store(false, Ordering::SeqCst);
                    return send(&proxy, json!({"type": "idle"}));
                }
                // An older request never stays for a start that asks nothing.
                online::clear(&root, which);
                if let Some((ask, player)) = &together {
                    if let Err(e) = online::prepare(&root, which, ask, player, &online::server(v["online"]["relay"].as_str().unwrap_or("")).unwrap_or_default(),
                                                     online::shared(&modsx::loaded(&root, which, false, false))) {
                        RUNNING.store(false, Ordering::SeqCst);
                        error(&proxy, e);
                        return send(&proxy, json!({"type": "idle"}));
                    }
                }
                let apart = match &together {
                    Some((ask, _)) => match session_saves(&root, &proxy, &s, which, ask, v["online"]["save"].as_str() == Some("new")) {
                        Ok(h) => Some(h),
                        Err(e) => {
                            online::clear(&root, which);
                            RUNNING.store(false, Ordering::SeqCst);
                            error(&proxy, e);
                            return send(&proxy, json!({"type": "idle"}));
                        }
                    },
                    None => None,
                };
                let safety = s.display.get("save_safety").map(String::as_str) == Some("1");
                let began = apart.is_none().then(|| saves::share::begin(&root, which));
                run_game(&root, &proxy, s, &engine, mods_off);
                online::clear(&root, which);
                send(&proxy, json!({"type": "online", "active": false, "ended": true}));
                if let Some(h) = apart {
                    if let Err(e) = h.end() {
                        error(&proxy, e);
                    }
                    send(&proxy, online::info(&root));
                }
                // The game recorded for the next start's shared save, and its safety copy after a long one.
                match began.and_then(|b| saves::share::end(&root, b, safety)) {
                    Some(Ok(id)) => send(&proxy, json!({"type": "safety_done", "id": id})),
                    Some(Err(e)) => send(&proxy, json!({"type": "safety_done", "error": e})),
                    None => {}
                }
                send(&proxy, saves_info(&root));
                // A start that failed before the game ended: its benchmark, if any, no longer watched.
                bench::ended(&root, { let p = proxy.clone(); move |m| send(&p, m) });
                RUNNING.store(false, Ordering::SeqCst);
                // The run is over however it ended (a start that failed sends no "finished").
                send(&proxy, json!({"type": "idle"}));
                warm_check(&root, after, &proxy);
            });
        }
        "warm" => {
            let Some(s) = settings else { return };
            if RUNNING.swap(true, Ordering::SeqCst) {
                error(&proxy, "Le jeu tourne déjà.");
                return;
            }
            std::thread::spawn(move || {
                if ensure_game(&root, &proxy) {
                    match backend::capture(&root, &s) {
                        Ok(cap) => {
                            let env = backend::final_env(&cap, &s);
                            warm(&root, &proxy, &cap, &env, "warm");
                        }
                        Err(e) => error(&proxy, e),
                    }
                }
                RUNNING.store(false, Ordering::SeqCst);
                send(&proxy, json!({"type": "warm_done"}));
            });
        }
        "sysinfo" => {
            std::thread::spawn(move || send(&proxy, json!({"type": "sysinfo", "info": stats::machine()})));
        }
        "mods" => {
            send(&proxy, json!({"type": "mods", "items": backend::mods(&root), "others": backend::other_mods(&root)}));
            // What each file says of itself comes after: Windows takes a moment to read them.
            std::thread::spawn(move || send(&proxy, json!({"type": "mods_about", "about": backend::mods_about(&root)})));
        }
        // The Mods page: one entry per mod of the four engines (`modsx`).
        "modsx" => {
            let running = game_runs();
            std::thread::spawn(move || send(&proxy, modsx::list_json(&root, running)));
        }
        // One switch per mod, on every engine that has it; not while a game runs (it holds the files it loaded).
        "modsx_set" => {
            let running = GAME_PID.load(Ordering::SeqCst) != 0 || RUNNING.load(Ordering::SeqCst);
            let id = v["id"].as_str().unwrap_or("");
            // Our test menu is put on the engines the first time it is turned on.
            let put = if id == trainer::ID && v["on"] == true && !running { trainer::put(&root) } else { Ok(()) };
            match put.and_then(|()| modsx::set(&root, id, v["on"] == true, running)) {
                Ok(report) => send(&proxy, json!({"type": "modsx_done", "report": report, "error": Value::Null})),
                Err(e) => send(&proxy, json!({"type": "modsx_done", "report": Value::Null, "error": e})),
            }
            send(&proxy, modsx::list_json(&root, running));
        }
        // The recommended mods (`modsreco`): the list, the authors asked, one installed, brought up to date or removed.
        "reco" => {
            let running = game_runs();
            std::thread::spawn(move || send(&proxy, modsreco::list_json(&root, running)));
        }
        "reco_check" => {
            let force = v["force"] == true;
            std::thread::spawn(move || {
                let told = std::sync::Mutex::new(proxy.clone());
                modsreco::check(&root, &modsreco::Curl, force, &|m| send(&told.lock().unwrap_or_else(|e| e.into_inner()), m));
                let running = game_runs();
                send(&proxy, modsreco::list_json(&root, running));
            });
        }
        // Its author's page in the browser: an address of the launcher's own list, never one the page sends.
        "reco_page" => {
            if let Some(url) = modsreco::page(v["id"].as_str().unwrap_or("")) {
                backend::open_page(url);
            }
        }
        "reco_stop" => modsreco::STOP.store(true, Ordering::SeqCst),
        "reco_install" | "reco_update" | "reco_remove" => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let op = cmd.trim_start_matches("reco_").to_string();
            let mut engines: Vec<String> = v["engines"].as_array().into_iter().flatten().filter_map(|e| e.as_str().map(str::to_string)).collect();
            let busy = RUNNING.swap(true, Ordering::SeqCst);
            let running = busy || GAME_PID.load(Ordering::SeqCst) != 0;
            let (turn_off, adopt, steps) = (v["turn_off"] == true, v["adopt"] == true, v["steps"] == true);
            if !busy {
                modsreco::STOP.store(false, Ordering::SeqCst);
                modsreco::BUSY.store(true, Ordering::SeqCst);
            }
            std::thread::spawn(move || {
                let res = if op == "remove" {
                    modsreco::remove(&root, &id, &engines, steps, running)
                } else {
                    if op == "update" {
                        engines = modsreco::ours_on(&root, &id);
                    }
                    let ask = modsreco::Ask { id: &id, engines, turn_off, adopt };
                    modsreco::install(&root, &ask, running, &modsreco::Curl, &modsreco::STOP, &mut |m| send(&proxy, m))
                };
                if !busy {
                    modsreco::BUSY.store(false, Ordering::SeqCst);
                    RUNNING.store(false, Ordering::SeqCst);
                }
                let (report, error) = match res {
                    Ok(r) => (json!(r), Value::Null),
                    Err(e) => (Value::Null, json!(e)),
                };
                send(&proxy, json!({"type": "reco_done", "id": id, "op": op, "report": report, "error": error}));
                let running = game_runs();
                send(&proxy, modsreco::list_json(&root, running));
                send(&proxy, modsx::list_json(&root, running));
            });
        }
        // Not while the game runs: it holds the files of the mods it loaded.
        "mod_toggle" => {
            if GAME_PID.load(Ordering::SeqCst) != 0 {
                error(&proxy, "Ferme le jeu avant de changer les mods.");
            } else if let Err(e) = backend::mod_toggle(&root, v["engine"].as_str().unwrap_or(""), v["name"].as_str().unwrap_or("")) {
                error(&proxy, e);
            }
            send(&proxy, json!({"type": "mods", "items": backend::mods(&root), "others": backend::other_mods(&root)}));
        }
        "open" => {
            let p = match v["what"].as_str().unwrap_or("") {
                "root" => root.clone(),
                "mods" => {
                    let d = backend::mods_dir(&root);
                    let _ = std::fs::create_dir_all(&d);
                    d
                }
                "logs" => root.join("logs"),
                "cache" => root.join("cache"),
                "runs" => backend::store_dir(&root).join("runs"),
                "file" => PathBuf::from(v["path"].as_str().unwrap_or("")),
                _ => return,
            };
            backend::open_in_explorer(&p);
        }
        // The other interface: this launcher again, with or without
        // `--console`, in place of this one.
        "switch_ui" => {
            if RUNNING.load(Ordering::SeqCst) {
                error(&proxy, "Ferme le jeu avant de changer d'interface.");
                return;
            }
            // The settings carry the interface asked for (`display.ui`):
            // saved, the launcher starts in it from now on.
            if let Some(s) = &settings {
                let _ = backend::save_settings(&root, s);
            }
            if let Ok(exe) = std::env::current_exe() {
                let mut again = std::process::Command::new(exe);
                again.arg(if v["to"].as_str() == Some("console") { "--console" } else { "--classic" });
                if again.spawn().is_ok() {
                    discord::shutdown();
                    discord_sdk::shutdown();
                    std::process::exit(0);
                }
            }
        }
        // The pads changed, as the interface saw: what they are, at once.
        // The page saw the mouse move (the pointer's log).
        "pads" => {
            std::thread::spawn(move || {
                for wait in [0, 400, 1500] {
                    std::thread::sleep(std::time::Duration::from_millis(wait));
                    send(&proxy, pad::status());
                }
            });
        }
        "overlay" if v["mode"] == "none" && GAME_PID.load(Ordering::SeqCst) != 0 => back_to_game(&proxy),
        "overlay" => {
            let _ = proxy.send_event(UserEvent::Overlay(v["mode"].as_str().unwrap_or("none").to_string()));
        }
        // Closes the running game (asked twice in the interface).
        "stop_game" => {
            let pid = GAME_PID.load(Ordering::SeqCst);
            // A benchmark is ended by its own loop, which ends the queue with it and keeps what the run measured.
            if pid != 0 && VIRAGE_ON.load(Ordering::SeqCst) {
                VIRAGE_STOP.store(true, Ordering::SeqCst);
            } else if pid != 0 {
                use std::os::windows::process::CommandExt;
                STOP_ASKED.store(true, Ordering::SeqCst);
                // Never closed while held still.
                ingame::resume();
                let _ = std::process::Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(0x0800_0000)
                    .spawn();
            }
        }
        "shortcut" => {
            std::thread::spawn(move || {
                let made = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| shortcut::make(&exe, None));
                send(&proxy, json!({"type": "shortcut", "ok": made.is_ok(), "error": made.err()}));
            });
        }
        "quit" => {
            if RUNNING.load(Ordering::SeqCst) {
                error(&proxy, "Le jeu tourne encore.");
                return;
            }
            discord::shutdown();
            discord_sdk::shutdown();
            std::process::exit(0);
        }
        "forget" => {
            let id = v["id"].as_str().unwrap_or("").to_string();
            let mut h = load_history(&root);
            h.retain(|e| e.id != id);
            save_history(&root, &h);
            send(&proxy, json!({"type": "history", "history": h}));
        }
        _ => {}
    }
}

/// The warm-up's lines as the interface shows them.
fn warm_text(line: &str) -> String {
    let n = |after: &str| -> Option<String> {
        let at = line.find(after)?;
        let before = line[..at].trim_end();
        Some(before.rsplit([' ', ';', ',']).next()?.to_string())
    };
    if line.contains("pipelines known") {
        return match (n(" to make"), n(" made before")) {
            (Some(todo), Some(done)) if todo == "0" => format!("Shaders déjà prêts ({done} en cache)."),
            (Some(todo), Some(done)) => format!("Préchauffage des shaders : {todo} à préparer ({done} déjà en cache)…"),
            _ => "Préchauffage des shaders…".into(),
        };
    }
    if let Some((count, rest)) = line.split_once(" of ") {
        let total = rest.split(',').next().unwrap_or("");
        return format!("Préchauffage des shaders : {count} sur {total}…");
    }
    if line.contains(" made in ") {
        let made = line.split(' ').next().unwrap_or("0");
        let secs = n(" s (").unwrap_or_default();
        return format!("Préchauffage terminé : {made} shaders préparés en {secs} s.");
    }
    String::new()
}

/// Warms the pipelines for `s`, telling the interface as it goes.
fn warm(root: &Path, proxy: &EventLoopProxy<UserEvent>, cap: &backend::Captured, env: &BTreeMap<String, String>, kind: &str) -> bool {
    discord::warming(true);
    let done = warm_told(root, proxy, cap, env, kind);
    discord::warming(false);
    done
}

/// The warm-up itself, its lines told to the interface.
fn warm_told(root: &Path, proxy: &EventLoopProxy<UserEvent>, cap: &backend::Captured, env: &BTreeMap<String, String>, kind: &str) -> bool {
    send(proxy, json!({"type": kind, "text": "Préchauffage des shaders…"}));
    let res = backend::warm(root, cap, env, |line| {
        let text = warm_text(line);
        if !text.is_empty() {
            send(proxy, json!({"type": kind, "text": text}));
        }
    });
    match res {
        Ok(last) => {
            let text = warm_text(&last);
            if !text.is_empty() {
                send(proxy, json!({"type": kind, "text": text}));
            }
            true
        }
        Err(e) => {
            send(proxy, json!({"type": kind, "text": e}));
            false
        }
    }
}

/// The saves and the copies as the page shows them, with the shared save's state.
fn saves_info(root: &Path) -> Value {
    let mut v = serde_json::to_value(saves::scan(root)).unwrap_or_default();
    v["type"] = json!("saves");
    let s = backend::load_settings(root, &backend::profiles(root));
    let on = |k: &str| s.display.get(k).map(String::as_str) == Some("1");
    v["share"] = saves::share::state(root, on("save_share"), on("save_safety"));
    v
}

/// The engine a start runs, as [`run_game`] picks it.
fn run_engine(root: &Path, s: &Settings, engine: &str) -> &'static str {
    let (larp, vodka, bogdy, mandy) = (backend::larp_dir(root).is_some(), vodka::dir(root).is_some(), bogdy::dir(root).is_some(), mandy::dir(root).is_some());
    if enginehook_for_run(engine, s, larp || vodka || bogdy || mandy, enginehook::dir(root).is_some()) {
        "enginehook"
    } else if mandy_for_run(engine, s, larp || vodka || bogdy, mandy) {
        "mandy"
    } else if bogdy_for_run(engine, s, larp, vodka, bogdy) {
        "bogdy"
    } else {
        engine_for_run(engine, s, larp, vodka)
    }
}

/// Before a start (`RUNNING` held): the shared save (`display.save_share`), the saves of the last
/// game with another engine taken when plainly newer ([`saves::share::decide`]). False when the
/// player is asked first: the start is not made, the page starts again with the answer (`choice`).
fn share_before_start(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings, engine: &str, choice: &str) -> bool {
    let on = s.display.get("save_share").map(String::as_str) == Some("1");
    match saves::share::before_start(root, engine, on, choice) {
        saves::share::Before::Go(said) => {
            if let Some(m) = said {
                send(proxy, m);
            }
            true
        }
        saves::share::Before::Ask(m) => {
            send(proxy, m);
            false
        }
    }
}

/// Before a start with a session: its own saves in place of the player's ([`saves::session`]), these
/// first copied as before any start. A session's first saves come from the solo's: with the shared
/// save on, those it would take for this engine.
fn session_saves(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings, engine: &str, ask: &online::Ask, new: bool) -> Result<saves::session::Held, String> {
    use saves::{session::Who, share};
    saves_before_start_of(root, proxy, s, engine);
    let who = if matches!(ask, online::Ask::Host { .. }) { Who::Host } else { Who::Guest };
    let book = share::load(root);
    let on = s.display.get("save_share").map(String::as_str) == Some("1");
    let from = match share::decide(on, engine, &book.sessions, &share::sides(root), &book.kept) {
        share::Decision::Take { from, .. } => from,
        _ => engine.to_string(),
    };
    saves::session::begin(root, engine, who, &from, new && who == Who::Host)
}

/// How many automatic copies of the saves are kept (`display.save_keep`).
fn saves_keep(s: Option<&Settings>) -> usize {
    s.and_then(|s| s.display.get("save_keep")).and_then(|k| k.parse().ok()).filter(|k| *k > 0).unwrap_or(saves::KEEP_DEFAULT)
}

/// One change to the saves or their copies, holding `RUNNING`; the page told how it went, then the list again.
fn saves_job(root: &Path, proxy: &EventLoopProxy<UserEvent>, did: &str, job: impl FnOnce(&Path) -> Result<Value, String>) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return send(proxy, json!({"type": "saves_done", "did": did, "error": "Attends la fin du jeu, du préchauffage ou de la mise à jour."}));
    }
    send(proxy, json!({"type": "saves_busy", "did": did}));
    let res = job(root);
    RUNNING.store(false, Ordering::SeqCst);
    let mut out = match res {
        Ok(v) => v,
        Err(e) => json!({"error": e}),
    };
    out["type"] = json!("saves_done");
    out["did"] = json!(did);
    send(proxy, out);
    send(proxy, saves_info(root));
}

/// Before a start (`RUNNING` held already): a copy of the saves when they changed since the last
/// copy, the automatic ones past the number kept removed. Unless turned off (`display.save_auto`);
/// a copy that fails is told and the game starts all the same.
fn saves_before_start(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings) {
    saves_before_start_of(root, proxy, s, "larp")
}

/// [`saves_before_start`] for the saves of the engine about to run.
fn saves_before_start_of(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings, engine: &str) {
    let there = match engine {
        "vodka" => vodka::dir(root).is_some(),
        "bogdy" => bogdy::dir(root).is_some(),
        "mandy" => mandy::dir(root).is_some(),
        _ => backend::larp_dir(root).is_some(),
    };
    // A session's own saves in place: the player's were copied before they were put aside.
    if s.display.get("save_auto").map(String::as_str) == Some("0") || !there || saves::session::on(root, engine) {
        return;
    }
    match saves::auto_backup_of(root, engine, saves_keep(Some(s))) {
        Ok(None) => {}
        Ok(Some(id)) => send(proxy, json!({"type": "saves_done", "did": "save_auto", "id": id})),
        Err(e) => send(proxy, json!({"type": "saves_done", "did": "save_auto", "error": e})),
    }
}

/// The game has ended: its log no longer read, and the settings the quick
/// menu changed meanwhile written for the next start.
fn game_ended(root: &Path, proxy: &EventLoopProxy<UserEvent>) {
    discord::game_over();
    capture::frames_stop();
    quick::set_log(None);
    send(proxy, quick::flush(root));
    // What the engine's own menu (F10) changed during this run goes to the other engines' files too.
    if let Some((engine, before)) = RUN_SETTINGS.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let changed: Vec<String> = backend::settings_values(root, engine).into_iter().filter(|(k, v)| before.get(k).is_some_and(|b| b != v)).map(|(k, _)| k).collect();
        if !changed.is_empty() {
            backend::sync_changed(root, engine, &changed);
        }
    }
    backend::settings_join(root);
    // The run's figures kept for the Benchmark page.
    bench::ended(root, { let p = proxy.clone(); move |m| send(&p, m) });
}

/// A VIrage benchmark runs (its runner is the launcher's "game" meanwhile).
static VIRAGE_ON: AtomicBool = AtomicBool::new(false);
/// The benchmark under way, its queue or the tool's download is asked to end.
static VIRAGE_STOP: AtomicBool = AtomicBool::new(false);
/// The tool is being downloaded.
static VIRAGE_GET: AtomicBool = AtomicBool::new(false);

/// The Benchmark page's VIrage part: the tool, the runs kept (one left marked under way by a launcher that
/// closed during it said interrupted), and what stands behind each engine's start.
fn virage_state(root: &Path) -> Value {
    let mut v = virage::state(root);
    let runs = virage::history(root);
    let runs = if VIRAGE_ON.load(Ordering::SeqCst) { runs } else { virage::interrupted(runs) };
    v["runs"] = json!(runs);
    v["table"] = virage::table();
    v["running"] = json!(VIRAGE_ON.load(Ordering::SeqCst));
    v["getting"] = json!(VIRAGE_GET.load(Ordering::SeqCst));
    v
}

/// The VIrage benchmark of `engine`, or with `all` of every engine installed in turn until one does not finish:
/// each run started as a game is (its runner the process the stop button ends, the launcher's menus never
/// holding it still), its passes told to the page (`virage_step`), its record at its end (`virage_done`).
fn run_virage(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings, engine: &str, track: &str, all: bool, opts: virage::RunOpts) {
    let Some(tool) = virage::find(root) else { return error(proxy, "VIrage n'est pas installé.") };
    let installed: Vec<&str> = [
        ("larp", backend::larp_dir(root).is_some()),
        ("vodka", vodka::dir(root).is_some()),
        ("bogdy", bogdy::dir(root).is_some()),
        ("mandy", mandy::dir(root).is_some()),
    ].into_iter().filter(|x| x.1).map(|x| x.0).collect();
    let queue = virage::queue(&installed, engine, all);
    if queue.is_empty() {
        if virage::OFF.contains(&engine) {
            return error(proxy, "VIrage est désactivé pour Larp pour l'instant.");
        }
        return error(proxy, "Moteur non installé.");
    }
    let budget = s.display.get("larp_stream_budget").and_then(|b| b.parse::<u32>().ok());
    VIRAGE_STOP.store(false, Ordering::SeqCst);
    VIRAGE_ON.store(true, Ordering::SeqCst);
    for (i, e) in queue.iter().enumerate() {
        GAME_MANDY.store(*e == "mandy", Ordering::SeqCst);
        send(proxy, json!({"type": "running", "exe": "virage.exe", "variant": "VIrage", "virage": e, "keys": ingame::keys(*e == "mandy").map(|k| k.2), "started": chrono::Local::now().to_rfc3339()}));
        send(proxy, json!({"type": "virage_step", "kind": "begin", "engine": e, "n": i + 1, "of": queue.len()}));
        RUN_BEHIND.store(true, Ordering::SeqCst);
        STOP_ASKED.store(false, Ordering::SeqCst);
        let rec = virage::run(root, &tool, e, track, &s.console, budget, opts, |pid| GAME_PID.store(pid, Ordering::SeqCst), |mut step| {
            step["type"] = json!("virage_step");
            step["engine"] = json!(e);
            send(proxy, step);
        }, &VIRAGE_STOP);
        let was_on = GAME_PID.swap(0, Ordering::SeqCst) != 0;
        if was_on {
            game_ended(root, proxy);
            let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
        }
        RUN_BEHIND.store(false, Ordering::SeqCst);
        STOP_ASKED.store(false, Ordering::SeqCst);
        let more = virage::goes_on(&rec) && i + 1 < queue.len() && !VIRAGE_STOP.load(Ordering::SeqCst);
        send(proxy, json!({"type": "virage_done", "run": rec, "n": i + 1, "of": queue.len(), "next": if more { json!(queue[i + 1]) } else { Value::Null }}));
        if !more {
            break;
        }
    }
    VIRAGE_ON.store(false, Ordering::SeqCst);
    GAME_MANDY.store(false, Ordering::SeqCst);
}

/// The engine of the run and its settings file's values when it started.
static RUN_SETTINGS: std::sync::Mutex<Option<(&'static str, std::collections::HashMap<String, String>)>> = std::sync::Mutex::new(None);

/// A run of `engine` starts: its options are the ones shown, and its file's values are kept to tell what its own menu changes.
fn run_settings(root: &Path, engine: &'static str) {
    backend::settings_engine_ask(engine);
    *RUN_SETTINGS.lock().unwrap_or_else(|e| e.into_inner()) = Some((engine, backend::settings_values(root, engine)));
}

/// The engine a start uses: the one asked for (`asked`, by the page for this
/// start), else the one the settings name (`display.engine_run`), when it is
/// installed; Larp otherwise, and Vodka where it is the only one.
fn engine_for_run(asked: &str, s: &Settings, larp: bool, vodka: bool) -> &'static str {
    let named = [asked, s.display.get("engine_run").map_or("", String::as_str)].into_iter().find(|e| !e.is_empty()).unwrap_or("");
    match named {
        "vodka" if vodka => "vodka",
        "larp" if larp => "larp",
        _ if vodka && !larp => "vodka",
        _ => "larp",
    }
}

/// Whether a start uses VIctory Bogdy: asked for (by the page for this start, else named by the
/// settings) and installed, or the only engine installed.
fn bogdy_for_run(asked: &str, s: &Settings, larp: bool, vodka: bool, bogdy: bool) -> bool {
    let named = [asked, s.display.get("engine_run").map_or("", String::as_str)].into_iter().find(|e| !e.is_empty()).unwrap_or("");
    bogdy && (named == "bogdy" || (!larp && !vodka))
}

/// Whether a start uses Mandy: asked for (by the page for this start, else named by the settings)
/// and installed, or the only engine installed.
fn mandy_for_run(asked: &str, s: &Settings, others: bool, mandy: bool) -> bool {
    let named = [asked, s.display.get("engine_run").map_or("", String::as_str)].into_iter().find(|e| !e.is_empty()).unwrap_or("");
    mandy && (named == "mandy" || !others)
}

/// Whether a start uses EngineHook: asked for (by the page for this start, else named by the
/// settings) and installed, or the only engine installed.
fn enginehook_for_run(asked: &str, s: &Settings, others: bool, here: bool) -> bool {
    let named = [asked, s.display.get("engine_run").map_or("", String::as_str)].into_iter().find(|e| !e.is_empty()).unwrap_or("");
    here && (named == "enginehook" || !others)
}

/// A run with EngineHook: its program started (the process is the game's own), waited for, and its
/// end told to the page with what the engine's own log says of the whole run. The achievements
/// are kept by our file among the programs beside it (`enginehook\bin\mods`), which the engine loads itself.
fn run_enginehook(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings) {
    let since = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
    run_settings(root, "enginehook");
    let route = EH_ROUTE.swap(false, Ordering::SeqCst);
    let (mut child, log) = match enginehook::launch(root, s, route) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    send(proxy, json!({
        "type": "running",
        "exe": enginehook::EXE,
        "variant": "EngineHook",
        "keys": ingame::keys(false).map(|k| k.2),
        "started": chrono::Local::now().to_rfc3339(),
    }));
    // The achievements are kept by our file among its mods when this run keeps them.
    let counted = !route && enginehook::achievements_kept(root, s);
    discord::playing("EngineHook", &s.console, counted.then(|| achievements_unlocked(root)));
    if let Some(t) = achievements::story(root) {
        discord::story(t);
    }
    quick::set_log(None);
    LIVE_SET.store(false, Ordering::SeqCst);
    RUN_BEHIND.store(false, Ordering::SeqCst);
    GAME_PID.store(child.id(), Ordering::SeqCst);
    STOP_ASKED.store(false, Ordering::SeqCst);
    // A picture at each achievement when asked; the game's own photos are taken by our file, said in its log.
    watch_shots(root, proxy, succes::log(root), counted && s.display.get("shot_ach").map_or(false, |v| v == "1"), None, false);
    let began = std::time::Instant::now();
    let code = child.wait().ok().and_then(|s| s.code());
    GAME_PID.store(0, Ordering::SeqCst);
    game_ended(root, proxy);
    let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
    let stopped = STOP_ASKED.swap(false, Ordering::SeqCst);
    if stopped {
        enginehook::ended_on_request(root);
    }
    let seconds = began.elapsed().as_secs();
    // Its own log of this run, when it wrote one: the one shown, and its last words on the frames.
    let own = enginehook::run_log(root, since);
    let frames = own.as_ref().and_then(|p| fs::read(p).ok()).and_then(|b| enginehook::run_frames(&String::from_utf8_lossy(&b[b.len().saturating_sub(16384)..])));
    send(proxy, json!({"type": "finished", "entry": Value::Null, "code": code, "asked": stopped, "seconds": seconds, "played": stats::add_played(root, seconds), "log": own.unwrap_or(log).display().to_string(),
        "summary": Value::Null, "why": enginehook::why(code, stopped), "engine": "enginehook", "frames": frames.map(|(n, ms)| json!({"count": n, "mean_ms": ms})),
        // Its benchmark's own words, when this start was one and it wrote them.
        "route": if route { enginehook::route_result(root, since).map_or(json!({}), |(f, t)| json!({"file": f.display().to_string(), "text": t})) } else { Value::Null }}));
    // The runs of its benchmark, with the one just made.
    if route {
        send(proxy, engine_info(root));
    }
}

/// A run with Mandy: its engine started (the process is the game's own), waited for, and its end
/// told to the page, with why it ended when it ended by itself. The launcher's menu over the game
/// reads what our Larp build writes: not here. The achievements are kept by our file in its mods
/// folder, which the engine loads itself.
fn run_mandy(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings) {
    let (mut child, log) = match mandy::launch(root, s) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    send(proxy, json!({
        "type": "running",
        "exe": "leonida.exe",
        "variant": "Mandy",
        "keys": ingame::keys(true).map(|k| k.2),
        "started": chrono::Local::now().to_rfc3339(),
    }));
    let counted = mandy::achievements_kept(root, s);
    discord::playing("Mandy", &s.console, counted.then(|| achievements_unlocked(root)));
    if let Some(t) = achievements::story(root) {
        discord::story(t);
    }
    run_settings(root, "mandy");
    quick::set_log(None);
    LIVE_SET.store(false, Ordering::SeqCst);
    RUN_BEHIND.store(false, Ordering::SeqCst);
    GAME_MANDY.store(true, Ordering::SeqCst);
    GAME_PID.store(child.id(), Ordering::SeqCst);
    STOP_ASKED.store(false, Ordering::SeqCst);
    // The pictures: the engine's frames on demand, for the launcher's and (asked by our file) the game's own photos.
    let wants = |k: &str| s.display.get(k).map_or(false, |v| v == "1");
    watch_shots(root, proxy, succes::log(root), counted && wants("shot_ach"), None, counted && s.display.get("shot_game").map(String::as_str) != Some("0"));
    let began = std::time::Instant::now();
    let code = child.wait().ok().and_then(|s| s.code());
    GAME_PID.store(0, Ordering::SeqCst);
    GAME_MANDY.store(false, Ordering::SeqCst);
    game_ended(root, proxy);
    let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
    let stopped = STOP_ASKED.swap(false, Ordering::SeqCst);
    let seconds = began.elapsed().as_secs();
    mandy::note_version(root, &log);
    send(proxy, json!({"type": "finished", "entry": Value::Null, "code": code, "asked": stopped, "seconds": seconds, "played": stats::add_played(root, seconds), "log": log.display().to_string(),
        "summary": Value::Null, "why": mandy::why(code, stopped), "engine": "mandy"}));
}

/// A run with VIctory Bogdy: its script started, waited for (it ends with the game), and its end
/// told to the page. Neither the launcher's menu over the game nor our achievements file are part
/// of it: the engine brings its own menu (F10) and its own mods.
fn run_bogdy(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings) {
    let (mut child, log) = match bogdy::launch(root, s) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    send(proxy, json!({
        "type": "running",
        "exe": "victory-amd.exe",
        "variant": "VIctory Bogdy",
        "started": chrono::Local::now().to_rfc3339(),
    }));
    // The achievements are counted on Discord when this run keeps them (our file in its mods folder).
    let counted = bogdy::achievements_kept(root, s);
    discord::playing("VIctory Bogdy", &s.console, counted.then(|| achievements_unlocked(root)));
    if let Some(t) = achievements::story(root) {
        discord::story(t);
    }
    run_settings(root, "bogdy");
    quick::set_log(None);
    LIVE_SET.store(false, Ordering::SeqCst);
    RUN_BEHIND.store(false, Ordering::SeqCst);
    let shell = child.id();
    GAME_PID.store(shell, Ordering::SeqCst);
    STOP_ASKED.store(false, Ordering::SeqCst);
    // The script starts the engine a little later: once it is there, the game is that process (the one
    // the menu over the game holds and gives the keyboard back to), not the script that waits for it.
    std::thread::spawn(move || {
        for _ in 0..240 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            if GAME_PID.load(Ordering::SeqCst) != shell {
                return;
            }
            if let Some(engine) = bogdy::engine_of(shell) {
                let _ = GAME_PID.compare_exchange(shell, engine, Ordering::SeqCst, Ordering::SeqCst);
                return;
            }
        }
    });
    // The pictures: the engine's frames on demand, for the launcher's and (asked by our file) the game's own photos.
    let wants = |k: &str| s.display.get(k).map_or(false, |v| v == "1");
    watch_shots(root, proxy, succes::log(root), counted && wants("shot_ach"), None, counted && s.display.get("shot_game").map(String::as_str) != Some("0"));
    let began = std::time::Instant::now();
    let code = child.wait().ok().and_then(|s| s.code());
    GAME_PID.store(0, Ordering::SeqCst);
    game_ended(root, proxy);
    let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
    let stopped = STOP_ASKED.swap(false, Ordering::SeqCst);
    let seconds = began.elapsed().as_secs();
    send(proxy, json!({"type": "finished", "entry": Value::Null, "code": code, "asked": stopped, "seconds": seconds, "played": stats::add_played(root, seconds), "log": log.display().to_string(),
        "summary": Value::Null, "why": Value::Null, "engine": "bogdy"}));
}

/// A run with Vodka: started, waited for, and its end told to the page. The
/// launcher's menu over the game reads what our Larp build writes: not here.
/// The achievements are kept by our file in its mods folder ([`succes`]).
fn run_vodka(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: &Settings) {
    let (mut child, log) = match vodka::launch(root, s) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    send(proxy, json!({
        "type": "running",
        "exe": "vodka.exe",
        "variant": "Vodka",
        "started": chrono::Local::now().to_rfc3339(),
    }));
    // The achievements are counted on Discord when this run keeps them (our file in Vodka's mods folder).
    let counted = succes::kept(root, s);
    discord::playing("Vodka", &s.console, counted.then(|| achievements_unlocked(root)));
    // The story's progress as the game last said it, until it says it again.
    if let Some(t) = achievements::story(root) {
        discord::story(t);
    }
    quick::set_log(None);
    run_settings(root, "vodka");
    LIVE_SET.store(false, Ordering::SeqCst);
    RUN_BEHIND.store(false, Ordering::SeqCst);
    GAME_PID.store(child.id(), Ordering::SeqCst);
    STOP_ASKED.store(false, Ordering::SeqCst);
    // The pictures: the engine's frames on demand; the game's own photos are its PNG files with a Vodka that keeps them.
    let wants = |k: &str| s.display.get(k).map_or(false, |v| v == "1");
    let photos = (s.display.get("shot_game").map(String::as_str) != Some("0") && vodka::own_photos(root)).then(|| vodka::photos_dir(root));
    watch_shots(root, proxy, succes::log(root), counted && wants("shot_ach"), photos, false);
    let began = std::time::Instant::now();
    let code = child.wait().ok().and_then(|s| s.code());
    GAME_PID.store(0, Ordering::SeqCst);
    game_ended(root, proxy);
    let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
    let stopped = STOP_ASKED.swap(false, Ordering::SeqCst);
    let seconds = began.elapsed().as_secs();
    send(proxy, json!({"type": "finished", "entry": Value::Null, "code": code, "asked": stopped, "seconds": seconds, "played": stats::add_played(root, seconds), "log": log.display().to_string(),
        "summary": Value::Null, "why": Value::Null, "engine": "vodka"}));
}

/// The engine's options for the page: whose they are, the changes waiting
/// for the game's end, whether the running engine takes one at once, and the
/// engines each option is kept the same in.
fn settings_msg(root: &Path) -> Value {
    let (sharing, shared) = backend::settings_shared(root);
    json!({"type": "larp_settings", "engine": backend::settings_engine(root), "items": backend::larp_settings(root), "queued": quick::queued(),
        "live": GAME_PID.load(Ordering::SeqCst) != 0 && LIVE_SET.load(Ordering::SeqCst), "sharing": sharing, "shared": shared})
}

fn run_game(root: &Path, proxy: &EventLoopProxy<UserEvent>, s: Settings, engine: &str, mods_off: bool) {
    let _ = backend::save_settings(root, &s);
    if !ensure_game(root, proxy) {
        return;
    }
    // A start without any mod: said to the engines in the run's settings only (never saved), and the
    // proxies beside the engine put aside until the run is over (`_aside` dropped when this returns).
    let mut s = s;
    if mods_off {
        s.display.insert(modsx::RUN_KEY.into(), "off".into());
    }
    let which = run_engine(root, &s, engine);
    let _aside = mods_off.then(|| modsx::aside(&modsx::bin(root, which))).flatten();
    if mods_off {
        let files: Vec<String> = _aside.iter().flat_map(|a| a.files.iter().map(|f| f.display().to_string())).collect();
        send(proxy, json!({"type": "modsx_run", "engine": which, "aside": files}));
    }
    if which == "enginehook" {
        return run_enginehook(root, proxy, &s);
    }
    if which == "mandy" {
        saves_before_start_of(root, proxy, &s, "mandy");
        return run_mandy(root, proxy, &s);
    }
    if which == "bogdy" {
        saves_before_start_of(root, proxy, &s, "bogdy");
        return run_bogdy(root, proxy, &s);
    }
    if which == "vodka" {
        saves_before_start_of(root, proxy, &s, "vodka");
        return run_vodka(root, proxy, &s);
    }
    saves_before_start(root, proxy, &s);
    if backend::larp_chosen(root, &s) {
        let (mut child, log) = match backend::launch_larp(root, &s) {
            Ok(c) => c,
            Err(e) => return error(proxy, e),
        };
        send(proxy, json!({
            "type": "running",
            "exe": "larp.exe",
            "variant": "Larp",
            "started": chrono::Local::now().to_rfc3339(),
        }));
        // The achievements are counted on Discord when this run keeps them, as the engine is told.
        let counted = backend::larp_counts(root, &s);
        // An engine that keeps the achievements whatever it is told (LarpCity 1.4) would count a run with
        // mods, or one with the achievements turned off: its file is put back as it was once the run is over.
        let uncounted = (!counted && backend::engine_words(root).keeps).then(|| achievements::held(root));
        discord::playing("Larp", &s.console, counted.then(|| achievements_unlocked(root)));
        // The story's progress as the game last said it, until it says it again.
        if let Some(t) = achievements::story(root) {
            discord::story(t);
        }
        quick::set_log(Some(log.clone()));
        run_settings(root, "larp");
        LIVE_SET.store(backend::engine_rereads(root), Ordering::SeqCst);
        RUN_BEHIND.store(false, Ordering::SeqCst);
        GAME_PID.store(child.id(), Ordering::SeqCst);
        let wants = |key: &str, default: bool| s.display.get(key).map_or(default, |v| v == "1");
        watch_shots(root, proxy, log.clone(), counted && wants("shot_ach", false), None, false);
        // The game's photos taken by our file are said in its own log.
        if backend::larp_photos_by_our_file(root, &s) {
            watch_shots(root, proxy, succes::log(root), false, None, false);
        }
        STOP_ASKED.store(false, Ordering::SeqCst);
        let began = std::time::Instant::now();
        let code = child.wait().ok().and_then(|s| s.code());
        GAME_PID.store(0, Ordering::SeqCst);
        if let Some(before) = uncounted {
            achievements::put_back(root, before);
        }
        game_ended(root, proxy);
        let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
        // How the run ended, for the page to say when the game stopped by itself:
        // the engine's exit code (0 after a normal end), and where its log is.
        let stopped = STOP_ASKED.swap(false, Ordering::SeqCst);
        let seconds = began.elapsed().as_secs();
        // The run's figures, and why it stopped when it stopped by itself.
        let text = fs::read(&log).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        return send(proxy, json!({"type": "finished", "entry": Value::Null, "code": code, "asked": stopped, "seconds": seconds, "played": stats::add_played(root, seconds), "log": log.display().to_string(),
            "summary": session::summary(&text), "why": session::diagnosis(&text, code, stopped)}));
    }
    send(proxy, json!({"type": "status", "text": "Préparation du profil…"}));
    let cap = match backend::capture(root, &s) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    let env = backend::final_env(&cap, &s);
    if s.display.get("warm").map(String::as_str) == Some("1") {
        // A warm-up that fails does not keep the game from starting.
        warm(root, proxy, &cap, &env, "status");
    }
    let mut child = match backend::launch(root, &cap, &env) {
        Ok(c) => c,
        Err(e) => return error(proxy, e),
    };
    let started = chrono::Local::now();
    send(proxy, json!({
        "type": "running",
        "exe": cap.exe,
        "variant": cap.variant,
        "started": started.to_rfc3339(),
    }));
    discord::playing("", &s.console, None);
    RUN_BEHIND.store(false, Ordering::SeqCst);
    GAME_PID.store(child.id(), Ordering::SeqCst);
    let began = std::time::Instant::now();
    let _ = child.wait();
    GAME_PID.store(0, Ordering::SeqCst);
    game_ended(root, proxy);
    let played = stats::add_played(root, began.elapsed().as_secs());
    let _ = proxy.send_event(UserEvent::Overlay("ended".into()));
    send(proxy, json!({"type": "status", "text": "Analyse de la partie…"}));
    let Some(log) = cap.log_file.clone() else {
        return send(proxy, json!({"type": "finished", "entry": Value::Null, "played": played}));
    };
    let text = fs::read(&log).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
    let result = analyze::analyze(&text);
    let id = format!("{}_{}", started.format("%Y-%m-%d_%H%M%S"), s.profile);
    let kept = backend::store_dir(root).join("runs").join(format!("{id}.log"));
    let _ = fs::copy(&log, &kept);
    let entry = RunEntry {
        id,
        date: started.format("%Y-%m-%d %H:%M").to_string(),
        profile: s.profile.clone(),
        variant: cap.variant.clone(),
        framegen: s.framegen,
        safe: s.safe,
        overrides: s.overrides.clone(),
        log: kept.display().to_string(),
        imported: false,
        result,
    };
    let mut h = load_history(root);
    h.push(entry.clone());
    save_history(root, &h);
    send(proxy, json!({"type": "finished", "entry": entry, "history": h, "played": played}));
}

fn main() -> wry::Result<()> {
    let root = backend::find_root();
    // A mods loader put aside for a benchmark or a run without mods and not put back (launcher closed during the run).
    modsx::back_all(&root);
    // Our test menu, where it is: this launcher's build.
    trainer::refresh(&root);
    // The player's own saves, when a session's were left in their place the same way (tried again below while its game still runs).
    let _ = saves::session::settle(&root);
    if std::env::args().any(|a| a == "--test-self") {
        // Check: this launcher's version against its newest release, and with `--update` the swap, to a file.
        let mut lines = vec![format!("{} {:?}", backend::launcher_version(), backend::launcher_latest(backend::launcher_beta(&root)))];
        if std::env::args().any(|a| a == "--update") {
            lines.push(format!("{:?}", backend::launcher_update(&root)));
        }
        let _ = fs::write(backend::store_dir(&root).join("test_self.txt"), lines.join("\n"));
        return Ok(());
    }
    if let Some(i) = std::env::args().position(|a| a == "--test-engine") {
        // Check: the newest release of an engine, and with `--update` its install, to a file.
        let source = std::env::args().nth(i + 1).unwrap_or_default();
        let mut lines = vec![format!("{:?} gpu={}", backend::engine_latest(&source, backend::engine_beta(&root)), backend::engine_for_gpu())];
        if std::env::args().any(|a| a == "--update") {
            let mut steps = Vec::new();
            let res = backend::engine_update(&root, &source, backend::engine_beta(&root), |s| steps.push(s.to_string()));
            lines.push(format!("{steps:?} {res:?} {:?} warm={}", backend::engine_installed(&root), backend::engine_warms(&root)));
        }
        let _ = fs::write(backend::store_dir(&root).join("test_engine.txt"), lines.join("\n"));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-larp-warm") {
        // Check: fifteen seconds of the warm-up as the interface runs it, its counts to a file.
        let profiles = backend::profiles(&root);
        let s = backend::load_settings(&root, &profiles);
        let mut lines = Vec::new();
        let res = backend::warm_larp(
            &root,
            &s,
            |pid| {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(15));
                    let _ = std::process::Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).output();
                });
            },
            |made, of| lines.push(format!("{made} / {of}")),
        );
        lines.push(format!("{res:?}"));
        let _ = fs::write(backend::store_dir(&root).join("test_larp_warm.txt"), lines.join("\n"));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-sysinfo") {
        // Check: the PC as the System section shows it, and the time played, to a file.
        let text = format!("{}
played {} s", serde_json::to_string_pretty(&stats::machine()).unwrap_or_default(), stats::played(&root));
        let _ = fs::write(backend::store_dir(&root).join("test_sysinfo.txt"), text);
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-larp-check") {
        // Check: what the engine says a warm-up would make, and how long it took to say it.
        let s = backend::load_settings(&root, &backend::profiles(&root));
        let t = std::time::Instant::now();
        let res = backend::warm_check_larp(&root, &s);
        let _ = fs::write(backend::store_dir(&root).join("test_larp_check.txt"), format!("{res:?} in {} ms", t.elapsed().as_millis()));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-larp") {
        // Check: the engine's settings as the interface gets them.
        let a: Vec<String> = std::env::args().collect();
        if let Some(i) = a.iter().position(|x| x == "--set") {
            if let (Some(k), Some(v)) = (a.get(i + 1), a.get(i + 2)) {
                let _ = fs::write(backend::store_dir(&root).join("test_larp_set.txt"), format!("{:?}", backend::set_larp_setting(&root, k, v)));
            }
        }
        let t = serde_json::to_string_pretty(&backend::larp_settings(&root)).unwrap_or_default();
        let _ = fs::write(backend::store_dir(&root).join("test_larp.json"), t);
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-larp-bindings") {
        // Check: the engine's keys as the interface gets them, after `--bind CONTROL KEY,KEY`
        // (an empty list unbinds) or `--bind-reset` when given; the outcome first.
        let a: Vec<String> = std::env::args().collect();
        let res = if let Some(i) = a.iter().position(|x| x == "--bind") {
            let keys = a.get(i + 2).map(|k| k.split(',').filter(|k| !k.is_empty()).map(String::from).collect()).unwrap_or_default();
            backend::set_larp_binding(&root, &[(a.get(i + 1).cloned().unwrap_or_default(), keys)])
        } else if a.iter().any(|x| x == "--bind-reset") {
            backend::reset_larp_bindings(&root, a.iter().position(|x| x == "--bind-reset").and_then(|i| a.get(i + 1)).map_or("classic", |p| p.as_str()))
        } else {
            Ok(())
        };
        let t = serde_json::to_string_pretty(&json!({"result": format!("{res:?}"), "bindings": backend::larp_bindings(&root)})).unwrap_or_default();
        let _ = fs::write(backend::store_dir(&root).join("test_larp_bindings.json"), t);
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-warm") {
        // Check: warm as the interface would, the lines to a file.
        let profiles = backend::profiles(&root);
        let s = backend::load_settings(&root, &profiles);
        let mut lines = Vec::new();
        match backend::capture(&root, &s) {
            Ok(cap) => {
                let env = backend::final_env(&cap, &s);
                let res = backend::warm(&root, &cap, &env, |l| lines.push(format!("{l}\n  -> {}", warm_text(l))));
                lines.push(format!("{res:?}"));
            }
            Err(e) => lines.push(e),
        }
        let _ = fs::write(backend::store_dir(&root).join("test_warm.txt"), lines.join("\n"));
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-pad") {
        // Check: what the console mode's top bar would show for the pad.
        pad::status();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let _ = fs::write(backend::store_dir(&root).join("test_pad.json"), pad::status().to_string());
        return Ok(());
    }
    if std::env::args().any(|a| a == "--test-capture") {
        // Check: capture every profile with saved settings, write what each would launch.
        let profiles = backend::profiles(&root);
        let base = backend::load_settings(&root, &profiles);
        let mut out = serde_json::Map::new();
        for p in &profiles {
            let s = Settings { profile: p.id.clone(), ..base.clone() };
            let v = match backend::capture(&root, &s) {
                Ok(c) => json!({"exe": c.exe, "args": c.args, "variant": c.variant, "log": c.log_file,
                                "vars": c.env.len(), "env": c.env}),
                Err(e) => json!({"error": e}),
            };
            out.insert(p.id.clone(), v);
        }
        let imported: Vec<_> = import_old_logs(&root)
            .into_iter()
            .map(|e| json!({"id": e.id, "fps": e.result.fps, "p99": e.result.p99, "s100": e.result.spikes100_per_slice, "wait": e.result.present_wait_ms}))
            .collect();
        out.insert("_imported".into(), json!(imported));
        let _ = fs::write(
            backend::store_dir(&root).join("test_capture.json"),
            serde_json::to_string_pretty(&out).unwrap_or_default(),
        );
        return Ok(());
    }
    // A game held still is let go whatever ends the launcher, a panic included.
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        ingame::resume();
        before(info);
    }));
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    // Discord Rich Presence: its thread starts only once the player turned it on; each
    // change of its status is told to the page.
    {
        let told = proxy.clone();
        discord::init(&backend::load_settings(&root, &backend::profiles(&root)).display, move |v| send(&told, v));
    }
    // The Discord Social SDK behind the Friends panel: its thread starts only with the activity
    // on and the SDK's file beside the launcher; the linking's steps and the friends are told to the page.
    {
        let told = proxy.clone();
        discord_sdk::init(&root, &backend::load_settings(&root, &backend::profiles(&root)).display, move |v| send(&told, v));
    }
    let window = WindowBuilder::new()
        .with_title("Claude Theft Auto")
        .with_window_icon(tao::window::Icon::from_rgba(icon(&root), 64, 64).ok())
        .with_inner_size(LogicalSize::new(1120.0, 740.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .build(&event_loop)
        .expect("window");
    backend::remove_old_launcher();
    if console_mode() {
        let s = backend::load_settings(&root, &backend::profiles(&root));
        WINDOWED.store(s.display.get("launcher_window").map(String::as_str) == Some("windowed"), Ordering::SeqCst);
        menu_pause_from(&s);
        whole_or_window(&window);
    }
    if let Some(m) = window.primary_monitor() {
        backend::set_screen(m.size().width, m.size().height);
    }
    let data = std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("ClaudeTheftAuto").join("launcher-webview"));
    let mut ctx = WebContext::new(data);
    // The pointer never kept inside a part of the screens while the launcher is in front.
    ingame::journal(backend::store_dir(&root).join("pause.log"));
    ingame::watch_cursor();
    // Windows' arrow drawn again when the pointer comes back onto the launcher's screen.
    {
        use tao::platform::windows::WindowExtWindows;
        pointer::start(window.hwnd());
    }
    // A session's saves left in place while its game outlived the launcher: the player's own back once it is closed.
    {
        let (p, root) = (proxy.clone(), root.clone());
        std::thread::spawn(move || loop {
            if saves::session::pending(&root) && !RUNNING.swap(true, Ordering::SeqCst) {
                let done = saves::session::settle(&root).is_ok();
                RUNNING.store(false, Ordering::SeqCst);
                if done {
                    send(&p, online::info(&root));
                    send(&p, saves_info(&root));
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(5));
        });
    }
    if console_mode() {
        // The pad's kind and battery, for the top bar.
        let proxy = proxy.clone();
        let home = proxy.clone();
        pad::watch(move |press| {
            let _ = home.send_event(UserEvent::Home(press));
        });
        // F1 and F2 while a game runs, and the ones another program holds told to the page.
        let (key, taken) = (proxy.clone(), proxy.clone());
        let shot_root = root.clone();
        ingame::watch_online(|| GAME_PID.load(Ordering::SeqCst));
        // The session our build of Menyoo Online says it is in, told to the page and to Discord when it changes.
        {
            let (p, root) = (proxy.clone(), root.clone());
            std::thread::spawn(move || {
                let mut last = Value::Null;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    let pid = GAME_PID.load(Ordering::SeqCst);
                    let now = chrono::Utc::now().timestamp();
                    let mut s = if pid == 0 { None } else { online::ENGINES.iter().find_map(|e| online::session(&root, e, pid, now)) }.unwrap_or(Value::Null);
                    if s["active"] == true && s["code"].is_null() && ON_SERVER.load(Ordering::SeqCst) {
                        s["server"] = json!(true);
                    }
                    if s != last {
                        discord::session(&s);
                        // No longer written (the game over, or the mod silent): the page forgets the session.
                        send(&p, if s.is_null() { json!({"type": "online", "ended": true}) } else { s.clone() });
                        last = s;
                    }
                }
            });
        }
        ingame::watch_keys(
            || GAME_PID.load(Ordering::SeqCst) != 0,
            || GAME_MANDY.load(Ordering::SeqCst),
            move |k| {
                if k == ingame::Key::Shot {
                    // F4: a picture of the game, taken at once.
                    return shot(&shot_root, &key, "key");
                }
                let _ = key.send_event(UserEvent::Key(k));
            },
            move |keys| send(&taken, json!({"type": "ingame", "taken": keys})),
        );
        std::thread::spawn(move || {
            let mut last = Value::Null;
            loop {
            // Every second, and told only when something changed.
            let now = pad::status();
            if now != last {
                send(&proxy, now.clone());
                last = now;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });
    }
    let ipc_root = root.clone();
    let ipc_proxy = proxy.clone();
    let video_root = root.clone();
    let mut shown = true;
    let webview = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_html(if console_mode() { DASH_HTML } else { HTML }.replace("__COVER__", &cover_in_page(&root)).replace("__CITY__", &cover_plain()).replace("__THEME__", &theme_word(&root)).replace("__INTRO__", &page_word(&root, "dash_intro")).replace("__MUTE__", &page_word(&root, "dash_mute")))
        .with_background_color((15, 10, 24, 255))
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |req| handle(req.body(), &ipc_root, &ipc_proxy))
        .with_custom_protocol(VIDEO_SCHEME.into(), move |_, req| {
            video_reply(&video_root, req.uri().path(), req.headers().get("Range").and_then(|r| r.to_str().ok()))
        })
        .build(&window)?;
    // The card over the game: its window and page are made at the first card,
    // which waits with any other until the page says it is loaded.
    let toast_proxy = proxy.clone();
    let mut toast: Option<(tao::window::Window, wry::WebView)> = None;
    let (mut toast_ready, mut toast_waiting) = (false, Vec::<Value>::new());
    let mut overlay = String::from("none");
    let overlay_proxy = proxy.clone();
    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // The card's window is not the launcher's: what happens to it changes nothing here.
            Event::WindowEvent { window_id, .. } if window_id != window.id() => {}
            Event::UserEvent(UserEvent::Js(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            // The home button, while the game runs: a press shows the launcher
            // over it (or goes back to the game), held it shows the quick menu.
            Event::UserEvent(UserEvent::Home(press)) => {
                if GAME_PID.load(Ordering::SeqCst) != 0 {
                    let next = match (press, overlay.as_str()) {
                        (pad::Press::Long, "guide") | (pad::Press::Short, "home" | "guide") => "none",
                        (pad::Press::Long, _) => "guide",
                        (pad::Press::Short, _) => "home",
                    };
                    let _ = overlay_proxy.send_event(UserEvent::Overlay(next.into()));
                }
            }
            // F1 and F2, while the game runs: each shows its menu over it, or
            // goes back to the game when that menu is the one shown.
            Event::UserEvent(UserEvent::Key(key)) => {
                if GAME_PID.load(Ordering::SeqCst) != 0 {
                    match ingame::next_overlay(key, &overlay) {
                        "none" => back_to_game(&overlay_proxy),
                        next => {
                            let _ = overlay_proxy.send_event(UserEvent::Overlay(next.into()));
                        }
                    }
                }
            }
            Event::UserEvent(UserEvent::Overlay(mode)) => {
                let ended = mode == "ended";
                let mode = if ended { "none".to_string() } else { mode };
                // The game runs again before it is given the keyboard back (and
                // nothing stays held once it ended); it is held, when a menu
                // opens over it, after it saw the keyboard go.
                let pid = GAME_PID.load(Ordering::SeqCst);
                if mode == "none" {
                    ingame::resume();
                } else if pid != 0 && MENU_PAUSE.load(Ordering::SeqCst) && !RUN_BEHIND.load(Ordering::SeqCst) && ingame::online() {
                    // In a session with other players: held, it would be dropped from it.
                    send(&overlay_proxy, json!({"type": "ingame", "online": true}));
                } else if pid != 0 && MENU_PAUSE.load(Ordering::SeqCst) && !RUN_BEHIND.load(Ordering::SeqCst) {
                    send(&overlay_proxy, json!({"type": "ingame", "online": false}));
                    let failed = overlay_proxy.clone();
                    ingame::pause_soon(
                        pid,
                        move || GAME_PID.load(Ordering::SeqCst) == pid && MENU_PAUSE.load(Ordering::SeqCst) && !RUN_BEHIND.load(Ordering::SeqCst) && !ingame::online(),
                        move || send(&failed, json!({"type": "ingame", "pause": false})),
                    );
                }
                // The pointer free and shown over a menu: the game may have left
                // it clipped to its window or hidden (the pause can catch it so).
                ingame::keep_cursor_free(mode != "none" && pid != 0);
                // A game that ended (or crashed) leaves its clip where it was.
                if mode != "none" || ended {
                    ingame::free_cursor();
                    ingame::show_cursor();
                    window.set_cursor_visible(true);
                }
                if mode == "guide" {
                    // A strip down the left of the screen, over the game.
                    window.set_fullscreen(None);
                    if let Some(m) = window.current_monitor().or_else(|| window.primary_monitor()) {
                        let (size, at) = (m.size(), m.position());
                        let wide = (f64::from(size.height) * 0.46).min(f64::from(size.width) * 0.4) as u32;
                        window.set_outer_position(tao::dpi::PhysicalPosition::new(at.x, at.y));
                        window.set_inner_size(tao::dpi::PhysicalSize::new(wide, size.height));
                    }
                    window.set_always_on_top(true);
                    window.set_focus();
                } else {
                    // Over a running game the launcher is held on top while it
                    // is shown: Windows does not let a background window take
                    // the front from a full-screen game by asking for focus.
                    let over_game = mode == "home" && GAME_PID.load(Ordering::SeqCst) != 0;
                    window.set_always_on_top(over_game);
                    if over_game {
                        window.set_decorations(false);
                        window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                    } else {
                        whole_or_window(&window);
                    }
                    if mode == "home" {
                        window.set_minimized(false);
                        window.set_focus();
                    }
                }
                let _ = webview.evaluate_script(&format!("window.host({})", json!({"type": "overlay", "mode": mode})));
                if mode == "none" && !ended {
                    let pid = GAME_PID.load(Ordering::SeqCst);
                    if pid != 0 {
                        pad::focus_process(pid);
                    }
                }
                overlay = mode;
            }
            Event::UserEvent(UserEvent::Toast(card)) => {
                if toast.is_none() {
                    let proxy = toast_proxy.clone();
                    toast = toast::window(target).and_then(|w| {
                        WebViewBuilder::new_with_web_context(&mut ctx)
                            .with_html(toast::HTML)
                            .with_transparent(true)
                            .with_background_color((0, 0, 0, 0))
                            .with_focused(false)
                            .with_ipc_handler(move |req| {
                                let _ = match serde_json::from_str::<Value>(req.body()).ok().as_ref().and_then(|v| v["cmd"].as_str()) {
                                    Some("toast_ready") => proxy.send_event(UserEvent::ToastReady),
                                    Some("toast_done") => proxy.send_event(UserEvent::ToastDone),
                                    _ => Ok(()),
                                };
                            })
                            .build(&w)
                            .ok()
                            .map(|v| (w, v))
                    });
                }
                if let Some((w, v)) = &toast {
                    toast::show(w, window.current_monitor().or_else(|| window.primary_monitor()));
                    if toast_ready {
                        let _ = v.evaluate_script(&format!("window.show({card})"));
                    } else {
                        toast_waiting.push(card);
                    }
                }
            }
            Event::UserEvent(UserEvent::ToastReady) => {
                toast_ready = true;
                if let Some((_, v)) = &toast {
                    for card in toast_waiting.drain(..) {
                        let _ = v.evaluate_script(&format!("window.show({card})"));
                    }
                }
            }
            Event::UserEvent(UserEvent::ToastDone) => {
                if let Some((w, _)) = &toast {
                    toast::hide(w);
                }
            }
            Event::UserEvent(UserEvent::Windowed(on)) => {
                WINDOWED.store(on, Ordering::SeqCst);
                if overlay == "none" {
                    whole_or_window(&window);
                }
            }
            Event::UserEvent(UserEvent::Minimize) => window.set_minimized(true),
            // Skipped by tao while the launcher is the active window, not minimized.
            Event::UserEvent(UserEvent::Attention) => {
                window.request_user_attention(Some(tao::window::UserAttentionType::Informational));
            }
            Event::UserEvent(UserEvent::Notice(text)) => {
                use tao::platform::windows::WindowExtWindows;
                notice::show(window.hwnd(), "Claude Theft Auto", &text);
            }
            // Back from the taskbar: Windows put the window back over the whole
            // screen itself; tao is told it is minimized no more, or its later
            // changes (the quick menu's strip) would not apply.
            // The page is told whether the window is the active one, which drives
            // its pad; the keyboard is put into the web view whenever it is.
            Event::WindowEvent { event: WindowEvent::Focused(on), .. } => {
                ACTIVE.store(on, Ordering::SeqCst);
                if on {
                    window.set_minimized(false);
                    let _ = webview.focus();
                    // The arrow drawn again where the pointer is (an old picture of it can
                    // stay on the screen after a trip to the other one).
                    pointer::refresh_pointer();
                }
                let _ = webview.evaluate_script(&format!("window.host&&window.host({})", json!({"type": "focused", "on": on})));
            }
            // The page is told when the window goes down to the taskbar and when
            // it is back (the web view does not tell it): its background video
            // stops meanwhile.
            Event::MainEventsCleared => {
                let now = !window.is_minimized() && window.is_visible();
                if now != shown {
                    shown = now;
                    let _ = webview.evaluate_script(&format!("window.host({})", json!({"type": "shown", "on": now})));
                }
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                ingame::resume();
                discord::shutdown();
                discord_sdk::shutdown();
                *control_flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                ingame::resume();
                discord::shutdown();
                discord_sdk::shutdown();
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_engine_of_a_start_is_the_one_asked_then_the_one_fixed_among_those_installed() {
        use super::{bogdy_for_run, engine_for_run, enginehook_for_run, mandy_for_run, BTreeMap, Settings};
        let s = |fixed: &str| Settings {
            profile: String::new(),
            framegen: false,
            safe: false,
            cpu_path: String::new(),
            console: "series-x".into(),
            overrides: BTreeMap::new(),
            display: [("engine_run".to_string(), fixed.to_string())].into_iter().filter(|(_, v)| !v.is_empty()).collect(),
        };
        // Nothing said: Larp, as before Vodka was there; Vodka where it is the only one.
        assert_eq!(engine_for_run("", &s(""), true, true), "larp");
        assert_eq!(engine_for_run("", &s(""), true, false), "larp");
        assert_eq!(engine_for_run("", &s(""), false, true), "vodka");
        assert!(bogdy_for_run("bogdy", &s(""), true, true, true) && bogdy_for_run("", &s("bogdy"), true, false, true) && bogdy_for_run("", &s(""), false, false, true));
        assert!(!bogdy_for_run("bogdy", &s(""), true, true, false) && !bogdy_for_run("", &s(""), true, false, true) && !bogdy_for_run("larp", &s("bogdy"), true, false, true));
        // Mandy the same way: asked for and installed, or the only engine there.
        assert!(mandy_for_run("mandy", &s(""), true, true) && mandy_for_run("", &s("mandy"), true, true) && mandy_for_run("", &s(""), false, true));
        assert!(!mandy_for_run("mandy", &s(""), true, false) && !mandy_for_run("", &s(""), true, true) && !mandy_for_run("bogdy", &s("mandy"), true, true));
        // EngineHook the same way.
        assert!(enginehook_for_run("enginehook", &s(""), true, true) && enginehook_for_run("", &s("enginehook"), true, true) && enginehook_for_run("", &s(""), false, true));
        assert!(!enginehook_for_run("enginehook", &s(""), true, false) && !enginehook_for_run("", &s(""), true, true) && !enginehook_for_run("mandy", &s("enginehook"), true, true));
        // Fixed in the settings, and the answer to the question going before it.
        assert_eq!(engine_for_run("", &s("vodka"), true, true), "vodka");
        assert_eq!(engine_for_run("larp", &s("vodka"), true, true), "larp");
        assert_eq!(engine_for_run("vodka", &s("larp"), true, true), "vodka");
        // Never an engine that is not installed, nor a name that is no engine.
        assert_eq!(engine_for_run("vodka", &s("vodka"), true, false), "larp");
        assert_eq!(engine_for_run("larp", &s(""), false, true), "vodka");
        assert_eq!(engine_for_run("other", &s("other"), true, true), "larp");
    }

    #[test]
    fn base64_pads() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn the_page_gets_a_plain_word_of_the_settings_or_nothing() {
        let root = std::env::temp_dir().join(format!("cta-word-{}", std::process::id()));
        let file = super::backend::store_dir(&root).join("settings.json");
        assert_eq!(super::page_word(&root, "dash_theme"), "");
        std::fs::write(&file, r#"{"display":{"dash_theme":"neon","bad":"a\"><b"}}"#).unwrap();
        assert_eq!(super::page_word(&root, "dash_theme"), "neon");
        assert_eq!(super::page_word(&root, "bad"), "");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_launcher_music_is_served_by_pieces_under_its_own_name() {
        let root = std::env::temp_dir().join(format!("cta-music-served-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert!(super::music_url(&root).is_none());
        assert_eq!(super::video_reply(&root, "/music.mp3", None).status(), 404);
        let picked = root.join("a.mp3");
        std::fs::write(&picked, b"0123456789").unwrap();
        super::backend::set_music(&root, Some(&picked)).unwrap();
        assert!(super::music_url(&root).unwrap().starts_with("http://ctavideo.localhost/music.mp3?v="));
        let r = super::video_reply(&root, "/music.mp3", Some("bytes=2-5"));
        assert_eq!((r.status().as_u16(), r.headers()["Content-Type"].to_str().unwrap(), &r.body()[..]), (206, "audio/mpeg", &b"2345"[..]));
        assert_eq!(super::video_reply(&root, "/music.ogg", None).status(), 404);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_background_video_is_copied_served_by_pieces_and_removed() {
        use super::backend::{set_video, video_file, video_range};
        let root = std::env::temp_dir().join(format!("cta-video-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert!(super::video_url(&root).is_none());
        assert_eq!(super::video_reply(&root, "/background.mp4", Some("bytes=0-")).status(), 404);
        let picked = root.join("mine.MP4");
        std::fs::write(&picked, b"0123456789").unwrap();
        assert!(set_video(&root, Some(&root.join("x.avi"))).is_err());
        set_video(&root, Some(&picked)).unwrap();
        let (file, kind, len) = video_file(&root).unwrap();
        assert!(file.ends_with("logs/launcher/background.mp4") && kind == "video/mp4" && len == 10 && picked.exists());
        let url = super::video_url(&root).unwrap();
        assert!(url.starts_with("http://ctavideo.localhost/background.mp4?v=") && !url.contains("cta-video"), "{url}");
        let r = super::video_reply(&root, "/background.mp4", Some("bytes=2-5"));
        assert_eq!((r.status().as_u16(), &r.body()[..], r.headers()["Content-Range"].to_str().unwrap()), (206, &b"2345"[..], "bytes 2-5/10"));
        assert_eq!(r.headers()["Content-Type"], "video/mp4");
        let r = super::video_reply(&root, "/background.mp4", Some("bytes=7-"));
        assert_eq!((r.status().as_u16(), &r.body()[..]), (206, &b"789"[..]));
        assert_eq!(super::video_reply(&root, "/background.mp4", None).status(), 200);
        assert_eq!(super::video_reply(&root, "/background.mp4", Some("bytes=10-")).status(), 416);
        // A sound built in is served; without the sounds built in it is not there, and the page plays its own tones.
        let r = super::video_reply(&root, "/snd/impact.mp3", None);
        if cfg!(feature = "sons") {
            assert!(r.status() == 200 && r.headers()["Access-Control-Allow-Origin"] == "*" && r.body().len() > 1000);
        } else {
            assert_eq!(r.status(), 404);
        }
        assert_eq!(super::video_reply(&root, "/snd/../main.rs", None).status(), 404);
        assert!(super::DASH_HTML.contains("data-mute=\"__MUTE__\"") && super::SOUNDS.iter().all(|(n, _)| super::DASH_HTML.contains(n)));
        assert_eq!(super::video_reply(&root, "/settings.json", None).status(), 404);
        assert_eq!(super::video_reply(&root, "/../../mine.MP4", None).status(), 404);
        // An answer carries at most a piece; the last bytes, a range past the end, a range that is none.
        assert_eq!(video_range(Some("bytes=0-"), 100, 16), Some((0, 15)));
        assert_eq!(video_range(Some("bytes=90-200"), 100, 16), Some((90, 99)));
        assert_eq!(video_range(Some("bytes=-4"), 100, 16), Some((96, 99)));
        assert_eq!(video_range(None, 100, 16), Some((0, 15)));
        assert_eq!(video_range(Some("bytes=100-"), 100, 16), None);
        assert_eq!(video_range(Some("bytes=5-2"), 100, 16), None);
        assert_eq!(video_range(Some("lines=1-2"), 100, 16), None);
        assert_eq!(video_range(Some("bytes=0-"), 0, 16), None);
        // A webm picked takes the mp4's place; removing leaves the player's files alone.
        let other = root.join("other.webm");
        std::fs::write(&other, b"w").unwrap();
        set_video(&root, Some(&other)).unwrap();
        assert!(video_file(&root).unwrap().0.ends_with("background.webm") && !file.exists());
        set_video(&root, None).unwrap();
        assert!(video_file(&root).is_none() && other.exists() && picked.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cover_is_set_and_reset_keeping_the_one_before() {
        let root = std::env::temp_dir().join(format!("cta-cover-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("cover.webp"), b"old").unwrap();
        let picked = root.join("mine.PNG");
        std::fs::write(&picked, b"new").unwrap();
        super::backend::set_cover(&root, Some(&picked)).unwrap();
        assert_eq!(std::fs::read(root.join("cover.png")).unwrap(), b"new");
        assert_eq!(std::fs::read(root.join("cover_precedente.webp")).unwrap(), b"old");
        assert!(!root.join("cover.webp").exists());
        assert!(super::cover(&root).starts_with("data:image/png;base64,bmV3"));
        assert!(super::backend::set_cover(&root, Some(&root.join("x.gif"))).is_err());
        super::backend::set_cover(&root, None).unwrap();
        assert!(super::cover(&root).starts_with("data:image/svg+xml;base64,"));
        // The city written a second time into the console page fits in what is counted for it.
        assert_eq!(super::CITY_IN_PAGE, super::cover_plain().len());
        assert_eq!(super::DASH_HTML.matches("__CITY__").count(), 1, "the console page names the built-in city once");
        // A cover too large for the page's own text leaves the built-in one there.
        // What must hold: the built-in city fits where the cover goes (a larger cover of the player's is sent once the
        // page has started). The room left for a small cover in the page itself shrinks as the page grows.
        assert!(super::COVER_IN_PAGE >= super::cover_plain().len() && super::DASH_HTML.len().max(super::HTML.len()) + super::COVER_IN_PAGE <= 1_500_000, "the page with a cover stays under what the web view takes");
        std::fs::write(root.join("cover.png"), vec![0u8; super::COVER_IN_PAGE]).unwrap();
        assert!(super::cover(&root).starts_with("data:image/png;") && super::cover_in_page(&root).starts_with("data:image/svg+xml;"));
        assert_eq!(std::fs::read(root.join("cover_precedente.png")).unwrap(), b"new");
        let _ = std::fs::remove_dir_all(&root);
    }
}
