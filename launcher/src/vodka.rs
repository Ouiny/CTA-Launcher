//! Vodka (github.com/skuza-oss/vodka), a second engine beside Larp: derived
//! from it, published by other people, taken as they publish it. Only its
//! engine is used (`vodka.exe`); its own launcher is left out.
//!
//! It lives in `<root>\vodka`, laid out as Larp is in `<root>\larp`: `bin`
//! (the archive as published: `vodka.exe`, `shader-replace`, its licences),
//! `data`, `cache`, `logs`, and `engine.txt` (the release installed). Its
//! data are its own: its `settings.ini` has the same name and place as
//! Larp's and other keys, and its shader cache is not Larp's. Only the saves
//! are the same on both sides (`data\<title>\saves`), see `saves::transfer`.
//!
//! It is started as its launcher starts it (its `launcher/src-tauri/src/
//! process/environment.rs` and `platform/windows/launch.rs`): `vodka.exe run
//! <game exe> --execute --console <x>`, its folders named by the `LARP_*`
//! variables it kept from Larp.
//!
//! Its archive holds no vendor file. Direct3D's (`D3D12\D3D12Core.dll`) must
//! be beside the exe and of the exact version the exe was built for: taken
//! from Larp's folder when it is that one, from Microsoft's package (NuGet)
//! otherwise, checked by the SHA-256 Vodka's own `scripts\get-runtimes.ps1`
//! names. FSR, XeSS and DLSS are read where they already are, in Larp's
//! folder, unless Vodka's own folder holds them.
//!
//! The other vendor files (the upscaler of the PC's card, NVIDIA Streamline
//! for frame generation, SDL3 for a PlayStation pad) are offered one by one
//! from that same script's list ([`components`]): downloaded on the player's
//! click only, from the address the script names, each file checked against
//! the SHA-256 it names. A set the script gives no signer for is told as
//! such before it is taken.

use crate::backend::{self, Settings};
use crate::saves;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const REPO: &str = "skuza-oss/vodka";
/// The archive of a release: the engine for Windows, without an installer.
const ARCHIVE: (&str, &str) = ("vodka-win64", ".zip");
/// Of the archive, what this launcher has no use for.
const LEFT_OUT: [&str; 2] = ["vodka-launcher.exe", "linux"];
/// What the player may have added in Vodka's folder, carried over an update.
const CARRIED: [&str; 7] = ["dlss", "dlss-int8", "fsr", "xess", "streamline", "mfg", "SDL3.dll"];
/// The folders of vendor files the engine is told of, each by the variable
/// that names it and a file that must be in it.
const RUNTIMES: [(&str, &str, &str); 4] = [
    ("LARP_DLSS_PATH", "dlss", "nvngx_dlss.dll"),
    ("LARP_FSR_PATH", "fsr", "amd_fidelityfx_loader_dx12.dll"),
    ("LARP_XESS_PATH", "xess", "libxess.dll"),
    ("LARP_STREAMLINE_DIR", "streamline", "sl.interposer.dll"),
];

/// Microsoft's Direct3D 12 package for the engine: its address and SHA-256,
/// the SHA-256 of the one file taken from it and where that file is in it.
#[derive(Debug, PartialEq, Clone)]
pub struct Direct3d {
    pub url: String,
    pub archive_sha256: String,
    pub dll_sha256: String,
    pub inside: String,
}

/// Vodka 0.7.5's, for a release whose script cannot be read.
fn direct3d_known() -> Direct3d {
    Direct3d {
        url: "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg".into(),
        archive_sha256: "70489669c2bbeaf318b62d72b0ac3e753d521387bfc848c9763791c4e920bfcc".into(),
        dll_sha256: "70a6d47d335b4a15180544c01a35b84474522a369dc582d85fe057313a3aeaa0".into(),
        inside: "build/native/bin/x64/D3D12Core.dll".into(),
    }
}

fn sha256_like(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// One file of a set: its name where it is put, its SHA-256, and where it is
/// in the set's archive or under its address.
#[derive(Debug, PartialEq, Clone)]
pub struct RuntimeFile {
    pub name: String,
    pub sha256: String,
    pub source: String,
}

/// A set of vendor files as `scripts\get-runtimes.ps1` lists it.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct Component {
    pub id: String,
    pub label: String,
    /// The folder beside the engine the files go in; empty for beside it.
    pub folder: String,
    /// Whose signature the script expects on the files; empty when it names none.
    pub signer: String,
    /// One archive holding the files, with its SHA-256; or `base`, the address each file is under.
    pub archive: Option<(String, String)>,
    pub base: String,
    pub files: Vec<RuntimeFile>,
}

/// The values between single or double quotes on a line, in order.
fn quoted_all(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find(['\'', '"']) {
        let q = rest.as_bytes()[at] as char;
        let Some(end) = rest[at + 1..].find(q) else { break };
        out.push(rest[at + 1..at + 1 + end].to_string());
        rest = &rest[at + 2 + end..];
    }
    out
}

/// A name with no way out of the folder it is put in.
fn plain_path(p: &str) -> bool {
    !p.is_empty() && !p.contains("..") && !p.contains('\\') && !p.contains(':') && !p.starts_with('/') && p.split('/').all(|part| !part.is_empty())
}

/// Only over https and only where the vendors publish: GitHub and NuGet.
fn known_host(url: &str) -> bool {
    ["https://github.com/", "https://api.nuget.org/"].iter().any(|h| url.starts_with(h))
}

/// The sets `scripts\get-runtimes.ps1` lists (its `$runtimes` table), read as
/// text: the script is never run. A set that is not whole, or that names an
/// address elsewhere than GitHub or NuGet, a path out of its folder or half
/// a SHA-256, is left out.
pub fn components(script: &str) -> Vec<Component> {
    let mut vars: Vec<(String, String)> = Vec::new();
    let mut out: Vec<Component> = Vec::new();
    let mut cur: Option<Component> = None;
    let mut inside = false;
    let value = |line: &str, vars: &[(String, String)]| -> String {
        let raw = line.split_once('=').map_or("", |x| x.1).trim();
        let mut v = quoted_all(raw).into_iter().next().unwrap_or_else(|| raw.to_string());
        for (name, text) in vars {
            v = v.replace(&format!("${name}"), text);
        }
        v
    };
    for line in script.lines() {
        let t = line.trim();
        if !inside {
            if let Some(name) = t.strip_prefix('$').and_then(|r| r.split_once(" = '")).filter(|x| x.1.ends_with('\'')) {
                vars.push((name.0.to_string(), name.1.trim_end_matches('\'').to_string()));
            }
            inside = t.starts_with("$runtimes") && t.ends_with("@{");
            continue;
        }
        // A set starts one step in from the table and ends on the brace at that step.
        let depth = line.len() - line.trim_start().len();
        if depth == 4 && t.ends_with("= @{") {
            cur = Some(Component { id: t.split_whitespace().next().unwrap_or("").to_string(), ..Default::default() });
        } else if depth == 4 && t == "}" {
            out.extend(cur.take());
        } else if depth == 0 && t == "}" {
            break;
        } else if let Some(c) = cur.as_mut() {
            if t.starts_with("(New-RuntimeFile ") {
                let q = quoted_all(t);
                if let [name, sha, rest @ ..] = &q[..] {
                    c.files.push(RuntimeFile { name: name.clone(), sha256: sha.to_lowercase(), source: rest.first().unwrap_or(name).clone() });
                }
            } else if t.starts_with("Label =") {
                c.label = value(t, &vars);
            } else if t.starts_with("Folder =") {
                c.folder = value(t, &vars);
            } else if t.starts_with("Signer =") {
                c.signer = value(t, &vars);
            } else if t.starts_with("ArchiveSha256 =") {
                let sha = value(t, &vars).to_lowercase();
                c.archive = Some((c.archive.take().map_or(String::new(), |a| a.0), sha));
            } else if t.starts_with("Archive =") {
                let url = value(t, &vars);
                c.archive = Some((url, c.archive.take().map_or(String::new(), |a| a.1)));
            } else if t.starts_with("Base =") {
                c.base = value(t, &vars);
            }
        }
    }
    out.retain(|c| {
        let from = match &c.archive {
            Some((url, sha)) => known_host(url) && sha256_like(sha) && c.base.is_empty(),
            None => known_host(&format!("{}/", c.base)) && !c.base.contains('$'),
        };
        let files = !c.files.is_empty() && c.files.iter().all(|f| plain_path(&f.name) && plain_path(&f.source) && sha256_like(&f.sha256));
        from && files && !c.id.is_empty() && (c.folder.is_empty() || plain_path(&c.folder))
    });
    out
}

/// What `scripts\get-runtimes.ps1` of a release says of Direct3D: the package
/// (only Microsoft's, on NuGet), its SHA-256, and the file's. `None` when the
/// script does not say it the way 0.7.5's does.
pub fn direct3d_of(script: &str) -> Option<Direct3d> {
    let c = components(script).into_iter().find(|c| c.id == "D3D12")?;
    let (url, archive_sha256) = c.archive?;
    let file = c.files.into_iter().find(|f| f.name == "D3D12Core.dll")?;
    let safe = url.starts_with("https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/") && url.ends_with(".nupkg") && file.source.ends_with("/D3D12Core.dll");
    safe.then_some(Direct3d { url, archive_sha256, dll_sha256: file.sha256, inside: file.source })
}

/// Vodka's folder, when the engine is in it (`<root>\vodka\bin\vodka.exe`).
pub fn dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("vodka");
    d.join("bin").join("vodka.exe").is_file().then_some(d)
}

/// The release installed: the one an install of ours noted (`engine.txt`), else, for files taken
/// from Vodka's own install or put by hand, the one its own `CHANGELOG.md` beside the exe starts
/// with (`## 0.8.1 - ...` is `v0.8.1`). Empty for none, or one that says nothing of itself.
pub fn installed(root: &Path) -> String {
    let text = fs::read_to_string(root.join("vodka").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    match (words.next(), words.next()) {
        (Some("vodka"), Some(tag)) => tag.to_string(),
        _ => dir(root).and_then(|d| fs::read_to_string(d.join("bin").join("CHANGELOG.md")).ok()).and_then(|t| changelog_tag(&t)).unwrap_or_default(),
    }
}

/// The version a changelog starts with, as a release's tag: its first `## ` title that begins with
/// a version number (digits and dots, at most 20 characters).
pub(crate) fn changelog_tag(text: &str) -> Option<String> {
    let first = text.lines().filter_map(|l| l.strip_prefix("## ")).map(|l| l.trim_start_matches('v').split_whitespace().next().unwrap_or("")).next()?;
    let ok = first.len() <= 20 && first.contains('.') && first.starts_with(|c: char| c.is_ascii_digit()) && first.chars().all(|c| c.is_ascii_digit() || c == '.');
    ok.then(|| format!("v{first}"))
}

#[test]
fn a_vodka_without_our_note_tells_its_version_by_its_own_changelog() {
    assert_eq!(changelog_tag("# Changelog\n\n## 0.8.1 - Launcher fix\n\ntext\n\n## 0.8.0 - Major\n"), Some("v0.8.1".into()));
    assert_eq!((changelog_tag("## v0.9.0\r\n"), changelog_tag("# Changelog\n"), changelog_tag("## Unreleased\n## 0.8.1\n"), changelog_tag("## 1.2.3-rc<script>\n")), (Some("v0.9.0".into()), None, None, None));
    let root = std::env::temp_dir().join(format!("cta-vodka-tag-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bin = root.join("vodka").join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("CHANGELOG.md"), "# Changelog\n\n## 0.8.1 - x\n").unwrap();
    assert_eq!(installed(&root), "", "no engine, no version");
    fs::write(bin.join("vodka.exe"), b"v").unwrap();
    assert_eq!(installed(&root), "v0.8.1");
    fs::write(root.join("vodka").join("engine.txt"), "vodka v0.7.5").unwrap();
    assert_eq!(installed(&root), "v0.7.5", "our own note first");
    let _ = fs::remove_dir_all(&root);
}

/// Said when Vodka's releases cannot be listed: GitHub closed its repository on 2026-12-22 (a takedown) and its
/// author stopped, so nothing can be installed or updated from there; one already on the PC is still imported.
pub const CLOSED: &str = "La source de Vodka ne répond plus : son dépôt est fermé depuis le 22/12/2026. Ni installation ni mise à jour possibles. Un Vodka déjà sur ce PC se reprend par « Rechercher les moteurs déjà installés ».";

/// Its releases, or that its source is closed.
pub(crate) fn releases() -> Result<Vec<serde_json::Value>, String> {
    backend::releases(REPO).map_err(|_| CLOSED.to_string())
}

fn release() -> Result<backend::EngineRelease, String> {
    backend::pick_release(&releases()?, ARCHIVE.0, ARCHIVE.1, None, false).ok_or_else(|| CLOSED.to_string())
}

/// The newest release: its tag and the size of its archive.
pub fn latest() -> Result<(String, u64), String> {
    release().map(|r| (r.tag, r.size))
}

/// The folder under `at` that holds `vodka.exe`: `at` itself or the one
/// folder an archive wraps everything in.
fn unpacked_root(at: &Path) -> Option<PathBuf> {
    if at.join("vodka.exe").is_file() {
        return Some(at.to_path_buf());
    }
    fs::read_dir(at).ok()?.flatten().map(|e| e.path()).find(|p| p.join("vodka.exe").is_file())
}

fn same_sha256(file: &Path, sha256: &str) -> bool {
    backend::file_sha256(file).is_some_and(|h| h.eq_ignore_ascii_case(sha256))
}

fn untar(archive: &Path, to: &Path, only: Option<&str>) -> bool {
    let mut cmd = Command::new(backend::system32("tar.exe"));
    cmd.arg("-xf").arg(archive).arg("-C").arg(to);
    if let Some(one) = only {
        cmd.arg(one);
    }
    cmd.creation_flags(backend::CREATE_NO_WINDOW).status().is_ok_and(|s| s.success())
}

/// Puts Direct3D's file in `fresh\D3D12`: a copy of one already on this PC
/// (`have`, in order) when it is the wanted one, Microsoft's package
/// otherwise (`get` downloads an address into a file, checking its SHA-256).
fn direct3d_put(want: &Direct3d, fresh: &Path, have: &[PathBuf], tmp: &Path, get: &dyn Fn(&str, &Path, &str) -> Result<(), String>) -> Result<(), String> {
    let to = fresh.join("D3D12");
    fs::create_dir_all(&to).map_err(|e| format!("Vodka non installé : {e}"))?;
    let dll = to.join("D3D12Core.dll");
    if let Some(found) = have.iter().find(|p| same_sha256(p, &want.dll_sha256)) {
        return fs::copy(found, &dll).map(|_| ()).map_err(|e| format!("Vodka non installé : {e}"));
    }
    let pkg = tmp.join("d3d12.zip");
    get(&want.url, &pkg, &want.archive_sha256)?;
    let out = tmp.join("d3d12");
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let got = want.inside.split('/').fold(out.clone(), |p, part| p.join(part));
    if !untar(&pkg, &out, Some(&want.inside)) || !same_sha256(&got, &want.dll_sha256) {
        return Err("Fichier Direct3D de Microsoft différent de celui attendu : rien n'a été installé.".into());
    }
    fs::copy(&got, &dll).map(|_| ()).map_err(|e| format!("Vodka non installé : {e}"))
}

/// Lays the unpacked engine `fresh` as `<home>\bin`, the one before kept
/// whole in `bin_avant_maj` with what the player had added carried over.
fn lay(home: &Path, fresh: &Path, tag: &str) -> Result<(), String> {
    let (bin, before) = (home.join("bin"), home.join("bin_avant_maj"));
    for name in LEFT_OUT {
        let p = fresh.join(name);
        let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
    }
    let _ = fs::remove_dir_all(&before);
    if bin.exists() {
        fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
    }
    if let Err(e) = fs::rename(fresh, &bin).or_else(|_| backend::copy_dir(fresh, &bin)) {
        let _ = fs::remove_dir_all(&bin);
        let _ = fs::rename(&before, &bin);
        return Err(format!("Vodka non installé : {e}"));
    }
    for name in CARRIED {
        let (from, to) = (before.join(name), bin.join(name));
        if to.exists() {
            continue;
        }
        let _ = if from.is_dir() { backend::copy_dir(&from, &to) } else if from.is_file() { fs::copy(&from, &to).map(|_| ()) } else { Ok(()) };
    }
    fs::write(home.join("engine.txt"), format!("vodka {tag}")).map_err(|e| e.to_string())
}

/// Installs the newest release, or updates to it: the archive downloaded and
/// checked against the SHA-256 GitHub publishes for it, Direct3D's file put
/// beside the engine, then the swap. Nothing of an install already there is
/// touched before everything is ready. `said` hears each step. The tag.
pub fn install(root: &Path, mut said: impl FnMut(&str)) -> Result<String, String> {
    let new = release()?;
    let home = root.join("vodka");
    let tmp = home.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| format!("Vodka non installé : {e}"))?;
    let done = (|| {
        said("download");
        let zip = tmp.join("vodka.zip");
        backend::fetch(&new.url, &zip, &new.sha256)?;
        said("unpack");
        if !untar(&zip, &tmp.join("x"), None) {
            return Err("Archive illisible.".to_string());
        }
        let fresh = unpacked_root(&tmp.join("x")).ok_or("L'archive ne contient pas vodka.exe.")?;
        if !fresh.join("shader-replace").is_dir() {
            return Err("L'archive ne contient pas le dossier shader-replace.".to_string());
        }
        said("runtime");
        let want = fs::read_to_string(fresh.join("scripts").join("get-runtimes.ps1")).ok().and_then(|t| direct3d_of(&t)).unwrap_or_else(direct3d_known);
        let have = [home.join("bin"), root.join("larp").join("bin")].map(|b| b.join("D3D12").join("D3D12Core.dll"));
        direct3d_put(&want, &fresh, &have, &tmp, &|url, to, sha| backend::fetch(url, to, sha))?;
        said("install");
        lay(&home, &fresh, &new.tag)
    })();
    let _ = fs::remove_dir_all(&tmp);
    done.map(|_| new.tag)
}

/// The sets offered for a card (`nv`, `amd`, `arc`), by their name in the
/// script: the ones the card's own features need, then the ones a player may
/// want. Direct3D is not here: the install puts it.
fn offered(card: &str) -> Vec<(&'static str, bool)> {
    let mut out = match card {
        "nv" => vec![("DLSS", true), ("Streamline", true), ("XeSS", false), ("MFG", false)],
        "arc" => vec![("XeSS", true), ("FSR", true)],
        _ => vec![("FSR", true), ("XeSS", false)],
    };
    out.push(("SDL3", false));
    out
}

/// The card's maker as [`offered`] names it, from the engine made for it.
pub fn card_of(engine: &str) -> &'static str {
    match engine {
        "city-nv" => "nv",
        "city-arc" => "arc",
        _ => "amd",
    }
}

fn component_dir(bin: &Path, c: &Component) -> PathBuf {
    if c.folder.is_empty() { bin.to_path_buf() } else { bin.join(&c.folder) }
}

fn file_at(dir: &Path, name: &str) -> PathBuf {
    name.split('/').fold(dir.to_path_buf(), |p, part| p.join(part))
}

/// The files of a set the engine loads: its programs. Its licence texts come with a download and are
/// not what makes it usable; a set that names no program is judged on all its files.
fn programs(c: &Component) -> Vec<&RuntimeFile> {
    let dlls: Vec<&RuntimeFile> = c.files.iter().filter(|f| f.name.to_ascii_lowercase().ends_with(".dll")).collect();
    if dlls.is_empty() { c.files.iter().collect() } else { dlls }
}

/// Where a set stands: `here` (every program of it in Vodka's folder, whatever its version: the ones
/// Vodka's own launcher put come with an imported engine, without the licence texts and not always of
/// the version the script names, and the engine loads them all the same), `larp` (its folder is read
/// from Larp's, which holds every program of it by name), or `none`. A download still checks each file
/// against the SHA-256 the script names ([`component_put`]).
fn state(root: &Path, bin: &Path, c: &Component) -> &'static str {
    let own = component_dir(bin, c);
    if programs(c).iter().all(|f| file_at(&own, &f.name).is_file()) {
        return "here";
    }
    let larp = root.join("larp").join("bin").join(&c.folder);
    if !c.folder.is_empty() && RUNTIMES.iter().any(|r| r.1 == c.folder) && programs(c).iter().all(|f| file_at(&larp, &f.name).is_file()) {
        return "larp";
    }
    "none"
}

/// The addresses a set is downloaded from: its archive, or each of its files.
fn addresses(c: &Component) -> Vec<String> {
    match &c.archive {
        Some((url, _)) => vec![url.clone()],
        None => c.files.iter().map(|f| format!("{}/{}", c.base, f.source)).collect(),
    }
}

/// The size a server announces for an address (after its redirections); none when it says nothing.
fn announced_size(url: &str) -> Option<u64> {
    let out = Command::new(backend::system32("curl.exe"))
        .args(["-sIL", "--fail", "-A", "cta-launcher", "--connect-timeout", "10", "--max-time", "20", url])
        .creation_flags(backend::CREATE_NO_WINDOW)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).lines().filter_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())).last()
}

fn installed_script(root: &Path) -> Option<String> {
    fs::read_to_string(dir(root)?.join("bin").join("scripts").join("get-runtimes.ps1")).ok()
}

/// The sets offered for this PC's card with where each stands, for the page:
/// its name, whether the card's features need it, its state, where it comes
/// from, whether the script names a signer for it, and for one not there yet
/// the size to download when the server says it. Empty without Vodka.
pub fn runtimes(root: &Path, card: &str) -> Vec<serde_json::Value> {
    let Some(script) = installed_script(root) else { return Vec::new() };
    let bin = root.join("vodka").join("bin");
    let all = components(&script);
    offered(card)
        .into_iter()
        .filter_map(|(id, needed)| {
            let c = all.iter().find(|c| c.id == id)?;
            let st = state(root, &bin, c);
            let from = addresses(c);
            let host = from.first().and_then(|u| u.split('/').nth(2)).unwrap_or("").to_string();
            // Who publishes it there: the first two parts of a GitHub address.
            let source = from.first().map(|u| u.split('/').skip(2).take(3).collect::<Vec<_>>().join("/")).unwrap_or(host);
            let size = if st == "none" { from.iter().map(|u| announced_size(u)).sum::<Option<u64>>() } else { None };
            Some(serde_json::json!({"id": c.id, "label": c.label, "needed": needed, "state": st, "source": source, "signed": !c.signer.is_empty(), "size": size}))
        })
        .collect()
}

/// Puts the set `c` in the engine's folder `bin`: downloaded into `tmp`
/// (`get` downloads an address into a file, checking its SHA-256), each file
/// checked against the SHA-256 the script names, and only then put in place,
/// all of them or none.
fn component_put(c: &Component, bin: &Path, tmp: &Path, get: &dyn Fn(&str, &Path, &str) -> Result<(), String>) -> Result<(), String> {
    let stage = tmp.join("files");
    let differs = || format!("Fichier téléchargé différent de celui attendu, rien n'a été installé : {}", c.label);
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let mut staged = Vec::new();
    match &c.archive {
        Some((url, sha)) => {
            let pkg = tmp.join("set.zip");
            get(url, &pkg, sha)?;
            let out = tmp.join("set");
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            for f in &c.files {
                let got = file_at(&out, &f.source);
                if !untar(&pkg, &out, Some(&f.source)) || !same_sha256(&got, &f.sha256) {
                    return Err(differs());
                }
                staged.push((got, f));
            }
        }
        None => {
            for (n, f) in c.files.iter().enumerate() {
                let got = stage.join(n.to_string());
                get(&format!("{}/{}", c.base, f.source), &got, &f.sha256)?;
                if !same_sha256(&got, &f.sha256) {
                    return Err(differs());
                }
                staged.push((got, f));
            }
        }
    }
    let to = component_dir(bin, c);
    for (got, f) in staged {
        let at = file_at(&to, &f.name);
        let put = at.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| fs::copy(&got, &at).map(|_| ()));
        put.map_err(|e| format!("Fichiers non installés : {e}"))?;
    }
    Ok(())
}

/// Downloads and installs the set `id` of the installed release's list,
/// among those offered for the card. `said` hears each step.
pub fn runtime_get(root: &Path, card: &str, id: &str, mut said: impl FnMut(&str)) -> Result<(), String> {
    let home = dir(root).ok_or("Moteur Vodka introuvable (vodka\\bin\\vodka.exe)")?;
    let c = installed_script(root)
        .map(|t| components(&t))
        .unwrap_or_default()
        .into_iter()
        .find(|c| c.id == id && offered(card).iter().any(|o| o.0 == id))
        .ok_or("Fichiers inconnus de cette version de Vodka.")?;
    let tmp = home.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    said("download");
    let done = component_put(&c, &home.join("bin"), &tmp, &|url, to, sha| backend::fetch(url, to, sha));
    let _ = fs::remove_dir_all(&tmp);
    done
}

/// Where the engine finds a vendor's files: its own folder when it holds
/// them, else Larp's (the same files, already on this PC).
fn runtime(root: &Path, folder: &str, file: &str) -> Option<PathBuf> {
    [root.join("vodka"), root.join("larp")].into_iter().map(|e| e.join("bin").join(folder)).find(|d| d.join(file).is_file())
}

/// The vendor folders a run names to the engine (`LARP_DLSS_PATH` and the rest), for a start made by another
/// program (VIrage's benchmark runner, `virage.rs`).
pub(crate) fn runtimes_env(root: &Path) -> Vec<(&'static str, PathBuf)> {
    RUNTIMES.iter().filter_map(|(var, folder, file)| runtime(root, folder, file).map(|d| (*var, d))).collect()
}

/// The engine's command with the environment every use of it has, as Vodka's
/// launcher gives it to a run and to a shader preparation alike: its folders
/// made and named by the `LARP_*` variables, the vendor folders, and nothing
/// of what this PC's environment says of Larp. Its arguments are the caller's.
fn engine_command(root: &Path, game: &Path) -> Result<Command, String> {
    let home = dir(root).ok_or("Moteur Vodka introuvable (vodka\\bin\\vodka.exe)")?;
    let bin = home.join("bin");
    let (cache, data, mods) = (home.join("cache"), home.join("data"), home.join("mods"));
    for d in [cache.join("shaders"), data.clone(), mods.clone(), home.join("logs")] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    if !bin.join("shader-replace").is_dir() {
        return Err("Dossier shader-replace de Vodka introuvable : réinstalle Vodka.".into());
    }
    let mut cmd = Command::new(bin.join("vodka.exe"));
    cmd.current_dir(&bin);
    for (k, _) in std::env::vars() {
        if k.starts_with("LARP_") || k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    cmd.env("LARP_LOG", "info").env("NO_COLOR", "1");
    if let Some(folder) = game.parent() {
        cmd.env("LARP_GAME_DIR", folder);
    }
    cmd.env("LARP_CACHE_DIR", &cache).env("LARP_DATA_DIR", &data).env("LARP_SHADER_REPLACE", bin.join("shader-replace"));
    // Its own mods folder, empty until the player puts something in it: a
    // mod made for Larp is not loaded into another engine unasked.
    cmd.env("LARP_MODS_DIR", &mods);
    for (var, folder, file) in RUNTIMES {
        if let Some(d) = runtime(root, folder, file) {
            cmd.env(var, d);
        }
    }
    Ok(cmd)
}

/// The command that starts the game with Vodka. Nothing of the launcher's
/// Larp settings is passed: Vodka's options are its own, kept in its
/// `settings.ini` and changed from its menu over the game.
fn command(root: &Path, game: &Path, s: &Settings) -> Result<Command, String> {
    let mut cmd = engine_command(root, game)?;
    cmd.arg("run").arg(game).arg("--execute");
    cmd.args(["--console", if s.console == "series-s" { "series-s" } else { "series-x" }]);
    // What Vodka takes at its start and does not keep in its file (the resolution), from the shared settings.
    for (var, value) in crate::backend::vodka_passed(root) {
        cmd.env(var, value);
    }
    // The controller options chosen in the launcher that Vodka names (`pad_options`).
    for (var, value) in crate::pad_options::env("vodka", &s.display) {
        cmd.env(var, value);
    }
    // A run asked without mods: the engine's own switch (it leaves the proxies beside it, put aside by the caller).
    for (k, v) in crate::modsx::run_env("vodka", s) {
        cmd.env(k, v);
    }
    // The achievements, when asked for: our file in its mods folder keeps them
    // in the one file both engines share; taken out of the folder otherwise.
    if let Some(file) = crate::succes::ready(root, s)? {
        cmd.env(crate::succes::WHERE, file);
        // The game's own photos (its photo and studio modes): our file reads the frames the engine shows
        // and keeps them where the launcher's pictures are.
        cmd.env(crate::succes::PHOTO_DIR, crate::capture::dir(root));
        // Not with a Vodka that keeps the game's photos itself (0.7.7 and after: taken before its panels are drawn).
        if s.display.get("shot_game").map(String::as_str) == Some("0") || own_photos(root) {
            cmd.env(crate::succes::PHOTO_GAME, "0");
        }
    }
    Ok(cmd)
}

/// The arguments of a shader preparation by its mode, as Vodka's launcher
/// gives them: `full` (every pipeline too), `fast` (the shaders only) or
/// `balanced`. `None` for another mode.
fn prepare_args(mode: &str) -> Option<&'static [&'static str]> {
    match mode {
        "full" => Some(&["--pipelines"]),
        "fast" => Some(&[]),
        "balanced" => Some(&["--prepare-mode", "balanced"]),
        _ => None,
    }
}

/// The command that prepares the game's shaders ahead of a run
/// (`vodka.exe prepare-shaders <game folder>`), with the environment of a run,
/// its output piped and no window.
fn prepare_command(root: &Path, game: &Path, mode: &str) -> Result<Command, String> {
    let args = prepare_args(mode).ok_or_else(|| format!("Mode de préparation inconnu : {mode}"))?;
    let folder = game.parent().ok_or("Exe du jeu introuvable")?;
    let mut cmd = engine_command(root, game)?;
    cmd.arg("prepare-shaders").arg(folder).args(args);
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    cmd.creation_flags(backend::CREATE_NO_WINDOW);
    Ok(cmd)
}

/// Prepares the game's shaders with Vodka in the mode asked (see
/// [`prepare_args`]). `started` is given the process's id, so that it can be
/// stopped; `said` each line it writes, from its output and its errors alike,
/// in the order they come. Its exit code once it has ended (`None` when it
/// was killed); the settings are the launcher's and say nothing to Vodka.
pub fn prepare(root: &Path, _settings: &Settings, mode: &str, started: impl FnOnce(u32), mut said: impl FnMut(&str)) -> Result<Option<i32>, String> {
    use std::io::{BufRead, BufReader};
    let (game, ok) = backend::game_exe(root);
    let game = game.filter(|_| ok).ok_or("Exe du jeu introuvable")?;
    let mut child = prepare_command(root, Path::new(&game), mode)?.spawn().map_err(|e| format!("Préparation des shaders impossible : {e}"))?;
    started(child.id());
    // Both streams through one channel, each read by a thread of its own, so that neither fills while the other is read.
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

/// How far a preparation is, from a line it writes, read as Vodka's own
/// launcher reads it: `PROGRESS <done>/<total>` or `programs <done>
/// translated of <total>`. Vodka has no command that counts what is left
/// without doing it: the count only exists while it works.
pub fn progress(line: &str) -> Option<(u64, u64)> {
    let t = line.trim();
    let (done, total) = if let Some(rest) = t.strip_prefix("PROGRESS ") {
        rest.split_whitespace().next()?.split_once('/')?
    } else {
        let (done, total) = t.strip_prefix("programs ")?.trim().split_once(" translated of ")?;
        (done, total.split_whitespace().next()?)
    };
    let (done, total): (u64, u64) = (done.parse().ok()?, total.parse().ok()?);
    (total > 0).then_some((done.min(total), total))
}

/// What a preparation says it did, from its last line (`prepared <n>/<total>
/// shaders (<c> cached, <t> newly translated, <p> pipelines, <s> skipped)`):
/// the shaders prepared, of how many, and the pipelines made.
pub fn summary(line: &str) -> Option<(u64, u64, u64)> {
    let (counts, rest) = line.trim().strip_prefix("prepared ")?.trim_start().split_once(" shaders (")?;
    let (prepared, total) = counts.split_once('/')?;
    let pipelines = rest.split_once(" newly translated, ")?.1.split_once(" pipelines, ")?.0;
    Some((prepared.parse().ok()?, total.parse().ok()?, pipelines.parse().ok()?))
}

fn prepared_file(root: &Path) -> PathBuf {
    root.join("vodka").join("prepared.json")
}

/// Keeps what a preparation that ended well did, with its mode and the
/// engine's version, for [`prepared`] to tell later.
pub fn prepared_keep(root: &Path, mode: &str, (shaders, total, pipelines): (u64, u64, u64)) {
    let tag = installed(root);
    let _ = fs::write(prepared_file(root), serde_json::json!({"tag": tag, "mode": mode, "shaders": shaders, "total": total, "pipelines": pipelines}).to_string());
}

/// Notes the shaders an import brought as prepared (`mode`: `imported`), when none of ours was
/// noted and the cache holds shaders and pipelines: its own launcher made them.
pub fn prepared_taken(root: &Path) {
    let cache = root.join("vodka").join("cache");
    let holds = |name: &str| fs::read_dir(cache.join(name)).is_ok_and(|mut d| d.next().is_some());
    if prepared(root).is_some() || !holds("shaders") || !holds("pipelines") {
        return;
    }
    let n = fs::read_dir(cache.join("shaders")).map(|d| d.flatten().count() as u64).unwrap_or(0).max(1);
    let _ = fs::write(prepared_file(root), serde_json::json!({"tag": installed(root), "mode": "imported", "shaders": n, "total": n, "pipelines": 0}).to_string());
}

/// The last preparation that ended well (`mode`, `shaders`, `total`,
/// `pipelines`), while it still holds: made by the version installed, and
/// its shader cache still there. `None` otherwise: to be prepared.
pub fn prepared(root: &Path) -> Option<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(prepared_file(root)).ok()?).ok()?;
    let tag = installed(root);
    let same = !tag.is_empty() && v["tag"] == tag.as_str();
    let cache = fs::read_dir(root.join("vodka").join("cache")).is_ok_and(|mut d| d.next().is_some());
    (same && cache && v["shaders"].as_u64().is_some_and(|n| n > 0)).then_some(v)
}

/// Removes Vodka from the game's folder: the engine, its caches, its logs,
/// its settings and its saves, Larp's folder never touched. With `keep_saves`
/// its saves are first kept as a copy of the launcher's (see
/// [`saves::keep_copy_of`]), and nothing is removed when that copy fails.
/// Refused when the folder is reached through a link or a junction or is not
/// inside the game's folder; a link found inside is removed, never followed.
/// The id of the copy made, if one was.
pub fn remove(root: &Path, keep_saves: bool) -> Result<Option<String>, String> {
    let (home, going) = (root.join("vodka"), root.join(".vodka-retire"));
    // What an earlier removal cut short left, under the name it was given then.
    if saves::inside(root, &going).is_ok() && fs::symlink_metadata(&going).is_ok_and(|m| m.is_dir()) {
        let _ = fs::remove_dir_all(&going);
    }
    let Ok(md) = fs::symlink_metadata(&home) else { return Ok(None) };
    // `inside` refuses a link or a junction on the way, the folder itself included.
    if saves::inside(root, &home).is_err() || !md.is_dir() {
        return Err(format!("Suppression refusée : {}", home.display()));
    }
    let kept = if keep_saves { saves::keep_copy_of(root, "vodka")? } else { None };
    // Renamed first: a file in use refuses that, and then nothing at all is removed.
    fs::rename(&home, &going).map_err(|e| format!("Vodka non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    fs::remove_dir_all(&going).map_err(|e| format!("Vodka non retiré, ferme ce qui utilise ses fichiers : {e}"))?;
    Ok(kept)
}

/// Whether the installed Vodka keeps the game's photos itself (its photo and studio modes), as
/// PNG files in `data\screenshots`: 0.7.7 and after, told by its own words. Read once per file.
pub fn own_photos(root: &Path) -> bool {
    static READ: std::sync::Mutex<Option<((u64, Option<std::time::SystemTime>), bool)>> = std::sync::Mutex::new(None);
    let exe = root.join("vodka").join("bin").join("vodka.exe");
    let Ok(md) = exe.metadata() else { return false };
    let key = (md.len(), md.modified().ok());
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, own)) = read.as_ref().filter(|(k, _)| *k == key) {
        return *own;
    }
    let own = fs::read(&exe).is_ok_and(|bytes| memchr::memmem::find(&bytes, b"data directory's screenshots folder").is_some());
    *read = Some((key, own));
    own
}

/// Where that Vodka keeps them.
pub fn photos_dir(root: &Path) -> PathBuf {
    root.join("vodka").join("data").join("screenshots")
}

/// Starts the game with Vodka, its output in `<vodka>\logs\play.log`. The
/// log's path is returned.
pub fn launch(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    let (game, ok) = backend::game_exe(root);
    let game = game.filter(|_| ok).ok_or("Exe du jeu introuvable")?;
    let mut cmd = command(root, Path::new(&game), s)?;
    // A frame on demand for the launcher's pictures, taken before the engine's panels are drawn
    // (`capture.rs`): its capture folder, and frames at full size.
    cmd.env("LARP_CAPTURE", crate::capture::frames_start(root)).env("LARP_CAPTURE_FULLRES", "1");
    let logs = root.join("vodka").join("logs");
    let log = logs.join("play.log");
    backend::keep_logs(&logs);
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    cmd.stdout(out).stderr(err);
    cmd.creation_flags(backend::ABOVE_NORMAL_PRIORITY_CLASS | backend::CREATE_NO_WINDOW);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The lines of 0.7.5's `scripts\get-runtimes.ps1` about Direct3D and the package after it.
    const SCRIPT: &str = r"$dlss = 'https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689'
$runtimes = [ordered]@{
    D3D12 = @{
        Folder = 'D3D12'
        Signer = 'Microsoft Corporation'
        Archive = 'https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/1.620.2/microsoft.direct3d.d3d12.1.620.2.nupkg'
        ArchiveSha256 = '70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC'
        Files = @(
            (New-RuntimeFile 'D3D12Core.dll' '70A6D47D335B4A15180544C01A35B84474522A369DC582D85FE057313A3AEAA0' 'build/native/bin/x64/D3D12Core.dll')
            (New-RuntimeFile 'LICENSE.txt' 'C30B054818F141F016901BBB6260069BED3BDB0EE30BBAD52F389258EC1A50AF')
        )
    }
    Streamline = @{
        Archive = 'https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip'
        ArchiveSha256 = '32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B'
    }
}";

    fn settings() -> Settings {
        Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: BTreeMap::new(), display: BTreeMap::new() }
    }

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cta-vodka-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn the_release_script_names_microsofts_direct3d_package_and_its_file() {
        assert_eq!(direct3d_of(SCRIPT), Some(direct3d_known()), "what is kept for a script that cannot be read is 0.7.5's own");
        // Another version of the package is followed.
        let newer = SCRIPT.replace("1.620.2", "1.700.1").replace("70A6D47D", "AAAAAAAA");
        let got = direct3d_of(&newer).unwrap();
        assert!(got.url.ends_with("/1.700.1/microsoft.direct3d.d3d12.1.700.1.nupkg") && got.dll_sha256.starts_with("aaaaaaaa"));
        // Never another host, never a path out of the package, never half a hash.
        assert_eq!(direct3d_of(&SCRIPT.replace("https://api.nuget.org/", "https://example.org/")), None);
        assert_eq!(direct3d_of(&SCRIPT.replace("build/native/bin/x64/D3D12Core.dll", "../../D3D12Core.dll")), None);
        assert_eq!(direct3d_of(&SCRIPT.replace("70A6D47D335B4A15", "70A6")), None);
        // The next package's hash is not taken for Direct3D's.
        assert_eq!(direct3d_of(&SCRIPT.replace("        ArchiveSha256 = '70489669C2BBEAF318B62D72B0AC3E753D521387BFC848C9763791C4E920BFCC'\n", "")), None);
        assert_eq!(direct3d_of("nothing of the kind"), None);
    }

    /// 0.7.5's own script, when the trial copy of the release is on this PC (`CTA_TEST_VODKA_SCRIPT`): every set it lists is read whole.
    #[test]
    fn every_set_of_the_real_script_is_read() {
        let Some(path) = std::env::var_os("CTA_TEST_VODKA_SCRIPT") else { return };
        let all = components(&fs::read_to_string(path).unwrap());
        let ids: Vec<&str> = all.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["D3D12", "DLSS", "DLSSRR", "DLSSLATEWARP", "DLSSINT8", "Streamline", "MFG", "FSR", "XeSS", "SDL3"]);
        let by = |id: &str| all.iter().find(|c| c.id == id).unwrap();
        assert_eq!(by("FSR").base, "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX");
        assert_eq!(by("FSR").files.iter().map(|f| f.source.as_str()).collect::<Vec<_>>(), ["signedbin/amd_fidelityfx_loader_dx12.dll", "signedbin/amd_fidelityfx_upscaler_dx12.dll", "signedbin/amd_fidelityfx_framegeneration_dx12.dll", "docs/license.md"]);
        assert!(by("DLSSRR").base.ends_with("/lib/Windows_x86_64/rel") && by("DLSSRR").base.starts_with("https://github.com/NVIDIA/DLSS/raw/"));
        assert!(by("MFG").signer.is_empty() && by("Streamline").signer == "NVIDIA Corporation" && by("SDL3").folder.is_empty());
        assert_eq!(by("Streamline").files.len(), 10);
    }

    #[test]
    fn the_sets_of_the_script_are_read_and_an_unsafe_one_is_left_out() {
        let script = r#"$fsr = 'https://github.com/GPUOpen/FidelityFX/raw/abc/Kits'
$runtimes = @{
    FSR = @{
        Label = 'AMD FidelityFX SDK'
        Folder = 'fsr'
        Signer = 'Advanced Micro Devices'
        Base = $fsr
        Files = @(
            (New-RuntimeFile 'loader.dll' 'AA00000000000000000000000000000000000000000000000000000000000001' 'signedbin/loader.dll')
            (New-RuntimeFile 'LICENSE.md' 'AA00000000000000000000000000000000000000000000000000000000000002' 'docs/license.md')
        )
    }
    Deep = @{
        Label = 'Under a folder of the address'
        Folder = 'dlss'
        Base = "$fsr/lib/rel"
        Files = @(
            (New-RuntimeFile 'a.dll' 'AA00000000000000000000000000000000000000000000000000000000000003')
        )
    }
    Elsewhere = @{
        Label = 'Not where the vendors publish'
        Archive = 'https://example.org/x.zip'
        ArchiveSha256 = 'AA00000000000000000000000000000000000000000000000000000000000004'
        Files = @(
            (New-RuntimeFile 'x.dll' 'AA00000000000000000000000000000000000000000000000000000000000005')
        )
    }
    Out = @{
        Label = 'A path out of its folder'
        Archive = 'https://github.com/a/b/releases/download/v1/x.zip'
        ArchiveSha256 = 'AA00000000000000000000000000000000000000000000000000000000000006'
        Files = @(
            (New-RuntimeFile '../x.dll' 'AA00000000000000000000000000000000000000000000000000000000000007')
        )
    }
    Tool = @{
        Label = 'A tool nobody signs'
        Archive = 'https://github.com/a/b/releases/download/v1/tool.zip'
        ArchiveSha256 = 'AA00000000000000000000000000000000000000000000000000000000000008'
        Files = @(
            (New-RuntimeFile 'tool.dll' 'AA00000000000000000000000000000000000000000000000000000000000009')
        )
    }
}
function After { }
"#;
        let all = components(script);
        assert_eq!(all.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["FSR", "Deep", "Tool"]);
        let fsr = &all[0];
        assert_eq!((fsr.label.as_str(), fsr.folder.as_str(), fsr.signer.as_str()), ("AMD FidelityFX SDK", "fsr", "Advanced Micro Devices"));
        assert_eq!(fsr.base, "https://github.com/GPUOpen/FidelityFX/raw/abc/Kits");
        assert_eq!(fsr.files[1], RuntimeFile { name: "LICENSE.md".into(), sha256: "aa00000000000000000000000000000000000000000000000000000000000002".into(), source: "docs/license.md".into() });
        assert_eq!(all[1].base, "https://github.com/GPUOpen/FidelityFX/raw/abc/Kits/lib/rel");
        assert_eq!(all[1].files[0].source, "a.dll", "a file with no other place is under its own name");
        assert!(all[2].signer.is_empty() && all[2].folder.is_empty() && all[2].archive.as_ref().unwrap().0.ends_with("/tool.zip"));
        assert_eq!(addresses(fsr), ["https://github.com/GPUOpen/FidelityFX/raw/abc/Kits/signedbin/loader.dll", "https://github.com/GPUOpen/FidelityFX/raw/abc/Kits/docs/license.md"]);
        // What each card is offered, the needed ones first; never Direct3D, which the install puts.
        assert_eq!(offered("nv"), [("DLSS", true), ("Streamline", true), ("XeSS", false), ("MFG", false), ("SDL3", false)]);
        assert_eq!(offered("amd"), [("FSR", true), ("XeSS", false), ("SDL3", false)]);
        assert_eq!(offered("arc"), [("XeSS", true), ("FSR", true), ("SDL3", false)]);
        assert_eq!((card_of("city-nv"), card_of("city-arc"), card_of("city-amd"), card_of("larp")), ("nv", "arc", "amd", "amd"));
    }

    #[test]
    fn a_set_is_put_whole_or_not_at_all_each_file_checked() {
        let root = scratch("set");
        let (bin, tmp) = (root.join("vodka").join("bin"), root.join("tmp"));
        fs::create_dir_all(&bin).unwrap();
        let sha = |text: &str| {
            let f = root.join("probe");
            fs::write(&f, text).unwrap();
            backend::file_sha256(&f).unwrap()
        };
        let file = |name: &str, text: &str| RuntimeFile { name: name.into(), sha256: sha(text), source: format!("signedbin/{name}") };
        let c = Component { id: "FSR".into(), label: "AMD FidelityFX SDK".into(), folder: "fsr".into(), signer: "Advanced Micro Devices".into(), archive: None, base: "https://github.com/x/y/raw/z".into(), files: vec![file("amd_fidelityfx_loader_dx12.dll", "loader"), file("up.dll", "upscaler")] };
        assert_eq!(state(&root, &bin, &c), "none");
        // Larp holds the folder: it is read from there.
        let larp = root.join("larp").join("bin").join("fsr");
        fs::create_dir_all(&larp).unwrap();
        for f in &c.files {
            fs::write(larp.join(&f.name), "whatever version Larp came with").unwrap();
        }
        assert_eq!(state(&root, &bin, &c), "larp");
        // One file that is not the one named: nothing is put.
        let wrong = |url: &str, to: &Path, _: &str| -> Result<(), String> { fs::write(to, if url.ends_with("up.dll") { "something else" } else { "loader" }).map_err(|e| e.to_string()) };
        fs::create_dir_all(&tmp).unwrap();
        assert!(component_put(&c, &bin, &tmp, &wrong).is_err());
        assert!(!bin.join("fsr").exists());
        // The files named, each from its own address under the set's.
        let asked = std::cell::RefCell::new(Vec::new());
        let right = |url: &str, to: &Path, _: &str| -> Result<(), String> {
            asked.borrow_mut().push(url.to_string());
            fs::write(to, if url.ends_with("up.dll") { "upscaler" } else { "loader" }).map_err(|e| e.to_string())
        };
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        component_put(&c, &bin, &tmp, &right).unwrap();
        assert_eq!(*asked.borrow(), ["https://github.com/x/y/raw/z/signedbin/amd_fidelityfx_loader_dx12.dll", "https://github.com/x/y/raw/z/signedbin/up.dll"]);
        assert_eq!(fs::read_to_string(bin.join("fsr").join("up.dll")).unwrap(), "upscaler");
        assert_eq!(state(&root, &bin, &c), "here");
        // An imported Vodka: the programs its own launcher put, of another version and without the
        // licence text the script names, are there all the same.
        let theirs = scratch("set-theirs");
        let tb = theirs.join("vodka").join("bin");
        fs::create_dir_all(tb.join("fsr")).unwrap();
        let with_text = Component { files: c.files.iter().cloned().chain([file("LICENSE.md", "text")]).collect(), ..c.clone() };
        fs::write(tb.join("fsr").join("amd_fidelityfx_loader_dx12.dll"), "another version").unwrap();
        assert_eq!(state(&theirs, &tb, &with_text), "none");
        fs::write(tb.join("fsr").join("up.dll"), "another version").unwrap();
        assert_eq!(state(&theirs, &tb, &with_text), "here");
        let _ = fs::remove_dir_all(&theirs);
        // Its own folder now goes before Larp's when the game starts.
        assert_eq!(runtime(&root, "fsr", "amd_fidelityfx_loader_dx12.dll"), Some(bin.join("fsr")));
        let _ = fs::remove_dir_all(&root);
    }

    /// A set downloaded for real into a scratch install (`CTA_TEST_VODKA_BIN` names an unpacked release, `CTA_TEST_SET` the set; SDL3 by default).
    #[test]
    #[ignore]
    fn a_real_set_downloads_and_checks() {
        let root = scratch("realset");
        let bin = root.join("vodka").join("bin");
        fs::create_dir_all(bin.join("scripts")).unwrap();
        let from = PathBuf::from(std::env::var_os("CTA_TEST_VODKA_BIN").expect("CTA_TEST_VODKA_BIN"));
        fs::copy(from.join("scripts").join("get-runtimes.ps1"), bin.join("scripts").join("get-runtimes.ps1")).unwrap();
        fs::write(bin.join("vodka.exe"), "").unwrap();
        let id = std::env::var("CTA_TEST_SET").unwrap_or_else(|_| "SDL3".into());
        let card = std::env::var("CTA_TEST_CARD").unwrap_or_else(|_| "amd".into());
        let before = runtimes(&root, &card);
        println!("before {before:?}");
        runtime_get(&root, &card, &id, |_| {}).unwrap();
        let after = runtimes(&root, &card);
        println!("after {after:?}");
        assert!(after.iter().any(|r| r["id"] == id.as_str() && r["state"] == "here"));
        assert!(runtime_get(&root, &card, "D3D12", |_| {}).is_err() && runtime_get(&root, &card, "DLSSINT8", |_| {}).is_err(), "only what is offered for the card");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_preparation_is_followed_by_its_lines_and_kept_while_it_holds() {
        assert_eq!(progress("PROGRESS 120/4812 shaders"), Some((120, 4812)));
        assert_eq!(progress("  programs 30 translated of 900 (12 cached)"), Some((30, 900)));
        assert_eq!(progress("PROGRESS 9/0"), None);
        assert_eq!(progress("warming up"), None);
        assert_eq!(summary("prepared 4800/4812 shaders (4000 cached, 800 newly translated, 9120 pipelines, 12 skipped)"), Some((4800, 4812, 9120)));
        assert_eq!(summary("prepared 0/0 shaders (no shader containers found)"), None);
        let root = scratch("prepared");
        let home = root.join("vodka");
        fs::create_dir_all(home.join("bin")).unwrap();
        fs::write(home.join("bin").join("vodka.exe"), "").unwrap();
        fs::write(home.join("engine.txt"), "vodka v0.7.5").unwrap();
        assert!(prepared(&root).is_none(), "never prepared");
        prepared_keep(&root, "full", (4800, 4812, 9120));
        assert!(prepared(&root).is_none(), "no shader cache: to prepare");
        fs::create_dir_all(home.join("cache").join("shaders")).unwrap();
        let p = prepared(&root).unwrap();
        assert_eq!((p["mode"].as_str(), p["shaders"].as_u64(), p["total"].as_u64(), p["pipelines"].as_u64()), (Some("full"), Some(4800), Some(4812), Some(9120)));
        // Another version of the engine: its preparation is to be made again.
        fs::write(home.join("engine.txt"), "vodka v0.7.6").unwrap();
        assert!(prepared(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn direct3d_is_copied_from_this_pc_when_it_is_the_wanted_file_and_downloaded_otherwise() {
        let root = scratch("d3d");
        let (fresh, tmp) = (root.join("fresh"), root.join("tmp"));
        fs::create_dir_all(&tmp).unwrap();
        let (other, right) = (root.join("other.dll"), root.join("right.dll"));
        fs::write(&other, "another version").unwrap();
        fs::write(&right, "the wanted version").unwrap();
        let mut want = direct3d_known();
        want.dll_sha256 = backend::file_sha256(&right).unwrap();
        let never = |_: &str, _: &Path, _: &str| -> Result<(), String> { panic!("nothing is downloaded when the file is already here") };
        direct3d_put(&want, &fresh, &[root.join("absent.dll"), other.clone(), right.clone()], &tmp, &never).unwrap();
        assert_eq!(fs::read_to_string(fresh.join("D3D12").join("D3D12Core.dll")).unwrap(), "the wanted version");
        // None here is the wanted one: the package is asked for, by its address and SHA-256; one that fails installs nothing.
        let asked = std::cell::RefCell::new(Vec::new());
        let fails = |url: &str, _: &Path, sha: &str| -> Result<(), String> {
            asked.borrow_mut().push((url.to_string(), sha.to_string()));
            Err("Téléchargement interrompu (connexion coupée ou trop lente).".into())
        };
        let fresh2 = root.join("fresh2");
        assert!(direct3d_put(&want, &fresh2, &[other], &tmp, &fails).is_err());
        assert_eq!(*asked.borrow(), vec![(want.url.clone(), want.archive_sha256.clone())]);
        assert!(!fresh2.join("D3D12").join("D3D12Core.dll").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// The whole install against GitHub, into a scratch folder (`cargo test -- --ignored the_newest_release`).
    /// `CTA_TEST_D3D12` names a `D3D12Core.dll` standing for Larp's, so that nothing is asked of NuGet when it is the wanted one.
    #[test]
    #[ignore]
    fn the_newest_release_installs_whole() {
        let root = scratch("real");
        if let Some(dll) = std::env::var_os("CTA_TEST_D3D12") {
            let d = root.join("larp").join("bin").join("D3D12");
            fs::create_dir_all(&d).unwrap();
            fs::copy(dll, d.join("D3D12Core.dll")).unwrap();
        }
        let mut steps = Vec::new();
        let tag = install(&root, |s| steps.push(s.to_string())).unwrap();
        println!("installed {tag}, steps {steps:?}");
        let bin = dir(&root).unwrap().join("bin");
        assert_eq!(installed(&root), tag);
        assert_eq!(steps, ["download", "unpack", "runtime", "install"]);
        let script = fs::read_to_string(bin.join("scripts").join("get-runtimes.ps1")).unwrap();
        let want = direct3d_of(&script).expect("the release's script still says Direct3D's package the way 0.7.5's does");
        println!("{want:?}");
        assert!(same_sha256(&bin.join("D3D12").join("D3D12Core.dll"), &want.dll_sha256));
        assert!(bin.join("shader-replace").is_dir() && bin.join("LICENSE").is_file() && !bin.join("vodka-launcher.exe").exists());
        assert!(!root.join("vodka").join("update").exists());
        command(&root, Path::new(r"F:\jeu\game.exe"), &settings()).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_update_keeps_the_engine_before_and_what_the_player_added() {
        let root = scratch("lay");
        let home = root.join("vodka");
        assert!(dir(&root).is_none() && installed(&root).is_empty());
        let unpack = |name: &str, exe: &str| {
            let fresh = root.join(name);
            fs::create_dir_all(fresh.join("shader-replace")).unwrap();
            fs::create_dir_all(fresh.join("linux")).unwrap();
            fs::write(fresh.join("vodka.exe"), exe).unwrap();
            fs::write(fresh.join("vodka-launcher.exe"), "its launcher").unwrap();
            fs::write(fresh.join("linux").join("run.sh"), "").unwrap();
            fresh
        };
        fs::create_dir_all(&home).unwrap();
        lay(&home, &unpack("a", "first"), "v0.7.5").unwrap();
        let bin = home.join("bin");
        assert!(dir(&root).is_some());
        assert_eq!(installed(&root), "v0.7.5");
        assert!(!bin.join("vodka-launcher.exe").exists() && !bin.join("linux").exists(), "only the engine is kept");
        // What the player added with Vodka's own tools.
        fs::create_dir_all(bin.join("fsr")).unwrap();
        fs::write(bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll"), "fsr").unwrap();
        fs::write(bin.join("SDL3.dll"), "sdl").unwrap();
        lay(&home, &unpack("b", "second"), "v0.7.6").unwrap();
        assert_eq!(fs::read_to_string(bin.join("vodka.exe")).unwrap(), "second");
        assert_eq!(installed(&root), "v0.7.6");
        assert_eq!(fs::read_to_string(home.join("bin_avant_maj").join("vodka.exe")).unwrap(), "first");
        assert_eq!(fs::read_to_string(bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll")).unwrap(), "fsr");
        assert_eq!(fs::read_to_string(bin.join("SDL3.dll")).unwrap(), "sdl");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_game_is_started_as_vodkas_launcher_starts_it_with_its_own_folders() {
        let root = scratch("run");
        assert!(command(&root, Path::new(r"F:\jeu\game.exe"), &settings()).is_err(), "no engine, no start");
        let bin = root.join("vodka").join("bin");
        fs::create_dir_all(bin.join("shader-replace")).unwrap();
        fs::write(bin.join("vodka.exe"), "").unwrap();
        // FSR is in Larp's folder only, XeSS in both: Vodka's own goes first.
        for (engine, folder, file) in [("larp", "fsr", "amd_fidelityfx_loader_dx12.dll"), ("larp", "xess", "libxess.dll"), ("vodka", "xess", "libxess.dll")] {
            let d = root.join(engine).join("bin").join(folder);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(file), "").unwrap();
        }
        let mut s = settings();
        s.console = "series-s".into();
        s.overrides.insert("LARP_SOMETHING_OF_LARP".into(), Some("1".into()));
        let cmd = command(&root, Path::new(r"F:\jeu\game.exe"), &s).unwrap();
        let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(args, ["run", r"F:\jeu\game.exe", "--execute", "--console", "series-s"]);
        assert_eq!(cmd.get_current_dir(), Some(bin.as_path()));
        let env: BTreeMap<String, Option<PathBuf>> = cmd.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(PathBuf::from))).collect();
        let at = |k: &str| env.get(k).cloned().flatten();
        let home = root.join("vodka");
        assert_eq!(at("LARP_GAME_DIR"), Some(PathBuf::from(r"F:\jeu")));
        assert_eq!(at("LARP_DATA_DIR"), Some(home.join("data")));
        assert_eq!(at("LARP_CACHE_DIR"), Some(home.join("cache")));
        assert_eq!(at("LARP_SHADER_REPLACE"), Some(bin.join("shader-replace")));
        assert_eq!(at("LARP_MODS_DIR"), Some(home.join("mods")));
        assert_eq!(at("LARP_FSR_PATH"), Some(root.join("larp").join("bin").join("fsr")));
        assert_eq!(at("LARP_XESS_PATH"), Some(bin.join("xess")));
        assert!(!env.contains_key("LARP_DLSS_PATH") && !env.contains_key("LARP_STREAMLINE_DIR"), "a folder that is not there is not named");
        assert!(!env.contains_key("LARP_SOMETHING_OF_LARP"), "Larp's own switches are not Vodka's");
        assert!(home.join("cache").join("shaders").is_dir() && home.join("data").is_dir() && home.join("logs").is_dir());
        assert!(!env.contains_key("LARP_NO_MODS"), "mods on unless this run is asked without them");
        // A run asked without mods (`modsx`): the engine's own switch.
        s.display.insert(crate::modsx::RUN_KEY.into(), "off".into());
        let cmd = command(&root, Path::new(r"F:\jeu\game.exe"), &s).unwrap();
        assert!(cmd.get_envs().any(|(k, v)| k == "LARP_NO_MODS" && v == Some(std::ffi::OsStr::new("1"))));
        s.display.remove(crate::modsx::RUN_KEY);
        // Without its replacement shaders the engine is not started.
        fs::remove_dir_all(bin.join("shader-replace")).unwrap();
        assert!(command(&root, Path::new(r"F:\jeu\game.exe"), &s).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_shaders_are_prepared_as_vodkas_launcher_prepares_them_in_each_mode() {
        let root = scratch("prepare");
        let game = Path::new(r"F:\jeu\game.exe");
        assert!(prepare_command(&root, game, "fast").is_err(), "no engine, no preparation");
        let bin = root.join("vodka").join("bin");
        fs::create_dir_all(bin.join("shader-replace")).unwrap();
        fs::write(bin.join("vodka.exe"), "").unwrap();
        let d = root.join("larp").join("bin").join("fsr");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("amd_fidelityfx_loader_dx12.dll"), "").unwrap();
        let home = root.join("vodka");
        for (mode, tail) in [("full", &["--pipelines"][..]), ("fast", &[][..]), ("balanced", &["--prepare-mode", "balanced"][..])] {
            let cmd = prepare_command(&root, game, mode).unwrap();
            assert_eq!(cmd.get_program(), bin.join("vodka.exe").as_os_str());
            let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
            let mut want = vec!["prepare-shaders".to_string(), r"F:\jeu".to_string()];
            want.extend(tail.iter().map(|s| s.to_string()));
            assert_eq!(args, want, "{mode}");
            assert_eq!(cmd.get_current_dir(), Some(bin.as_path()));
            let env: BTreeMap<String, Option<PathBuf>> = cmd.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(PathBuf::from))).collect();
            let at = |k: &str| env.get(k).cloned().flatten();
            // The same environment as a run's.
            assert_eq!(at("LARP_GAME_DIR"), Some(PathBuf::from(r"F:\jeu")));
            assert_eq!(at("LARP_CACHE_DIR"), Some(home.join("cache")));
            assert_eq!(at("LARP_DATA_DIR"), Some(home.join("data")));
            assert_eq!(at("LARP_SHADER_REPLACE"), Some(bin.join("shader-replace")));
            assert_eq!(at("LARP_LOG"), Some(PathBuf::from("info")));
            assert_eq!(at("NO_COLOR"), Some(PathBuf::from("1")));
            assert_eq!(at("LARP_FSR_PATH"), Some(d.clone()));
            assert!(!env.contains_key("LARP_DLSS_PATH"));
        }
        // Only the modes its launcher knows.
        assert!(prepare_command(&root, game, "").is_err() && prepare_command(&root, game, "--pipelines").is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vodka_is_removed_whole_its_saves_kept_on_asking_and_larps_folder_never_touched() {
        let root = scratch("remove");
        assert_eq!(remove(&root, true), Ok(None), "nothing to remove");
        let put = |rel: &str, text: &str| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        };
        let scid = "0009000000000001\\00000000-0000-0000-0000-00007952987a";
        for engine in ["larp", "vodka"] {
            put(&format!("{engine}\\data\\7952987A\\saves\\{scid}\\SARC0015~f3\\v1\\0"), &format!("slot of {engine}"));
            put(&format!("{engine}\\data\\7952987A\\saves\\{scid}\\SARC0015~f3\\v1\\manifest"), "m");
            put(&format!("{engine}\\data\\7952987A\\settings.ini"), engine);
            put(&format!("{engine}\\cache\\shaders\\a"), "x");
            put(&format!("{engine}\\logs\\play.log"), "x");
        }
        put("vodka\\bin\\vodka.exe", "");
        put("larp\\bin\\larp.exe", "");
        let kept = remove(&root, true).unwrap().expect("its saves are copied first");
        assert!(!root.join("vodka").exists() && !root.join(".vodka-retire").exists());
        let copy = saves::backups(&root).into_iter().find(|b| b.id == kept).unwrap();
        assert_eq!((copy.meta.kind.as_str(), copy.meta.label.as_str()), ("manual", "Vodka"));
        let in_copy = saves::backups_dir(&root).join(&kept).join("saves").join(scid).join("SARC0015~f3\\v1\\0");
        assert_eq!(fs::read_to_string(in_copy).unwrap(), "slot of vodka");
        for stays in ["larp\\bin\\larp.exe", "larp\\cache\\shaders\\a", "larp\\logs\\play.log", "larp\\data\\7952987A\\settings.ini"] {
            assert!(root.join(stays).is_file(), "{stays}");
        }
        assert_eq!(fs::read_to_string(saves::saves_dir(&root).join(scid).join("SARC0015~f3\\v1\\0")).unwrap(), "slot of larp");
        // Without keeping the saves: no copy made.
        put("vodka\\bin\\vodka.exe", "");
        put(&format!("vodka\\data\\7952987A\\saves\\{scid}\\Other~1\\v1\\manifest"), "m");
        let before = saves::backups(&root).len();
        assert_eq!(remove(&root, false), Ok(None));
        assert!(!root.join("vodka").exists());
        assert_eq!(saves::backups(&root).len(), before);
        let _ = fs::remove_dir_all(&root);
    }

    /// A junction, made as Windows' own `mklink /J` does (no rights needed).
    fn junction(at: &Path, to: &Path) -> bool {
        Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success())
    }

    #[test]
    fn a_vodka_folder_that_is_a_junction_is_not_followed_nor_removed() {
        let root = scratch("remove-link");
        let out = scratch("remove-link-outside");
        fs::write(out.join("precious"), "x").unwrap();
        if junction(&root.join("vodka"), &out) {
            assert!(remove(&root, true).is_err());
            assert!(remove(&root, false).is_err());
            assert!(out.join("precious").is_file());
            fs::remove_dir(root.join("vodka")).unwrap();
        }
        // One inside the folder: the junction goes, what it points to stays.
        fs::create_dir_all(root.join("vodka\\bin")).unwrap();
        fs::write(root.join("vodka\\bin\\vodka.exe"), "").unwrap();
        let inner = junction(&root.join("vodka\\cache"), &out);
        assert_eq!(remove(&root, false), Ok(None));
        assert!(!root.join("vodka").exists());
        assert!(out.join("precious").is_file(), "inner junction made: {inner}");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&out);
    }
}
