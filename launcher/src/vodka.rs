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

use crate::backend::{self, Settings};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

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

/// The text between the first pair of single quotes after `after` in `line`.
fn quoted(line: &str, after: &str) -> Option<String> {
    let rest = &line[line.find(after)? + after.len()..];
    let rest = &rest[rest.find('\'')? + 1..];
    Some(rest[..rest.find('\'')?].to_string())
}

fn sha256_like(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// What `scripts\get-runtimes.ps1` of a release says of Direct3D: the package
/// (only Microsoft's, on NuGet), its SHA-256, and the file's. `None` when the
/// script does not say it the way 0.7.5's does.
pub fn direct3d_of(script: &str) -> Option<Direct3d> {
    let lines: Vec<&str> = script.lines().collect();
    let at = lines.iter().position(|l| l.contains("Archive =") && l.contains("microsoft.direct3d.d3d12"))?;
    let url = quoted(lines[at], "Archive =")?;
    let rest = &lines[at + 1..];
    // Its own lines end where the next package starts.
    let end = rest.iter().position(|l| l.contains("Archive =") || l.contains("Base =")).unwrap_or(rest.len());
    let own = &rest[..end];
    let archive_sha256 = own.iter().find(|l| l.contains("ArchiveSha256 ="))?;
    let archive_sha256 = quoted(archive_sha256, "ArchiveSha256 =")?.to_lowercase();
    let file = own.iter().find(|l| l.contains("New-RuntimeFile 'D3D12Core.dll'"))?;
    let mut words = file.split('\'').skip(1).step_by(2);
    let (_, dll_sha256, inside) = (words.next()?, words.next()?.to_lowercase(), words.next()?.to_string());
    let safe = url.starts_with("https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/") && url.ends_with(".nupkg") && !inside.contains("..") && inside.ends_with("/D3D12Core.dll");
    (safe && sha256_like(&archive_sha256) && sha256_like(&dll_sha256)).then_some(Direct3d { url, archive_sha256, dll_sha256, inside })
}

/// Vodka's folder, when the engine is in it (`<root>\vodka\bin\vodka.exe`).
pub fn dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("vodka");
    d.join("bin").join("vodka.exe").is_file().then_some(d)
}

/// The release an install of ours put there; empty for none or one put by hand.
pub fn installed(root: &Path) -> String {
    let text = fs::read_to_string(root.join("vodka").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    match (words.next(), words.next()) {
        (Some("vodka"), Some(tag)) => tag.to_string(),
        _ => String::new(),
    }
}

fn release() -> Result<backend::EngineRelease, String> {
    backend::pick_release(&backend::releases(REPO)?, ARCHIVE.0, ARCHIVE.1, None).ok_or_else(|| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string())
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

/// Where the engine finds a vendor's files: its own folder when it holds
/// them, else Larp's (the same files, already on this PC).
fn runtime(root: &Path, folder: &str, file: &str) -> Option<PathBuf> {
    [root.join("vodka"), root.join("larp")].into_iter().map(|e| e.join("bin").join(folder)).find(|d| d.join(file).is_file())
}

/// The command that starts the game with Vodka, and its log's path. Nothing
/// of the launcher's Larp settings is passed: Vodka's options are its own,
/// kept in its `settings.ini` and changed from its menu over the game.
fn command(root: &Path, game: &Path, s: &Settings) -> Result<Command, String> {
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
    cmd.arg("run").arg(game).arg("--execute");
    cmd.args(["--console", if s.console == "series-s" { "series-s" } else { "series-x" }]);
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

/// Starts the game with Vodka, its output in `<vodka>\logs\play.log`. The
/// log's path is returned.
pub fn launch(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    let (game, ok) = backend::game_exe(root);
    let game = game.filter(|_| ok).ok_or("Exe du jeu introuvable")?;
    let mut cmd = command(root, Path::new(&game), s)?;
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
        // Without its replacement shaders the engine is not started.
        fs::remove_dir_all(bin.join("shader-replace")).unwrap();
        assert!(command(&root, Path::new(r"F:\jeu\game.exe"), &s).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
