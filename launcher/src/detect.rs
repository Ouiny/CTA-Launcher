//! The engines already on this PC, and their import: one service for the five engines (Larp, Vodka,
//! VIctory Bogdy, Mandy, EngineHook), used before any install and by the first configuration.
//!
//! [`look`] reads, in order, the places each engine is known to be: what its own launcher's settings
//! name, the folders its own installer uses by default, the uninstall entries Windows keeps for it,
//! the engine the launcher itself kept aside before an update (`bin_avant_maj`), then the folders a
//! player may have unpacked one into (the roots of the system drive and of the game's, `Program
//! Files`, `%LOCALAPPDATA%` and its `Programs`, the Desktop and Downloads, one level deep each). It
//! never walks a disk: the last part opens at most [`MOST_DIRS`] folders within [`BUDGET`], and says
//! so when it stopped (`capped`). It only reads.
//!
//! [`import`] is the one import of every engine: its program files copied where the launcher keeps
//! it, the version noted, what the player has beside it taken (saves, settings, keys: each engine's
//! own table, [`TABLES`]), the shader cache by each engine's rule, nothing of the folder it came
//! from changed. The saves are taken when ours holds none; when ours holds some, the player chose
//! first: ours kept, or theirs taken with ours kept as a copy in the Saves page.

use crate::{attach, backend, bogdy, enginehook, mandy, saves, vodka};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The engines, by the launcher's folder for each and the program that is the engine.
pub const ENGINES: [(&str, &str); 5] = [("larp", "larp.exe"), ("vodka", "vodka.exe"), ("bogdy", "victory-amd.exe"), ("mandy", "leonida.exe"), ("enginehook", "enginehook.exe")];

/// How long the look at the common folders may take, and how many folders it opens at most.
const BUDGET: Duration = Duration::from_millis(1500);
const MOST_DIRS: usize = 800;

/// Vodka's own launcher (its Tauri identifier, under `%APPDATA%`) and the folder its installer uses (under `%LOCALAPPDATA%`).
const VODKA_HOME: &str = "app.skuza.vodka";
const VODKA_DIR: &str = "VODKA";
/// Mandy's own launcher, under `%APPDATA%`, and the folder it installs its engine in on a drive.
const MANDY_HOME: &str = "app.mandy.launcher";
const MANDY_DIR: &str = "Mandy";
/// VIctory Bogdy's own launcher, under `%LOCALAPPDATA%`.
const BOGDY_HOME: &str = "VIctoryBogdy";

/// What an import takes of the player's beside the engine, for each engine: its settings file and
/// its keys' file (`None`: that engine's keys are not taken), by their name in `<data>\<title>`.
/// Vodka's keys (`bindings.ini`) are beside its program and come with it.
const TABLES: [(&str, Option<&str>, Option<&str>); 4] =
    [("larp", Some("settings.ini"), Some("controls.ini")), ("vodka", Some("settings.ini"), None), ("bogdy", Some("settings.ini"), None), ("mandy", Some("settings.ini"), Some("controls.ini"))];

/// What its own launcher leaves beside Vodka's program and is not the engine's: left out of our copy.
const VODKA_LEFT_OUT: [&str; 3] = ["vodka-launcher.exe", "Uninstall.exe", "linux"];

/// An engine found on this PC.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Find {
    pub engine: &'static str,
    /// The folder the player knows it by (the one named back to import it).
    pub folder: String,
    /// The same, short: under the player's folder from `~`, else its drive and its last two folders.
    pub short: String,
    /// The version, when it can be read; empty when not.
    pub version: String,
    /// What comes with it: saves (a file at least), a settings file, a keys' file, the shader cache's size.
    pub saves: bool,
    pub settings: bool,
    pub keys: bool,
    pub cache: u64,
    /// The cache was counted whole (else `cache` is a floor: it holds at least that).
    pub cache_whole: bool,
    /// The same program as the one the launcher already has for this engine.
    pub same: bool,
    /// The launcher already has this engine (another copy, or this one).
    pub ours: bool,
    /// Where it was found: `theirs` (its own launcher's or installer's), `before` (kept by ours), `common` (a folder looked at).
    pub from: &'static str,
    #[serde(skip)]
    pub bin: PathBuf,
    /// The folder holding `<title>` (its saves and settings), its shader cache, its keys' file.
    #[serde(skip)]
    pub data: Option<PathBuf>,
    #[serde(skip)]
    pub cache_dir: Option<PathBuf>,
    #[serde(skip)]
    pub keys_file: Option<PathBuf>,
    /// The console its own launcher started it as, when it says one: its shader cache was made for it.
    pub console: Option<String>,
    /// What its own launcher passes it at a start and its file does not keep (Vodka's resolution), in our keys.
    #[serde(skip)]
    pub passed: Vec<(String, String)>,
}

/// What a look found, and whether it stopped short of the common folders' end.
#[derive(Debug, Default, Serialize)]
pub struct Look {
    pub finds: Vec<Find>,
    pub capped: bool,
}

/// The places of this PC a look reads; [`Places::of_this_pc`] for the real one, tests give their own.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub appdata: Option<PathBuf>,
    pub local: Option<PathBuf>,
    pub profile: Option<PathBuf>,
    /// The system drive's root and the game's (`C:\`).
    pub drives: Vec<PathBuf>,
    pub program_files: Vec<PathBuf>,
    /// The uninstall entries Windows keeps that name one of the engines: their name and their folder.
    pub uninstall: Vec<(String, PathBuf)>,
}

impl Places {
    pub fn of_this_pc(root: &Path) -> Places {
        let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let mut drives: Vec<PathBuf> = env("SystemDrive").map(|d| PathBuf::from(format!("{}\\", d.to_string_lossy()))).into_iter().collect();
        let game = backend::game_exe(root).0.map(PathBuf::from);
        for p in [game.as_deref(), Some(root)].into_iter().flatten() {
            if let Some(std::path::Component::Prefix(pre)) = p.components().next() {
                let d = PathBuf::from(format!("{}\\", pre.as_os_str().to_string_lossy()));
                if !drives.iter().any(|x| same_text(x, &d)) {
                    drives.push(d);
                }
            }
        }
        let program_files = ["ProgramFiles", "ProgramFiles(x86)"].iter().filter_map(|k| env(k)).collect();
        Places { appdata: env("APPDATA"), local: env("LOCALAPPDATA"), profile: env("USERPROFILE"), drives, program_files, uninstall: uninstall_entries() }
    }
}

fn same_text(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_end_matches('\\').eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches('\\'))
}

fn same_place(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => same_text(a, b),
    }
}

fn exe_of(engine: &str) -> &'static str {
    ENGINES.iter().find(|e| e.0 == engine).map_or("", |e| e.1)
}

/// Whether `d` holds a file somewhere under it.
fn holds_file(d: &Path) -> bool {
    fs::read_dir(d).is_ok_and(|r| r.flatten().any(|e| if e.path().is_dir() { holds_file(&e.path()) } else { true }))
}

fn json_at(path: &Path) -> Value {
    fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null)
}

fn named(v: &Value) -> Option<PathBuf> {
    v.as_str().filter(|s| !s.trim().is_empty()).map(PathBuf::from)
}

/// The console an engine's own launcher starts it as (`launch.console` of its `launcher-config.json`), when it is one of ours.
fn console_of(config: &Value) -> Option<String> {
    config["launch"]["console"].as_str().filter(|c| matches!(*c, "series-s" | "series-x")).map(str::to_string)
}

/// A place to look at, and what its engine's own launcher says is beside it.
#[derive(Debug, Clone, Default)]
struct Seed {
    folder: PathBuf,
    from: &'static str,
    data: Option<PathBuf>,
    cache: Option<PathBuf>,
    keys: Option<PathBuf>,
    /// Its own launcher's folder, which may name the version.
    home: Option<PathBuf>,
    /// The console its own launcher started it as (`launch.console`): `series-s` or `series-x`.
    console: Option<String>,
    /// What its own launcher passes it at a start and its settings file does not keep (Vodka's
    /// resolution and ultrawide interface), as our settings name them.
    passed: Vec<(String, String)>,
}

/// The places named for one engine, in the order they are read (the common folders apart).
fn seeds(engine: &str, root: &Path, p: &Places) -> Vec<Seed> {
    let mut out = Vec::new();
    let by_name = |words: &[&str]| -> Vec<PathBuf> {
        p.uninstall.iter().filter(|(n, _)| words.iter().any(|w| n.trim().to_ascii_lowercase().starts_with(w))).map(|(_, d)| d.clone()).collect()
    };
    match engine {
        "mandy" => {
            // Its launcher's settings (`launcher-config.json`): the engine it names, its data and cache folders.
            let home = p.appdata.as_ref().map(|a| a.join(MANDY_HOME)).filter(|h| h.is_dir());
            let config = home.as_ref().map(|h| json_at(&h.join("launcher-config.json"))).unwrap_or(Value::Null);
            let data = named(&config["paths"]["dataDir"]).or_else(|| home.as_ref().map(|h| h.join("data")));
            let cache = named(&config["paths"]["cacheDir"]).or_else(|| home.as_ref().map(|h| h.join("cache")));
            let console = console_of(&config);
            let at = |folder: PathBuf| Seed { folder, from: "theirs", data: data.clone(), cache: cache.clone(), keys: None, home: home.clone(), console: console.clone(), passed: Vec::new() };
            if let Some(h) = &home {
                if let Some(t) = mandy::theirs_of(&config, h, None) {
                    out.push(at(t.bin));
                }
            }
            // The folder it installs to by default, on the system drive (and the game's); its uninstall entry.
            out.extend(p.drives.iter().map(|d| at(d.join(MANDY_DIR))));
            out.extend(by_name(&["mandy"]).into_iter().map(at));
        }
        "vodka" => {
            // Its launcher's settings name its engine as Larp's (`paths.larpExe`), its data, cache and keys.
            let home = p.appdata.as_ref().map(|a| a.join(VODKA_HOME)).filter(|h| h.is_dir());
            let config = home.as_ref().map(|h| json_at(&h.join("launcher-config.json"))).unwrap_or(Value::Null);
            let data = named(&config["paths"]["dataDir"]).or_else(|| home.as_ref().map(|h| h.join("data")));
            let cache = named(&config["paths"]["cacheDir"]).or_else(|| home.as_ref().map(|h| h.join("cache")));
            let keys = named(&config["paths"]["bindings"]);
            let console = console_of(&config);
            let mut passed: Vec<(String, String)> = Vec::new();
            if let Some(r) = config["launch"]["resolution"].as_str().filter(|r| r.split_once('x').is_some_and(|(w, h)| w.parse::<u32>().is_ok() && h.parse::<u32>().is_ok())) {
                passed.push(("resolution".into(), r.into()));
            }
            if let Some(u) = config["launch"]["ultrawide"].as_bool() {
                passed.push(("ultrawide_interface".into(), if u { "on" } else { "off" }.into()));
            }
            let at = |folder: PathBuf| Seed { folder, from: "theirs", data: data.clone(), cache: cache.clone(), keys: keys.clone(), home: None, console: console.clone(), passed: passed.clone() };
            if let Some(exe) = named(&config["paths"]["larpExe"]).or_else(|| named(&config["paths"]["vodkaExe"])) {
                out.extend(exe.parent().map(|d| at(d.to_path_buf())));
            }
            out.extend(p.local.iter().flat_map(|l| [l.join(VODKA_DIR), l.join("Programs").join(VODKA_DIR)]).map(at));
            out.extend(by_name(&["vodka"]).into_iter().map(at));
        }
        "bogdy" => {
            // Its launcher keeps each version in a folder of its own (`launcher\versions\<tag>`), its data and cache beside.
            if let Some(h) = p.local.as_ref().map(|l| l.join(BOGDY_HOME)).filter(|h| h.is_dir()) {
                if let Some((dir, _)) = bogdy::theirs_in(&h) {
                    out.push(Seed { folder: dir, from: "theirs", data: Some(h.join("data")), cache: Some(h.join("bogdy-cache")), keys: None, home: Some(h), console: None, passed: Vec::new() });
                }
            }
            out.extend(by_name(&["victory bogdy", "victorybogdy", "bogdy"]).into_iter().map(|folder| Seed { folder, from: "theirs", ..Seed::default() }));
        }
        _ => {
            out.extend(by_name(&["larp"]).into_iter().map(|folder| Seed { folder, from: "theirs", ..Seed::default() }));
        }
    }
    // The engine ours kept aside before an update, when the one in place is gone.
    let before = root.join(engine).join("bin_avant_maj");
    if !root.join(engine).join("bin").join(exe_of(engine)).is_file() {
        out.push(Seed { folder: before, from: "before", ..Seed::default() });
    }
    out
}

/// The folders under the common places that hold an engine's program (in them or in their `bin`),
/// one level deep; at most [`MOST_DIRS`] folders opened, within `budget`. Whether it stopped short.
fn common(p: &Places, budget: Duration) -> (Vec<PathBuf>, bool) {
    let start = Instant::now();
    let mut tops: Vec<PathBuf> = p.drives.clone();
    tops.extend(p.program_files.iter().cloned());
    tops.extend(p.local.iter().flat_map(|l| [l.clone(), l.join("Programs")]));
    tops.extend(p.profile.iter().flat_map(|u| [u.join("Desktop"), u.join("Downloads")]));
    let (mut found, mut opened) = (Vec::new(), 0usize);
    for top in tops {
        let Ok(list) = fs::read_dir(&top) else { continue };
        for e in list.flatten() {
            if opened >= MOST_DIRS || start.elapsed() > budget {
                return (found, true);
            }
            let name = e.file_name().to_string_lossy().to_string();
            // Windows' own folders and what it hides at a drive's root are never an engine's.
            if name.starts_with(['$', '.']) || ["windows", "programdata", "system volume information", "recovery"].contains(&name.to_ascii_lowercase().as_str()) {
                continue;
            }
            let d = e.path();
            if !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            opened += 1;
            if ENGINES.iter().any(|(_, exe)| d.join(exe).is_file() || d.join("bin").join(exe).is_file()) {
                found.push(d);
            }
        }
    }
    (found, false)
}

/// The version of an engine at `bin` (its own launcher's folder `home` when known).
fn version(engine: &str, bin: &Path, home: Option<&Path>) -> String {
    match engine {
        "mandy" => mandy::version_of(bin, home),
        "bogdy" => bogdy::tag_of(bin),
        "enginehook" => enginehook::version_of(bin),
        "vodka" => fs::read_to_string(bin.join("CHANGELOG.md")).ok().and_then(|t| vodka::changelog_tag(&t)).unwrap_or_default(),
        // Larp's, as an install of ours notes it beside `bin` (`city-amd v1.4-rc.2`).
        _ => [bin.parent().map(|d| d.join("engine.txt")), Some(bin.join("engine.txt"))]
            .into_iter()
            .flatten()
            .find_map(|f| fs::read_to_string(f).ok())
            .and_then(|t| t.split_whitespace().nth(1).map(str::to_string))
            .filter(|t| t.len() <= 30 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)))
            .unwrap_or_default(),
    }
}

/// Whether two programs are the same file: the same size and the same time, else the same bytes.
fn same_file(a: &Path, b: &Path) -> bool {
    let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) else { return false };
    if ma.len() != mb.len() {
        return false;
    }
    if ma.modified().ok().is_some_and(|t| mb.modified().ok() == Some(t)) {
        return true;
    }
    ma.len() <= 256 * 1024 * 1024 && backend::file_sha256(a).is_some_and(|h| backend::file_sha256(b) == Some(h))
}

/// How long the size of one shader cache may take to count: a cache holds some hundred thousand
/// files, so past this the size is what was counted, said as a floor.
const CACHE_BUDGET: Duration = Duration::from_millis(250);

/// A shader cache's size, without what DirectStorage reads (`dstorage`, remade by the engine), and
/// whether it was counted whole within `budget`.
fn cache_size(d: &Path, budget: Duration) -> (u64, bool) {
    let start = Instant::now();
    let mut todo: Vec<PathBuf> = fs::read_dir(d).into_iter().flatten().flatten().filter(|e| !e.file_name().eq_ignore_ascii_case("dstorage")).map(|e| e.path()).collect();
    let mut size = 0u64;
    while let Some(p) = todo.pop() {
        if start.elapsed() > budget {
            return (size, false);
        }
        let Ok(md) = fs::symlink_metadata(&p) else { continue };
        if md.is_file() {
            size += md.len();
            continue;
        }
        if !md.is_dir() {
            continue;
        }
        // A folder's files by what its listing gives, without opening each one.
        for e in fs::read_dir(&p).into_iter().flatten().flatten() {
            match e.file_type() {
                Ok(t) if t.is_dir() => todo.push(e.path()),
                Ok(t) if t.is_file() => size += e.metadata().map(|m| m.len()).unwrap_or(0),
                _ => {}
            }
        }
    }
    (size, true)
}

/// The short form of a folder for the page: under the player's own folder from `~`, else whole when
/// short, else its drive and its last two folders.
pub fn short(p: &Path, profile: Option<&Path>) -> String {
    let text = p.display().to_string();
    if let Some(pr) = profile.map(|x| x.display().to_string()).filter(|x| !x.is_empty()) {
        if text.len() > pr.len() && text[..pr.len()].eq_ignore_ascii_case(&pr) && text[pr.len()..].starts_with('\\') {
            return format!("~{}", &text[pr.len()..]);
        }
    }
    let parts: Vec<&str> = text.split('\\').filter(|s| !s.is_empty()).collect();
    if parts.len() <= 3 {
        return text;
    }
    format!("{}\\…\\{}\\{}", parts[0], parts[parts.len() - 2], parts[parts.len() - 1])
}

/// The find an engine folder makes: `seed` read, validated as a file dialog's choice is (`attach::find`).
fn find_at(engine: &str, seed: &Seed, root: &Path, p: &Places) -> Option<Find> {
    let f = attach::find(&seed.folder)?;
    if f.engine != engine {
        return None;
    }
    let ours_bin = root.join(engine).join("bin");
    // The launcher's own folder for it is not a find.
    if same_place(&f.bin, &ours_bin) {
        return None;
    }
    let exe = f.bin.join(exe_of(engine));
    if engine == "enginehook" {
        // All it writes is in one folder its own file names: its saves, its settings and keys
        // beside them, its cache (never copied: `enginehook::bring`).
        let paths = enginehook::paths_of(&f.bin);
        let cache_dir = Some(paths.cache.clone()).filter(|c| c.is_dir());
        let cache = cache_dir.as_deref().map_or((0, true), |c| cache_size(c, CACHE_BUDGET));
        let keys_file = Some(paths.data.join(enginehook::KEYS)).filter(|k| k.is_file());
        return Some(Find {
            engine: ENGINES.iter().find(|e| e.0 == engine)?.0,
            folder: f.home.display().to_string(),
            short: short(&f.home, p.profile.as_deref()),
            version: version(engine, &f.bin, None),
            saves: holds_file(&paths.data.join("saves")),
            settings: paths.data.join(enginehook::SETTINGS).is_file(),
            keys: keys_file.is_some(),
            cache: cache.0,
            cache_whole: cache.1,
            same: same_file(&exe, &ours_bin.join(exe_of(engine))),
            ours: ours_bin.join(exe_of(engine)).is_file(),
            from: seed.from,
            bin: f.bin,
            data: Some(paths.data).filter(|d| d.is_dir()),
            cache_dir,
            keys_file,
            console: None,
            passed: Vec::new(),
        });
    }
    let data = seed.data.clone().or_else(|| Some(f.home.join("data"))).filter(|d| d.join(saves::TITLE).is_dir());
    let title = data.as_ref().map(|d| d.join(saves::TITLE));
    let cache_dir = seed.cache.clone().or_else(|| (engine == "larp").then(|| f.home.join("cache"))).filter(|c| c.is_dir() && c != &f.bin);
    let (_, settings_name, keys_name) = TABLES.iter().find(|t| t.0 == engine).copied().unwrap_or(("", None, None));
    let keys_file = match engine {
        "vodka" => seed.keys.clone().filter(|k| k.is_file()).or_else(|| Some(f.bin.join("bindings.ini")).filter(|k| k.is_file())),
        _ => keys_name.and_then(|n| [title.as_ref().map(|t| t.join(n)), Some(f.home.join(n)), Some(f.bin.join(n))].into_iter().flatten().find(|k| k.is_file())),
    };
    let home = seed.home.clone();
    let cache = cache_dir.as_deref().map_or((0, true), |c| cache_size(c, CACHE_BUDGET));
    Some(Find {
        engine: ENGINES.iter().find(|e| e.0 == engine)?.0,
        folder: f.home.display().to_string(),
        short: short(&f.home, p.profile.as_deref()),
        version: version(engine, &f.bin, home.as_deref()),
        saves: title.as_ref().is_some_and(|t| holds_file(&t.join("saves"))),
        settings: settings_name.is_some_and(|n| title.as_ref().is_some_and(|t| t.join(n).is_file())),
        keys: keys_file.is_some(),
        cache: cache.0,
        cache_whole: cache.1,
        same: same_file(&exe, &ours_bin.join(exe_of(engine))),
        ours: ours_bin.join(exe_of(engine)).is_file(),
        from: seed.from,
        bin: f.bin,
        data,
        cache_dir,
        keys_file,
        console: seed.console.clone(),
        passed: seed.passed.clone(),
    })
}

/// The engines on this PC outside the launcher (`only`: one engine), in each one's order. Reads only.
pub fn look_in(root: &Path, p: &Places, only: Option<&str>, budget: Duration) -> Look {
    let wanted: Vec<&str> = ENGINES.iter().map(|e| e.0).filter(|e| only.is_none_or(|o| o == *e)).collect();
    let mut finds: Vec<Find> = Vec::new();
    fn add(f: Find, finds: &mut Vec<Find>) {
        if !finds.iter().any(|x| same_place(&x.bin, &f.bin)) {
            finds.push(f);
        }
    }
    for e in &wanted {
        for s in seeds(e, root, p) {
            if let Some(f) = find_at(e, &s, root, p) {
                add(f, &mut finds);
            }
        }
    }
    let (places, capped) = common(p, budget);
    for d in places {
        for e in &wanted {
            // A folder found this way: only what is in it comes along.
            let seed = Seed { folder: d.clone(), from: "common", ..Seed::default() };
            if let Some(f) = find_at(e, &seed, root, p) {
                add(f, &mut finds);
            }
        }
    }
    // In the engines' order, each one's places as read.
    finds.sort_by_key(|f| ENGINES.iter().position(|e| e.0 == f.engine));
    Look { finds, capped }
}

/// [`look_in`] on this PC.
pub fn look(root: &Path, only: Option<&str>) -> Look {
    look_in(root, &Places::of_this_pc(root), only, BUDGET)
}

/// The finds last told to the page: the only places an import is taken from by name.
static LAST: Mutex<Vec<Find>> = Mutex::new(Vec::new());

pub fn remember(finds: &[Find]) {
    let mut l = LAST.lock().unwrap_or_else(|e| e.into_inner());
    // The newest find of a place takes the older one's: what it holds may have changed since.
    for f in finds {
        l.retain(|x| !(x.folder == f.folder && x.engine == f.engine));
        l.push(f.clone());
    }
}

/// The find of that folder, when one was told.
pub fn remembered(engine: Option<&str>, folder: &str) -> Option<Find> {
    LAST.lock().unwrap_or_else(|e| e.into_inner()).iter().rev().find(|f| f.folder == folder && engine.is_none_or(|e| e == f.engine)).cloned()
}

/// The find a folder or a program the player named makes (the file dialog), as the look would make it.
pub fn of_named(root: &Path, named: &Path) -> Result<Find, String> {
    let f = attach::find(named).ok_or("Aucun moteur ici : il faut larp.exe, vodka.exe, victory-amd.exe, leonida.exe ou enginehook.exe, ou le dossier qui le contient.")?;
    if same_place(&f.bin, &root.join(f.engine).join("bin")) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    let p = Places::of_this_pc(root);
    // Its own launcher's data come along when it is that launcher's engine.
    let seed = seeds(f.engine, root, &p).into_iter().find(|s| s.from == "theirs" && attach::find(&s.folder).is_some_and(|x| same_place(&x.bin, &f.bin)));
    let seed = seed.unwrap_or(Seed { folder: f.home.clone(), from: "common", ..Seed::default() });
    find_at(f.engine, &Seed { folder: f.home.clone(), ..seed }, root, &p).ok_or_else(|| "Aucun moteur ici : il faut larp.exe, vodka.exe, victory-amd.exe, leonida.exe ou enginehook.exe, ou le dossier qui le contient.".to_string())
}

/// Whether importing `f` needs the player's choice of saves: it has some, and ours has some too.
pub fn needs_choice(root: &Path, f: &Find) -> bool {
    if f.engine == "enginehook" {
        return f.saves && enginehook::saves_held(root);
    }
    f.saves && saves_in(&root.join(f.engine).join("data").join(saves::TITLE).join("saves"))
}

fn saves_in(d: &Path) -> bool {
    holds_file(d)
}

/// What an import did: the engine, its version, what came with it, the copy of our saves made first.
#[derive(Debug, PartialEq, Serialize)]
pub struct Imported {
    pub engine: &'static str,
    pub tag: String,
    pub brought: Vec<&'static str>,
    pub kept: Option<String>,
    /// The console its own launcher started it as: the launcher's own follows it.
    pub console: Option<String>,
}

/// The saves of `from` put in place of `ours` (a `saves` folder each): through a new folder put in its place, ours removed only once it is.
fn put_saves(from: &Path, ours: &Path) -> Result<(), String> {
    let t = ours.parent().ok_or("Sauvegardes non reprises")?;
    fs::create_dir_all(t).map_err(|e| format!("Sauvegardes non reprises : {e}"))?;
    let (new, old) = (t.join(".cta-saves-new"), t.join(".cta-saves-old"));
    let _ = fs::remove_dir_all(&new);
    let _ = fs::remove_dir_all(&old);
    backend::copy_dir(from, &new).map_err(|e| {
        let _ = fs::remove_dir_all(&new);
        format!("Sauvegardes non reprises : {e}")
    })?;
    let had = ours.exists();
    if had {
        fs::rename(ours, &old).map_err(|e| {
            let _ = fs::remove_dir_all(&new);
            format!("Sauvegardes non reprises : {e}")
        })?;
    }
    if let Err(e) = fs::rename(&new, ours) {
        if had {
            let _ = fs::rename(&old, ours);
        }
        let _ = fs::remove_dir_all(&new);
        return Err(format!("Sauvegardes non reprises : {e}"));
    }
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

/// The files of `from` that `to` lacks, copied under it (none of `to`'s replaced); how many came.
fn add_missing(from: &Path, to: &Path) -> u64 {
    if fs::create_dir_all(to).is_err() {
        return 0;
    }
    let mut n = 0;
    for e in fs::read_dir(from).into_iter().flatten().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            n += add_missing(&src, &dst);
        } else if !dst.exists() && fs::copy(&src, &dst).is_ok() {
            n += 1;
        }
    }
    n
}

/// The answers to the saves' question: ours kept, theirs taken (ours kept as a copy first), or theirs left where they are.
pub const CHOICES: [&str; 3] = ["keep", "take", "leave"];

/// The one import of every engine (see the module's words). `choice`: what to do of the saves when ours
/// holds some (`keep`, `take`); refused when it is needed and not given. `leave`: its saves are not
/// brought at all, whether ours holds some or not (the first start's switch turned off). `said` hears
/// each step (`copy`, `saves`, `settings`, `cache`).
pub fn import(root: &Path, f: &Find, choice: &str, mut said: impl FnMut(&str)) -> Result<Imported, String> {
    let conflict = needs_choice(root, f);
    if conflict && !CHOICES.contains(&choice) {
        return Err("Choisis d'abord quelles sauvegardes garder.".into());
    }
    if !f.bin.join(exe_of(f.engine)).is_file() {
        return Err("Aucun moteur ici : il faut larp.exe, vodka.exe, victory-amd.exe, leonida.exe ou enginehook.exe, ou le dossier qui le contient.".into());
    }
    // 1. The program files, by each engine's own way of laying them.
    said("copy");
    let home = root.join(f.engine);
    if f.engine == "enginehook" {
        // Its program, then what it wrote beside: one folder of its own, brought by its own rule.
        let tag = enginehook::take(root, &f.bin)?;
        said("saves");
        let (brought, kept) = enginehook::bring(root, &enginehook::paths_of(&f.bin), choice)?;
        return Ok(Imported { engine: f.engine, tag, brought, kept, console: None });
    }
    let tag = match f.engine {
        "bogdy" => bogdy::take(root, &f.bin).map(|_| f.version.clone())?,
        "mandy" => mandy::take(root, &f.bin)?,
        _ => {
            attach::attach(root, &f.bin)?;
            if f.engine == "vodka" {
                for name in VODKA_LEFT_OUT {
                    let p = home.join("bin").join(name);
                    let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
                }
                if !f.version.is_empty() {
                    let _ = fs::write(home.join("engine.txt"), format!("vodka {}", f.version));
                }
            }
            f.version.clone()
        }
    };
    let mut brought = Vec::new();
    let mut kept = None;
    let title = f.data.as_ref().map(|d| d.join(saves::TITLE));
    let ours = home.join("data").join(saves::TITLE);
    // 2. The saves: when ours holds none; else as the player chose, ours kept as a copy first.
    said("saves");
    let mut decided = false;
    if let Some(t) = title.as_ref().filter(|t| holds_file(&t.join("saves"))) {
        decided = true;
        if choice != "leave" && (!conflict || choice == "take") {
            if conflict {
                kept = saves::keep_copy_of(root, f.engine)?;
            }
            put_saves(&t.join("saves"), &ours.join("saves"))?;
            brought.push("saves");
        }
    }
    // 3. Its settings and keys in place of ours, ours kept beside (`.avant_reprise`).
    said("settings");
    let (_, settings_name, keys_name) = TABLES.iter().find(|t| t.0 == f.engine).copied().unwrap_or(("", None, None));
    let mut files: Vec<(&'static str, PathBuf, PathBuf)> = Vec::new();
    if let (Some(n), Some(t)) = (settings_name, title.as_ref()) {
        files.push(("settings", t.join(n), ours.join(n)));
    }
    if let (Some(n), Some(from)) = (keys_name, f.keys_file.clone()) {
        let to = if f.engine == "larp" { backend::city_controls_file(&home) } else { ours.join(n) };
        files.push(("controls", from, to));
    }
    if f.engine == "vodka" {
        // Vodka's keys come with its program; a file its launcher named elsewhere goes beside it.
        if let Some(from) = f.keys_file.clone().filter(|k| !k.starts_with(&f.bin)) {
            files.push(("controls", from, home.join("bin").join("bindings.ini")));
        } else if f.keys_file.is_some() {
            brought.push("controls");
        }
    }
    for (word, from, to) in files {
        if !from.is_file() || same_place(&from, &to) {
            continue;
        }
        if let Some(d) = to.parent() {
            let _ = fs::create_dir_all(d);
        }
        if to.is_file() {
            let name = to.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let _ = fs::copy(&to, to.with_file_name(format!("{name}.avant_reprise")));
        }
        if fs::copy(&from, &to).is_ok() {
            brought.push(word);
        }
    }
    // What Vodka's own launcher passed it at a start (its resolution): kept by ours on a PC without Larp.
    if f.engine == "vodka" && backend::vodka_take_passed(root, &f.passed) > 0 && !brought.contains(&"settings") {
        brought.push("settings");
    }
    // 4. The shader cache, by each engine's rule: Mandy's copied when small, else used where it is;
    // VIctory Bogdy's run reads its own launcher's where it is; Larp's and Vodka's copied when small.
    said("cache");
    // By what the folder holds now, not by the size the look counted: that count stops after a
    // quarter of a second and can read nothing on a disk slow to answer.
    if let Some(c) = f.cache_dir.as_ref().filter(|c| f.cache > 0 || holds_file(c)) {
        match f.engine {
            "mandy" => mandy::cache_take(&home, c),
            "bogdy" => {}
            // Whatever its size: remaking it takes the player far longer than copying it. What ours
            // already holds stays; only what it lacks is added.
            _ => {
                let mut added = 0u64;
                for e in fs::read_dir(c).into_iter().flatten().flatten() {
                    if e.path().is_dir() && !e.file_name().eq_ignore_ascii_case("dstorage") {
                        added += add_missing(&e.path(), &home.join("cache").join(e.file_name()));
                    }
                }
                if added > 0 {
                    brought.push("cache");
                }
                // Vodka's shaders came ready from its own launcher: not to be prepared again.
                if f.engine == "vodka" {
                    vodka::prepared_taken(root);
                }
            }
        }
        if f.engine == "mandy" && (home.join("cache.txt").is_file() || home.join("cache").is_dir()) {
            brought.push("cache");
        }
    }
    // What its own launcher's background check reads: done once, not again (`adopted.txt`).
    if f.from == "theirs" && ["bogdy", "mandy"].contains(&f.engine) {
        let note = home.join("adopted.txt");
        let mut all: Vec<String> = fs::read_to_string(&note).unwrap_or_default().split_whitespace().map(str::to_string).collect();
        let mut words: Vec<&str> = brought.iter().copied().filter(|w| *w != "cache").collect();
        if decided {
            words.push("saves");
        }
        for w in words {
            if !all.iter().any(|x| x == w) {
                all.push(w.to_string());
            }
        }
        let _ = fs::write(note, all.join(" "));
    }
    brought.dedup();
    Ok(Imported { engine: f.engine, tag, brought, kept, console: f.console.clone() })
}

/// How many files a folder holds, and their size (links not followed).
fn weight(dir: &Path) -> (u64, u64) {
    let (mut n, mut bytes) = (0, 0);
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        match e.file_type() {
            Ok(t) if t.is_dir() => {
                let (a, b) = weight(&e.path());
                n += a;
                bytes += b;
            }
            Ok(t) if t.is_file() => {
                n += 1;
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
            _ => {}
        }
    }
    (n, bytes)
}

/// One import written to the launcher's journal (`logs\launcher\import.log`, kept on this PC): what was
/// found, what the player answered, what came, and what theirs and ours hold after it (saves, each cache folder).
pub fn note(root: &Path, f: &Find, choice: &str, conflict: bool, res: &Result<Imported, String>) {
    use std::io::Write;
    let home = root.join(f.engine);
    let mut t = format!("{} import {} {} from={} folder={}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), f.engine, if f.version.is_empty() { "?" } else { &f.version }, f.from, f.folder);
    t += &format!("  found: saves={} settings={} keys={} cache={} MB console={}\n", f.saves, f.settings, f.keys, f.cache / 1_048_576, f.console.as_deref().unwrap_or("-"));
    t += &format!("  asked: saves choice='{choice}' both hold saves={conflict}\n");
    match res {
        Ok(d) => t += &format!("  done: tag={} brought={:?} kept={}\n", d.tag, d.brought, d.kept.as_deref().unwrap_or("-")),
        Err(e) => t += &format!("  FAILED: {e}\n"),
    }
    let line = |what: &str, theirs: Option<PathBuf>, ours: PathBuf| {
        let (a, b) = (theirs.as_deref().map(weight), weight(&ours));
        format!("  {what}: theirs={} ours={} files / {} MB\n", a.map_or("-".to_string(), |(n, s)| format!("{n} files / {} MB", s / 1_048_576)), b.0, b.1 / 1_048_576)
    };
    // EngineHook keeps its saves one folder above the title's (`data\saves\<title>`).
    let saves_of = |d: &Path| if f.engine == "enginehook" { d.join("saves") } else { d.join(saves::TITLE).join("saves") };
    t += &line("saves", f.data.as_deref().map(saves_of), saves_of(&home.join("data")));
    if let Some(c) = &f.cache_dir {
        for e in fs::read_dir(c).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.eq_ignore_ascii_case("dstorage") {
                t += &line(&format!("cache\\{name}"), Some(e.path()), home.join("cache").join(&name));
            }
        }
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(backend::store_dir(root).join("import.log")) {
        let _ = file.write_all(t.as_bytes());
    }
}

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(key: isize, sub: *const u16, options: u32, sam: u32, out: *mut isize) -> i32;
    fn RegEnumKeyExW(key: isize, index: u32, name: *mut u16, len: *mut u32, reserved: *mut u32, class: *mut u16, class_len: *mut u32, time: *mut u64) -> i32;
    fn RegQueryValueExW(key: isize, name: *const u16, reserved: *mut u32, kind: *mut u32, data: *mut u8, len: *mut u32) -> i32;
    fn RegCloseKey(key: isize) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// A text value of an open key (`REG_SZ`, `REG_EXPAND_SZ`), unexpanded.
fn reg_text(key: isize, name: &str) -> Option<String> {
    let mut buf = vec![0u8; 2048];
    let (mut kind, mut len) = (0u32, buf.len() as u32);
    // SAFETY: the name is a terminated UTF-16 string; the buffer is as long as the length given.
    let r = unsafe { RegQueryValueExW(key, wide(name).as_ptr(), std::ptr::null_mut(), &mut kind, buf.as_mut_ptr(), &mut len) };
    if r != 0 || !(kind == 1 || kind == 2) {
        return None;
    }
    let units: Vec<u16> = buf[..len as usize].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0).collect();
    Some(String::from_utf16_lossy(&units))
}

/// The uninstall entries of Windows (the user's and the machine's) whose name starts with an engine's:
/// their name and their folder (`InstallLocation`).
fn uninstall_entries() -> Vec<(String, PathBuf)> {
    const HKCU: isize = 0x8000_0001u32 as i32 as isize;
    const HKLM: isize = 0x8000_0002u32 as i32 as isize;
    const READ: u32 = 0x2_0019;
    let path = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall");
    let mut out = Vec::new();
    for (hive, view) in [(HKCU, 0), (HKLM, 0x100), (HKLM, 0x200)] {
        let mut key = 0isize;
        // SAFETY: a key opened for reading, its subkeys listed by index into a buffer of the length given, each closed.
        unsafe {
            if RegOpenKeyExW(hive, path.as_ptr(), 0, READ | view, &mut key) != 0 {
                continue;
            }
            for i in 0..2000u32 {
                let mut name = [0u16; 256];
                let mut len = name.len() as u32;
                if RegEnumKeyExW(key, i, name.as_mut_ptr(), &mut len, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
                    break;
                }
                let mut sub = 0isize;
                let mut sub_name: Vec<u16> = name[..len as usize].to_vec();
                sub_name.push(0);
                if RegOpenKeyExW(key, sub_name.as_ptr(), 0, READ | view, &mut sub) != 0 {
                    continue;
                }
                let shown = reg_text(sub, "DisplayName").unwrap_or_default();
                let low = shown.to_ascii_lowercase();
                if ["vodka", "mandy", "larp", "victory bogdy", "victorybogdy", "bogdy"].iter().any(|w| low.trim().starts_with(w)) {
                    if let Some(at) = reg_text(sub, "InstallLocation").map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()) {
                        out.push((shown, PathBuf::from(at)));
                    }
                }
                RegCloseKey(sub);
            }
            RegCloseKey(key);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-detect-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(p: &Path, bytes: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    /// A fake PC under `d`: its folders as Windows names them, none of the real ones.
    fn pc(d: &Path) -> Places {
        let (appdata, local, profile, drive) = (d.join("Roaming"), d.join("Local"), d.join("User"), d.join("C"));
        for f in [&appdata, &local, &profile, &drive] {
            fs::create_dir_all(f).unwrap();
        }
        Places { appdata: Some(appdata), local: Some(local), profile: Some(profile), drives: vec![drive], program_files: vec![d.join("PF")], uninstall: Vec::new() }
    }

    const SLOT: &str = "saves/0009000000000001/00000000-0000-0000-0000-00007952987a/SARC0015~x/v1/0";

    /// Each engine where its own launcher or installer puts it, with what the player has beside it.
    fn their_installs(d: &Path, p: &Places) {
        let (roam, local) = (p.appdata.clone().unwrap(), p.local.clone().unwrap());
        // Mandy: its launcher's settings name its engine elsewhere than the default, and its data.
        let mandy = d.join("D").join("Games").join("Mandy");
        put(&mandy.join("leonida.exe"), b"m");
        put(&mandy.join("mandy-launcher.exe"), b"l");
        let mhome = roam.join(MANDY_HOME);
        put(&mhome.join("launcher-config.json"), serde_json::json!({"paths": {"leonidaExe": mandy.join("leonida.exe")}}).to_string().as_bytes());
        put(&mhome.join("data").join(saves::TITLE).join(SLOT), b"ms");
        put(&mhome.join("data").join(saves::TITLE).join("settings.ini"), b"[picture]\nupscaler = fsr\n");
        put(&mhome.join("data").join(saves::TITLE).join("controls.ini"), b"profile = custom\n");
        put(&mhome.join("cache").join("shaders").join("a"), &[1u8; 100]);
        put(&mhome.join("cache").join("dstorage").join("b"), &[1u8; 1000]);
        // Vodka: installed where its installer puts it, the engine named as Larp's in its settings.
        let vodka = local.join(VODKA_DIR);
        put(&vodka.join("vodka.exe"), b"v");
        put(&vodka.join("vodka-launcher.exe"), b"l");
        put(&vodka.join("Uninstall.exe"), b"u");
        put(&vodka.join("linux").join("x"), b"x");
        put(&vodka.join("bindings.ini"), b"Sensitivity = 1\n");
        put(&vodka.join("CHANGELOG.md"), b"# Changelog\n\n## 0.8.1 - fix\n");
        let vhome = roam.join(VODKA_HOME);
        put(&vhome.join("launcher-config.json"), serde_json::json!({"paths": {"larpExe": vodka.join("vodka.exe"), "dataDir": vhome.join("data"), "cacheDir": vhome.join("cache"), "bindings": ""}, "launch": {"console": "series-x"}}).to_string().as_bytes());
        put(&vhome.join("data").join(saves::TITLE).join("settings.ini"), b"[x]\na = 1\n");
        put(&vhome.join("cache").join("pipelines").join("p"), &[2u8; 50]);
        // VIctory Bogdy: the version its launcher selected, its data beside.
        let bhome = local.join(BOGDY_HOME);
        let pkg = bhome.join("launcher").join("versions").join("v3.0.0");
        put(&pkg.join("victory-amd.exe"), b"b");
        put(&pkg.join("scripts").join("PLAY_AMD.ps1"), b"# PC EDITION (V3.0.0): x");
        put(&pkg.join("scripts").join("PREPARE_AMD.ps1"), b"p");
        fs::create_dir_all(pkg.join("shader-replace")).unwrap();
        put(&bhome.join("launcher").join("config.json"), br#"{"selected":"v3.0.0"}"#);
        put(&bhome.join("data").join(saves::TITLE).join(SLOT), b"bs");
        // Larp: an archive unpacked on the Desktop, in a folder of its own, with its data.
        let larp = p.profile.clone().unwrap().join("Desktop").join("larp-amd");
        put(&larp.join("bin").join("larp.exe"), b"l");
        put(&larp.join("engine.txt"), b"city-amd v1.4-rc.2");
        put(&larp.join("data").join(saves::TITLE).join("controls.ini"), b"k");
        put(&larp.join("data").join(saves::TITLE).join(SLOT), b"ls");
    }

    #[test]
    fn each_engine_is_found_where_its_own_launcher_puts_it_with_what_comes_with_it() {
        let d = temp("find");
        let p = pc(&d);
        their_installs(&d, &p);
        let root = d.join("game");
        fs::create_dir_all(&root).unwrap();
        let look = look_in(&root, &p, None, BUDGET);
        let e: Vec<&str> = look.finds.iter().map(|f| f.engine).collect();
        assert_eq!(e, ["larp", "vodka", "bogdy", "mandy"], "{:#?}", look.finds);
        let of = |n: &str| look.finds.iter().find(|f| f.engine == n).unwrap();
        let m = of("mandy");
        assert_eq!((m.from, m.version.as_str(), m.saves, m.settings, m.keys, m.cache, m.same, m.ours), ("theirs", "", true, true, true, 100, false, false));
        assert_eq!(m.bin, d.join("D").join("Games").join("Mandy"));
        let v = of("vodka");
        assert_eq!((v.version.as_str(), v.saves, v.settings, v.keys, v.cache), ("v0.8.1", false, true, true, 50));
        let b = of("bogdy");
        assert_eq!((b.version.as_str(), b.saves, b.settings, b.keys, b.from), ("v3.0.0", true, false, false, "theirs"));
        let l = of("larp");
        assert_eq!((l.version.as_str(), l.saves, l.keys, l.from), ("v1.4-rc.2", true, true, "common"));
        assert_eq!(l.short, "~\\Desktop\\larp-amd", "the player's folder named from ~");
        assert!(!look.capped);
        // One engine asked: only its places.
        assert_eq!(look_in(&root, &p, Some("vodka"), BUDGET).finds.iter().map(|f| f.engine).collect::<Vec<_>>(), ["vodka"]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn several_finds_the_same_one_as_ours_and_nothing_found() {
        let d = temp("many");
        let p = pc(&d);
        let root = d.join("game");
        // Nothing on this PC.
        assert!(look_in(&root, &p, None, BUDGET).finds.is_empty());
        // Mandy at its default place on the drive, and another copy in Program Files.
        let a = p.drives[0].join(MANDY_DIR);
        put(&a.join("leonida.exe"), b"same bytes");
        let b = d.join("PF").join("Mandy 2");
        put(&b.join("leonida.exe"), b"other");
        // Ours: the same program as the first (copied, its time kept).
        fs::create_dir_all(root.join("mandy").join("bin")).unwrap();
        fs::copy(a.join("leonida.exe"), root.join("mandy").join("bin").join("leonida.exe")).unwrap();
        let look = look_in(&root, &p, Some("mandy"), BUDGET);
        assert_eq!(look.finds.len(), 2, "{:#?}", look.finds);
        assert_eq!((look.finds[0].bin.clone(), look.finds[0].same, look.finds[0].ours), (a.clone(), true, true));
        assert_eq!((look.finds[1].bin.clone(), look.finds[1].same, look.finds[1].from), (b.clone(), false, "common"));
        // The launcher's own folder is never a find, even named by an uninstall entry.
        let p2 = Places { uninstall: vec![("Mandy".into(), root.join("mandy").join("bin"))], ..p.clone() };
        assert_eq!(look_in(&root, &p2, Some("mandy"), BUDGET).finds.len(), 2);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_broken_config_an_uninstall_entry_and_ours_kept_aside() {
        let d = temp("broken");
        let p = pc(&d);
        let root = d.join("game");
        // Mandy's settings unreadable: its default place still read.
        put(&p.appdata.clone().unwrap().join(MANDY_HOME).join("launcher-config.json"), b"{ not json");
        put(&p.drives[0].join(MANDY_DIR).join("leonida.exe"), b"m");
        // Vodka only named by its uninstall entry, the folder it names.
        let v = d.join("Elsewhere").join("VODKA");
        put(&v.join("vodka.exe"), b"v");
        // Larp: only the engine ours kept aside before an update, the one in place gone.
        put(&root.join("larp").join("bin_avant_maj").join("larp.exe"), b"old");
        let p = Places { uninstall: vec![("VODKA".into(), v.clone()), ("Something else".into(), d.clone())], ..p };
        let look = look_in(&root, &p, None, BUDGET);
        let got: Vec<(&str, &str)> = look.finds.iter().map(|f| (f.engine, f.from)).collect();
        assert_eq!(got, [("larp", "before"), ("vodka", "theirs"), ("mandy", "theirs")], "{:#?}", look.finds);
        // A folder with an exe of another engine's name is not taken for this one.
        put(&d.join("PF").join("fake").join("bin").join("notes.txt"), b"x");
        assert_eq!(look_in(&root, &p, Some("bogdy"), BUDGET).finds.len(), 0);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_huge_tree_is_cut_short_and_said() {
        let d = temp("huge");
        let p = pc(&d);
        for i in 0..(MOST_DIRS + 50) {
            fs::create_dir_all(p.drives[0].join(format!("f{i:04}"))).unwrap();
        }
        let look = look_in(&d.join("game"), &p, None, BUDGET);
        assert!(look.capped && look.finds.is_empty());
        // A budget of no time: cut short at once.
        let small = pc(&temp("huge2"));
        fs::create_dir_all(small.drives[0].join("one")).unwrap();
        assert!(look_in(&d.join("game"), &small, None, Duration::ZERO).capped);
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(std::env::temp_dir().join(format!("cta-detect-huge2-{}", std::process::id())));
    }

    #[test]
    fn short_forms_hide_the_players_folder() {
        let u = Path::new("C:\\Users\\someone");
        assert_eq!(short(Path::new("C:\\Users\\someone\\AppData\\Local\\VODKA"), Some(u)), "~\\AppData\\Local\\VODKA");
        assert_eq!(short(Path::new("C:\\Mandy"), Some(u)), "C:\\Mandy");
        assert_eq!(short(Path::new("D:\\a\\b\\c\\d"), Some(u)), "D:\\…\\c\\d");
        assert_eq!(short(Path::new("C:\\Users\\someone2\\x\\y"), Some(u)), "C:\\…\\x\\y");
    }

    fn files_under(d: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            if e.path().is_dir() {
                out.extend(files_under(&e.path()));
            } else {
                out.push((e.path(), fs::read(e.path()).unwrap()));
            }
        }
        out.sort();
        out
    }

    #[test]
    fn the_one_import_takes_each_engine_with_its_own_table_and_leaves_the_source_as_it_was() {
        let d = temp("import");
        let p = pc(&d);
        their_installs(&d, &p);
        let root = d.join("game");
        fs::create_dir_all(&root).unwrap();
        let before = files_under(&d.join("Roaming")).into_iter().chain(files_under(&d.join("Local"))).chain(files_under(&d.join("D"))).chain(files_under(&d.join("User"))).collect::<Vec<_>>();
        let look = look_in(&root, &p, None, BUDGET);
        let of = |n: &str| look.finds.iter().find(|f| f.engine == n).unwrap().clone();
        let mut steps = Vec::new();
        // Mandy: without its launcher, its saves, settings and keys, its small cache copied, noted once.
        let m = import(&root, &of("mandy"), "", |s| steps.push(s.to_string())).unwrap();
        assert_eq!(steps, ["copy", "saves", "settings", "cache"]);
        assert_eq!(m.brought, ["saves", "settings", "controls", "cache"]);
        let mt = root.join("mandy").join("data").join(saves::TITLE);
        assert!(root.join("mandy").join("bin").join("leonida.exe").is_file() && !root.join("mandy").join("bin").join("mandy-launcher.exe").exists());
        assert!(mt.join(SLOT).is_file() && mt.join("settings.ini").is_file() && mt.join("controls.ini").is_file());
        assert!(root.join("mandy").join("cache").join("shaders").join("a").is_file() && !root.join("mandy").join("cache").join("dstorage").exists());
        assert_eq!(fs::read_to_string(root.join("mandy").join("adopted.txt")).unwrap(), "saves settings controls");
        assert!(mandy::adopt_theirs(&root).is_empty(), "its background check does nothing more");
        // Vodka: its launcher's files left out, its keys with its program, its version noted, its cache
        // added to the one ours already holds (a folder of the same name there, its own file kept).
        put(&root.join("vodka").join("cache").join("pipelines").join("mine"), &[9u8; 5]);
        // Its cache comes even when the look counted nothing of it (a disk slow to answer within the count's time).
        let slow = Find { cache: 0, cache_whole: false, ..of("vodka").clone() };
        let v = import(&root, &slow, "", |_| {}).unwrap();
        let vb = root.join("vodka").join("bin");
        assert!(vb.join("vodka.exe").is_file() && vb.join("bindings.ini").is_file() && !vb.join("vodka-launcher.exe").exists() && !vb.join("Uninstall.exe").exists() && !vb.join("linux").exists());
        assert_eq!((v.tag.as_str(), vodka::installed(&root)), ("v0.8.1", "v0.8.1".to_string()));
        assert!(v.brought.contains(&"settings") && v.brought.contains(&"controls") && root.join("vodka").join("cache").join("pipelines").join("p").is_file());
        assert!(v.brought.contains(&"cache") && root.join("vodka").join("cache").join("pipelines").join("mine").is_file());
        // The console its own launcher started it as comes with it (its shaders were made for it); Mandy's said none.
        assert_eq!((v.console.as_deref(), m.console.as_deref()), (Some("series-x"), None));
        // The journal says what was found, what came, and what each side holds after it.
        note(&root, &of("vodka"), "", false, &Ok(v));
        let said = fs::read_to_string(backend::store_dir(&root).join("import.log")).unwrap();
        assert!(said.contains(" import vodka v0.8.1 from=theirs") && said.contains("console=series-x") && said.contains("cache\\pipelines: theirs=1 files") && said.contains("saves: "), "{said}");
        // VIctory Bogdy: its package whole, its saves; its cache stays its own launcher's (read where it is).
        let b = import(&root, &of("bogdy"), "", |_| {}).unwrap();
        assert_eq!((b.tag.as_str(), bogdy::installed(&root)), ("v3.0.0", "v3.0.0".to_string()));
        assert!(root.join("bogdy").join("data").join(saves::TITLE).join(SLOT).is_file() && !root.join("bogdy").join("cache").exists());
        // Larp: its program files and its note, its saves and keys.
        let l = import(&root, &of("larp"), "", |_| {}).unwrap();
        assert_eq!((l.engine, backend::engine_installed(&root).1), ("larp", "v1.4-rc.2".to_string()));
        assert!(root.join("larp").join("data").join(saves::TITLE).join(SLOT).is_file() && l.brought.contains(&"controls"));
        // Nothing of the places it came from was changed.
        let after = files_under(&d.join("Roaming")).into_iter().chain(files_under(&d.join("Local"))).chain(files_under(&d.join("D"))).chain(files_under(&d.join("User"))).collect::<Vec<_>>();
        assert_eq!(before, after);
        // Each now the same as ours.
        assert!(look_in(&root, &p, None, BUDGET).finds.iter().all(|f| f.same && f.ours));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn saves_are_never_overwritten_without_the_players_choice() {
        let d = temp("saves");
        let p = pc(&d);
        their_installs(&d, &p);
        let root = d.join("game");
        let ours = root.join("mandy").join("data").join(saves::TITLE);
        put(&ours.join(SLOT), b"mine");
        put(&ours.join("settings.ini"), b"my settings");
        let f = look_in(&root, &p, Some("mandy"), BUDGET).finds.remove(0);
        assert!(needs_choice(&root, &f));
        // No choice: refused before anything is done.
        assert!(import(&root, &f, "", |_| {}).is_err());
        assert!(!root.join("mandy").join("bin").exists() && fs::read(ours.join(SLOT)).unwrap() == b"mine");
        // Ours kept: theirs not taken, the settings still come (ours beside).
        let k = import(&root, &f, "keep", |_| {}).unwrap();
        assert!(!k.brought.contains(&"saves") && k.kept.is_none() && fs::read(ours.join(SLOT)).unwrap() == b"mine");
        assert_eq!(fs::read(ours.join("settings.ini.avant_reprise")).unwrap(), b"my settings");
        // Theirs taken: ours first kept as a copy of the Saves page.
        let t = import(&root, &f, "take", |_| {}).unwrap();
        assert!(t.brought.contains(&"saves") && t.kept.is_some() && fs::read(ours.join(SLOT)).unwrap() == b"ms");
        assert!(saves::backups(&root).iter().any(|b| Some(&b.id) == t.kept.as_ref()));
        let _ = fs::remove_dir_all(&d);
    }

    /// The first start's « Récupérer ses sauvegardes » turned off: the engine comes, its saves stay where they are,
    /// with or without saves of ours, and nothing of ours is copied aside.
    #[test]
    fn saves_left_where_they_are_when_the_player_says_so() {
        let d = temp("leave");
        let p = pc(&d);
        their_installs(&d, &p);
        let root = d.join("game");
        let ours = root.join("mandy").join("data").join(saves::TITLE);
        // No saves of ours: no question, and theirs still stay.
        let f = look_in(&root, &p, Some("mandy"), BUDGET).finds.remove(0);
        assert!(!needs_choice(&root, &f));
        let l = import(&root, &f, "leave", |_| {}).unwrap();
        assert!(!l.brought.contains(&"saves") && l.kept.is_none() && !ours.join(SLOT).exists());
        assert!(root.join("mandy").join("bin").exists());
        // Saves of ours: « leave » answers the question, ours untouched.
        put(&ours.join(SLOT), b"mine");
        let f = look_in(&root, &p, Some("mandy"), BUDGET).finds.remove(0);
        assert!(needs_choice(&root, &f));
        let l = import(&root, &f, "leave", |_| {}).unwrap();
        assert!(!l.brought.contains(&"saves") && l.kept.is_none() && fs::read(ours.join(SLOT)).unwrap() == b"mine");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn enginehook_is_found_where_it_was_unpacked_and_taken_with_what_it_wrote() {
        let d = temp("enginehook");
        let (p, root) = (pc(&d), d.join("game"));
        let theirs = d.join("User").join("Desktop").join("enginehook-3.3-amd");
        put(&theirs.join("enginehook.exe"), b"x build=release options=none version=3.3.0 commit=0cbed3c879ae\n");
        put(&theirs.join("amd_ags_x64.dll"), b"a");
        let slot = Path::new("saves").join(saves::TITLE).join("saves").join("u").join("slot");
        put(&theirs.join("data").join(&slot), b"theirs");
        put(&theirs.join("data").join(enginehook::SETTINGS), b"fps_cap = 60\n");
        put(&theirs.join("data").join(enginehook::KEYS), b"Format = 4\n");
        put(&d.join("far").join("images").join("a"), b"1234567");
        fs::write(theirs.join("enginehook.toml"), format!("[paths]\ngame_dir = 'F:\\x'\ncache_dir = '{}'\n", d.join("far").display())).unwrap();
        let look = look_in(&root, &p, None, BUDGET);
        assert_eq!(look.finds.iter().map(|f| f.engine).collect::<Vec<_>>(), ["enginehook"], "{:#?}", look.finds);
        let f = look.finds[0].clone();
        assert_eq!((f.version.as_str(), f.from, f.saves, f.settings, f.keys, f.cache, f.ours, f.short.as_str()), ("3.3.0", "common", true, true, true, 7, false, "~\\Desktop\\enginehook-3.3-amd"));
        assert!(!needs_choice(&root, &f));
        let done = import(&root, &f, "", |_| {}).unwrap();
        assert_eq!((done.engine, done.tag.as_str(), done.brought.clone(), done.kept.clone()), ("enginehook", "3.3.0", vec!["saves", "settings", "controls", "cache"], None));
        let home = root.join("enginehook");
        assert!(home.join("bin").join("enginehook.exe").is_file() && !home.join("bin").join("data").exists() && !home.join("cache").exists());
        assert_eq!(fs::read(home.join("data").join(&slot)).unwrap(), b"theirs");
        assert_eq!((enginehook::installed(&root).as_str(), enginehook::variant(&root).as_str(), enginehook::cache_outside(&root)), ("3.3.0", "amd", Some((d.join("far"), 7))));
        // Looked at again: the same program as ours, and its saves now ask before they replace ours.
        let f = look_in(&root, &p, Some("enginehook"), BUDGET).finds.remove(0);
        assert!(f.same && f.ours && needs_choice(&root, &f));
        assert!(import(&root, &f, "", |_| {}).is_err(), "never unasked over saves of ours");
        fs::write(home.join("data").join(&slot), b"mine").unwrap();
        let kept = import(&root, &f, "take", |_| {}).unwrap().kept.expect("ours put aside");
        assert_eq!((fs::read(home.join("data").join(&slot)).unwrap(), fs::read(home.join("data").join(&kept).join(saves::TITLE).join("saves").join("u").join("slot")).unwrap()), (b"theirs".to_vec(), b"mine".to_vec()));
        // The folder or the program named in the file dialog is the same find.
        assert_eq!(attach::find(&theirs.join("enginehook.exe")).map(|x| x.engine), Some("enginehook"));
        assert!(look_in(&root, &p, Some("mandy"), BUDGET).finds.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    /// What detection finds on this PC (engine and version only). Reads only.
    #[test]
    #[ignore]
    fn what_this_pc_has() {
        let root = PathBuf::from(std::env::var_os("CTA_ROOT").unwrap_or_else(|| "C:\\nowhere".into()));
        let t = Instant::now();
        let look = look(&root, None);
        for f in &look.finds {
            println!("{} {} from={} saves={} settings={} keys={} cache={}{} same={}", f.engine, if f.version.is_empty() { "?" } else { &f.version }, f.from, f.saves, f.settings, f.keys, f.cache, if f.cache_whole { "" } else { "+" }, f.same);
        }
        println!("capped={} in {} ms", look.capped, t.elapsed().as_millis());
    }
}
