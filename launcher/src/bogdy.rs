//! VIctory Bogdy (git.victorybogdy.com/victory-bogdy/victory-bogdy), a third
//! engine beside Larp and Vodka: a modified Vodka for AMD Radeon cards,
//! published by other people under the GPL-3.0, taken as they publish it.
//! Only its engine package is used; its own launcher is left out.
//!
//! It lives in `<root>\bogdy`, laid out as Vodka is in `<root>\vodka`: `bin`
//! (the package as published: `victory-amd.exe`, `scripts`, `shader-replace`,
//! its licences and notices, kept whole), `data` (its settings and its saves,
//! `data\<title>\saves` as the two others), `logs`, and `engine.txt` (the
//! release installed).
//!
//! It is started as its package says to start it without its launcher
//! (`PLAY.cmd`): its own script `scripts\PLAY_AMD.ps1`, run by PowerShell 7,
//! which sets the engine's environment for the PC's card and waits for the
//! game's end. The folders are named to it (`-DataDirectory`,
//! `-CacheDirectory`, `-LogDirectory`); the shader cache its own launcher
//! already filled on this PC (`%LOCALAPPDATA%\VIctoryBogdy\bogdy-cache`) is
//! used when there is one, so that nothing is prepared twice.
//!
//! Its releases are told by a catalogue it publishes (`catalog.json`): the
//! archive of each version in parts, each with its SHA-256, and the SHA-256
//! of the whole. Every part and the whole are checked before anything is
//! unpacked.

use crate::backend::{self, Settings};
use crate::saves;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Where its releases are downloaded from: `<this>/<tag>/<file>`.
const DOWNLOADS: &str = "https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download";
/// Its engine, and the scripts of its package that start and prepare it.
const EXE: &str = "victory-amd.exe";
const PLAY: &str = "PLAY_AMD.ps1";
const PREPARE: &str = "PREPARE_AMD.ps1";
/// Its own launcher's folder under `%LOCALAPPDATA%`.
const THEIRS: &str = "VIctoryBogdy";

/// The engine's folder in the game's, when the engine is there.
pub fn dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("bogdy");
    d.join("bin").join(EXE).is_file().then_some(d)
}

/// The release installed, as an install or an import of ours noted it (`engine.txt`). Empty for none.
pub fn installed(root: &Path) -> String {
    let text = fs::read_to_string(root.join("bogdy").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    match (words.next(), words.next()) {
        (Some("bogdy"), Some(tag)) if tag_ok(tag) && dir(root).is_some() => tag.to_string(),
        _ => String::new(),
    }
}

/// A release's tag as the catalogue writes it: `v` and a version of digits and dots.
fn tag_ok(tag: &str) -> bool {
    tag.len() <= 20 && tag.strip_prefix('v').is_some_and(|v| !v.is_empty() && v.split('.').all(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit())))
}

fn version(tag: &str) -> Vec<u32> {
    tag.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Its own launcher's folder on this PC.
fn their_home() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join(THEIRS)).filter(|p| p.is_dir())
}

/// The engine its own launcher installed under `home`: the version that launcher has selected
/// (`launcher\config.json`), else the newest one, with its tag. Reads only.
fn theirs_in(home: &Path) -> Option<(PathBuf, String)> {
    let versions = home.join("launcher").join("versions");
    let whole = |tag: &str| {
        let d = versions.join(tag);
        (tag_ok(tag) && d.join(EXE).is_file() && d.join("scripts").join(PLAY).is_file()).then(|| (d, tag.to_string()))
    };
    let selected = fs::read_to_string(home.join("launcher").join("config.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).and_then(|v| v["selected"].as_str().map(str::to_string));
    if let Some(found) = selected.as_deref().and_then(whole) {
        return Some(found);
    }
    let mut tags: Vec<String> = fs::read_dir(&versions).ok()?.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    tags.sort_by_key(|t| std::cmp::Reverse(version(t)));
    tags.iter().find_map(|t| whole(t))
}

/// The folder of the engine its own launcher installed on this PC.
pub fn their_dir() -> Option<PathBuf> {
    their_home().and_then(|h| theirs_in(&h)).map(|(d, _)| d)
}

/// The version of a package, as it says it itself: its start script's title line (`... PC EDITION
/// (V3.0.0): ...`), else the name of its folder when that is a tag. Empty when it says nothing.
fn tag_of(package: &Path) -> String {
    let said = fs::read_to_string(package.join("scripts").join(PLAY)).ok().and_then(|t| {
        let rest = &t[t.find("PC EDITION (V")? + "PC EDITION (V".len()..];
        Some(format!("v{}", &rest[..rest.find(')')?]))
    });
    let named = package.file_name().map(|n| n.to_string_lossy().into_owned());
    said.into_iter().chain(named).find(|t| tag_ok(t)).unwrap_or_default()
}

/// Takes the package in `from` (a folder the player named, or the one of its own launcher) as the
/// launcher's: a copy, `from` left as it is, the engine that was there kept beside. Refused when
/// `from` is the launcher's own folder for it.
pub fn take(root: &Path, from: &Path) -> Result<(), String> {
    let home = root.join("bogdy");
    if matches!((from.canonicalize(), home.join("bin").canonicalize()), (Ok(a), Ok(b)) if a == b) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    let tag = tag_of(from);
    // What a download cut short left is of no use once the engine is taken from the PC itself.
    let _ = fs::remove_dir_all(home.join("update"));
    lay(&home, from, &tag, false)
}

/// The engine already on this PC, installed by its own launcher: its tag, when there is one to import.
pub fn elsewhere() -> Option<String> {
    their_home().and_then(|h| theirs_in(&h)).map(|(_, tag)| tag)
}

/// A release of the catalogue: its tag, the parts of its archive (name, size, SHA-256) and the whole's size and SHA-256.
#[derive(Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub size: u64,
    sha256: String,
    parts: Vec<(String, u64, String)>,
}

fn sha256_like(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A file's name with nothing of a path in it.
fn plain_name(n: &str) -> bool {
    !n.is_empty() && n.len() <= 120 && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

/// The newest stable release a catalogue names, among those it describes whole: a tag, parts whose
/// names are plain file names of the archive's, each with its SHA-256, sizes that add up.
pub fn pick(catalog: &serde_json::Value) -> Option<Release> {
    let one = |e: &serde_json::Value| {
        let tag = e["tag"].as_str().filter(|t| tag_ok(t))?;
        let (zip, sha256, size) = (e["zip_name"].as_str().filter(|n| plain_name(n))?, e["zip_sha256"].as_str().filter(|s| sha256_like(s))?, e["zip_size"].as_u64()?);
        let parts: Vec<(String, u64, String)> = e["parts"].as_array()?.iter().map(|p| {
            let name = p["name"].as_str().filter(|n| plain_name(n) && n.starts_with(zip))?;
            Some((name.to_string(), p["size"].as_u64()?, p["sha256"].as_str().filter(|s| sha256_like(s))?.to_string()))
        }).collect::<Option<_>>()?;
        (e["channel"] == "stable" && !parts.is_empty() && parts.len() <= 40 && parts.iter().map(|p| p.1).sum::<u64>() == size && size < 2_000_000_000)
            .then(|| Release { tag: tag.to_string(), size, sha256: sha256.to_string(), parts })
    };
    catalog["engines"].as_array()?.iter().filter_map(one).max_by_key(|r| version(&r.tag))
}

fn release() -> Result<Release, String> {
    let text = backend::text_at(&format!("{DOWNLOADS}/engine-catalog/catalog.json"))?;
    serde_json::from_str(&text).ok().as_ref().and_then(pick).ok_or_else(|| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string())
}

/// The newest release: its tag and the size of its archive.
pub fn latest() -> Result<(String, u64), String> {
    release().map(|r| (r.tag, r.size))
}

/// The folder under `at` that holds the engine: `at` itself or the one folder an archive wraps everything in.
fn unpacked_root(at: &Path) -> Option<PathBuf> {
    if at.join(EXE).is_file() {
        return Some(at.to_path_buf());
    }
    fs::read_dir(at).ok()?.flatten().map(|e| e.path()).find(|p| p.join(EXE).is_file())
}

/// What a package must hold to be started: the engine, its two scripts and its replacement shaders.
fn whole(fresh: &Path) -> Result<(), String> {
    let scripts = fresh.join("scripts");
    if !fresh.join(EXE).is_file() || !scripts.join(PLAY).is_file() || !scripts.join(PREPARE).is_file() || !fresh.join("shader-replace").is_dir() {
        return Err("Ce paquet de VIctory Bogdy est incomplet (moteur, scripts ou shader-replace manquants).".into());
    }
    Ok(())
}

/// Lays the package `fresh` as `<home>\bin`, the one before kept whole in `bin_avant_maj`.
fn lay(home: &Path, fresh: &Path, tag: &str, moved: bool) -> Result<(), String> {
    whole(fresh)?;
    let (bin, before) = (home.join("bin"), home.join("bin_avant_maj"));
    let _ = fs::remove_dir_all(&before);
    if bin.exists() {
        fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
    }
    let put = if moved { fs::rename(fresh, &bin).or_else(|_| backend::copy_dir(fresh, &bin)) } else { backend::copy_dir(fresh, &bin) };
    if let Err(e) = put {
        let _ = fs::remove_dir_all(&bin);
        let _ = fs::rename(&before, &bin);
        return Err(format!("VIctory Bogdy non installé : {e}"));
    }
    // What a run of its own launcher left beside the engine and is that launcher's: the game's folder it chose.
    let _ = fs::remove_file(bin.join("game-folder.txt"));
    fs::write(home.join("engine.txt"), format!("bogdy {tag}")).map_err(|e| e.to_string())
}

/// Installs the newest release, or updates to it: each part of the archive downloaded and checked
/// against the SHA-256 the catalogue names, the parts put together and the whole checked again,
/// then unpacked and swapped. Nothing of an install already there is touched before everything is
/// ready. `said` hears each step, and during the download the bytes got of how many. The tag.
pub fn install(root: &Path, mut said: impl FnMut(&str, u64, u64)) -> Result<String, String> {
    let new = release()?;
    let home = root.join("bogdy");
    let tmp = home.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| format!("VIctory Bogdy non installé : {e}"))?;
    let done = (|| {
        said("download", 0, new.size);
        let mut before = 0u64;
        let zip = tmp.join("bogdy.zip");
        let mut out = fs::File::create(&zip).map_err(|e| e.to_string())?;
        for (name, size, sha256) in &new.parts {
            let part = tmp.join("part");
            backend::fetch_watched(&format!("{DOWNLOADS}/{}/{name}", new.tag), &part, sha256, &mut |n| said("download", before + n, new.size), None)?;
            let mut from = fs::File::open(&part).map_err(|e| e.to_string())?;
            std::io::copy(&mut from, &mut out).map_err(|e| format!("VIctory Bogdy non installé : {e}"))?;
            let _ = fs::remove_file(&part);
            before += size;
        }
        drop(out);
        if !backend::file_sha256(&zip).is_some_and(|h| h.eq_ignore_ascii_case(&new.sha256)) {
            return Err("Archive différente de celle que le catalogue annonce : rien n'a été installé.".to_string());
        }
        said("unpack", 0, 0);
        let unpacked = Command::new(backend::system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(backend::CREATE_NO_WINDOW).status().is_ok_and(|s| s.success());
        if !unpacked {
            return Err("Archive illisible.".to_string());
        }
        let fresh = unpacked_root(&tmp.join("x")).ok_or("L'archive ne contient pas le moteur.")?;
        said("install", 0, 0);
        lay(&home, &fresh, &new.tag, true)
    })();
    let _ = fs::remove_dir_all(&tmp);
    done.map(|_| new.tag)
}

/// Takes the engine its own launcher installed on this PC: a copy, that launcher's files left as they are. The tag.
pub fn import(root: &Path) -> Result<String, String> {
    let (from, tag) = their_home().and_then(|h| theirs_in(&h)).ok_or("VIctory Bogdy n'est pas installé sur ce PC.")?;
    take(root, &from).map(|_| tag)
}

/// Its settings file before a first start: the engine writes it then, from the template its package
/// carries (`scripts\default-settings.ini`); the same template is put there so that its options can
/// be set without starting the game. Nothing when the file is there.
pub fn settings_ready(root: &Path) {
    let Some(home) = dir(root) else { return };
    let to = home.join("data").join(saves::TITLE);
    if !to.join("settings.ini").exists() && fs::create_dir_all(&to).is_ok() {
        let _ = fs::copy(home.join("bin").join("scripts").join("default-settings.ini"), to.join("settings.ini"));
    }
}

/// Its options as the engine itself describes them (`settings.schema.json`, written beside its
/// settings file at each start and carried in its package): every option with its label, what it
/// does and its values, whatever the settings file holds. That file may name only what was changed
/// (its own launcher writes it so), so an option it does not name is at `default`.
///
/// `section` says where the page puts each: `picture` (display, upscaling, image), `perf`, `game`,
/// `rt`, else the engine's own group (`textures`, `controller`, `untested`). `amd`: the values the
/// engine offers on a Radeon when it lists them apart.
pub fn settings(root: &Path, amd: bool) -> Option<Vec<backend::LarpSetting>> {
    let home = dir(root)?;
    let data = home.join("data").join(saves::TITLE);
    let schema = [data.join("settings.schema.json"), home.join("bin").join("scripts").join("settings.schema.json")].into_iter().find_map(|p| fs::read(p).ok())?;
    let schema: Value = serde_json::from_str(&String::from_utf8_lossy(&schema)).ok()?;
    let held = fs::read_to_string(data.join("settings.ini")).unwrap_or_default();
    Some(settings_of(&schema, &held, amd))
}

fn settings_of(schema: &Value, held: &str, amd: bool) -> Vec<backend::LarpSetting> {
    let now: HashMap<&str, &str> = held.lines().filter(|l| !l.trim_start().starts_with(';')).filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect();
    let words = |v: &Value| v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    let mut out = Vec::new();
    for s in schema["settings"].as_array().map(|a| a.as_slice()).unwrap_or_default() {
        let (Some(key), level) = (s["key"].as_str(), s["level"].as_str().unwrap_or("")) else { continue };
        if level == "hidden" || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let mut values = if amd && s["offers"]["amd"].is_array() { words(&s["offers"]["amd"]) } else { words(&s["values"]) };
        let told = s["type"].as_str() != Some("choice") || s["read_only"].as_bool() == Some(true);
        if told {
            values.clear();
        } else {
            values.retain(|v| v != "default");
            values.insert(0, "default".into());
        }
        let value = now.get(key).map_or(if told { "" } else { "default" }, |v| *v).to_string();
        // A value the file holds and the list does not name stays shown and choosable.
        if !told && !values.contains(&value) {
            values.push(value.clone());
        }
        let section = match s["group"].as_str().unwrap_or("") {
            "display" | "upscaling" | "image" => "picture",
            "performance" => "perf",
            "game" => "game",
            "ray_tracing" => "rt",
            "" => "untested",
            other => other,
        };
        let when = match s["apply"].as_str().unwrap_or("") {
            "live" => "now",
            "reset" => "reset",
            "restart" => "start",
            _ => "",
        };
        out.push(backend::LarpSetting {
            key: key.into(),
            section: section.into(),
            label: s["label"]["en"].as_str().unwrap_or(key).into(),
            about: s["about"]["en"].as_str().unwrap_or("").into(),
            values,
            value,
            when: when.into(),
        });
    }
    out
}

/// Writes one option in its settings file: its line when the file has it, else a new line in the
/// file's section the engine names for it (made when missing). Through a new file put in its place.
pub fn set_setting(root: &Path, amd: bool, key: &str, value: &str) -> Result<(), String> {
    let home = dir(root).ok_or("Moteur introuvable")?;
    let known = settings(root, amd).ok_or("Moteur introuvable")?;
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let data = home.join("data").join(saves::TITLE);
    let schema = [data.join("settings.schema.json"), home.join("bin").join("scripts").join("settings.schema.json")].into_iter().find_map(|p| fs::read(p).ok()).ok_or("Moteur introuvable")?;
    let schema: Value = serde_json::from_str(&String::from_utf8_lossy(&schema)).map_err(|e| e.to_string())?;
    let section = schema["settings"].as_array().and_then(|a| a.iter().find(|x| x["key"] == key)).and_then(|x| x["section"].as_str()).unwrap_or("picture").to_string();
    fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let path = data.join("settings.ini");
    let text = fs::read_to_string(&path).unwrap_or_default();
    let new = path.with_extension("ini.cta");
    fs::write(&new, written(&text, &section, key, value)).map_err(|e| e.to_string())?;
    fs::rename(&new, &path).map_err(|e| e.to_string())
}

/// `text` with `key = value`: in place of its line, else at the end of `[section]`, else in a new one.
fn written(text: &str, section: &str, key: &str, value: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let is = |l: &str| !l.trim_start().starts_with(';') && l.split_once('=').is_some_and(|(k, _)| k.trim() == key);
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let line = format!("{key} = {value}");
    if let Some(i) = lines.iter().position(|l| is(l)) {
        lines[i] = line;
    } else if let Some(head) = lines.iter().position(|l| l.trim() == format!("[{section}]")) {
        let end = lines.iter().enumerate().skip(head + 1).find(|(_, l)| l.trim_start().starts_with('[')).map_or(lines.len(), |(i, _)| i);
        let at = (head + 1..end).rev().find(|i| !lines[*i].trim().is_empty()).map_or(head + 1, |i| i + 1);
        lines.insert(at, line);
    } else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("[{section}]"));
        lines.push(line);
    }
    lines.join(nl) + nl
}

/// Once, for an engine taken from its own launcher: what the player has there comes along, a copy
/// each time and that launcher's files left as they are. Its saves when ours holds none; its
/// settings file in place of ours, ours kept beside (`settings.ini.avant_reprise`). Noted in
/// `adopted.txt` so that neither is done twice; the saves are tried again while they were not
/// brought and ours still holds no file (the engine makes empty folders at its first start).
/// What was brought this time (`saves`, `settings`).
fn adopt(home: &Path, theirs: Option<&Path>) -> Vec<&'static str> {
    let note = home.join("adopted.txt");
    let done = fs::read_to_string(&note).ok();
    let was = |w: &str| done.as_deref().is_some_and(|d| d.split_whitespace().any(|x| x == w));
    let Some(theirs) = theirs.map(|t| t.join("data").join(saves::TITLE)).filter(|t| t.is_dir() && !was("saves")) else { return Vec::new() };
    let ours = home.join("data").join(saves::TITLE);
    let mut brought = Vec::new();
    if fs::create_dir_all(&ours).is_ok() {
        fn holds_file(d: &Path) -> bool {
            fs::read_dir(d).is_ok_and(|r| r.flatten().any(|e| if e.path().is_dir() { holds_file(&e.path()) } else { true }))
        }
        let empty = |d: &Path| !holds_file(d);
        if !empty(&theirs.join("saves")) && empty(&ours.join("saves")) && backend::copy_dir(&theirs.join("saves"), &ours.join("saves")).is_ok() {
            brought.push("saves");
        }
        if done.is_none() && theirs.join("settings.ini").is_file() {
            let mine = ours.join("settings.ini");
            if mine.is_file() {
                let _ = fs::copy(&mine, ours.join("settings.ini.avant_reprise"));
            }
            if fs::copy(theirs.join("settings.ini"), &mine).is_ok() {
                brought.push("settings");
            }
        }
    }
    let mut all: Vec<&str> = done.as_deref().unwrap_or("").split_whitespace().collect();
    all.extend(brought.iter().copied());
    let _ = fs::write(note, all.join(" "));
    brought
}

/// [`adopt`] for the engine of the game's folder, from its own launcher's folder on this PC.
pub fn adopt_theirs(root: &Path) -> Vec<&'static str> {
    dir(root).map(|home| adopt(&home, their_home().as_deref())).unwrap_or_default()
}

/// Its mods folder, in its package.
pub fn mods_dir(root: &Path) -> PathBuf {
    root.join("bogdy").join("bin").join("mods")
}

/// The mods its package carries itself: no mods of the player's.
const OWN_MODS: [&str; 2] = ["vicehook.dll", "bogdymenu.asi"];

/// Whether a run keeps achievements: asked for, and no mod of the player's in its folder.
pub fn achievements_kept(root: &Path, s: &Settings) -> bool {
    s.display.get("larp_achievements").map(String::as_str) == Some("1")
        && crate::succes::others(&mods_dir(root)).iter().all(|n| OWN_MODS.contains(&n.to_ascii_lowercase().as_str()))
}

#[repr(C)]
struct ProcessEntry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut std::ffi::c_void;
    fn Process32FirstW(snapshot: *mut std::ffi::c_void, entry: *mut ProcessEntry) -> i32;
    fn Process32NextW(snapshot: *mut std::ffi::c_void, entry: *mut ProcessEntry) -> i32;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}

/// The engine the play script of process `shell` started: the game's own process, the one a menu
/// over the game holds, gives the keyboard back to and asks for pictures.
pub fn engine_of(shell: u32) -> Option<u32> {
    // SAFETY: a snapshot of the process list, read entry by entry into a struct of the size given, then closed.
    unsafe {
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap as isize == -1 {
            return None;
        }
        let mut e: ProcessEntry = std::mem::zeroed();
        e.size = std::mem::size_of::<ProcessEntry>() as u32;
        let mut found = None;
        let mut more = Process32FirstW(snap, &mut e);
        while more != 0 {
            let name = String::from_utf16_lossy(&e.exe[..e.exe.iter().position(|c| *c == 0).unwrap_or(e.exe.len())]);
            if e.parent == shell && name.eq_ignore_ascii_case(EXE) {
                found = Some(e.pid);
                break;
            }
            more = Process32NextW(snap, &mut e);
        }
        CloseHandle(snap);
        found
    }
}

/// PowerShell 7, which the engine's scripts need: the one on the PATH, else Microsoft's usual place.
fn pwsh() -> Option<PathBuf> {
    let on_path = std::env::var_os("PATH").into_iter().flat_map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).map(|d| d.join("pwsh.exe"));
    let usual = std::env::var_os("ProgramFiles").map(|p| PathBuf::from(p).join("PowerShell").join("7").join("pwsh.exe"));
    on_path.chain(usual).find(|p| p.is_absolute() && p.is_file())
}

/// The shader cache: the one its own launcher filled on this PC when it holds something, ours otherwise.
fn cache_dir(home: &Path, theirs: Option<&Path>) -> PathBuf {
    theirs.map(|t| t.join("bogdy-cache")).filter(|c| fs::read_dir(c.join("shaders")).is_ok_and(|mut d| d.next().is_some())).unwrap_or_else(|| home.join("cache"))
}

/// The shader cache a run of ours reads ([`cache_dir`]), for a start made by another program (`virage.rs`).
pub(crate) fn run_cache(root: &Path) -> Option<PathBuf> {
    dir(root).map(|home| cache_dir(&home, their_home().as_deref()))
}

/// The shader cache a run reads when it is the one its own launcher filled, outside the game's
/// folder: where it is and what it takes. None when the engine is not here or reads ours.
pub fn cache_outside(root: &Path) -> Option<(PathBuf, u64)> {
    let home = dir(root)?;
    let cache = cache_dir(&home, their_home().as_deref());
    (!cache.starts_with(&home)).then(|| { let size = crate::storage::measure(&cache).0; (cache, size) })
}

/// One of the package's scripts run by PowerShell 7 with the folders named to it, nothing inherited
/// of another engine's environment.
fn script_command(root: &Path, game: &Path, script: &str, pwsh: &Path, theirs: Option<&Path>) -> Result<Command, String> {
    let home = dir(root).ok_or("Moteur VIctory Bogdy introuvable (bogdy\\bin\\victory-amd.exe)")?;
    let bin = home.join("bin");
    whole(&bin)?;
    let folder = game.parent().ok_or("Exe du jeu introuvable")?;
    let (data, logs, cache) = (home.join("data"), home.join("logs"), cache_dir(&home, theirs));
    for d in [&data, &logs, &cache] {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let mut cmd = Command::new(pwsh);
    cmd.current_dir(&bin);
    for (k, _) in std::env::vars() {
        if ["LARP_", "VICTORY_", "BOGDY_"].iter().any(|p| k.starts_with(p)) {
            cmd.env_remove(k);
        }
    }
    cmd.env("NO_COLOR", "1");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]).arg(bin.join("scripts").join(script));
    cmd.arg("-GameDirectory").arg(folder).arg("-DataDirectory").arg(&data).arg("-CacheDirectory").arg(&cache).arg("-LogDirectory").arg(&logs);
    Ok(cmd)
}

fn game(root: &Path) -> Result<PathBuf, String> {
    let (game, ok) = backend::game_exe(root);
    game.filter(|_| ok).map(PathBuf::from).ok_or_else(|| "Exe du jeu introuvable".to_string())
}

const NO_PWSH: &str = "VIctory Bogdy a besoin de PowerShell 7, absent de ce PC : installe-le depuis le Microsoft Store (« PowerShell »), puis relance.";

/// Starts the game with VIctory Bogdy, what its script says in `<bogdy>\logs\play.log` (the engine's
/// own log is beside it, named by the script). The process is the script's: it ends when the game
/// does, with the engine's exit code. The log's path is returned.
pub fn launch(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    // The controller options chosen in the launcher that it keeps in its settings file (`pad_options`):
    // written through the same writer as its other options, before the start reads the file.
    let held = backend::engine_settings(root, "bogdy");
    for (key, value) in crate::pad_options::file("bogdy", &s.display) {
        if !held.iter().any(|h| h.key == key && h.value == value) {
            let _ = backend::set_engine_setting(root, "bogdy", key, &value);
        }
    }
    let mut cmd = script_command(root, &game(root)?, PLAY, &pwsh().ok_or(NO_PWSH)?, their_home().as_deref())?;
    cmd.args(["-Console", if s.console == "series-s" { "series-s" } else { "series-x" }]);
    // The achievements, when asked for: our file in its mods folder keeps them in the file the engines
    // share (the script's variables go on to the engine it starts); taken out of the folder otherwise.
    // A frame on demand for the launcher's pictures, taken before the engine's panels are drawn
    // (`capture.rs`): its capture folder, and frames at full size. Its scripts let both through.
    let frames = crate::capture::frames_start(root);
    cmd.env("BOGDY_CAPTURE", &frames).env("BOGDY_CAPTURE_FULLRES", "1");
    if let Some(file) = crate::succes::ready_in(&mods_dir(root), achievements_kept(root, s), root)? {
        cmd.env(crate::succes::WHERE, file);
        cmd.env(crate::succes::PHOTO_DIR, crate::capture::dir(root));
        if s.display.get("shot_game").map(String::as_str) == Some("0") {
            cmd.env(crate::succes::PHOTO_GAME, "0");
        } else {
            // The game's own photos: our file asks the engine for such a frame too.
            cmd.env("CTA_PHOTO_NOW", &frames);
        }
    }
    let logs = root.join("bogdy").join("logs");
    let log = logs.join("play.log");
    backend::keep_logs(&logs);
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(out).stderr(err);
    cmd.creation_flags(backend::CREATE_NO_WINDOW);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

/// The newest file of `logs` whose name ends with `ending`, made since `since`.
fn newest(logs: &Path, ending: &str, since: std::time::SystemTime) -> Option<PathBuf> {
    fs::read_dir(logs).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(ending))
        .filter_map(|e| e.metadata().ok().and_then(|m| m.modified().ok()).filter(|t| *t >= since).map(|t| (t, e.path())))
        .max_by_key(|(t, _)| *t).map(|(_, p)| p)
}

/// Prepares the game's shaders and pipelines without the game, by the package's own script. The
/// engine's lines go to a file the script names (`*-prepare.log.stdout.log`), not to the script's
/// output: that file is read as it grows, each whole line given to `said` (they are Vodka's:
/// `PROGRESS <done>/<total>`, then `prepared <n>/<total> shaders (...)`). `started` is given the
/// script's process id. The exit code once it has ended (`None` when it was killed).
pub fn prepare(root: &Path, started: impl FnOnce(u32), mut said: impl FnMut(&str)) -> Result<Option<i32>, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut cmd = script_command(root, &game(root)?, PREPARE, &pwsh().ok_or(NO_PWSH)?, their_home().as_deref())?;
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(backend::CREATE_NO_WINDOW);
    let logs = root.join("bogdy").join("logs");
    let since = std::time::SystemTime::now() - std::time::Duration::from_secs(2);
    let mut child = cmd.spawn().map_err(|e| format!("Préparation des shaders impossible : {e}"))?;
    started(child.id());
    let (mut at, mut rest) = (0u64, String::new());
    let mut read = |last: bool, said: &mut dyn FnMut(&str)| {
        let Some(mut f) = newest(&logs, "-prepare.log.stdout.log", since).and_then(|p| fs::File::open(p).ok()) else { return };
        let mut fresh = Vec::new();
        if f.seek(SeekFrom::Start(at)).is_ok() && f.read_to_end(&mut fresh).is_ok() {
            at += fresh.len() as u64;
            rest.push_str(&String::from_utf8_lossy(&fresh));
            while let Some(end) = rest.find('\n') {
                said(rest[..end].trim_end_matches('\r'));
                rest.drain(..=end);
            }
            if last && !rest.trim().is_empty() {
                said(rest.trim());
            }
        }
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                read(true, &mut said);
                return Ok(status.code());
            }
            Ok(None) => read(false, &mut said),
            Err(e) => return Err(format!("Préparation des shaders impossible : {e}")),
        }
        std::thread::sleep(std::time::Duration::from_millis(400));
    }
}

fn prepared_file(root: &Path) -> PathBuf {
    root.join("bogdy").join("prepared.json")
}

/// Keeps what a preparation that ended well did, with the engine's version, for [`prepared`] to tell later.
pub fn prepared_keep(root: &Path, (shaders, total, pipelines): (u64, u64, u64)) {
    let _ = fs::write(prepared_file(root), serde_json::json!({"tag": installed(root), "mode": "full", "shaders": shaders, "total": total, "pipelines": pipelines}).to_string());
}

/// The last preparation of ours that ended well, while the version installed is still the one that made it.
pub fn prepared(root: &Path) -> Option<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(prepared_file(root)).ok()?).ok()?;
    let tag = installed(root);
    (!tag.is_empty() && v["tag"] == tag.as_str() && v["shaders"].as_u64().is_some_and(|n| n > 0)).then_some(v)
}

/// Removes VIctory Bogdy from the game's folder: the engine, our cache, its logs, its settings and
/// its saves; what its own launcher keeps elsewhere on the PC is never touched. With `keep_saves`
/// its saves are first kept as a copy of the launcher's, and nothing is removed when that copy
/// fails. Refused when the folder is reached through a link or is not inside the game's folder.
pub fn remove(root: &Path, keep_saves: bool) -> Result<Option<String>, String> {
    let (home, going) = (root.join("bogdy"), root.join(".bogdy-retire"));
    if saves::inside(root, &going).is_ok() && fs::symlink_metadata(&going).is_ok_and(|m| m.is_dir()) {
        let _ = fs::remove_dir_all(&going);
    }
    let Ok(md) = fs::symlink_metadata(&home) else { return Ok(None) };
    if saves::inside(root, &home).is_err() || !md.is_dir() {
        return Err(format!("Suppression refusée : {}", home.display()));
    }
    let kept = if keep_saves { saves::keep_copy_of(root, "bogdy")? } else { None };
    fs::rename(&home, &going).map_err(|e| format!("VIctory Bogdy non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    fs::remove_dir_all(&going).map_err(|e| format!("VIctory Bogdy non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-bogdy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn fresh_named(base: &Path, name: &str) -> PathBuf {
        let d = base.join(name);
        if !d.exists() {
            package(&d);
        }
        d
    }

    fn package(at: &Path) {
        fs::create_dir_all(at.join("scripts")).unwrap();
        fs::create_dir_all(at.join("shader-replace")).unwrap();
        for f in [EXE.to_string(), format!("scripts\\{PLAY}"), format!("scripts\\{PREPARE}"), "NOTICE.md".to_string(), "game-folder.txt".to_string()] {
            fs::write(at.join(f), b"x").unwrap();
        }
    }

    #[test]
    fn the_catalogue_gives_its_newest_stable_release_only_when_described_whole() {
        let sha = "a".repeat(64);
        let entry = |tag: &str, channel: Option<&str>, parts: serde_json::Value, size: u64| {
            let mut e = json!({"tag": tag, "zip_name": format!("bogdy-{tag}.zip"), "zip_sha256": sha, "zip_size": size, "parts": parts});
            if let Some(c) = channel {
                e["channel"] = json!(c);
            }
            e
        };
        let parts = |tag: &str| json!([{"name": format!("bogdy-{tag}.zip.001"), "size": 10, "sha256": sha}, {"name": format!("bogdy-{tag}.zip.002"), "size": 5, "sha256": sha}]);
        let cat = json!({"schema": 1, "engines": [
            entry("v2.4.0", None, parts("v2.4.0"), 15),
            entry("v2.7.0", Some("stable"), parts("v2.7.0"), 15),
            entry("v3.0.0", Some("stable"), parts("v3.0.0"), 15),
            entry("v2.10.0", Some("stable"), parts("v2.10.0"), 15),
            entry("v9.0.0", Some("beta"), parts("v9.0.0"), 15),
            entry("v8.0.0", Some("stable"), parts("v8.0.0"), 16),
            entry("v7.0.0", Some("stable"), json!([{"name": "..\\evil.zip.001", "size": 15, "sha256": sha}]), 15),
            entry("v6.0.0", Some("stable"), json!([{"name": "other.zip.001", "size": 15, "sha256": sha}]), 15),
            entry("v5.0.0", Some("stable"), json!([{"name": "bogdy-v5.0.0.zip.001", "size": 15, "sha256": "zz"}]), 15),
            entry("../v4", Some("stable"), parts("v4"), 15),
        ]});
        let r = pick(&cat).expect("a release");
        assert_eq!((r.tag.as_str(), r.size, r.parts.len(), r.parts[1].0.as_str()), ("v3.0.0", 15, 2, "bogdy-v3.0.0.zip.002"));
        assert_eq!(pick(&json!({"engines": []})), None);
        assert_eq!(pick(&json!("nothing")), None);
    }

    #[test]
    fn the_engine_of_its_own_launcher_is_found_and_imported_as_a_copy() {
        let base = temp("import");
        let (home, root) = (base.join("theirs"), base.join("game"));
        let versions = home.join("launcher").join("versions");
        for tag in ["v2.7.0", "v3.0.0", "v2.10.0"] {
            package(&versions.join(tag));
        }
        fs::create_dir_all(versions.join("v9.9.9")).unwrap();
        assert_eq!(theirs_in(&home).unwrap().1, "v3.0.0", "the newest whole one without a selection");
        fs::write(home.join("launcher").join("config.json"), r#"{"selected":"v2.7.0"}"#).unwrap();
        assert_eq!(theirs_in(&home).unwrap().1, "v2.7.0", "the one their launcher has selected");
        fs::write(home.join("launcher").join("config.json"), r#"{"selected":"v9.9.9"}"#).unwrap();
        assert_eq!(theirs_in(&home).unwrap().1, "v3.0.0", "a selection that is not whole is passed over");
        assert!(theirs_in(&base.join("nowhere")).is_none());

        assert!(dir(&root).is_none() && installed(&root).is_empty());
        let (from, tag) = theirs_in(&home).unwrap();
        lay(&root.join("bogdy"), &from, &tag, false).unwrap();
        assert_eq!(installed(&root), "v3.0.0");
        let bin = dir(&root).unwrap().join("bin");
        assert!(bin.join("NOTICE.md").is_file() && !bin.join("game-folder.txt").exists(), "its notices come along, their launcher's note does not");
        assert!(from.join(EXE).is_file() && from.join("game-folder.txt").is_file(), "their files are left as they are");
        // An update keeps the one before, and an incomplete package changes nothing.
        let fresh = base.join("fresh");
        package(&fresh);
        lay(&root.join("bogdy"), &fresh, "v3.1.0", true).unwrap();
        assert!(installed(&root) == "v3.1.0" && root.join("bogdy").join("bin_avant_maj").join(EXE).is_file() && !fresh.exists());
        let broken = base.join("broken");
        fs::create_dir_all(&broken).unwrap();
        fs::write(broken.join(EXE), b"x").unwrap();
        assert!(lay(&root.join("bogdy"), &broken, "v3.2.0", true).is_err());
        assert_eq!(installed(&root), "v3.1.0");
        // A folder the player names says its version by its start script, else by its name.
        fs::write(fresh_named(&base, "anything").join("scripts").join(PLAY), "Write-Host \"BY BOGDY 6 PC EDITION (V3.4.1): Xbox\"").unwrap();
        assert_eq!((tag_of(&base.join("anything")), tag_of(&fresh_named(&base, "v2.9.0")), tag_of(&fresh_named(&base, "stuff"))), ("v3.4.1".to_string(), "v2.9.0".to_string(), String::new()));
        take(&root, &base.join("anything")).unwrap();
        assert!(installed(&root) == "v3.4.1" && base.join("anything").join(EXE).is_file());
        assert!(take(&root, &root.join("bogdy").join("bin")).is_err(), "its own folder is not taken from itself");
        fs::write(root.join("bogdy").join("engine.txt"), "bogdy ..\\x").unwrap();
        assert!(installed(&root).is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn it_is_started_and_prepared_by_its_own_scripts_with_our_folders() {
        let base = temp("start");
        let (root, theirs) = (base.join("game"), base.join("theirs"));
        package(&root.join("bogdy").join("bin"));
        let game = base.join("dump").join("game_scarlett_master.exe");
        let pwsh = base.join("pwsh.exe");
        let args = |cmd: &Command| cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let cmd = script_command(&root, &game, PLAY, &pwsh, Some(&theirs)).unwrap();
        let a = args(&cmd);
        let home = root.join("bogdy");
        let s = |p: PathBuf| p.to_string_lossy().into_owned();
        assert_eq!(a[..5], ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]);
        assert_eq!(a[5..], [s(home.join("bin").join("scripts").join(PLAY)), "-GameDirectory".into(), s(base.join("dump")), "-DataDirectory".into(), s(home.join("data")),
            "-CacheDirectory".into(), s(home.join("cache")), "-LogDirectory".into(), s(home.join("logs"))]);
        assert!(home.join("data").is_dir() && home.join("logs").is_dir());
        // The cache their launcher filled is used once it holds shaders.
        fs::create_dir_all(theirs.join("bogdy-cache").join("shaders")).unwrap();
        assert_eq!(cache_dir(&home, Some(&theirs)), home.join("cache"));
        fs::write(theirs.join("bogdy-cache").join("shaders").join("a"), b"x").unwrap();
        assert_eq!(cache_dir(&home, Some(&theirs)), theirs.join("bogdy-cache"));
        assert!(args(&script_command(&root, &game, PREPARE, &pwsh, Some(&theirs)).unwrap()).contains(&s(theirs.join("bogdy-cache"))));
        // What the player had with its own launcher comes along once: saves into an empty place, settings in place of ours.
        let (their_data, our_data) = (theirs.join("data").join(saves::TITLE), home.join("data").join(saves::TITLE));
        fs::create_dir_all(their_data.join("saves").join("0009")).unwrap();
        fs::write(their_data.join("saves").join("0009").join("a"), b"save").unwrap();
        fs::write(their_data.join("settings.ini"), b"theirs").unwrap();
        fs::write(home.join("bin").join("scripts").join("default-settings.ini"), b"template").unwrap();
        settings_ready(&root);
        assert_eq!(fs::read(our_data.join("settings.ini")).unwrap(), b"template");
        assert_eq!(adopt(&home, Some(&theirs)), ["saves", "settings"]);
        assert_eq!((fs::read(our_data.join("saves").join("0009").join("a")).unwrap(), fs::read(our_data.join("settings.ini")).unwrap(), fs::read(our_data.join("settings.ini.avant_reprise")).unwrap()), (b"save".to_vec(), b"theirs".to_vec(), b"template".to_vec()));
        fs::write(our_data.join("settings.ini"), b"mine now").unwrap();
        assert!(adopt(&home, Some(&theirs)).is_empty() && fs::read(our_data.join("settings.ini")).unwrap() == b"mine now", "never twice");
        // Saves not brought the first time (only the settings noted): tried again over the empty folders the engine made, the settings left alone.
        fs::remove_dir_all(our_data.join("saves")).unwrap();
        fs::create_dir_all(our_data.join("saves").join("0009").join("x")).unwrap();
        fs::write(home.join("adopted.txt"), "settings").unwrap();
        assert_eq!(adopt(&home, Some(&theirs)), ["saves"]);
        assert!(our_data.join("saves").join("0009").join("a").is_file() && fs::read(our_data.join("settings.ini")).unwrap() == b"mine now" && fs::read_to_string(home.join("adopted.txt")).unwrap() == "settings saves");
        assert!(their_data.join("saves").join("0009").join("a").is_file());
        // Its options come from its own description, whatever the settings file names; a change is written where the engine reads it.
        let schema = json!({"settings": [
            {"key": "frame_rate", "group": "performance", "section": "picture", "label": {"en": "Frame-rate cap"}, "about": {"en": "Frames."}, "type": "choice", "values": ["30", "60", "120"], "apply": "live", "level": "basic"},
            {"key": "upscaler", "group": "upscaling", "section": "picture", "label": {"en": "Upscaler"}, "about": {"en": "U."}, "type": "choice", "values": ["off", "dlss", "fsr"], "offers": {"amd": ["off", "fsr"]}, "apply": "restart", "level": "basic"},
            {"key": "pad_a", "group": "controller", "section": "controller", "label": {"en": "Gamepad A"}, "about": {"en": "P."}, "type": "choice", "values": ["A", "B"], "apply": "live", "level": "expert"},
            {"key": "kept_mips", "group": "textures", "section": "textures", "label": {"en": "Kept"}, "about": {"en": "K."}, "type": "info", "values": [], "read_only": true, "apply": "live", "level": "basic"},
            {"key": "secret", "group": "game", "section": "picture", "label": {"en": "S"}, "about": {"en": "S"}, "type": "choice", "values": ["a"], "apply": "live", "level": "hidden"}]});
        fs::write(our_data.join("settings.schema.json"), schema.to_string()).unwrap();
        fs::write(our_data.join("settings.ini"), "[picture]\nframe_rate = 144\nother = 1\n").unwrap();
        let list = settings(&root, true).unwrap();
        let of = |k: &str| list.iter().find(|s| s.key == k).map(|s| (s.section.clone(), s.values.join(","), s.value.clone(), s.when.clone()));
        assert_eq!(list.len(), 4);
        assert_eq!(of("frame_rate"), Some(("perf".into(), "default,30,60,120,144".into(), "144".into(), "now".into())));
        assert_eq!(of("upscaler"), Some(("picture".into(), "default,off,fsr".into(), "default".into(), "start".into())));
        assert_eq!(of("kept_mips").map(|x| x.1), Some(String::new()));
        assert_eq!(settings(&root, false).unwrap().iter().find(|s| s.key == "upscaler").unwrap().values.join(","), "default,off,dlss,fsr");
        set_setting(&root, true, "frame_rate", "60").unwrap();
        set_setting(&root, true, "upscaler", "fsr").unwrap();
        set_setting(&root, true, "pad_a", "B").unwrap();
        assert_eq!(fs::read_to_string(our_data.join("settings.ini")).unwrap(), "[picture]\nframe_rate = 60\nother = 1\nupscaler = fsr\n\n[controller]\npad_a = B\n");
        assert!(set_setting(&root, true, "upscaler", "dlss").is_err() && set_setting(&root, true, "kept_mips", "1").is_err() && set_setting(&root, true, "secret", "a").is_err());
        fs::remove_file(our_data.join("settings.schema.json")).unwrap();
        // Achievements: kept when asked for and only the package's own mods are there.
        let asked = |v: &str| { let mut s = Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: Default::default(), display: Default::default() }; s.display.insert("larp_achievements".into(), v.into()); s };
        fs::create_dir_all(mods_dir(&root)).unwrap();
        fs::write(mods_dir(&root).join("ViceHook.dll"), b"x").unwrap();
        fs::write(mods_dir(&root).join("BogdyMenu.asi"), b"x").unwrap();
        assert!(achievements_kept(&root, &asked("1")) && !achievements_kept(&root, &asked("0")));
        fs::write(mods_dir(&root).join("trainer.asi"), b"x").unwrap();
        assert!(!achievements_kept(&root, &asked("1")));
        fs::remove_file(mods_dir(&root).join("trainer.asi")).unwrap();
        assert_eq!(engine_of(std::process::id()), None);
        fs::remove_dir_all(home.join("bin").join("shader-replace")).unwrap();
        assert!(script_command(&root, &game, PLAY, &pwsh, None).is_err(), "an incomplete engine is not started");
        assert!(script_command(&base.join("none"), &game, PLAY, &pwsh, None).is_err());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_log_file_is_picked_by_its_ending_and_its_age() {
        let logs = temp("logs");
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(5);
        fs::write(logs.join("1-prepare.log.stdout.log"), b"a").unwrap();
        fs::write(logs.join("2-runtime.log.stdout.log"), b"b").unwrap();
        assert_eq!(newest(&logs, "-prepare.log.stdout.log", old), Some(logs.join("1-prepare.log.stdout.log")));
        assert_eq!(newest(&logs, "-prepare.log.stdout.log", std::time::SystemTime::now() + std::time::Duration::from_secs(60)), None);
        let _ = fs::remove_dir_all(&logs);
    }
}
