//! EngineHook (git.gtahub.st/SavageCore/EngineHook), a fifth engine beside Larp, Vodka, VIctory
//! Bogdy and Mandy: `enginehook.exe`, published by other people under the GPL-3.0, taken as they
//! publish it. Its notices say where it comes from: VIctory, then Larp, then Leila.
//!
//! It lives in `<root>\enginehook`, laid out as the others: `bin` (the package as published: the
//! program, the libraries beside it, its licences, and the loose `.dll` and `.asi` mods a player
//! put there), `data` (all it writes: `enginehook-settings.ini`, `enginehook-keys.ini`, `saves`,
//! `save-copies`, `mods`, its own `logs`), `cache` (unless the cache of the folder it was taken
//! from is used where it is, see [`cache_dir`]), `logs` (what a run of ours says) and `engine.txt`
//! (the version and the variant installed).
//!
//! It reads where its folders are from `enginehook.toml` beside the program (`[paths]`: `game_dir`,
//! `data_dir`, `cache_dir`; its own `enginehook.example.toml`). The launcher writes that section
//! before each start and leaves the file's other sections as they are.
//!
//! It is started as its own help says (read in the program, 3.3.0): `enginehook.exe play <game exe>`,
//! `--no-mods` for one start with every mod off. Its cache is large (the game's files converted,
//! some 160 GB on the owner's PC), so an import never copies it.
//!
//! Three of its options report paid content as owned (`unlock_dlc_packs`, `unlock_gta_plus`,
//! `unlock_rsg_reward`). The launcher neither shows nor writes them.

use crate::backend::{self, Settings};
use serde_json::{json, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Its program, and the file beside it that names its folders.
pub const EXE: &str = "enginehook.exe";
const TOML: &str = "enginehook.toml";
/// Its settings and its keys, in its data folder.
pub const SETTINGS: &str = "enginehook-settings.ini";
pub const KEYS: &str = "enginehook-keys.ini";
/// What may lie beside the program and is not the engine's: what it writes (`data`, `cache`,
/// `logs`) and the game itself, which it looks for in `game` beside it when nothing names another.
const LEFT_OUT: [&str; 5] = ["data", "cache", "game", "logs", "EngineHook-play"];
/// The variants its releases come in (`enginehook-<version>-<variant>.zip`).
const VARIANTS: [&str; 4] = ["amd", "standard", "nvidia", "intel"];

/// The engine's folder in the game's, when the engine is there.
pub fn dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("enginehook");
    d.join("bin").join(EXE).is_file().then_some(d)
}

/// What `engine.txt` says: the version and the variant. Empty words for none.
fn noted(root: &Path) -> (String, String) {
    let text = fs::read_to_string(root.join("enginehook").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    match (words.next(), words.next(), words.next()) {
        (Some("enginehook"), Some(v), variant) if version_ok(v) && dir(root).is_some() => (v.to_string(), variant.filter(|x| VARIANTS.contains(x)).unwrap_or("").to_string()),
        _ => Default::default(),
    }
}

/// The version installed, as an import of ours noted it. Empty for none.
pub fn installed(root: &Path) -> String {
    noted(root).0
}

/// The variant installed (`amd`, `standard`, `nvidia`, `intel`). Empty when it could not be told.
pub fn variant(root: &Path) -> String {
    noted(root).1
}

/// A version as the program writes its own: numbers and dots (`3.3.0`).
fn version_ok(v: &str) -> bool {
    v.len() <= 20 && v.split('.').count() <= 4 && v.split('.').all(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The version a program names in the first line of every log it writes (`... version=3.3.0
/// commit=...`), read from its bytes.
fn version_in(exe: &[u8]) -> Option<String> {
    const KEY: &[u8] = b" version=";
    const AFTER: &[u8] = b" commit=";
    let mut from = 0;
    while let Some(at) = exe[from..].windows(KEY.len()).position(|w| w == KEY).map(|p| p + from + KEY.len()) {
        let end = exe[at..].iter().take(21).position(|b| !(b.is_ascii_digit() || *b == b'.')).map(|n| at + n)?;
        let v = std::str::from_utf8(&exe[at..end]).ok().filter(|v| version_ok(v));
        if let Some(v) = v.filter(|_| exe[end..].starts_with(AFTER)) {
            return Some(v.to_string());
        }
        from = at;
    }
    None
}

/// [`version_in`] of a program, read once for each state of the file (it is some 20 MB, and the
/// page asks for the engines often).
fn program_version(exe: &Path) -> Option<String> {
    use std::sync::Mutex;
    static SEEN: Mutex<Option<(PathBuf, u64, Option<std::time::SystemTime>, Option<String>)>> = Mutex::new(None);
    let md = fs::metadata(exe).ok()?;
    let (size, at) = (md.len(), md.modified().ok());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, s, m, v)) = seen.as_ref() {
        if p == exe && *s == size && *m == at {
            return v.clone();
        }
    }
    let v = fs::read(exe).ok().and_then(|b| version_in(&b));
    *seen = Some((exe.to_path_buf(), size, at, v.clone()));
    v
}

/// What the name of a folder says when it is the one a release unpacks to
/// (`enginehook-3.3-amd`): the version and the variant.
fn named(folder: &Path) -> (Option<String>, Option<&'static str>) {
    let name = folder.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let Some(rest) = name.strip_prefix("enginehook-") else { return (None, None) };
    let mut parts = rest.split('-');
    let version = parts.next().filter(|v| version_ok(v)).map(str::to_string);
    let variant = parts.next().and_then(|v| VARIANTS.iter().find(|x| **x == v).copied());
    (version, variant)
}

/// The version of the engine in `bin`: what its program names, else what its folder's name says. Empty when neither does.
pub(crate) fn version_of(bin: &Path) -> String {
    program_version(&bin.join(EXE)).or_else(|| named(bin).0).unwrap_or_default()
}

/// The variant of the engine in `bin`: what its folder's name says, else AMD's when AMD's own
/// library is beside the program (only that variant carries it). Empty when neither tells.
pub(crate) fn variant_of(bin: &Path) -> &'static str {
    named(bin).1.unwrap_or(if bin.join("amd_ags_x64.dll").is_file() { "amd" } else { "" })
}

/// The folders an engine folder uses, as its `enginehook.toml` names them or by its defaults:
/// `data` beside the program, `cache` in the data folder.
#[derive(Debug, PartialEq, Clone)]
pub struct Paths {
    pub data: PathBuf,
    pub cache: PathBuf,
}

/// One value of the `[paths]` section of its file: a literal text in single quotes, or one in
/// double quotes with its escapes. A path that is not whole starts at `base`, the file's folder.
fn path_value(raw: &str, base: &Path) -> Option<PathBuf> {
    let raw = raw.trim();
    let text = if let Some(rest) = raw.strip_prefix('\'') {
        rest[..rest.find('\'')?].to_string()
    } else if let Some(rest) = raw.strip_prefix('"') {
        let (mut out, mut chars) = (String::new(), rest.chars());
        loop {
            match chars.next()? {
                '"' => break,
                '\\' => out.push(match chars.next()? {
                    'n' | 'r' | 't' => return None,
                    c => c,
                }),
                c => out.push(c),
            }
        }
        out
    } else {
        return None;
    };
    let p = PathBuf::from(text.trim());
    (!p.as_os_str().is_empty()).then(|| if p.is_absolute() { p } else { base.join(p) })
}

/// The values of the `[paths]` section of a file's text, by their keys.
fn paths_in(text: &str, base: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[paths]";
        } else if inside && !line.starts_with('#') {
            if let Some((k, v)) = line.split_once('=') {
                out.extend(path_value(v, base).map(|p| (k.trim().to_string(), p)));
            }
        }
    }
    out
}

/// [`Paths`] of the engine folder `bin`.
pub(crate) fn paths_of(bin: &Path) -> Paths {
    let named = paths_in(&fs::read_to_string(bin.join(TOML)).unwrap_or_default(), bin);
    let of = |k: &str| named.iter().find(|(key, _)| key == k).map(|(_, p)| p.clone());
    let data = of("data_dir").unwrap_or_else(|| bin.join("data"));
    let cache = of("cache_dir").unwrap_or_else(|| data.join("cache"));
    Paths { data, cache }
}

/// A path as a value of its file: literal when it can be, else escaped.
fn quoted(p: &Path) -> String {
    let s = p.display().to_string();
    if s.contains('\'') {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        format!("'{s}'")
    }
}

/// Its file's text with our folders in `[paths]`: that section written anew, first, every other
/// section left as the player has it, with the comments above it.
fn toml_text(old: &str, game: &Path, data: &Path, cache: &Path) -> String {
    let mut rest: Vec<&str> = Vec::new();
    // The comments that end `[paths]` are the next section's heading: they stay above it.
    let mut heading: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in old.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == "[paths]";
            rest.extend(heading.drain(..).skip_while(|l| l.trim().is_empty()));
        }
        if !inside {
            rest.push(line);
        } else if t.is_empty() || t.starts_with('#') {
            heading.push(line);
        } else {
            heading.clear();
        }
    }
    while rest.first().is_some_and(|l| l.trim().is_empty()) {
        rest.remove(0);
    }
    let mut text = format!("[paths]\ngame_dir = {}\ndata_dir = {}\ncache_dir = {}\n", quoted(game), quoted(data), quoted(cache));
    if !rest.is_empty() {
        text.push('\n');
        text.push_str(&rest.join("\n"));
        text.push('\n');
    }
    text
}

/// What an engine folder must hold to be started.
fn whole(fresh: &Path) -> Result<(), String> {
    if !fresh.join(EXE).is_file() {
        return Err("Ce dossier ne contient pas EngineHook (enginehook.exe).".into());
    }
    Ok(())
}

/// Copies an engine folder without what it writes beside its program ([`LEFT_OUT`]).
fn copy_engine(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if LEFT_OUT.iter().any(|n| name.eq_ignore_ascii_case(n)) {
            continue;
        }
        let (src, dst) = (e.path(), to.join(&name));
        if src.is_dir() {
            backend::copy_dir(&src, &dst)?;
        } else {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// Lays the engine folder `fresh` as `<home>\bin`, the one before kept whole in `bin_avant_maj`.
fn lay(home: &Path, fresh: &Path, version: &str, variant: &str) -> Result<(), String> {
    whole(fresh)?;
    fs::create_dir_all(home).map_err(|e| format!("EngineHook non installé : {e}"))?;
    let (bin, before) = (home.join("bin"), home.join("bin_avant_maj"));
    let _ = fs::remove_dir_all(&before);
    if bin.exists() {
        fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
    }
    if let Err(e) = copy_engine(fresh, &bin) {
        let _ = fs::remove_dir_all(&bin);
        let _ = fs::rename(&before, &bin);
        return Err(format!("EngineHook non installé : {e}"));
    }
    // The programs the player had beside it (`bin\mods`) go on with the new engine when it brings none.
    if before.join("mods").is_dir() && !bin.join("mods").exists() {
        backend::copy_dir(&before.join("mods"), &bin.join("mods")).map_err(|e| format!("Les mods du moteur d'avant n'ont pas pu être repris : {e}"))?;
    }
    fs::write(home.join("engine.txt"), format!("enginehook {} {variant}", if version.is_empty() { "?" } else { version }).trim_end()).map_err(|e| e.to_string())
}

/// Takes the engine in `from` (a folder the player named or the launcher found) as the launcher's:
/// a copy, `from` left as it is, the engine that was there kept beside. Refused when `from` is the
/// launcher's own folder for it. The version.
pub fn take(root: &Path, from: &Path) -> Result<String, String> {
    let home = root.join("enginehook");
    if matches!((from.canonicalize(), home.join("bin").canonicalize()), (Ok(a), Ok(b)) if a == b) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    let version = version_of(from);
    lay(&home, from, &version, variant_of(from))?;
    Ok(version)
}

fn holds_file(d: &Path) -> bool {
    fs::read_dir(d).is_ok_and(|r| r.flatten().any(|e| if e.path().is_dir() { holds_file(&e.path()) } else { true }))
}

/// Whether the launcher's EngineHook holds saves.
pub fn saves_held(root: &Path) -> bool {
    holds_file(&root.join("enginehook").join("data").join("saves"))
}

/// The files of `from` that `to` lacks, copied under it; none of `to`'s replaced.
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

/// What an import brings beside the program, from the folders the engine it came from used
/// (`theirs`), nothing of them changed:
/// - its saves, when ours holds none; when ours holds some, as the player chose (`take`: ours
///   first put aside whole as `saves.avant_reprise_<date>`, named back; `keep`: ours stay). With
///   `leave` they are not brought at all;
/// - its settings and its keys in place of ours, ours kept beside (`.avant_reprise`);
/// - its mods, those ours lacks;
/// - its cache, never copied: noted to be used where it is (`cache.txt`: its path, then its size).
///
/// What came (`saves`, `settings`, `controls`, `cache`), and the folder ours were put aside in.
pub fn bring(root: &Path, theirs: &Paths, choice: &str) -> Result<(Vec<&'static str>, Option<String>), String> {
    let home = root.join("enginehook");
    let ours = home.join("data");
    fs::create_dir_all(&ours).map_err(|e| format!("{}: {e}", ours.display()))?;
    let (mut brought, mut kept) = (Vec::new(), None);
    let (from, to) = (theirs.data.join("saves"), ours.join("saves"));
    if choice != "leave" && holds_file(&from) {
        let conflict = holds_file(&to);
        if !conflict || choice == "take" {
            if conflict {
                let aside = format!("saves.avant_reprise_{}", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
                fs::rename(&to, ours.join(&aside)).map_err(|e| format!("Sauvegardes non reprises : {e}"))?;
                kept = Some(aside);
            } else {
                // Only empty folders are there: the engine made them at a first start.
                let _ = fs::remove_dir_all(&to);
            }
            backend::copy_dir(&from, &to).map_err(|e| format!("Sauvegardes non reprises : {e}"))?;
            brought.push("saves");
        }
    }
    for (word, name) in [("settings", SETTINGS), ("controls", KEYS)] {
        let (from, to) = (theirs.data.join(name), ours.join(name));
        if !from.is_file() {
            continue;
        }
        if to.is_file() {
            let _ = fs::copy(&to, ours.join(format!("{name}.avant_reprise")));
        }
        if fs::copy(&from, &to).is_ok() {
            brought.push(word);
        }
    }
    if theirs.data.join("mods").is_dir() {
        add_missing(&theirs.data.join("mods"), &ours.join("mods"));
    }
    if theirs.cache.is_dir() && holds_file(&theirs.cache) {
        let size = crate::storage::measure(&theirs.cache).0;
        if fs::write(home.join("cache.txt"), format!("{}\n{size}\n", theirs.cache.display())).is_ok() {
            brought.push("cache");
        }
    }
    Ok((brought, kept))
}

fn cache_noted(home: &Path) -> Option<(PathBuf, u64)> {
    let text = fs::read_to_string(home.join("cache.txt")).ok()?;
    let mut lines = text.lines();
    let path = PathBuf::from(lines.next()?.trim());
    let size = lines.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    (path.is_absolute() && path.is_dir()).then_some((path, size))
}

/// The cache a run uses: the one of the folder the engine was taken from, when an import noted it
/// and it is still there; ours otherwise.
fn cache_dir(home: &Path) -> PathBuf {
    cache_noted(home).map(|(p, _)| p).unwrap_or_else(|| home.join("cache"))
}

/// The cache a run reads when it is outside the launcher's folder for the engine: where it is and
/// what it took when it was noted. None when the engine is not here or reads ours.
pub fn cache_outside(root: &Path) -> Option<(PathBuf, u64)> {
    cache_noted(&dir(root)?)
}

fn game(root: &Path) -> Result<PathBuf, String> {
    let (game, ok) = backend::game_exe(root);
    game.filter(|_| ok).map(PathBuf::from).ok_or_else(|| "Exe du jeu introuvable".to_string())
}

/// A run's arguments: `play`, the game, and its switch for a start without any mod.
fn run_args(game: &Path, mods_off: bool, route: bool) -> Vec<std::ffi::OsString> {
    let mut a: Vec<std::ffi::OsString> = vec![if route { "benchmark" } else { "play" }.into()];
    if mods_off {
        a.push("--no-mods".into());
    }
    a.push(game.into());
    a
}

/// The engine's command: its folders written in its file first, nothing inherited of another
/// engine's environment nor of its own test variables.
fn command(root: &Path) -> Result<(Command, PathBuf), String> {
    let home = dir(root).ok_or("Moteur EngineHook introuvable (enginehook\\bin\\enginehook.exe)")?;
    let (bin, game) = (home.join("bin"), game(root)?);
    let folder = game.parent().ok_or("Exe du jeu introuvable")?;
    // It refuses to keep its files in the game's folder, where it writes nothing.
    if bin.starts_with(folder) {
        return Err("EngineHook ne peut pas être dans le dossier du jeu : déplace le dossier du jeu ou celui du launcher.".into());
    }
    let (data, cache) = (home.join("data"), cache_dir(&home));
    for d in [&data, &home.join("logs"), &cache] {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let file = bin.join(TOML);
    let text = toml_text(&fs::read_to_string(&file).unwrap_or_default(), folder, &data, &cache);
    if fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) {
        let new = bin.join(format!("{TOML}.cta"));
        fs::write(&new, &text).and_then(|_| fs::rename(&new, &file)).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    let mut cmd = Command::new(bin.join(EXE));
    cmd.current_dir(&bin);
    for (k, _) in std::env::vars() {
        if ["ENGINEHOOK_", "LEONIDA_", "LARP_", "VICTORY_", "BOGDY_", "MANDY_"].iter().any(|p| k.starts_with(p)) {
            cmd.env_remove(k);
        }
    }
    cmd.env("NO_COLOR", "1");
    Ok((cmd, game))
}

/// Starts the game with EngineHook, what it says in `<enginehook>\logs\play.log` (its own log of
/// the run is in its data folder, see [`run_log`]). The process is the game's own. The log's path
/// is returned.
pub fn launch(root: &Path, s: &Settings, route: bool) -> Result<(Child, PathBuf), String> {
    let (mut cmd, game) = command(root)?;
    // Its own benchmark (`benchmark`, the same options as `play`): its fixed camera route, which saves nothing.
    cmd.args(run_args(&game, crate::modsx::run_off(s), route));
    // The achievements, when asked for: our file among the programs beside it (`bin\mods`, where it
    // loads the loose `.dll` and `.asi` itself; never from its data folder's mods) keeps them in the
    // file the engines share. The same file takes the game's own photos (its photo and studio modes):
    // this engine answers the game that no capture can be made (seen 2027-01-02, « Capture impossible »).
    // So the file goes in whenever the mods are loaded, and is told to leave the achievements alone when
    // they are not kept (a menu mod loaded, or not asked for). A file of ours an earlier build put in the
    // data folder's mods is removed.
    let _ = crate::succes::ready_in(&mods_dir(root), false, root);
    if let Some(file) = crate::succes::ready_in(&programs_dir(root), !route && our_file_goes(root, s), root)? {
        cmd.env(crate::succes::WHERE, file);
        if !achievements_kept(root, s) {
            cmd.env(crate::succes::ACHIEVEMENTS, "0");
        }
        if photos_by_our_file(root, s) {
            cmd.env(crate::succes::PHOTO_DIR, crate::capture::dir(root));
        } else {
            cmd.env(crate::succes::PHOTO_GAME, "0");
        }
    }
    let logs = root.join("enginehook").join("logs");
    let log = logs.join("play.log");
    backend::keep_logs(&logs);
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(out).stderr(err);
    cmd.creation_flags(backend::CREATE_NO_WINDOW);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

/// What its benchmark wrote since `since`: the newest file of a `benchmark\results` folder under the engine's own
/// (its data folder or beside the program; the caches and the saves are not walked), and its text.
pub fn route_result(root: &Path, since: std::time::SystemTime) -> Option<(PathBuf, String)> {
    let (_, file) = route_files(root).into_iter().find(|(m, _)| *m >= since)?;
    let raw = fs::read(&file).ok()?;
    let text = String::from_utf8_lossy(&raw[..raw.len().min(8192)]).trim().to_string();
    Some((file, text))
}

/// One run of its benchmark, as its result file says it: when, the figures of its `Average` line (fps, and the
/// worst frame in ms), the sizes the picture was drawn and shown at, and the whole text.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct RouteRun {
    pub file: String,
    pub at: u64,
    pub mean: Option<f64>,
    pub low1: Option<f64>,
    pub low01: Option<f64>,
    pub worst_ms: Option<f64>,
    pub drawn: String,
    pub shown: String,
    pub text: String,
}

/// The number written just after `label` in `text`.
fn figure(text: &str, label: &str) -> Option<f64> {
    let rest = text[text.find(label)? + label.len()..].trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// A size (`960x540`) written just after `label`.
fn size_after(text: &str, label: &str) -> String {
    let Some(at) = text.find(label) else { return String::new() };
    let rest = text[at + label.len()..].trim_start();
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != 'x').unwrap_or(rest.len());
    Some(&rest[..end]).filter(|s| s.split('x').count() == 2 && s.split('x').all(|n| !n.is_empty())).unwrap_or("").to_string()
}

/// A result file's text read into a run.
pub fn route_read(file: &str, at: u64, text: &str) -> RouteRun {
    RouteRun { file: file.into(), at, mean: figure(text, "Average"), low1: figure(text, "1 % low").filter(|_| text.contains("   1 % low")), low01: figure(text, "0.1 % low"),
        worst_ms: figure(text, "Worst frame"), drawn: size_after(text, "rendered at"), shown: size_after(text, "shown at"), text: text.into() }
}

/// Its benchmark's runs, the newest first, twenty at most.
pub fn route_runs(root: &Path) -> Vec<RouteRun> {
    route_files(root).into_iter().take(20).filter_map(|(m, file)| {
        let raw = fs::read(&file).ok()?;
        let text = String::from_utf8_lossy(&raw[..raw.len().min(8192)]).trim().to_string();
        let at = m.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Some(route_read(&file.file_name()?.to_string_lossy(), at, &text))
    }).collect()
}

/// The files of the `benchmark\results` folders under the engine's own, the newest first.
fn route_files(root: &Path) -> Vec<(std::time::SystemTime, PathBuf)> {
    fn walk(d: &Path, depth: u32, all: &mut Vec<(std::time::SystemTime, PathBuf)>) {
        let here = d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("results")) && d.parent().and_then(Path::file_name).is_some_and(|n| n.eq_ignore_ascii_case("benchmark"));
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let (p, Ok(t)) = (e.path(), e.file_type()) else { continue };
            if t.is_dir() {
                let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                if depth > 0 && !["cache", "saves", "save-copies", "mods", "d3d12"].contains(&name.as_str()) {
                    walk(&p, depth - 1, all);
                }
            } else if here && t.is_file() {
                if let Some(m) = e.metadata().ok().and_then(|m| m.modified().ok()) {
                    all.push((m, p));
                }
            }
        }
    }
    let mut all = Vec::new();
    walk(&root.join("enginehook"), 5, &mut all);
    all.sort_by(|a, b| b.0.cmp(&a.0));
    all
}

#[test]
fn a_benchmark_result_is_read_as_the_engine_wrote_it() {
    // The head of a real result (2027-01-02, EngineHook 3.3.0).
    let text = "EngineHook benchmark, route 1, EngineHook 3.3.0 (amd-ags, 0cbed3c879ae)\nAverage 71.7 fps   1 % low 54.5 fps   0.1 % low 51.9 fps   Worst frame 19.4 ms\nUPSCALED with FSR 4, FSR4 INT8: rendered at 960x540, shown at 1920x1080 (50 %)\nNo frame cap, no V-sync\n";
    let r = route_read("a.txt", 5, text);
    assert_eq!((r.mean, r.low1, r.low01, r.worst_ms, r.drawn.as_str(), r.shown.as_str()), (Some(71.7), Some(54.5), Some(51.9), Some(19.4), "960x540", "1920x1080"));
    // Another wording: nothing invented, the text kept.
    let other = route_read("b.txt", 6, "Something else entirely");
    assert_eq!((other.mean, other.low1, other.drawn.as_str(), other.text.as_str()), (None, None, "", "Something else entirely"));
    // The runs listed, the newest first, from the results folder only.
    let root = std::env::temp_dir().join(format!("cta-hook-runs-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("enginehook").join("data").join("benchmark").join("results");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("one.txt"), text).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(30));
    fs::write(dir.join("two.txt"), text.replace("71.7", "80.0")).unwrap();
    fs::create_dir_all(root.join("enginehook").join("data").join("benchmark").join("run")).unwrap();
    fs::write(root.join("enginehook").join("data").join("benchmark").join("run").join("x.txt"), text).unwrap();
    let runs = route_runs(&root);
    assert_eq!(runs.iter().map(|r| (r.file.as_str(), r.mean)).collect::<Vec<_>>(), [("two.txt", Some(80.0)), ("one.txt", Some(71.7))]);
    let _ = fs::remove_dir_all(&root);
}

/// Where it reads its own kind of mods: `mods` in its data folder (a folder or a zip per mod, data
/// only: its own words are "EngineHook does not load code from mods"), and where it keeps `.enginehook`.
pub fn mods_dir(root: &Path) -> PathBuf {
    root.join("enginehook").join("data").join("mods")
}

/// Where it loads programs from: the `.dll` and `.asi` loose in `mods` beside the program.
pub fn programs_dir(root: &Path) -> PathBuf {
    root.join("enginehook").join("bin").join("mods")
}

/// Whether a run keeps achievements: asked for, not a run without mods (`--no-mods` leaves our
/// file out too), not while it holds the mods off, and what it loads allowed by the owner's rule (`modsx`).
pub fn achievements_kept(root: &Path, s: &Settings) -> bool {
    s.display.get("larp_achievements").map(String::as_str) == Some("1")
        && !crate::modsx::run_off(s)
        && !mods_held(root)
        && crate::modsx::achievements_with("enginehook", &crate::modsx::loaded(root, "enginehook", false, false)).0
}

/// Whether our file is among the programs it loads for a run: whenever it loads mods at all (not a run
/// without mods, not while it holds them off), and there is something for the file to do.
pub fn our_file_goes(root: &Path, s: &Settings) -> bool {
    !crate::modsx::run_off(s) && !mods_held(root) && (achievements_kept(root, s) || s.display.get("shot_game").map(String::as_str) != Some("0"))
}

/// Whether that file takes the game's own photos in a run: it is loaded, and the player did not turn them off.
pub fn photos_by_our_file(root: &Path, s: &Settings) -> bool {
    our_file_goes(root, s) && s.display.get("shot_game").map(String::as_str) != Some("0")
}

fn held_file(root: &Path) -> PathBuf {
    mods_dir(root).join(".enginehook").join("held-off")
}

/// Whether it holds every mod off: after a run that ended badly it writes `held-off` in
/// `mods\.enginehook`, and loads none until that file is gone (its `docs/modding.md`).
pub fn mods_held(root: &Path) -> bool {
    held_file(root).is_file()
}

/// Lets it load the mods again: its `held-off` file removed, as its author says to.
pub fn mods_release(root: &Path) -> Result<(), String> {
    let f = held_file(root);
    if f.is_file() {
        fs::remove_file(&f).map_err(|e| format!("{}: {e}", f.display()))?;
    }
    // Its mark of a start with mods, left by a game that did not end: it would hold them off again at the next start.
    let _ = fs::remove_file(f.with_file_name("starting"));
    Ok(())
}

/// The game was ended by the launcher's own Stop, not by a fault: its mark of a start with mods is removed, or it
/// would take that end for a crash and hold every mod off at the next start. A hold already there is left.
pub fn ended_on_request(root: &Path) {
    let _ = fs::remove_file(held_file(root).with_file_name("starting"));
}

/// How far a preparation is, from a line it writes: the step (`textures`, `shaders`, `pipelines`,
/// the first word) and its count (`<done> / <total>` at the line's end, as its `pipelines` line
/// has it each second).
pub fn progress(line: &str) -> Option<(&'static str, u64, u64)> {
    let line = line.trim();
    let step = ["textures", "shaders", "pipelines", "prewarm"].into_iter().find(|s| line.strip_prefix(s).is_some_and(|r| r.starts_with(' ')))?;
    let (before, total) = line.rsplit_once(" / ")?;
    let total: u64 = total.split_whitespace().next()?.parse().ok()?;
    let done: u64 = before.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    (total > 0).then_some((step, done.min(total), total))
}

/// Prepares the game's textures, shaders and pipelines without the game (`enginehook.exe prewarm
/// <game exe>`, what its own launcher's « Prepare now » does), each line it writes given to `said`.
/// `started` is given its process id. The exit code once it has ended (`None` when it was killed:
/// it says itself that the next one resumes where it left off).
pub fn prepare(root: &Path, started: impl FnOnce(u32), mut said: impl FnMut(&str)) -> Result<Option<i32>, String> {
    use std::io::{BufRead, BufReader};
    let (mut cmd, game) = command(root)?;
    cmd.arg("prewarm").arg(&game);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).creation_flags(backend::CREATE_NO_WINDOW);
    let mut child = cmd.spawn().map_err(|e| format!("Préparation des shaders impossible : {e}"))?;
    started(child.id());
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let mut readers = Vec::new();
    if let Some(out) = child.stdout.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || BufReader::new(out).split(b'\n').map_while(Result::ok).for_each(|l| String::from_utf8_lossy(&l).split('\r').for_each(|p| drop(tx.send(p.to_string()))))));
    }
    if let Some(err) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || BufReader::new(err).split(b'\n').map_while(Result::ok).for_each(|l| String::from_utf8_lossy(&l).split('\r').for_each(|p| drop(tx.send(p.to_string()))))));
    }
    drop(tx);
    for line in rx {
        said(&line);
    }
    for r in readers {
        let _ = r.join();
    }
    child.wait().map(|s| s.code()).map_err(|e| format!("Préparation des shaders impossible : {e}"))
}

fn prepared_file(root: &Path) -> PathBuf {
    root.join("enginehook").join("prepared.json")
}

/// Keeps that a preparation of ours ended well, with the engine's version and the cache it filled.
pub fn prepared_keep(root: &Path, pipelines: u64) {
    let cache = dir(root).map(|h| cache_dir(&h).to_string_lossy().to_string()).unwrap_or_default();
    let _ = fs::write(prepared_file(root), json!({"tag": installed(root), "cache": cache, "pipelines": pipelines}).to_string());
}

/// The last preparation of ours that ended well, while the version installed and the cache read
/// are still the ones it was made with.
pub fn prepared(root: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&fs::read_to_string(prepared_file(root)).ok()?).ok()?;
    let (tag, cache) = (installed(root), cache_dir(&dir(root)?).to_string_lossy().to_string());
    (!tag.is_empty() && v["tag"] == tag.as_str() && v["cache"] == cache.as_str()).then_some(v)
}

/// The log the engine itself wrote of a run started at `since` or after
/// (`data\logs\enginehook-play-<date>-<time>-<pid>.log`): the newest one.
pub fn run_log(root: &Path, since: std::time::SystemTime) -> Option<PathBuf> {
    let logs = root.join("enginehook").join("data").join("logs");
    fs::read_dir(logs).ok()?.flatten()
        .filter(|e| { let n = e.file_name().to_string_lossy().to_ascii_lowercase(); n.starts_with("enginehook-play-") && n.ends_with(".log") })
        .filter_map(|e| e.metadata().ok().and_then(|m| m.modified().ok()).filter(|t| *t >= since).map(|t| (t, e.path())))
        .max_by_key(|(t, _)| *t).map(|(_, p)| p)
}

/// What the engine says of a whole run in the last lines of its log (`frames, whole run: 40712 in
/// play, mean 12.2 ms, ...`): the frames drawn and the mean time of one, in milliseconds.
pub fn run_frames(log: &str) -> Option<(u64, f64)> {
    let line = log.lines().rev().find(|l| l.contains("frames, whole run: "))?;
    let rest = &line[line.find("frames, whole run: ")? + "frames, whole run: ".len()..];
    let frames = rest.split_whitespace().next()?.parse().ok()?;
    let mean = rest[rest.find("mean ")? + 5..].split_whitespace().next()?.parse().ok()?;
    Some((frames, mean))
}

/// Why a run ended by itself, as the page says it (`why_<kind>`). Its exit codes are not
/// documented: only Windows' own are told apart. None for a run that ended well or was stopped.
pub fn why(code: Option<i32>, asked: bool) -> Option<Value> {
    if asked || code == Some(0) {
        return None;
    }
    let kind = match code.map(|c| c as u32) {
        Some(0x887A_0005 | 0x887A_0006 | 0x887A_0007) => "gpu_lost",
        Some(0xC000_0005 | 0xC000_0409 | 0xE06D_7363) => "engine",
        _ => "unknown",
    };
    Some(json!({"kind": kind, "detail": "", "code": code}))
}

/// Its newest release, as its Forgejo describes it.
const LATEST: &str = "https://git.gtahub.st/api/v1/repos/SavageCore/EngineHook/releases/latest";
/// The file of a release that holds the SHA-256 of each archive.
const SUMS: &str = "SHA256SUMS.txt";
/// The largest archive taken (3.3's are 49 MB each).
const MAX_ZIP: u64 = 256 * 1024 * 1024;

/// A release: its tag, the variant taken, where its archive is, how large, and where the file of
/// its SHA-256 is.
#[derive(Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub variant: &'static str,
    pub size: u64,
    name: String,
    zip: String,
    sums: String,
}

/// Whether a download address is one of its releases', on its own Forgejo.
fn url_ok(url: &str) -> bool {
    !url.contains("..") && !url.contains(['\\', ' ', '"', '\'', '?', '#']) && url.len() <= 300 && url.starts_with("https://git.gtahub.st/SavageCore/EngineHook/releases/download/")
}

/// The release a description names (`tag_name`, `assets`: `name`, `browser_download_url`, `size`)
/// in `variant`: its archive (`enginehook-<tag>-<variant>.zip`) and the file of sums, both on its
/// own addresses, the size within bounds. Drafts and pre-releases are not taken.
pub fn pick(release: &Value, variant: &str) -> Option<Release> {
    let tag = release["tag_name"].as_str().filter(|t| version_ok(t))?.to_string();
    let variant = VARIANTS.iter().find(|v| **v == variant).copied()?;
    if release["draft"] == true || release["prerelease"] == true {
        return None;
    }
    let asset = |name: &str| release["assets"].as_array()?.iter().find(|a| a["name"] == name).and_then(|a| Some((a["browser_download_url"].as_str().filter(|u| url_ok(u))?.to_string(), a["size"].as_u64().unwrap_or(0))));
    let name = format!("enginehook-{tag}-{variant}.zip");
    let (zip, size) = asset(&name)?;
    let (sums, _) = asset(SUMS)?;
    (size > 0 && size <= MAX_ZIP).then_some(Release { tag, variant, size, name, zip, sums })
}

/// The SHA-256 a file of sums names for `name` (`<64 hex> <name>`, the name after a `*` or not).
fn sum_of(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let (hash, file) = l.trim().split_once(char::is_whitespace)?;
        (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && file.trim().trim_start_matches('*') == name).then(|| hash.to_ascii_lowercase())
    })
}

/// The variant a download takes: the one installed, else the one its release names for this PC's
/// graphics card (AMD's own for an AMD card, its NVIDIA and Intel ones, which it calls experimental).
pub fn variant_wanted(root: &Path) -> &'static str {
    let have = variant(root);
    VARIANTS.iter().find(|v| **v == have).copied().unwrap_or(match crate::vodka::card_of(backend::engine_for_gpu()) {
        "nv" => "nvidia",
        "arc" => "intel",
        _ => "amd",
    })
}

fn numbers(v: &str) -> Vec<u32> {
    let mut n: Vec<u32> = v.split('.').map(|n| n.parse().unwrap_or(0)).collect();
    while n.last() == Some(&0) {
        n.pop();
    }
    n
}

/// Whether `latest` is a newer version than `have` (`3.3` is `3.3.0`; none installed: any is).
pub fn newer(latest: &str, have: &str) -> bool {
    version_ok(latest) && (!version_ok(have) || numbers(latest) > numbers(have))
}

fn release(root: &Path) -> Result<Release, String> {
    let none = || "Aucune version publiée à cette adresse (ou pas de connexion).".to_string();
    serde_json::from_str::<Value>(&backend::text_at(LATEST)?).ok().as_ref().and_then(|r| pick(r, variant_wanted(root))).ok_or_else(none)
}

/// The newest release for this PC: its tag, its variant and the size of its archive. Network.
pub fn latest(root: &Path) -> Result<(String, &'static str, u64), String> {
    release(root).map(|r| (r.tag, r.variant, r.size))
}

/// The engine folder an unpacked archive holds: its top, or the one folder at its top.
fn unpacked_engine(at: &Path) -> Option<PathBuf> {
    if at.join(EXE).is_file() {
        return Some(at.to_path_buf());
    }
    let mut dirs = fs::read_dir(at).ok()?.flatten().map(|e| e.path()).filter(|p| fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()));
    let only = dirs.next().filter(|d| d.join(EXE).is_file())?;
    dirs.next().is_none().then_some(only)
}

/// Lays the unpacked release in `fresh` as the launcher's engine: the engine before kept whole
/// (`bin_avant_maj`), the file of its folders carried over. Saves, settings, keys and cache are
/// in `data` and beside, which an update does not touch.
fn lay_release(home: &Path, fresh: &Path, tag: &str, variant: &str) -> Result<String, String> {
    let engine = unpacked_engine(fresh).ok_or("Archive illisible.")?;
    let version = program_version(&engine.join(EXE)).unwrap_or_else(|| tag.to_string());
    lay(home, &engine, &version, variant)?;
    let (old, new) = (home.join("bin_avant_maj").join(TOML), home.join("bin").join(TOML));
    if old.is_file() {
        let _ = fs::copy(&old, &new);
    }
    Ok(version)
}

/// Installs its newest release, or updates to it: the archive of the variant downloaded from its
/// Forgejo and checked against the SHA-256 its release names, unpacked, then swapped. Nothing of
/// an install already there is touched before everything is ready. `said` hears each step, and
/// during the download the bytes got of how many. The version.
pub fn install(root: &Path, mut said: impl FnMut(&str, u64, u64)) -> Result<String, String> {
    let new = release(root)?;
    let sha256 = sum_of(&backend::text_at(&new.sums)?, &new.name).ok_or("La version publiée ne donne pas l'empreinte de son archive : rien n'a été installé.")?;
    let home = root.join("enginehook");
    let tmp = home.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| format!("EngineHook non installé : {e}"))?;
    let done = (|| {
        said("download", 0, new.size);
        let zip = tmp.join("enginehook.zip");
        backend::fetch_watched(&new.zip, &zip, &sha256, &mut |n| said("download", n, new.size), None)?;
        said("unpack", 0, 0);
        let unpacked = Command::new(backend::system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(backend::CREATE_NO_WINDOW).status().is_ok_and(|s| s.success());
        if !unpacked {
            return Err("Archive illisible.".to_string());
        }
        said("install", 0, 0);
        lay_release(&home, &tmp.join("x"), &new.tag, new.variant)
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

/// Removes EngineHook from the game's folder: the engine, our cache, its logs, its settings; the
/// cache of the folder it was taken from, elsewhere on the PC, is never touched. With `keep_saves`
/// its saves stay where they are (`enginehook\data\saves`), found again by the next install; said
/// back. Refused when the folder is reached through a link or is not inside the game's folder.
pub fn remove(root: &Path, keep_saves: bool) -> Result<Option<String>, String> {
    use crate::saves;
    let (home, going) = (root.join("enginehook"), root.join(".enginehook-retire"));
    if saves::inside(root, &going).is_ok() && fs::symlink_metadata(&going).is_ok_and(|m| m.is_dir()) {
        let _ = fs::remove_dir_all(&going);
    }
    let Ok(md) = fs::symlink_metadata(&home) else { return Ok(None) };
    if saves::inside(root, &home).is_err() || !md.is_dir() {
        return Err(format!("Suppression refusée : {}", home.display()));
    }
    let busy = |e: std::io::Error| format!("EngineHook non retiré, ferme ce qui utilise ses fichiers : {e}");
    fs::rename(&home, &going).map_err(busy)?;
    let mut kept = None;
    let saves = going.join("data").join("saves");
    if keep_saves && holds_file(&saves) {
        let to = home.join("data");
        if let Err(e) = fs::create_dir_all(&to).and_then(|_| fs::rename(&saves, to.join("saves"))) {
            // Nothing is removed when the saves cannot stay.
            let _ = fs::remove_dir_all(&home);
            let _ = fs::rename(&going, &home);
            return Err(busy(e));
        }
        kept = Some("enginehook\\data\\saves".to_string());
    }
    fs::remove_dir_all(&going).map_err(busy)?;
    Ok(kept)
}

const TABLE: &str = include_str!("enginehook-settings-3.3.json");

/// One line of its settings file that holds a value: the key, the value, and the comment lines
/// right above it (what the program itself says of the option).
fn file_lines(text: &str) -> Vec<(String, String, String)> {
    let (mut out, mut said) = (Vec::new(), Vec::<&str>::new());
    for line in text.trim_start_matches('\u{feff}').lines() {
        let l = line.trim();
        if let Some(c) = l.strip_prefix('#') {
            said.push(c.trim());
        } else if let Some((k, v)) = l.split_once('=') {
            out.push((k.trim().to_string(), v.split('#').next().unwrap_or("").trim().to_string(), said.join(" ")));
            said.clear();
        } else {
            said.clear();
        }
    }
    out
}

/// The options it reports paid content as owned with: never shown, never written by the launcher.
fn left_alone(key: &str) -> bool {
    key.starts_with("unlock_")
}

/// Its options, with what its file holds (`data\enginehook-settings.ini`): those of the table
/// (`enginehook-settings-3.3.json`: the accepted words and when a change takes effect, from its
/// source), then the screen effects and the fixes of the title the file itself lists (`on`/`off`,
/// each with the program's own comment). The title's members are named `title.<member>` as in the
/// file; `default` stands for its word `title` (the game's own value). The file is read strictly by
/// the program (one word outside an option's list and the whole file is left unused), so nothing
/// outside these lists is ever written.
fn settings_of(held: &str) -> Vec<backend::LarpSetting> {
    let table: Value = serde_json::from_str(TABLE).unwrap_or(Value::Null);
    let lines = file_lines(held);
    let now = |key: &str| lines.iter().find(|(k, _, _)| k == key);
    let list = |s: &Value| -> Vec<String> { s["values"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default() };
    let words = |key: &str| {
        let w = key.trim_start_matches("title.").replace('_', " ");
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    };
    let mut out = Vec::new();
    let mut one = |key: String, section: &str, mut values: Vec<String>, value: String, when: &str, about: &str| {
        // A word the file holds and the list does not name stays shown (the program's `first_start`, a frame rate typed by hand).
        if !values.contains(&value) {
            values.push(value.clone());
        }
        out.push(backend::LarpSetting { label: words(&key), key, section: section.into(), about: about.into(), values, value, when: when.into() });
    };
    for s in table["settings"].as_array().map(|a| a.as_slice()).unwrap_or_default() {
        let Some(key) = s["key"].as_str() else { continue };
        let value = now(key).map(|l| l.1.clone()).filter(|v| !v.is_empty()).unwrap_or_else(|| s["default"].as_str().unwrap_or("").to_string());
        one(key.into(), if s["adv"] == true { "untested" } else { "picture" }, list(s), value, s["when"].as_str().unwrap_or(""), "");
    }
    for (key, value, about) in lines.iter().filter(|(k, v, _)| k.starts_with("effect_") && ["on", "off"].contains(&v.as_str())) {
        one(key.clone(), "picture", vec!["off".into(), "on".into()], value.clone(), "start", about);
    }
    for s in table["title"].as_array().map(|a| a.as_slice()).unwrap_or_default() {
        let Some(member) = s["key"].as_str() else { continue };
        let key = format!("title.{member}");
        let value = match now(&key).map(|l| l.1.as_str()) {
            None | Some("title") | Some("") => "default".to_string(),
            Some(v) => v.to_string(),
        };
        let mut values = vec!["default".to_string()];
        values.extend(list(s));
        one(key, if s["adv"] == true { "untested" } else { "picture" }, values, value, s["when"].as_str().unwrap_or(""), "");
    }
    for (key, value, about) in lines.iter().filter(|(k, v, _)| k.starts_with("fix_") && ["on", "off"].contains(&v.as_str())) {
        one(key.clone(), "untested", vec!["off".into(), "on".into()], value.clone(), "start", about);
    }
    out
}

fn settings_file(root: &Path) -> Option<PathBuf> {
    Some(dir(root)?.join("data").join(SETTINGS))
}

/// Its options with their values. Empty until its file is there (the program writes it at its
/// first start, an import brings it).
pub fn settings(root: &Path) -> Option<Vec<backend::LarpSetting>> {
    let file = settings_file(root)?;
    Some(fs::read_to_string(file).map(|held| settings_of(&held)).unwrap_or_default())
}

/// `text` with `key` at `value`: its line changed (the comments and every other line kept as they
/// are), or a new line at the end when the file has none for it. A key is never written twice: the
/// program then leaves the whole file unused.
fn written(text: &str, key: &str, value: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let is = |l: &str| !l.trim_start().starts_with('#') && l.split_once('=').is_some_and(|(k, _)| k.trim() == key);
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let line = format!("{key} = {value}");
    match lines.iter().position(|l| is(l)) {
        Some(i) => lines[i] = line,
        None => lines.push(line),
    }
    format!("{}{nl}", lines.join(nl))
}

/// Writes one option in its file, through a new file put in its place; the file as it was before
/// the launcher's first change is kept beside (`.avant_launcher`). Refused for an option or a word
/// its list does not have, and while the file is not there yet.
pub fn set_setting(root: &Path, key: &str, value: &str) -> Result<(), String> {
    let path = settings_file(root).ok_or("Moteur EngineHook introuvable (enginehook\\bin\\enginehook.exe)")?;
    let text = fs::read_to_string(&path).map_err(|_| "EngineHook n'a pas encore écrit ses réglages : lance le jeu une fois avec lui.".to_string())?;
    if left_alone(key) {
        return Err("Réglage inconnu".into());
    }
    let known = settings_of(&text);
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let word = if value == "default" && key.starts_with("title.") { "title" } else { value };
    let before = path.with_extension("ini.avant_launcher");
    if !before.exists() {
        let _ = fs::copy(&path, &before);
    }
    let new = path.with_extension("ini.cta");
    fs::write(&new, written(&text, key, word)).map_err(|e| e.to_string())?;
    fs::rename(&new, &path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Our achievements file is among its mods only when achievements are kept, and never while it holds the mods off.
    #[test]
    fn our_file_is_in_its_mods_when_achievements_are_kept() {
        let root = std::env::temp_dir().join(format!("cta-hook-succes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("enginehook").join("bin")).unwrap();
        fs::write(root.join("enginehook").join("bin").join(EXE), b"x").unwrap();
        let new = || Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: Default::default(), display: Default::default() };
        let (mut on, off) = (new(), new());
        on.display.insert("larp_achievements".into(), "1".into());
        assert!(achievements_kept(&root, &on) && !achievements_kept(&root, &off));
        let ours = programs_dir(&root).join(crate::succes::NAME);
        assert!(crate::succes::ready_in(&programs_dir(&root), true, &root).unwrap().is_some() && ours.is_file());
        // Ours is no mod of the player's; a program of theirs the launcher does not know ends them.
        assert!(achievements_kept(&root, &on));
        fs::write(programs_dir(&root).join("trainer.asi"), b"x").unwrap();
        assert!(!achievements_kept(&root, &on));
        // Our file still goes in then, for the game's photos the engine does not take; not when those are turned off too.
        assert!(our_file_goes(&root, &on) && photos_by_our_file(&root, &on) && our_file_goes(&root, &off));
        let mut none = new();
        none.display.insert("shot_game".into(), "0".into());
        assert!(!our_file_goes(&root, &none) && !photos_by_our_file(&root, &none));
        none.display.insert("larp_achievements".into(), "1".into());
        fs::rename(programs_dir(&root).join("trainer.asi"), programs_dir(&root).join("trainer.asi.off")).unwrap();
        assert!(our_file_goes(&root, &none) && !photos_by_our_file(&root, &none));
        fs::rename(programs_dir(&root).join("trainer.asi.off"), programs_dir(&root).join("trainer.asi")).unwrap();
        fs::rename(programs_dir(&root).join("trainer.asi"), programs_dir(&root).join("trainer.asi.off")).unwrap();
        assert!(achievements_kept(&root, &on));
        // An update keeps the programs beside the engine.
        let fresh = root.join("fresh");
        fs::create_dir_all(&fresh).unwrap();
        fs::write(fresh.join(EXE), b"new").unwrap();
        lay(&root.join("enginehook"), &fresh, "3.4", "amd").unwrap();
        assert!(ours.is_file() && programs_dir(&root).join("trainer.asi.off").is_file() && fs::read(root.join("enginehook").join("bin").join(EXE)).unwrap() == b"new");
        // Held off by the engine after a bad end: none kept, until it is let go.
        fs::create_dir_all(mods_dir(&root).join(".enginehook")).unwrap();
        fs::write(held_file(&root), b"").unwrap();
        assert!(mods_held(&root) && !achievements_kept(&root, &on) && !our_file_goes(&root, &on));
        mods_release(&root).unwrap();
        assert!(!mods_held(&root) && achievements_kept(&root, &on) && mods_release(&root).is_ok());
        // Ended by the launcher's own Stop: its mark of a start is removed, a hold already there is left.
        let mark = held_file(&root).with_file_name("starting");
        put(&mark, b"MenyooDX12");
        put(&held_file(&root), b"x");
        ended_on_request(&root);
        assert!(!mark.exists() && mods_held(&root));
        mods_release(&root).unwrap();
        let mut once = new();
        once.display.insert("larp_achievements".into(), "1".into());
        once.display.insert(crate::modsx::RUN_KEY.into(), "off".into());
        assert!(!achievements_kept(&root, &once));
        assert!(crate::succes::ready_in(&programs_dir(&root), false, &root).unwrap().is_none() && !ours.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// A preparation's lines: the step and its count where a line gives one.
    #[test]
    fn a_preparation_says_how_far_it_is() {
        assert_eq!(progress("pipelines        120 / 4042"), Some(("pipelines", 120, 4042)));
        assert_eq!(progress("prewarm          stores: 12 / 57\r"), Some(("prewarm", 12, 57)));
        assert_eq!(progress("textures         358274 / 358274 records"), Some(("textures", 358274, 358274)));
        assert_eq!(progress("shaders          9 / 5"), Some(("shaders", 5, 5)));
        for none in ["pipelines      prepared in 12.0 s", "prewarm        done in 3.1 s (a / b)", "Log: C:\\x / 3", "pipelines 1 / 0", "pipelinesx 1 / 2", ""] {
            assert_eq!(progress(none), None, "{none}");
        }
        // Kept only for the version and the cache it was made with.
        let root = std::env::temp_dir().join(format!("cta-hook-prepared-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let home = root.join("enginehook");
        fs::create_dir_all(home.join("bin")).unwrap();
        fs::write(home.join("bin").join(EXE), b"x").unwrap();
        fs::write(home.join("engine.txt"), b"enginehook 3.3.0 amd").unwrap();
        assert!(prepared(&root).is_none());
        prepared_keep(&root, 4042);
        assert_eq!(prepared(&root).unwrap()["pipelines"], 4042);
        fs::write(home.join("engine.txt"), b"enginehook 3.4.0 amd").unwrap();
        assert!(prepared(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    /// Its release as its Forgejo describes it: the archive of the variant and the file of sums, on its own addresses only.
    #[test]
    fn a_release_is_taken_in_the_variant_wanted_from_its_own_addresses() {
        let at = "https://git.gtahub.st/SavageCore/EngineHook/releases/download/3.3/";
        let asset = |n: &str, size: u64| json!({"name": n, "size": size, "browser_download_url": format!("{at}{n}")});
        let rel = json!({"tag_name": "3.3", "draft": false, "prerelease": false, "assets": [asset("enginehook-3.3-amd.zip", 49425044), asset("enginehook-3.3-nvidia.zip", 49325252), asset("SHA256SUMS.txt", 370)]});
        let r = pick(&rel, "amd").unwrap();
        assert_eq!((r.tag.as_str(), r.variant, r.size, r.name.as_str(), r.zip.as_str()), ("3.3", "amd", 49425044, "enginehook-3.3-amd.zip", "https://git.gtahub.st/SavageCore/EngineHook/releases/download/3.3/enginehook-3.3-amd.zip"));
        assert_eq!(pick(&rel, "nvidia").unwrap().size, 49325252);
        // No archive of that variant, an unknown variant, a pre-release, a draft, an address elsewhere, a size out of bounds, no sums.
        assert!(pick(&rel, "intel").is_none() && pick(&rel, "x").is_none());
        for (k, v) in [("prerelease", json!(true)), ("draft", json!(true)), ("tag_name", json!("v3.3")), ("tag_name", json!("../3.3"))] {
            let mut bad = rel.clone();
            bad[k] = v;
            assert!(pick(&bad, "amd").is_none(), "{k}");
        }
        for url in ["http://git.gtahub.st/SavageCore/EngineHook/releases/download/3.3/enginehook-3.3-amd.zip", "https://example.org/SavageCore/EngineHook/releases/download/3.3/enginehook-3.3-amd.zip", "https://git.gtahub.st/Other/EngineHook/releases/download/3.3/enginehook-3.3-amd.zip", "https://git.gtahub.st/SavageCore/EngineHook/releases/download/../../x/enginehook-3.3-amd.zip"] {
            let mut bad = rel.clone();
            bad["assets"][0]["browser_download_url"] = json!(url);
            assert!(pick(&bad, "amd").is_none(), "{url}");
        }
        let mut bad = rel.clone();
        bad["assets"][0]["size"] = json!(MAX_ZIP + 1);
        assert!(pick(&bad, "amd").is_none());
        bad = rel.clone();
        bad["assets"].as_array_mut().unwrap().pop();
        assert!(pick(&bad, "amd").is_none());
        let h = "ab".repeat(32);
        assert_eq!(sum_of(&format!("{}  enginehook-3.3-intel.zip\n{h} *enginehook-3.3-amd.zip\n", "cd".repeat(32)), "enginehook-3.3-amd.zip"), Some(h));
        assert_eq!(sum_of("abc  enginehook-3.3-amd.zip", "enginehook-3.3-amd.zip"), None);
        assert!(newer("3.4", "3.3.0") && newer("3.3.1", "3.3") && newer("3.3", "") && newer("3.3", "?") && !newer("3.3", "3.3.0") && !newer("3.3.0", "3.3") && !newer("3.2.9", "3.3.0") && !newer("x", "3.3"));
    }

    /// An unpacked release laid over the engine: the one before kept, the file of its folders and everything in `data` still there.
    #[test]
    fn an_update_keeps_the_engine_before_and_what_the_player_has() {
        let root = std::env::temp_dir().join(format!("cta-hook-update-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |p: &Path, b: &[u8]| {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b).unwrap();
        };
        let home = root.join("enginehook");
        put(&home.join("bin").join(EXE), b"old");
        put(&home.join("bin").join(TOML), b"game_dir = 'G'\n");
        put(&home.join("engine.txt"), b"enginehook 3.3.0 amd");
        put(&home.join("cache.txt"), b"X:\\c\n1");
        put(&home.join("data").join(SETTINGS), b"fps_cap = 60\n");
        put(&home.join("data").join("saves").join("7952987A").join("saves").join("u").join("slot"), b"s");
        // The archive holds one folder (or the engine at its top), with a `data` of its own that is not taken.
        let x = home.join("update").join("x");
        put(&x.join("enginehook-3.4-amd").join(EXE), b"new program version=3.4.0 commit=abc");
        put(&x.join("enginehook-3.4-amd").join("dstorage.dll"), b"d");
        put(&x.join("enginehook-3.4-amd").join("data").join(SETTINGS), b"theirs");
        assert_eq!(lay_release(&home, &x, "3.4", "amd").unwrap(), "3.4.0");
        assert_eq!(fs::read(home.join("bin").join(EXE)).unwrap(), b"new program version=3.4.0 commit=abc");
        assert_eq!(fs::read(home.join("bin_avant_maj").join(EXE)).unwrap(), b"old");
        assert_eq!(fs::read(home.join("bin").join(TOML)).unwrap(), b"game_dir = 'G'\n");
        assert!(home.join("bin").join("dstorage.dll").is_file() && !home.join("bin").join("data").exists());
        assert_eq!((installed(&root), variant(&root)), ("3.4.0".to_string(), "amd".to_string()));
        assert_eq!(fs::read(home.join("data").join(SETTINGS)).unwrap(), b"fps_cap = 60\n");
        assert!(home.join("data").join("saves").join("7952987A").join("saves").join("u").join("slot").is_file() && home.join("cache.txt").is_file());
        assert_eq!(variant_wanted(&root), "amd");
        // The engine at the archive's top; two folders, or none with the program: refused, the engine left as it is.
        let y = root.join("y");
        put(&y.join(EXE), b"flat");
        assert_eq!(lay_release(&home, &y, "3.5", "amd").unwrap(), "3.5");
        let z = root.join("z");
        put(&z.join("a").join(EXE), b"a");
        put(&z.join("b").join("x"), b"b");
        assert!(lay_release(&home, &z, "3.6", "amd").is_err() && lay_release(&home, &root.join("none"), "3.6", "amd").is_err());
        assert_eq!(fs::read(home.join("bin").join(EXE)).unwrap(), b"flat");
        let _ = fs::remove_dir_all(&root);
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-enginehook-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    const PROGRAM: &[u8] = b"\0x version=9 y\0# run=\xc0> build=release options=none version=3.3.0 commit=0cbed3c879ae\n\0";

    #[test]
    fn the_version_and_the_variant_are_read_from_the_program_and_the_folder() {
        assert_eq!(version_in(PROGRAM).as_deref(), Some("3.3.0"));
        assert_eq!(version_in(b"nothing version=abc commit=1"), None);
        assert_eq!(version_in(b" version=3.3.0"), None);
        let base = temp("version");
        let (named_one, plain) = (base.join("enginehook-3.4-nvidia"), base.join("stuff"));
        put(&named_one.join(EXE), b"no version here");
        put(&plain.join(EXE), PROGRAM);
        put(&plain.join("amd_ags_x64.dll"), b"x");
        assert_eq!((version_of(&named_one).as_str(), variant_of(&named_one)), ("3.4", "nvidia"));
        assert_eq!((version_of(&plain).as_str(), variant_of(&plain)), ("3.3.0", "amd"));
        assert_eq!(named(Path::new("C:\\x\\EngineHook-3.3-AMD")), (Some("3.3".to_string()), Some("amd")));
        assert_eq!(named(Path::new("C:\\x\\enginehook-..-evil")), (None, None));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn its_folders_are_read_from_its_file_and_written_back_with_the_other_sections_kept() {
        let base = Path::new("C:\\eh");
        let text = "# note\n[paths]\ngame_dir = 'F:\\Dump XS\\GTAVI'\n# data_dir = 'E:\\no'\ncache_dir = \"F:\\\\VI\"\nrel = 'sub\\x'\nbad = nothing\n\n[shaders.savings]\nneighbours = false\n";
        let got = paths_in(text, base);
        assert_eq!(got, [("game_dir".to_string(), PathBuf::from("F:\\Dump XS\\GTAVI")), ("cache_dir".into(), PathBuf::from("F:\\VI")), ("rel".into(), base.join("sub\\x"))]);
        let new = toml_text(text, Path::new("D:\\Game"), Path::new("C:\\l\\data"), Path::new("F:\\it's"));
        assert_eq!(new, "[paths]\ngame_dir = 'D:\\Game'\ndata_dir = 'C:\\l\\data'\ncache_dir = \"F:\\\\it's\"\n\n# note\n[shaders.savings]\nneighbours = false\n");
        assert_eq!(paths_in(&new, base), [("game_dir".to_string(), PathBuf::from("D:\\Game")), ("data_dir".into(), PathBuf::from("C:\\l\\data")), ("cache_dir".into(), PathBuf::from("F:\\it's"))]);
        // Written twice, it is the same text; from nothing, only our section.
        assert_eq!(toml_text(&new, Path::new("D:\\Game"), Path::new("C:\\l\\data"), Path::new("F:\\it's")), new);
        assert_eq!(toml_text("", Path::new("a"), Path::new("b"), Path::new("c")), "[paths]\ngame_dir = 'a'\ndata_dir = 'b'\ncache_dir = 'c'\n");
        // Without a file: `data` beside the program, `cache` in it.
        let d = temp("paths");
        assert_eq!(paths_of(&d), Paths { data: d.join("data"), cache: d.join("data").join("cache") });
        fs::write(d.join(TOML), "[paths]\ndata_dir = 'elsewhere'\n").unwrap();
        assert_eq!(paths_of(&d), Paths { data: d.join("elsewhere"), cache: d.join("elsewhere").join("cache") });
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn it_is_taken_as_a_copy_with_what_the_player_has_and_its_cache_left_where_it_is() {
        let base = temp("take");
        let (root, theirs, far) = (base.join("game"), base.join("enginehook-3.3-amd"), base.join("far-cache"));
        put(&theirs.join(EXE), PROGRAM);
        put(&theirs.join("amd_ags_x64.dll"), b"x");
        put(&theirs.join("licenses").join("EngineHook").join("LICENSE"), b"gpl");
        put(&theirs.join("loose.asi"), b"mod");
        put(&theirs.join("game").join("big.rpf"), b"the game itself");
        put(&theirs.join("data").join("logs").join("enginehook-play-1.log"), b"log");
        put(&theirs.join("data").join("saves").join("7952987A").join("saves").join("u").join("slot"), b"theirs");
        put(&theirs.join("data").join(SETTINGS), b"fps_cap = 60\nunlock_gta_plus = on\n");
        put(&theirs.join("data").join(KEYS), b"Format = 4\n");
        put(&theirs.join("data").join("mods").join("VISE").join("vise.ini"), b"v");
        put(&far.join("images").join("a"), b"12345");
        fs::write(theirs.join(TOML), format!("[paths]\ngame_dir = 'F:\\x'\ncache_dir = '{}'\n", far.display())).unwrap();
        assert!(dir(&root).is_none() && installed(&root).is_empty() && !saves_held(&root));

        assert_eq!(take(&root, &theirs).as_deref(), Ok("3.3.0"));
        let home = dir(&root).unwrap();
        let bin = home.join("bin");
        assert_eq!((installed(&root).as_str(), variant(&root).as_str()), ("3.3.0", "amd"));
        assert!(bin.join("licenses").join("EngineHook").join("LICENSE").is_file() && bin.join("loose.asi").is_file(), "its notices and the loose mods come along");
        assert!(!bin.join("game").exists() && !bin.join("data").exists(), "neither the game nor what it wrote is copied as the program");
        assert!(take(&root, &bin).is_err(), "its own folder is not taken from itself");

        let p = paths_of(&theirs);
        assert_eq!(p, Paths { data: theirs.join("data"), cache: far.clone() });
        assert_eq!(bring(&root, &p, "").unwrap(), (vec!["saves", "settings", "controls", "cache"], None));
        let ours = home.join("data");
        let slot = Path::new("saves").join("7952987A").join("saves").join("u").join("slot");
        assert_eq!(fs::read(ours.join(&slot)).unwrap(), b"theirs");
        // Its file is brought as it is: the launcher changes none of its lines.
        assert_eq!(fs::read(ours.join(SETTINGS)).unwrap(), b"fps_cap = 60\nunlock_gta_plus = on\n");
        assert!(ours.join(KEYS).is_file() && ours.join("mods").join("VISE").join("vise.ini").is_file() && !ours.join("logs").exists());
        assert!(saves_held(&root));
        assert_eq!(cache_outside(&root), Some((far.clone(), 5)));
        assert_eq!(cache_dir(&home), far);
        assert!(!home.join("cache").exists(), "nothing of its cache is copied");
        // Again, ours holding saves: kept unless theirs are asked for, and then put aside whole first.
        fs::write(ours.join(&slot), b"mine").unwrap();
        assert_eq!(bring(&root, &p, "keep").unwrap().0, ["settings", "controls", "cache"]);
        assert_eq!(bring(&root, &p, "leave").unwrap().0, ["settings", "controls", "cache"]);
        assert_eq!(fs::read(ours.join(&slot)).unwrap(), b"mine");
        let (brought, kept) = bring(&root, &p, "take").unwrap();
        let kept = kept.expect("ours put aside");
        assert_eq!((brought[0], fs::read(ours.join(&slot)).unwrap(), fs::read(ours.join(&kept).join("7952987A").join("saves").join("u").join("slot")).unwrap()), ("saves", b"theirs".to_vec(), b"mine".to_vec()));
        assert_eq!(fs::read(ours.join(format!("{SETTINGS}.avant_reprise"))).unwrap(), b"fps_cap = 60\nunlock_gta_plus = on\n");
        assert_eq!(fs::read(theirs.join("data").join(&slot)).unwrap(), b"theirs", "theirs are left as they are");
        // A cache that is gone is no longer read: ours takes over.
        fs::remove_dir_all(&far).unwrap();
        assert_eq!((cache_outside(&root), cache_dir(&home)), (None, home.join("cache")));

        // An update keeps the engine before; a folder without the program changes nothing.
        let empty = base.join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(take(&root, &empty).is_err() && installed(&root) == "3.3.0");
        let newer = base.join("enginehook-3.4-standard");
        put(&newer.join(EXE), b"new");
        assert_eq!(take(&root, &newer).as_deref(), Ok("3.4"));
        assert_eq!((installed(&root).as_str(), variant(&root).as_str(), fs::read(home.join("bin_avant_maj").join(EXE)).unwrap()), ("3.4", "standard", PROGRAM.to_vec()));
        fs::write(home.join("engine.txt"), "enginehook ..\\x amd").unwrap();
        assert!(installed(&root).is_empty());

        // Removed with its saves kept where they are, then whole.
        assert_eq!(remove(&root, true), Ok(Some("enginehook\\data\\saves".to_string())));
        assert!(dir(&root).is_none() && saves_held(&root) && !root.join("enginehook").join("bin").exists() && !root.join(".enginehook-retire").exists());
        assert_eq!(remove(&root, false), Ok(None));
        assert!(!root.join("enginehook").exists() && theirs.join(EXE).is_file());
        assert_eq!(remove(&root, false), Ok(None));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn it_is_started_by_play_with_its_folders_written_in_its_file() {
        let base = temp("start");
        let root = base.join("launcher");
        let game = base.join("dump").join("game_scarlett_master.exe");
        put(&game, b"g");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("config.bat"), format!("set \"GAME_DIR={}\"\r\nset \"GAME_EXE=%GAME_DIR%\\game_scarlett_master.exe\"\r\n", base.join("dump").display())).unwrap();
        assert!(command(&root).is_err(), "no engine, no start");
        let bin = root.join("enginehook").join("bin");
        put(&bin.join(EXE), PROGRAM);
        fs::write(bin.join(TOML), "[paths]\ngame_dir = 'old'\n\n[diagnostics]\ngpu_events = true\n").unwrap();
        let (cmd, found) = command(&root).unwrap();
        let home = root.join("enginehook");
        assert_eq!((found.clone(), cmd.get_program().to_os_string(), cmd.get_current_dir()), (game.clone(), bin.join(EXE).into_os_string(), Some(bin.as_path())));
        assert_eq!(fs::read_to_string(bin.join(TOML)).unwrap(), format!("[paths]\ngame_dir = '{}'\ndata_dir = '{}'\ncache_dir = '{}'\n\n[diagnostics]\ngpu_events = true\n",
            base.join("dump").display(), home.join("data").display(), home.join("cache").display()));
        assert!(home.join("data").is_dir() && home.join("logs").is_dir() && home.join("cache").is_dir());
        let args = |off| run_args(&game, off, false).into_iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(args(false), ["play".to_string(), game.display().to_string()]);
        assert_eq!(args(true), ["play".to_string(), "--no-mods".into(), game.display().to_string()]);
        // Its own benchmark: the same options; its result is the newest file of a `benchmark\\results` folder written since.
        assert_eq!(run_args(&game, true, true)[0], "benchmark");
        let before = std::time::SystemTime::now() - std::time::Duration::from_secs(5);
        assert!(route_result(&root, before).is_none());
        put(&home.join("data").join("benchmark").join("results").join("r1.txt"), b"EngineHook benchmark, route 1\n 61.2 fps\n");
        put(&home.join("data").join("saves").join("benchmark").join("results").join("x.txt"), b"no");
        assert_eq!(route_result(&root, before).map(|r| r.1).as_deref(), Some("EngineHook benchmark, route 1\n 61.2 fps"));
        assert!(route_result(&root, std::time::SystemTime::now() + std::time::Duration::from_secs(60)).is_none());
        // Its own log of a run, and what it says of the whole run.
        let logs = home.join("data").join("logs");
        put(&logs.join("enginehook-prepare-20261231-135148-11248.log"), b"p");
        put(&logs.join("enginehook-play-20261231-135148-10192.log"), b"a");
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(5);
        assert_eq!(run_log(&root, old), Some(logs.join("enginehook-play-20261231-135148-10192.log")));
        assert_eq!(run_log(&root, std::time::SystemTime::now() + std::time::Duration::from_secs(60)), None);
        let said = "  510.959 #000866  INFO [hle] x: title suspended; ending the title\n  510.959 #000867  INFO [perf] enginehook_d3d12::present::late: frames, whole run: 40712 in play, mean 12.2 ms, the GPU the limit in 16 %; 83 late\n";
        assert_eq!(run_frames(said), Some((40712, 12.2)));
        assert_eq!(run_frames("nothing"), None);
        assert_eq!((why(Some(0), false), why(Some(1), true), why(Some(1), false).map(|v| v["kind"].clone())), (None, None, Some(json!("unknown"))));
        // In the game's folder it is not started: it refuses to keep its files there.
        fs::write(root.join("config.bat"), format!("set \"GAME_DIR={}\"\r\nset \"GAME_EXE=%GAME_DIR%\\game.exe\"\r\n", root.display())).unwrap();
        put(&root.join("game.exe"), b"g");
        assert!(command(&root).is_err());
        let _ = fs::remove_dir_all(&base);
    }
    #[test]
    fn its_options_are_read_from_its_file_and_one_line_is_written_back() {
        let held = "# EngineHook settings (F10 in game)\r\ndefaults = 2\r\n# Frames per second\r\nfps_cap = 59.94\r\npresent = tearing\r\ninternal_resolution = first_start\r\nrender_scale = 50\r\n# Blur of what is out of focus,\r\n# also in cutscenes\r\neffect_depth_of_field = on\r\n# Reported as owned (next launch): on/off\r\nunlock_gta_plus = on\r\n# The sound mixer gives its lock back\r\nfix_mixer_lock = on\r\nconsole_profile = series-s\r\ntitle.lighting = medium\r\ntitle.decals = title\r\ntitle.mip_bias = -1.5\r\n";
        let list = settings_of(held);
        let of = |k: &str| list.iter().find(|s| s.key == k).unwrap_or_else(|| panic!("{k} missing"));
        assert!(!list.iter().any(|s| s.key.starts_with("unlock_") || s.key == "defaults" || s.key == "console_profile"), "what the launcher leaves alone is not listed");
        assert_eq!((of("fps_cap").value.as_str(), of("fps_cap").values.last().unwrap().as_str(), of("fps_cap").when.as_str()), ("59.94", "59.94", "now"));
        assert_eq!((of("internal_resolution").value.as_str(), of("internal_resolution").values.contains(&"first_start".to_string())), ("first_start", true));
        assert_eq!((of("render_scale").value.as_str(), of("upscaler").value.as_str(), of("anti_lag").value.as_str()), ("50", "native", "off"), "held, else its own default");
        assert_eq!((of("effect_depth_of_field").about.as_str(), of("effect_depth_of_field").values.len(), of("effect_depth_of_field").section.as_str()), ("Blur of what is out of focus, also in cutscenes", 2, "picture"));
        assert_eq!((of("fix_mixer_lock").about.as_str(), of("fix_mixer_lock").section.as_str(), of("fix_mixer_lock").when.as_str()), ("The sound mixer gives its lock back", "untested", "start"));
        assert_eq!((of("title.lighting").value.as_str(), of("title.lighting").values.join(","), of("title.lighting").label.as_str()), ("medium", "default,low,medium,high,ultra".to_string(), "Lighting"));
        assert_eq!((of("title.decals").value.as_str(), of("title.taa").value.as_str(), of("title.mip_bias").value.as_str(), of("title.mip_bias").section.as_str()), ("default", "default", "-1.5", "untested"));
        // Every list of the table is there, each option once.
        let mut keys: Vec<&str> = list.iter().map(|s| s.key.as_str()).collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert!(n == keys.len() && n == 22 + 1 + 81 + 1, "{n}");

        assert_eq!(written(held, "present", "vsync"), held.replace("present = tearing", "present = vsync"));
        assert_eq!(written("a = 1\n# x = 2\n", "x", "3"), "a = 1\n# x = 2\nx = 3\n");

        let root = temp("settings");
        assert!(settings(&root).is_none() && set_setting(&root, "present", "vsync").is_err());
        put(&root.join("enginehook").join("bin").join(EXE), PROGRAM);
        assert!(settings(&root).is_some_and(|l| l.is_empty()), "no file yet: nothing to show");
        assert!(set_setting(&root, "present", "vsync").unwrap_err().contains("lance le jeu"));
        let file = root.join("enginehook").join("data").join(SETTINGS);
        put(&file, held.as_bytes());
        set_setting(&root, "present", "vsync").unwrap();
        set_setting(&root, "title.lighting", "default").unwrap();
        set_setting(&root, "title.taa", "reduced").unwrap();
        set_setting(&root, "fix_mixer_lock", "off").unwrap();
        let now = fs::read_to_string(&file).unwrap();
        assert_eq!(now, held.replace("present = tearing", "present = vsync").replace("title.lighting = medium", "title.lighting = title").replace("fix_mixer_lock = on", "fix_mixer_lock = off") + "title.taa = reduced\r\n");
        assert_eq!(fs::read_to_string(file.with_extension("ini.avant_launcher")).unwrap(), held, "the file as it was is kept once");
        for (k, v) in [("present", "fast"), ("unlock_gta_plus", "off"), ("unlock_dlc_packs", "on"), ("defaults", "3"), ("title.lighting", "title"), ("title.nothing", "low"), ("fix_unknown", "on")] {
            assert!(set_setting(&root, k, v).is_err(), "{k} = {v} refused");
        }
        assert_eq!(fs::read_to_string(&file).unwrap(), now, "a refusal writes nothing");
        let _ = fs::remove_dir_all(&root);
    }
    /// The list the page gets for a real settings file (`CTA_EH_SETTINGS`), as JSON: read only.
    #[test]
    #[ignore]
    fn what_a_real_file_gives() {
        let Ok(file) = std::env::var("CTA_EH_SETTINGS") else { return };
        let list = settings_of(&fs::read_to_string(file).unwrap());
        println!("JSON{}", serde_json::to_string(&list).unwrap());
    }
}
