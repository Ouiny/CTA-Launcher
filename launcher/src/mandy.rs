//! Mandy (git.leonida.now/leonida/mandy), a fourth engine beside Larp, Vodka and VIctory Bogdy:
//! `leonida.exe`, published by other people under the GPL-3.0, taken as they publish it. Only its
//! engine is used; its own launcher (`mandy-launcher.exe`) is left out.
//!
//! It lives in `<root>\mandy`, laid out as the others: `bin` (the engine and the files beside it:
//! its runtimes `D3D12`, `fsr`, `SDL3.dll`, its `pipeline-recipes.bin`, its licences, and `mods`,
//! the folder it loads `.dll` and `.asi` files from), `data` (the folder that holds `<title>`: its
//! settings, its saves, its `controls.ini`), `cache` (its shaders and pipelines, unless the cache
//! of its own launcher is used, see [`cache_dir`]), `logs`, and `engine.txt` (the version installed).
//!
//! It is started as its own launcher starts it (`launcher/src-tauri/src/process.rs` of Mandy
//! 2.1.2): `leonida.exe run <game exe> --execute --console <console> --`, the folders named by
//! `LEONIDA_*` variables, nothing of another engine's environment inherited. Its shaders are
//! prepared by `leonida.exe first-start <game exe>`, which says how far it is in `@progress`
//! lines (`apps/leonida/src/launcher_contract.rs`).
//!
//! Its releases are told by its Forgejo (GitHub when that cannot be reached), the archive
//! `mandy-win64.zip` checked against the `SHA256SUMS.txt` of the same release before anything
//! is unpacked (as its own updater does, `launcher/src-tauri/src/updater.rs`).

use crate::backend::{self, Settings};
use crate::saves;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Its engine, and its own launcher, which is never taken.
const EXE: &str = "leonida.exe";
const LAUNCHER: &str = "mandy-launcher.exe";
/// Its own launcher's folder under `%APPDATA%` (its Tauri identifier).
const THEIRS: &str = "app.mandy.launcher";
/// Its releases: the newest one's description, from its Forgejo first, from GitHub when that cannot be reached.
const LATEST: [&str; 2] = ["https://clearfieldswimming.com/api/v1/repos/leonida/mandy/releases/latest", "https://api.github.com/repos/MandyFR/mandy/releases/latest"];
/// Its last releases with their texts, on GitHub (its Forgejo's robots.txt closes `/api/`).
pub(crate) const RELEASES: &str = "https://api.github.com/repos/MandyFR/mandy/releases?per_page=50";
/// The archive of a release and the file that holds its SHA-256.
const ZIP: &str = "mandy-win64.zip";
const SUMS: &str = "SHA256SUMS.txt";
/// The largest archive taken (its own updater's bound).
const MAX_ZIP: u64 = 256 * 1024 * 1024;
/// What its release archive may hold, by name at its top (its own updater's list); a folder ends with `/`.
const IN_ZIP: [&str; 14] = [
    "mandy.exe", "leonida.exe", "mandy-launcher.exe", "LICENSE", "README.md", "vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll",
    "pipeline-recipes.bin", "CHANGELOG.md", "scripts/", "licenses/", "shader-replace/", "LICENSE.txt",
];
/// What the engine needs beside it that its release archive does not carry (its own launcher downloads
/// them: `runtimes.rs`, `agility.rs`), kept from the engine before an update.
const RUNTIMES: [&str; 9] = ["D3D12", "fsr", "dlss", "dlssnr", "dlss-nr-compat", "streamline", "xess", "mfg", "SDL3.dll"];
/// Above this, the shader cache its own launcher filled is used where it is rather than copied.
const COPY_MOST: u64 = 1024 * 1024 * 1024;

/// The engine's folder in the game's, when the engine is there.
pub fn dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("mandy");
    d.join("bin").join(EXE).is_file().then_some(d)
}

/// The version installed, as an install or an import of ours noted it (`engine.txt`). Empty for none.
pub fn installed(root: &Path) -> String {
    let text = fs::read_to_string(root.join("mandy").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    match (words.next(), words.next()) {
        (Some("mandy"), Some(tag)) if tag_ok(tag) && dir(root).is_some() => tag.to_string(),
        _ => String::new(),
    }
}

/// A version as its releases write their tags: `v` and three numbers or fewer.
fn tag_ok(tag: &str) -> bool {
    tag.len() <= 20 && tag.strip_prefix('v').is_some_and(|v| !v.is_empty() && v.split('.').count() <= 4 && v.split('.').all(|n| !n.is_empty() && n.len() <= 5 && n.bytes().all(|b| b.is_ascii_digit())))
}

/// A version written as its tags and its programs write it (`v2.1.2`, `2.1.2`), as a tag; None for anything else.
fn tag_of(version: &str) -> Option<String> {
    let t = format!("v{}", version.trim().trim_start_matches(['v', 'V']));
    tag_ok(&t).then_some(t)
}

fn version(tag: &str) -> Vec<u32> {
    tag.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Whether `latest` is a newer version than `have` (none installed: any is).
pub fn newer(latest: &str, have: &str) -> bool {
    tag_ok(latest) && (!tag_ok(have) || version(latest) > version(have))
}

/// The version a program's own resources name (its `FileVersion`), read from its bytes: the
/// UTF-16 text after the key, as Windows lays a version block out. None when it names none.
fn file_version(exe: &[u8]) -> Option<String> {
    let key: Vec<u8> = "FileVersion\0".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let at = exe.windows(key.len()).position(|w| w == key.as_slice())? + key.len();
    // The value starts on the next 32-bit boundary of the block; reading from the next character that is not 0 is the same here.
    let mut i = at;
    while i + 1 < exe.len() && exe[i] == 0 && exe[i + 1] == 0 && i < at + 8 {
        i += 2;
    }
    let mut out = String::new();
    while i + 1 < exe.len() && out.len() < 24 {
        let u = u16::from_le_bytes([exe[i], exe[i + 1]]);
        if u == 0 {
            break;
        }
        out.push(char::from_u32(u as u32)?);
        i += 2;
    }
    tag_of(&out)
}

/// The version the engine named in a log: its first line says `... leonida build <version>`. The last one said.
fn build_in(log: &str) -> Option<String> {
    log.lines().rev().find_map(|l| {
        let rest = &l[l.find("leonida build ")? + "leonida build ".len()..];
        tag_of(rest.split_whitespace().next()?)
    })
}

/// Where its own launcher keeps what it has on this PC (`%APPDATA%\app.mandy.launcher`).
fn their_home() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(THEIRS)).filter(|p| p.is_dir())
}

/// What its own launcher installed on this PC, as its settings say it (`launcher-config.json`).
#[derive(Debug, PartialEq, Clone)]
pub struct Theirs {
    /// The folder of `leonida.exe`.
    pub bin: PathBuf,
    /// The folder that holds `<title>` (its settings, its saves).
    pub data: PathBuf,
    /// Its shader cache.
    pub cache: PathBuf,
}

/// Its install from its own launcher's settings (`config`, under `home`): the engine it names
/// (`paths.leonidaExe`, else `installDir`), else the place it installs to by default
/// (`<system drive>\Mandy`); its data and cache folders as named, else where it puts them.
pub(crate) fn theirs_of(config: &Value, home: &Path, system_drive: Option<&Path>) -> Option<Theirs> {
    let named = |v: &Value| v.as_str().filter(|s| !s.trim().is_empty()).map(PathBuf::from);
    let bin = named(&config["paths"]["leonidaExe"]).and_then(|e| e.parent().map(Path::to_path_buf))
        .into_iter()
        .chain(named(&config["installDir"]))
        .chain(system_drive.map(|d| d.join("Mandy")))
        .find(|d| d.join(EXE).is_file())?;
    let data = named(&config["paths"]["dataDir"]).unwrap_or_else(|| home.join("data"));
    let cache = named(&config["paths"]["cacheDir"]).unwrap_or_else(|| home.join("cache"));
    Some(Theirs { bin, data, cache })
}

/// Its install on this PC by its own launcher. Reads only.
pub fn theirs() -> Option<Theirs> {
    let home = their_home();
    let config = home.as_ref().and_then(|h| fs::read_to_string(h.join("launcher-config.json")).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let drive = std::env::var_os("SystemDrive").map(|d| PathBuf::from(format!("{}\\", d.to_string_lossy())));
    theirs_of(&config, home.as_deref().unwrap_or(Path::new("")), drive.as_deref()).filter(|t| home.is_some() || t.bin.join(LAUNCHER).is_file())
}

/// The version of an install: what its own launcher's program names itself, else what its log last said.
pub(crate) fn version_of(bin: &Path, home: Option<&Path>) -> String {
    launcher_version(&bin.join(LAUNCHER))
        .or_else(|| home.and_then(|h| fs::read(h.join("logs").join("launcher.log")).ok()).and_then(|b| build_in(&String::from_utf8_lossy(&b))))
        .unwrap_or_default()
}

/// The version its own launcher's program names, read once for each state of the file (it is some 20 MB, and the
/// page asks for the engines often).
fn launcher_version(exe: &Path) -> Option<String> {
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
    let v = fs::read(exe).ok().and_then(|b| file_version(&b));
    *seen = Some((exe.to_path_buf(), size, at, v.clone()));
    v
}

/// What an engine folder must hold to be started.
fn whole(fresh: &Path) -> Result<(), String> {
    if !fresh.join(EXE).is_file() {
        return Err("Ce dossier ne contient pas le moteur de Mandy (leonida.exe).".into());
    }
    Ok(())
}

/// Copies an engine folder, its own launcher and what that launcher leaves beside it left out.
fn copy_engine(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.eq_ignore_ascii_case(LAUNCHER) || name.eq_ignore_ascii_case("logs") || name.eq_ignore_ascii_case("webview") {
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

/// Lays the engine folder `fresh` as `<home>\bin`, the one before kept whole in `bin_avant_maj`;
/// what the engine needs that `fresh` lacks (its runtimes, the player's mods) taken from the one
/// before, else from `extra`. `moved`: `fresh` is ours to move rather than copy.
fn lay(home: &Path, fresh: &Path, tag: &str, moved: bool, extra: Option<&Path>) -> Result<(), String> {
    whole(fresh)?;
    fs::create_dir_all(home).map_err(|e| format!("Mandy non installé : {e}"))?;
    let (bin, before) = (home.join("bin"), home.join("bin_avant_maj"));
    let _ = fs::remove_dir_all(&before);
    if bin.exists() {
        fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
    }
    let put = if moved { fs::rename(fresh, &bin).or_else(|_| copy_engine(fresh, &bin)) } else { copy_engine(fresh, &bin) };
    if let Err(e) = put {
        let _ = fs::remove_dir_all(&bin);
        let _ = fs::rename(&before, &bin);
        return Err(format!("Mandy non installé : {e}"));
    }
    for name in RUNTIMES.iter().copied().chain(["mods"]) {
        if bin.join(name).exists() {
            continue;
        }
        if let Some(from) = [before.as_path()].into_iter().chain(extra).map(|d| d.join(name)).find(|p| p.exists()) {
            let _ = if from.is_dir() { backend::copy_dir(&from, &bin.join(name)) } else { fs::copy(&from, bin.join(name)).map(|_| ()) };
        }
    }
    // What the player's mods put beside the engine (a loader, its plugins, their settings): all that the
    // engine before held at its top and no release does.
    for e in fs::read_dir(&before).into_iter().flatten().flatten() {
        let (name, from) = (e.file_name().to_string_lossy().to_string(), e.path());
        let ours = of_release(&name, from.is_dir()) || ["native", "linux", "logs", "webview"].iter().any(|n| name.eq_ignore_ascii_case(n)) || name.eq_ignore_ascii_case(LAUNCHER);
        // (A loader's scripts lie in the release's own `scripts` folder: those come along one by one.)
        if name.eq_ignore_ascii_case("scripts") && from.is_dir() {
            for s in fs::read_dir(&from).into_iter().flatten().flatten() {
                let (n, to) = (s.file_name().to_string_lossy().to_string(), bin.join("scripts").join(s.file_name()));
                if !n.eq_ignore_ascii_case("native") && !to.exists() && fs::create_dir_all(bin.join("scripts")).is_ok() {
                    let _ = if s.path().is_dir() { backend::copy_dir(&s.path(), &to) } else { fs::copy(s.path(), &to).map(|_| ()) };
                }
            }
            continue;
        }
        if ours || bin.join(&name).exists() {
            continue;
        }
        let _ = if from.is_dir() { backend::copy_dir(&from, &bin.join(&name)) } else { fs::copy(&from, bin.join(&name)).map(|_| ()) };
    }
    fs::write(home.join("engine.txt"), format!("mandy {}", if tag.is_empty() { "?" } else { tag })).map_err(|e| e.to_string())
}

/// Takes the engine in `from` (a folder the player named, or the one of its own launcher) as the
/// launcher's: a copy, `from` left as it is, the engine that was there kept beside. Refused when
/// `from` is the launcher's own folder for it. The version.
pub fn take(root: &Path, from: &Path) -> Result<String, String> {
    let home = root.join("mandy");
    if matches!((from.canonicalize(), home.join("bin").canonicalize()), (Ok(a), Ok(b)) if a == b) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    let tag = version_of(from, their_home().as_deref().filter(|_| theirs().is_some_and(|t| same(&t.bin, from))));
    let _ = fs::remove_dir_all(home.join("update"));
    lay(&home, from, &tag, false, None)?;
    Ok(tag)
}

fn same(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// The cache of its own launcher, at an import: copied into ours when it is small, else noted to be
/// used where it is (`cache.txt`: its path, then its size), so that nothing is prepared twice and
/// nothing large is copied. What `dstorage` holds (the game's files as DirectStorage reads them,
/// remade by the engine) is neither counted nor copied.
pub(crate) fn cache_take(home: &Path, theirs: &Path) {
    let has = |d: &str| fs::read_dir(theirs.join(d)).is_ok_and(|mut r| r.next().is_some());
    if !has("pipelines") && !has("shaders") {
        return;
    }
    let size: u64 = ["shaders", "pipelines", "images"].iter().map(|d| crate::storage::measure(&theirs.join(d)).0).sum();
    match cache_plan(size) {
        "copy" => {
            let ours = home.join("cache");
            for d in ["shaders", "pipelines", "images"] {
                if theirs.join(d).is_dir() && !ours.join(d).exists() {
                    let _ = backend::copy_dir(&theirs.join(d), &ours.join(d));
                }
            }
            let _ = fs::remove_file(home.join("cache.txt"));
        }
        _ => {
            let _ = fs::write(home.join("cache.txt"), format!("{}\n{size}\n", theirs.display()));
        }
    }
}

/// Copy a cache of `size` bytes, or use it where it is.
fn cache_plan(size: u64) -> &'static str {
    if size <= COPY_MOST { "copy" } else { "point" }
}

/// The shader cache a run uses: the one its own launcher filled, when an import noted it and it is
/// still there; ours otherwise.
fn cache_dir(home: &Path) -> PathBuf {
    cache_noted(home).map(|(p, _)| p).unwrap_or_else(|| home.join("cache"))
}

fn cache_noted(home: &Path) -> Option<(PathBuf, u64)> {
    let text = fs::read_to_string(home.join("cache.txt")).ok()?;
    let mut lines = text.lines();
    let path = PathBuf::from(lines.next()?.trim());
    let size = lines.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
    (path.is_absolute() && path.is_dir()).then_some((path, size))
}

/// The shader cache a run reads when it is the one its own launcher filled, outside the game's
/// folder: where it is and what it took when it was noted. None when the engine is not here or reads ours.
pub fn cache_outside(root: &Path) -> Option<(PathBuf, u64)> {
    cache_noted(&dir(root)?)
}

/// Once, for an engine taken from its own launcher: what the player has there comes along, a copy
/// each time and that launcher's files left as they are. Its saves when ours holds none; its
/// settings file and its keys in place of ours, ours kept beside (`.avant_reprise`). Noted in
/// `adopted.txt` so that nothing is done twice; the saves are tried again while they were not
/// brought and ours still holds no file. What was brought this time (`saves`, `settings`, `controls`).
fn adopt(home: &Path, theirs: Option<&Theirs>) -> Vec<&'static str> {
    let note = home.join("adopted.txt");
    let done = fs::read_to_string(&note).ok();
    let was = |w: &str| done.as_deref().is_some_and(|d| d.split_whitespace().any(|x| x == w));
    let Some(t) = theirs.filter(|_| !was("saves")) else { return Vec::new() };
    let (from, ours) = (t.data.join(saves::TITLE), home.join("data").join(saves::TITLE));
    if !from.is_dir() {
        return Vec::new();
    }
    let mut brought = Vec::new();
    if fs::create_dir_all(&ours).is_ok() {
        fn holds_file(d: &Path) -> bool {
            fs::read_dir(d).is_ok_and(|r| r.flatten().any(|e| if e.path().is_dir() { holds_file(&e.path()) } else { true }))
        }
        if holds_file(&from.join("saves")) && !holds_file(&ours.join("saves")) && backend::copy_dir(&from.join("saves"), &ours.join("saves")).is_ok() {
            brought.push("saves");
        }
        if done.is_none() {
            // Its keys may be beside its engine too, the first place the engine looks after the variable.
            let files = [("settings", from.join("settings.ini"), "settings.ini"), ("controls", [from.join("controls.ini"), t.bin.join("controls.ini")].into_iter().find(|p| p.is_file()).unwrap_or_default(), "controls.ini")];
            for (word, theirs, name) in files {
                if !theirs.is_file() {
                    continue;
                }
                let mine = ours.join(name);
                if mine.is_file() {
                    let _ = fs::copy(&mine, ours.join(format!("{name}.avant_reprise")));
                }
                if fs::copy(&theirs, &mine).is_ok() {
                    brought.push(word);
                }
            }
        }
    }
    let mut all: Vec<&str> = done.as_deref().unwrap_or("").split_whitespace().collect();
    all.extend(brought.iter().copied());
    let _ = fs::write(note, all.join(" "));
    brought
}

/// [`adopt`] for the engine of the game's folder, from its own launcher's folders on this PC, once it
/// was imported from there (never for an engine downloaded by ours, which starts with its own).
pub fn adopt_theirs(root: &Path) -> Vec<&'static str> {
    let Some(home) = dir(root) else { return Vec::new() };
    if !home.join("adopted.txt").is_file() {
        return Vec::new();
    }
    adopt(&home, theirs().as_ref())
}

/// A release as its Forgejo or GitHub describe it: its tag, where its archive is, how large, and
/// where the file of its SHA-256 is.
#[derive(Debug, PartialEq)]
pub struct Release {
    pub tag: String,
    pub size: u64,
    zip: String,
    sums: String,
}

/// Whether a download address is one of the release's, on the hosts its own updater trusts.
fn url_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    if url.contains("..") || url.contains(['\\', ' ', '"', '\'']) || url.len() > 400 {
        return false;
    }
    match host {
        "clearfieldswimming.com" | "git.leonida.now" => path.starts_with("leonida/mandy/releases/download/") || path.starts_with("api/v1/repos/leonida/mandy/"),
        "github.com" => path.starts_with("MandyFR/mandy/releases/download/"),
        _ => false,
    }
}

/// The release a description names (`tag_name`, `assets`: `name`, `browser_download_url`, `size`),
/// when it has the archive and the file of sums on trusted addresses and a size within bounds.
pub fn pick(release: &Value) -> Option<Release> {
    let tag = release["tag_name"].as_str().and_then(tag_of)?;
    if release["draft"] == true || release["prerelease"] == true {
        return None;
    }
    let asset = |name: &str| release["assets"].as_array()?.iter().find(|a| a["name"] == name).and_then(|a| Some((a["browser_download_url"].as_str().filter(|u| url_ok(u))?.to_string(), a["size"].as_u64().unwrap_or(0))));
    let (zip, size) = asset(ZIP)?;
    let (sums, _) = asset(SUMS)?;
    (size > 0 && size <= MAX_ZIP).then_some(Release { tag, size, zip, sums })
}

/// The SHA-256 a file of sums names for `name` (`<64 hex> <name>`, the name after a `*` or not).
fn sum_of(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let (hash, file) = l.trim().split_once(char::is_whitespace)?;
        (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && file.trim().trim_start_matches('*') == name).then(|| hash.to_ascii_lowercase())
    })
}

/// The newest release, from its Forgejo, else from GitHub. Network.
fn release() -> Result<Release, String> {
    let mut last = "Aucune version publiée à cette adresse (ou pas de connexion).".to_string();
    for url in LATEST {
        match backend::text_at(url) {
            Ok(text) => return serde_json::from_str(&text).ok().as_ref().and_then(pick).ok_or_else(|| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string()),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// The newest release: its tag and the size of its archive.
pub fn latest() -> Result<(String, u64), String> {
    release().map(|r| (r.tag, r.size))
}

/// Whether a name at the top of an engine folder is one its release archive may hold.
fn of_release(name: &str, folder: bool) -> bool {
    IN_ZIP.iter().any(|w| if folder { w.strip_suffix('/') == Some(name) } else { *w == name })
}

/// Leaves out of an unpacked archive what a release is not known to hold at its top, as its own
/// updater does (`allowed_release_entry`: 2.2.4 came with a `linux/` folder). False when that fails.
fn keep_known(at: &Path) -> bool {
    fs::read_dir(at).is_ok_and(|r| {
        r.flatten().all(|e| {
            let (p, d) = (e.path(), e.path().is_dir());
            of_release(&e.file_name().to_string_lossy(), d) || if d { fs::remove_dir_all(&p).is_ok() } else { fs::remove_file(&p).is_ok() }
        })
    })
}

/// The native engine's programs (`native_engine.rs` of its launcher, `FILES`), beside leonida.exe.
const NATIVE: [&str; 4] = ["native/leonida-native.exe", "native/leonida_native.dll", "native/make-pack.exe", "native/D3D12/D3D12Core.dll"];

/// Puts the native engine's programs in their place when a release holds them in `scripts`, as its
/// own launcher does at its start (`settle`): all of them or none.
fn settle_native(at: &Path) {
    let shipped = at.join("scripts");
    if !NATIVE.iter().all(|f| shipped.join(f).is_file()) {
        return;
    }
    let _ = fs::remove_dir_all(at.join("native"));
    let placed = NATIVE.iter().all(|f| at.join(f).parent().is_some_and(|d| fs::create_dir_all(d).is_ok()) && fs::copy(shipped.join(f), at.join(f)).is_ok());
    let _ = fs::remove_dir_all(if placed { shipped.join("native") } else { at.join("native") });
}

/// Installs the newest release, or updates to it: its archive downloaded and checked against the
/// SHA-256 its release names, unpacked, checked to hold only what a release holds, then swapped (the
/// engine before kept, its runtimes and the player's mods carried over; with none before, those of
/// its own launcher's install when there is one). Nothing of an install already there is touched
/// before everything is ready. `said` hears each step, and during the download the bytes got of
/// how many. The tag.
pub fn install(root: &Path, mut said: impl FnMut(&str, u64, u64)) -> Result<String, String> {
    let new = release()?;
    let sha256 = sum_of(&backend::text_at(&new.sums)?, ZIP).ok_or("La version publiée ne donne pas l'empreinte de son archive : rien n'a été installé.")?;
    let home = root.join("mandy");
    let tmp = home.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| format!("Mandy non installé : {e}"))?;
    let done = (|| {
        said("download", 0, new.size);
        let zip = tmp.join(ZIP);
        backend::fetch_watched(&new.zip, &zip, &sha256, &mut |n| said("download", n, new.size), None)?;
        said("unpack", 0, 0);
        let unpacked = Command::new(backend::system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(backend::CREATE_NO_WINDOW).status().is_ok_and(|s| s.success());
        if !unpacked || !keep_known(&tmp.join("x")) {
            return Err("Archive illisible.".to_string());
        }
        settle_native(&tmp.join("x"));
        said("install", 0, 0);
        let extra = theirs().map(|t| t.bin);
        lay(&home, &tmp.join("x"), &new.tag, true, extra.as_deref())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done.map(|_| new.tag)
}

/// Its options, from the list its settings table has (`crates/leonida-game/src/settings.rs` of
/// Mandy 2.1.2, as `mandy-settings-2.1.2.json`: keys, the page each is on, the values and when a
/// change takes effect), with what its settings file holds; then the two the launcher passes at its
/// start (`display_mode`, `hdr`, held in `<mandy>\launch.ini`). An option the file does not name is at
/// `default`, which leaves the title's own value.
pub fn settings(root: &Path) -> Option<Vec<backend::LarpSetting>> {
    let home = dir(root)?;
    let held = fs::read_to_string(home.join("data").join(saves::TITLE).join("settings.ini")).unwrap_or_default();
    let launch = fs::read_to_string(home.join("launch.ini")).unwrap_or_default();
    Some(settings_of(&held, &launch))
}

const TABLE: &str = include_str!("mandy-settings-2.1.2.json");

/// The options the launcher passes at the start, not in the engine's file: key, values (`default`
/// first), and when they take effect.
const PASSED: [(&str, &[&str]); 2] = [("display_mode", &["default", "borderless", "windowed"]), ("hdr", &["default", "on"])];

/// A file's values by key: text before `;` or `#`, keys as written, the last line of a key counting.
fn values_in(text: &str) -> HashMap<String, String> {
    text.trim_start_matches('\u{feff}').lines().filter_map(|l| {
        let code = l.split([';', '#']).next()?.trim();
        let (k, v) = code.split_once('=')?;
        Some((k.trim().to_string(), v.trim().to_string()))
    }).filter(|(k, v)| !k.is_empty() && !v.is_empty()).collect()
}

/// An option's name as words, for an option no text of the page names.
fn words(key: &str) -> String {
    let w = key.replace('_', " ");
    let mut c = w.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

fn settings_of(held: &str, launch: &str) -> Vec<backend::LarpSetting> {
    let table: Value = serde_json::from_str(TABLE).unwrap_or(Value::Null);
    let (now, passed) = (values_in(held), values_in(launch));
    let mut out = Vec::new();
    let one = |key: &str, section: &str, list: Vec<String>, value: Option<&String>, when: &str| {
        let mut values = vec!["default".to_string()];
        values.extend(list.into_iter().filter(|v| v != "default"));
        let value = value.cloned().unwrap_or_else(|| "default".into());
        // A value the file holds and the list does not name stays shown and choosable.
        if !values.contains(&value) {
            values.push(value.clone());
        }
        backend::LarpSetting { key: key.into(), section: section.into(), label: words(key), about: String::new(), values, value, when: when.into() }
    };
    for s in table["settings"].as_array().map(|a| a.as_slice()).unwrap_or_default() {
        let Some(key) = s["key"].as_str() else { continue };
        let list = s["values"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let section = if s["page"] == "picture" { "picture" } else { "untested" };
        out.push(one(key, section, list, now.get(key), s["when"].as_str().unwrap_or("")));
    }
    for (key, list) in PASSED {
        out.push(one(key, "picture", list.iter().map(|v| v.to_string()).collect(), passed.get(key), "start"));
    }
    out
}

/// Writes one option: in its settings file (its line when the file has it, else a new line in the
/// option's section, made when missing), or in `launch.ini` for one the launcher passes. Through a
/// new file put in its place; refused for an option or a value the list does not have.
pub fn set_setting(root: &Path, key: &str, value: &str) -> Result<(), String> {
    let home = dir(root).ok_or("Moteur introuvable")?;
    let known = settings(root).ok_or("Moteur introuvable")?;
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let (path, section) = if PASSED.iter().any(|(k, _)| *k == key) {
        (home.join("launch.ini"), "launch".to_string())
    } else {
        let data = home.join("data").join(saves::TITLE);
        fs::create_dir_all(&data).map_err(|e| e.to_string())?;
        (data.join("settings.ini"), s.section.clone())
    };
    let text = fs::read_to_string(&path).unwrap_or_default();
    let new = path.with_extension("ini.cta");
    fs::write(&new, written(&text, &section, key, value)).map_err(|e| e.to_string())?;
    fs::rename(&new, &path).map_err(|e| e.to_string())
}

/// `text` with `key = value`: in place of its last line (its inline comment kept), else at the end
/// of `[section]`, else in a new one at the end, as the engine writes its file (`settings/file.rs`).
fn written(text: &str, section: &str, key: &str, value: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (bom, text) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let is = |l: &str| !l.trim_start().starts_with([';', '#']) && l.split([';', '#']).next().and_then(|c| c.split_once('=')).is_some_and(|(k, _)| k.trim() == key);
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let line = format!("{key} = {value}");
    if let Some(i) = lines.iter().rposition(|l| is(l)) {
        let note = lines[i].split_once('=').and_then(|(_, v)| v.find([';', '#']).map(|at| v[at..].trim_end().to_string()));
        lines[i] = note.map_or(line.clone(), |n| format!("{line} {n}"));
    } else if let Some(head) = lines.iter().position(|l| l.trim() == format!("[{section}]")) {
        let end = lines.iter().enumerate().skip(head + 1).find(|(_, l)| l.trim_start().starts_with('[')).map_or(lines.len(), |(i, _)| i);
        let at = (head + 1..end).rev().find(|i| lines[*i].contains('=') && !lines[*i].trim_start().starts_with([';', '#'])).map_or(head + 1, |i| i + 1);
        lines.insert(at, line);
    } else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("[{section}]"));
        lines.push(line);
    }
    format!("{bom}{}{nl}", lines.join(nl))
}

/// Its mods folder: beside the engine, where it loads `.dll` and `.asi` files from.
pub fn mods_dir(root: &Path) -> PathBuf {
    root.join("mandy").join("bin").join("mods")
}

/// Whether a run keeps achievements: asked for, not a run without mods (the engine's switch would leave
/// our file out too), and what it loads allowed by the owner's rule (`modsx`): every folder it loads from
/// (beside it, the one above its folder, `%LOCALAPPDATA%\leonida\mods`) and the proxy beside it. Palmline,
/// the menu its own launcher offers, keeps them by `modsx::MANDY_PALMLINE_KEEPS`.
pub fn achievements_kept(root: &Path, s: &Settings) -> bool {
    s.display.get("larp_achievements").map(String::as_str) == Some("1")
        && !crate::modsx::run_off(s)
        && crate::modsx::achievements_with("mandy", &crate::modsx::loaded(root, "mandy", false, false)).0
}

fn game(root: &Path) -> Result<PathBuf, String> {
    let (game, ok) = backend::game_exe(root);
    game.filter(|_| ok).map(PathBuf::from).ok_or_else(|| "Exe du jeu introuvable".to_string())
}

/// The engine's variables for a run or a preparation, as its own launcher sets them: the game's,
/// cache and data folders, its runtimes beside it when they are there, its keys' file, and for a
/// run the two options the launcher passes. `launch` holds those (`launch.ini`), `play` says a run.
fn run_env(bin: &Path, home: &Path, game: &Path, launch: &HashMap<String, String>, play: bool) -> Vec<(String, PathBuf)> {
    let mut env: Vec<(String, PathBuf)> = vec![
        ("LEONIDA_LOG".into(), "info".into()),
        ("NO_COLOR".into(), "1".into()),
        // Its progress said in `@progress` lines, as to its own launcher.
        ("MANDY_LAUNCHER".into(), "1".into()),
        ("LEONIDA_CACHE_DIR".into(), cache_dir(home)),
        ("LEONIDA_DATA_DIR".into(), home.join("data")),
    ];
    if let Some(folder) = game.parent() {
        env.insert(3, ("LEONIDA_GAME_DIR".into(), folder.to_path_buf()));
    }
    if !play {
        return env;
    }
    for (var, folder, file) in [("LEONIDA_DLSS_PATH", "dlss", "nvngx_dlss.dll"), ("LEONIDA_FSR_PATH", "fsr", "amd_fidelityfx_loader_dx12.dll"), ("LEONIDA_STREAMLINE_DIR", "streamline", "sl.interposer.dll"), ("LEONIDA_XESS_PATH", "xess", "libxess_fg.dll")] {
        if bin.join(folder).join(file).is_file() {
            env.push((var.into(), bin.join(folder)));
        }
    }
    env.push(("LEONIDA_CONTROLS_INI".into(), controls_file(home)));
    if let Some(mode @ ("borderless" | "windowed")) = launch.get("display_mode").map(String::as_str) {
        env.push(("LEONIDA_DISPLAY_MODE".into(), mode.into()));
    }
    if launch.get("hdr").map(String::as_str) == Some("on") {
        env.push(("LEONIDA_HDR".into(), "1".into()));
    }
    env
}

/// What a run of ours gives the engine, for a start made by another program (`virage.rs`): its folder,
/// the shader cache it reads and the variables of a run ([`run_env`]).
pub(crate) fn bench_env(root: &Path) -> Option<(PathBuf, PathBuf, Vec<(String, PathBuf)>)> {
    let home = dir(root)?;
    let game = game(root).ok()?;
    let launch = values_in(&fs::read_to_string(home.join("launch.ini")).unwrap_or_default());
    let env = run_env(&home.join("bin"), &home, &game, &launch, true);
    let cache = cache_dir(&home);
    Some((home, cache, env))
}

/// Its keys' file (`controls.ini`), named to it, in its data folder beside its settings.
pub fn controls_file(home: &Path) -> PathBuf {
    home.join("data").join(saves::TITLE).join("controls.ini")
}

/// A run's arguments: the game, its console, and the game's own after `--` (its intro skipped unless asked).
fn run_args(game: &Path, console: &str, intro: bool) -> Vec<std::ffi::OsString> {
    let mut a: Vec<std::ffi::OsString> = vec!["run".into(), game.into(), "--execute".into(), "--console".into(), (if console == "series-x" { "series-x" } else { "series-s" }).into(), "--".into()];
    if !intro {
        a.push("-skipToIIS".into());
    }
    a
}

/// The engine's command, nothing inherited of another engine's environment.
fn command(root: &Path, play: bool) -> Result<(Command, PathBuf), String> {
    let home = dir(root).ok_or("Moteur Mandy introuvable (mandy\\bin\\leonida.exe)")?;
    let (bin, game) = (home.join("bin"), game(root)?);
    for d in [home.join("data").join(saves::TITLE), home.join("logs"), cache_dir(&home)] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let mut cmd = Command::new(bin.join(EXE));
    cmd.current_dir(&bin);
    for (k, _) in std::env::vars() {
        if ["LEONIDA_", "LARP_", "VICTORY_", "BOGDY_", "MANDY_"].iter().any(|p| k.starts_with(p)) {
            cmd.env_remove(k);
        }
    }
    let launch = values_in(&fs::read_to_string(home.join("launch.ini")).unwrap_or_default());
    for (k, v) in run_env(&bin, &home, &game, &launch, play) {
        cmd.env(k, v);
    }
    Ok((cmd, game))
}

/// Starts the game with Mandy, what it says in `<mandy>\logs\play.log`. The process is the game's
/// own. The log's path is returned.
pub fn launch(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    let (mut cmd, game) = command(root, true)?;
    cmd.args(run_args(&game, &s.console, s.display.get("larp_intro").map(String::as_str) == Some("1")));
    // A frame on demand for the launcher's pictures, read before the engine's panels are drawn
    // (`capture.rs`); the engine saves them at half size.
    let frames = crate::capture::frames_start(root);
    cmd.env("LEONIDA_CAPTURE", &frames);
    // The controller options every engine shares, in Mandy's words (`pad_options.rs`).
    for (var, value) in crate::pad_options::env("mandy", &s.display) {
        cmd.env(var, value);
    }
    // A run asked without mods: the engine's own switch.
    for (k, v) in crate::modsx::run_env("mandy", s) {
        cmd.env(k, v);
    }
    // The achievements, when asked for: our file in its mods folder (the engine loads `.asi` files
    // itself) keeps them in the file the engines share; taken out of the folder otherwise.
    if let Some(file) = crate::succes::ready_in(&mods_dir(root), achievements_kept(root, s), root)? {
        cmd.env(crate::succes::WHERE, file);
        cmd.env(crate::succes::PHOTO_DIR, crate::capture::dir(root));
        if s.display.get("shot_game").map(String::as_str) == Some("0") {
            cmd.env(crate::succes::PHOTO_GAME, "0");
        } else {
            // The game's own photos: the engine takes none for the game, so our file asks it for such a frame.
            cmd.env("CTA_PHOTO_NOW", &frames);
        }
    }
    let logs = root.join("mandy").join("logs");
    let log = logs.join("play.log");
    backend::keep_logs(&logs);
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.stdin(Stdio::null()).stdout(out).stderr(err);
    cmd.creation_flags(backend::ABOVE_NORMAL_PRIORITY_CLASS | backend::CREATE_NO_WINDOW);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

/// After a run: the version the engine named in its log noted, when an import could not tell it.
pub fn note_version(root: &Path, log: &Path) {
    if !installed(root).is_empty() || dir(root).is_none() {
        return;
    }
    if let Some(tag) = fs::read(log).ok().and_then(|b| build_in(&String::from_utf8_lossy(&b[..b.len().min(65536)]))) {
        let _ = fs::write(root.join("mandy").join("engine.txt"), format!("mandy {tag}"));
    }
}

/// Why a run ended by itself, from its exit code, as the page says it (`why_<kind>`): the ones its own
/// launcher names (`process.rs`, `crash_reason`). None for a run that ended well or was stopped.
pub fn why(code: Option<i32>, asked: bool) -> Option<Value> {
    if asked || code == Some(0) {
        return None;
    }
    let kind = match code.map(|c| c as u32) {
        Some(78) => "no_rt",
        Some(0x887A_0005 | 0x887A_0006 | 0x887A_0007) => "gpu_lost",
        Some(0xC000_0005 | 0xC000_0409 | 0xE06D_7363) => "engine",
        _ => "unknown",
    };
    Some(json!({"kind": kind, "detail": "", "code": code}))
}

/// How far a preparation is, from a line it writes (`@progress <pipelines|shaders> <made> <all> <seconds left>`).
pub fn progress(line: &str) -> Option<(u64, u64)> {
    let mut w = line.trim().strip_prefix("@progress ")?.split_whitespace();
    let (_what, made, all) = (w.next()?, w.next()?.parse::<u64>().ok()?, w.next()?.parse::<u64>().ok()?);
    (all > 0).then_some((made.min(all), all))
}

/// Prepares the game's shaders and pipelines without the game (`leonida.exe first-start <game exe>`),
/// each line it writes given to `said`, from its output and its errors alike. `started` is given its
/// process id. The exit code once it has ended (`None` when it was killed).
pub fn prepare(root: &Path, started: impl FnOnce(u32), mut said: impl FnMut(&str)) -> Result<Option<i32>, String> {
    use std::io::{BufRead, BufReader};
    let (mut cmd, game) = command(root, false)?;
    cmd.arg("first-start").arg(&game);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).creation_flags(backend::CREATE_NO_WINDOW);
    let mut child = cmd.spawn().map_err(|e| format!("Préparation des shaders impossible : {e}"))?;
    started(child.id());
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let mut readers = Vec::new();
    if let Some(out) = child.stdout.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).for_each(|l| drop(tx.send(l)))));
    }
    if let Some(err) = child.stderr.take() {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || BufReader::new(err).lines().map_while(Result::ok).for_each(|l| drop(tx.send(l)))));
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
    root.join("mandy").join("prepared.json")
}

/// Keeps what a preparation that ended well did (the pipelines it counted), with the engine's version.
pub fn prepared_keep(root: &Path, pipelines: u64) {
    let _ = fs::write(prepared_file(root), json!({"tag": installed(root), "mode": "full", "shaders": pipelines, "total": pipelines, "pipelines": pipelines}).to_string());
}

/// The last preparation of ours that ended well, while the version installed is still the one that made it.
pub fn prepared(root: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&fs::read_to_string(prepared_file(root)).ok()?).ok()?;
    let tag = installed(root);
    (!tag.is_empty() && v["tag"] == tag.as_str() && v["shaders"].as_u64().is_some_and(|n| n > 0)).then_some(v)
}

/// Removes Mandy from the game's folder: the engine, our cache, its logs, its settings and its
/// saves; what its own launcher keeps elsewhere on the PC (its cache included) is never touched.
/// With `keep_saves` its saves are first kept as a copy of the launcher's, and nothing is removed
/// when that copy fails. Refused when the folder is reached through a link or is not inside the game's folder.
pub fn remove(root: &Path, keep_saves: bool) -> Result<Option<String>, String> {
    let (home, going) = (root.join("mandy"), root.join(".mandy-retire"));
    if saves::inside(root, &going).is_ok() && fs::symlink_metadata(&going).is_ok_and(|m| m.is_dir()) {
        let _ = fs::remove_dir_all(&going);
    }
    let Ok(md) = fs::symlink_metadata(&home) else { return Ok(None) };
    if saves::inside(root, &home).is_err() || !md.is_dir() {
        return Err(format!("Suppression refusée : {}", home.display()));
    }
    let kept = if keep_saves { saves::keep_copy_of(root, "mandy")? } else { None };
    fs::rename(&home, &going).map_err(|e| format!("Mandy non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    fs::remove_dir_all(&going).map_err(|e| format!("Mandy non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game's program, as the engine is given it.
    const GAME_EXE: &str = "game_scarlett_master.exe";

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-mandy-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(p: &Path, bytes: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    #[test]
    fn versions_are_read_as_its_tags_and_programs_write_them() {
        assert_eq!((tag_of("2.1.2"), tag_of("v2.1.2"), tag_of("V10.0"), tag_of("2.x"), tag_of("")), (Some("v2.1.2".into()), Some("v2.1.2".into()), Some("v10.0".into()), None, None));
        assert!(newer("v2.1.3", "v2.1.2") && newer("v2.10.0", "v2.9.9") && newer("v2.1.2", "") && !newer("v2.1.2", "v2.1.2") && !newer("v2.1.1", "v2.1.2") && !newer("x", ""));
        let line = "2026-12-21T10:37:35Z  INFO leonida_gpu::host: Mandy (git.leonida.now/leonida/mandy): leonida build 2.1.2 build=\"2.1.2\"";
        assert_eq!(build_in(&format!("x\n{line}\nmore")), Some("v2.1.2".into()));
        assert_eq!(build_in("nothing here"), None);
        // A version block: the key in UTF-16, padding, the value in UTF-16, a 0.
        let mut exe = b"MZ....".to_vec();
        exe.extend("FileVersion\0".encode_utf16().flat_map(|u| u.to_le_bytes()));
        exe.extend([0, 0]);
        exe.extend("2.1.2\0".encode_utf16().flat_map(|u| u.to_le_bytes()));
        assert_eq!(file_version(&exe), Some("v2.1.2".into()));
        assert_eq!(file_version(b"no version"), None);
    }

    /// Its own launcher's program on this PC, named by `CTA_MANDY_LAUNCHER`: the version its resources name.
    #[test]
    #[ignore]
    fn the_version_of_a_real_launcher_program_is_read() {
        let exe = PathBuf::from(std::env::var_os("CTA_MANDY_LAUNCHER").expect("CTA_MANDY_LAUNCHER"));
        let v = launcher_version(&exe);
        println!("{v:?} {:?}", theirs());
        assert!(v.is_some_and(|v| tag_ok(&v)));
    }

    #[test]
    fn its_install_is_found_from_its_own_launchers_settings() {
        let d = temp("theirs");
        let (home, engine) = (d.join("app.mandy.launcher"), d.join("Elsewhere"));
        put(&engine.join(EXE), b"e");
        let config = json!({"paths": {"leonidaExe": engine.join(EXE), "dataDir": d.join("data"), "cacheDir": ""}, "installDir": ""});
        assert_eq!(theirs_of(&config, &home, None), Some(Theirs { bin: engine.clone(), data: d.join("data"), cache: home.join("cache") }));
        // No engine named: the install folder, else its default place on the system drive.
        let drive = d.join("drive");
        put(&drive.join("Mandy").join(EXE), b"e");
        assert_eq!(theirs_of(&json!({}), &home, Some(&drive)).map(|t| t.bin), Some(drive.join("Mandy")));
        assert_eq!(theirs_of(&json!({"installDir": engine}), &home, None).map(|t| t.bin), Some(engine.clone()));
        assert_eq!(theirs_of(&json!({"installDir": d.join("none")}), &home, None), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_engine_is_taken_without_its_launcher_and_an_update_keeps_its_runtimes() {
        let (root, from) = (temp("take-root"), temp("take-from"));
        for f in [EXE, LAUNCHER, "SDL3.dll", "fsr/amd_fidelityfx_loader_dx12.dll", "D3D12/D3D12Core.dll", "mods/palmline.dll", "pipeline-recipes.bin"] {
            put(&from.join(f), b"x");
        }
        put(&from.join("logs").join("a.log"), b"l");
        assert!(take(&root, &from).is_ok());
        let bin = root.join("mandy").join("bin");
        assert!(bin.join(EXE).is_file() && !bin.join(LAUNCHER).exists() && !bin.join("logs").exists() && bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll").is_file() && bin.join("mods").join("palmline.dll").is_file());
        assert!(from.join(LAUNCHER).is_file(), "the folder named is left as it was");
        assert_eq!(fs::read_to_string(root.join("mandy").join("engine.txt")).unwrap(), "mandy ?");
        assert_eq!((installed(&root), dir(&root).is_some()), (String::new(), true));
        // An update laid from a release's archive: what it lacks comes from the engine before, which is kept.
        let fresh = temp("take-fresh");
        put(&fresh.join(EXE), b"new");
        put(&fresh.join("LICENSE"), b"gpl");
        lay(&root.join("mandy"), &fresh, "v2.1.3", true, None).unwrap();
        assert_eq!(fs::read(bin.join(EXE)).unwrap(), b"new");
        assert!(bin.join("SDL3.dll").is_file() && bin.join("D3D12").join("D3D12Core.dll").is_file() && bin.join("mods").join("palmline.dll").is_file() && !bin.join(LAUNCHER).exists());
        assert!(root.join("mandy").join("bin_avant_maj").join(EXE).is_file() && installed(&root) == "v2.1.3");
        // The launcher's own folder named: refused; a folder with no engine: refused, nothing changed.
        assert!(take(&root, &bin).is_err());
        assert!(take(&root, &root.join("nothing")).is_err() && bin.join(EXE).is_file());
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&from), fs::remove_dir_all(&fresh));
    }

    #[test]
    fn a_release_is_taken_only_with_its_archive_and_sums_on_trusted_addresses() {
        let at = |host: &str, name: &str| format!("https://{host}/leonida/mandy/releases/download/v2.1.3/{name}");
        let rel = |zip: String| json!({"tag_name": "v2.1.3", "assets": [{"name": ZIP, "browser_download_url": zip, "size": 40_000_000}, {"name": SUMS, "browser_download_url": at("clearfieldswimming.com", SUMS), "size": 120}]});
        let r = pick(&rel(at("clearfieldswimming.com", ZIP))).unwrap();
        assert_eq!((r.tag.as_str(), r.size), ("v2.1.3", 40_000_000));
        assert!(pick(&rel("https://github.com/MandyFR/mandy/releases/download/v2.1.3/mandy-win64.zip".into())).is_some());
        for bad in [at("example.org", ZIP), "http://clearfieldswimming.com/leonida/mandy/releases/download/v2.1.3/mandy-win64.zip".into(), at("clearfieldswimming.com", "../../x.zip"), "https://github.com/someone/else/releases/download/v1/mandy-win64.zip".into()] {
            assert_eq!(pick(&rel(bad.clone())), None, "{bad}");
        }
        let mut big = rel(at("clearfieldswimming.com", ZIP));
        big["assets"][0]["size"] = json!(MAX_ZIP + 1);
        let mut pre = rel(at("clearfieldswimming.com", ZIP));
        pre["prerelease"] = json!(true);
        let mut no_sums = rel(at("clearfieldswimming.com", ZIP));
        no_sums["assets"].as_array_mut().unwrap().pop();
        assert!(pick(&big).is_none() && pick(&pre).is_none() && pick(&no_sums).is_none() && pick(&json!({"tag_name": "latest"})).is_none());
        let h = "a".repeat(64);
        assert_eq!(sum_of(&format!("{} other.zip\n{h} *{ZIP}\n", "b".repeat(64)), ZIP), Some(h.clone()));
        assert_eq!(sum_of(&format!("{h}  {ZIP}"), ZIP), Some(h));
        assert_eq!((sum_of("abc mandy-win64.zip", ZIP), sum_of("", ZIP)), (None, None));
    }

    #[test]
    fn what_a_release_is_not_known_to_hold_is_left_out() {
        let d = temp("zip");
        for f in [EXE, "LICENSE", "licenses/THIRD-PARTY-NOTICES.txt", "pipeline-recipes.bin"] {
            put(&d.join(f), b"x");
        }
        for f in ["other.exe", "linux/SHA256SUMS.txt", "scripts/lib/a.lua"] {
            put(&d.join(f), b"x");
        }
        for f in NATIVE {
            put(&d.join("scripts").join(f), b"n");
        }
        assert!(keep_known(&d));
        settle_native(&d);
        assert!(!d.join("other.exe").exists() && !d.join("linux").exists() && d.join(EXE).is_file() && d.join("scripts/lib/a.lua").is_file());
        assert!(NATIVE.iter().all(|f| fs::read(d.join(f)).unwrap() == b"n") && !d.join("scripts/native").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn an_update_keeps_what_the_mods_put_beside_the_engine() {
        let root = temp("modskept");
        let home = root.join("mandy");
        for f in [EXE, "vise_core.dll", "xinput1_4.dll", "plugins/a.asi", "mods/m.dll", "native/old.exe", "LICENSE.txt", "scripts/lib/a.luau", "scripts/b.luau", "scripts/native/old.exe"] {
            put(&home.join("bin").join(f), b"old");
        }
        let fresh = root.join("fresh");
        put(&fresh.join(EXE), b"new");
        lay(&home, &fresh, "v2.2.4", true, None).unwrap();
        let bin = home.join("bin");
        assert_eq!(fs::read(bin.join(EXE)).unwrap(), b"new");
        assert!(["vise_core.dll", "xinput1_4.dll", "plugins/a.asi", "mods/m.dll", "scripts/lib/a.luau", "scripts/b.luau"].iter().all(|f| bin.join(f).is_file()));
        assert!(!bin.join("native").exists() && !bin.join("LICENSE.txt").exists() && !bin.join("scripts/native").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn its_options_come_from_its_table_with_the_files_values() {
        let list = settings_of("[picture]\nupscaler = fsr ; mine\nframe_generation = 2x\nresolution = 2560x1440\n[untested]\nwater_quality = 7\n", "display_mode = windowed\n");
        let of = |k: &str| list.iter().find(|s| s.key == k).unwrap();
        assert_eq!((of("upscaler").value.as_str(), of("upscaler").section.as_str(), of("upscaler").when.as_str()), ("fsr", "picture", "reset"));
        assert_eq!(of("upscaler").values, ["default", "off", "dlss", "fsr", "dittosr"]);
        assert_eq!((of("frame_rate").value.as_str(), of("resolution").when.as_str()), ("default", "start"));
        assert_eq!((of("water_quality").section.as_str(), of("water_quality").values.last().unwrap().as_str()), ("untested", "7"), "a value the list does not name stays");
        assert_eq!((of("display_mode").value.as_str(), of("hdr").value.as_str(), of("hdr").values.len()), ("windowed", "default", 2));
        assert_eq!(of("rt_local_shadows").label, "Rt local shadows");
        assert!(list.len() > 100 && list.iter().all(|s| s.values[0] == "default" && s.about.is_empty()));
    }

    #[test]
    fn an_option_is_written_in_place_or_in_its_section() {
        let text = "\u{feff}; The settings\r\n[picture]\r\nupscaler = fsr ; mine\r\nreflex = on\r\n\r\n[untested]\r\nlod = 1\r\n";
        assert_eq!(written(text, "picture", "upscaler", "dlss"), "\u{feff}; The settings\r\n[picture]\r\nupscaler = dlss ; mine\r\nreflex = on\r\n\r\n[untested]\r\nlod = 1\r\n");
        assert_eq!(written(text, "picture", "taa", "1"), "\u{feff}; The settings\r\n[picture]\r\nupscaler = fsr ; mine\r\nreflex = on\r\ntaa = 1\r\n\r\n[untested]\r\nlod = 1\r\n");
        assert_eq!(written("", "untested", "lod", "2"), "[untested]\nlod = 2\n");
        assert_eq!(written("; only = a comment\n", "picture", "only", "x"), "; only = a comment\n\n[picture]\nonly = x\n");
        let root = temp("set");
        put(&root.join("mandy").join("bin").join(EXE), b"e");
        set_setting(&root, "upscaler", "fsr").unwrap();
        set_setting(&root, "display_mode", "borderless").unwrap();
        assert_eq!(fs::read_to_string(root.join("mandy").join("data").join(saves::TITLE).join("settings.ini")).unwrap(), "[picture]\nupscaler = fsr\n");
        assert_eq!(fs::read_to_string(root.join("mandy").join("launch.ini")).unwrap(), "[launch]\ndisplay_mode = borderless\n");
        assert!(set_setting(&root, "upscaler", "magic").is_err() && set_setting(&root, "nope", "on").is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_run_gets_its_folders_runtimes_and_the_options_passed() {
        let d = temp("env");
        let (home, bin) = (d.join("mandy"), d.join("mandy").join("bin"));
        put(&bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll"), b"f");
        put(&bin.join("dlss").join("other.dll"), b"x");
        let game = d.join("game").join(GAME_EXE);
        let launch: HashMap<String, String> = [("display_mode".to_string(), "windowed".to_string()), ("hdr".to_string(), "on".to_string())].into();
        let env = run_env(&bin, &home, &game, &launch, true);
        let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        assert_eq!((get("LEONIDA_GAME_DIR"), get("LEONIDA_DATA_DIR"), get("LEONIDA_CACHE_DIR")), (Some(d.join("game")), Some(home.join("data")), Some(home.join("cache"))));
        assert_eq!((get("LEONIDA_FSR_PATH"), get("LEONIDA_DLSS_PATH")), (Some(bin.join("fsr")), None), "a runtime only when its file is there");
        assert_eq!((get("LEONIDA_DISPLAY_MODE"), get("LEONIDA_HDR"), get("MANDY_LAUNCHER")), (Some("windowed".into()), Some("1".into()), Some("1".into())));
        assert_eq!(get("LEONIDA_CONTROLS_INI"), Some(home.join("data").join(saves::TITLE).join("controls.ini")));
        let prep = run_env(&bin, &home, &game, &launch, false);
        assert!(prep.iter().all(|(n, _)| !["LEONIDA_FSR_PATH", "LEONIDA_DISPLAY_MODE", "LEONIDA_CONTROLS_INI"].contains(&n.as_str())));
        let none = run_env(&bin, &home, &game, &[("display_mode".to_string(), "default".to_string())].into(), true);
        assert!(none.iter().all(|(n, _)| n != "LEONIDA_DISPLAY_MODE" && n != "LEONIDA_HDR"));
        let a: Vec<String> = run_args(&game, "series-x", false).iter().map(|s| s.to_string_lossy().into_owned()).collect();
        assert_eq!(a, ["run", game.to_str().unwrap(), "--execute", "--console", "series-x", "--", "-skipToIIS"]);
        assert_eq!(run_args(&game, "other", true).len(), 6);
        // The cache of its own launcher, once noted at an import and while it is there.
        let theirs = d.join("their-cache");
        fs::create_dir_all(&theirs).unwrap();
        fs::write(home.join("cache.txt"), format!("{}\n12345\n", theirs.display())).unwrap();
        assert_eq!((cache_dir(&home), cache_noted(&home)), (theirs.clone(), Some((theirs.clone(), 12345))));
        fs::remove_dir_all(&theirs).unwrap();
        assert_eq!(cache_dir(&home), home.join("cache"));
        assert_eq!((cache_plan(10), cache_plan(COPY_MOST + 1)), ("copy", "point"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn what_it_says_of_its_progress_and_its_end_is_read() {
        assert_eq!(progress("@progress pipelines 120 93505 340"), Some((120, 93505)));
        assert_eq!(progress("  @progress shaders 9 4 0"), Some((4, 4)));
        assert_eq!((progress("@progress pipelines 1 0 0"), progress("progress 1 2"), progress("@progress x y z")), (None, None, None));
        assert_eq!(why(Some(0), false), None);
        assert_eq!(why(Some(5), true), None);
        assert_eq!(why(Some(0xC000_0005u32 as i32), false).unwrap()["kind"], "engine");
        assert_eq!(why(Some(0x887A_0006u32 as i32), false).unwrap()["kind"], "gpu_lost");
        assert_eq!((why(Some(78), false).unwrap()["kind"].clone(), why(None, false).unwrap()["kind"].clone()), (json!("no_rt"), json!("unknown")));
    }

    #[test]
    fn its_saves_settings_and_keys_come_along_once() {
        let d = temp("adopt");
        let home = d.join("mandy");
        let t = Theirs { bin: d.join("C-Mandy"), data: d.join("their-data"), cache: d.join("their-cache") };
        let from = t.data.join(saves::TITLE);
        put(&from.join("saves").join("0009").join("slot"), b"s");
        put(&from.join("settings.ini"), b"[picture]\nupscaler = fsr\n");
        put(&t.bin.join("controls.ini"), b"profile = custom\n");
        put(&home.join("data").join(saves::TITLE).join("settings.ini"), b"mine");
        assert_eq!(adopt(&home, Some(&t)), ["saves", "settings", "controls"]);
        let ours = home.join("data").join(saves::TITLE);
        assert_eq!((fs::read(ours.join("saves").join("0009").join("slot")).unwrap(), fs::read(ours.join("settings.ini.avant_reprise")).unwrap()), (b"s".to_vec(), b"mine".to_vec()));
        assert_eq!(fs::read_to_string(ours.join("controls.ini")).unwrap(), "profile = custom\n");
        assert!(adopt(&home, Some(&t)).is_empty(), "once");
        assert!(from.join("settings.ini").is_file() && t.bin.join("controls.ini").is_file(), "theirs left as they are");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn removing_it_keeps_its_saves_first_when_asked() {
        let root = temp("remove");
        put(&root.join("mandy").join("bin").join(EXE), b"e");
        put(&root.join("mandy").join("data").join(saves::TITLE).join("saves").join("0009").join("SARC0015~x").join("v1").join("0"), b"slot");
        let kept = remove(&root, false).unwrap();
        assert!(kept.is_none() && !root.join("mandy").exists() && !root.join(".mandy-retire").exists());
        assert_eq!(remove(&root, true), Ok(None), "nothing there: nothing to do");
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod kept_tests {
    use super::*;
    #[test]
    fn achievements_count_with_its_own_menu_and_not_with_another_mod() {
        let root = std::env::temp_dir().join(format!("cta_mandy_kept_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(mods_dir(&root)).unwrap();
        let asked = |v: &str| { let mut s = Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: Default::default(), display: Default::default() }; s.display.insert("larp_achievements".into(), v.into()); s };
        fs::write(mods_dir(&root).join("Palmline.dll"), b"x").unwrap();
        assert!(achievements_kept(&root, &asked("1")) && !achievements_kept(&root, &asked("0")));
        fs::write(mods_dir(&root).join("trainer.asi"), b"x").unwrap();
        assert!(!achievements_kept(&root, &asked("1")));
        let _ = fs::remove_dir_all(&root);
    }
}
