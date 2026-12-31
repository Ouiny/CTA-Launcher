//! What the game's folder holds besides the game: the installed engine, its
//! caches, and what older engines, updates and backups left behind, each with
//! its size; and the removal of what the installed engine no longer reads.
//!
//! Nothing is removed that [`scan`] did not list as old or as another file,
//! and nothing outside the game's folder ([`checked`]).

use serde::Serialize;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

/// Whether the installed engine reads an item.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Read by the installed engine, or not known to be left behind.
    Current,
    /// Left behind by an update, another driver or an engine no longer used.
    Old,
    /// A backup someone made by hand: removed one at a time only.
    Other,
}

/// One folder or file of the list.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Item {
    /// Its path under the game's folder, with backslashes: the page gives it
    /// back to have the item removed.
    pub id: String,
    /// What it is: `shaders`, `pipelines`, `images`, `dstorage`, `cache`
    /// (the installed engine's caches), `blobs` (compiled pipelines of
    /// another driver or engine), `family` (a cache of the engine family used
    /// before Larp), `engine` (the engine an update replaced), `exe` (the
    /// `larp.exe` an update went over), `update` (what an interrupted update
    /// left), `launcher` (a launcher from before), `backup` and `folder`
    /// (made by hand), `captures` (the pictures of the game the launcher
    /// keeps) and `reports` (the archives it made for whoever helps).
    /// For Vodka's items, `logs` too (its engine's logs, made by hand's state).
    pub kind: &'static str,
    pub state: State,
    pub size: u64,
    /// The engine whose folder holds it, `larp`, `vodka`, `bogdy` or `mandy`; empty for what is beside them.
    pub engine: &'static str,
}

/// The installed engine's size (`larp\bin` without the backups listed apart),
/// Vodka's, VIctory Bogdy's and Mandy's (`vodka\bin`, `bogdy\bin`, `mandy\bin`, none when not installed) and the list.
#[derive(Serialize, Debug)]
pub struct Storage {
    pub engine: u64,
    pub vodka: Option<u64>,
    pub bogdy: Option<u64>,
    pub mandy: Option<u64>,
    pub enginehook: Option<u64>,
    pub items: Vec<Item>,
}

/// What is never removed, nor anything holding it: the saves and the
/// launcher's copies of them, the mods, the logs of Larp and of the launcher
/// (its settings are among them), each engine itself and its settings.
/// Vodka's and VIctory Bogdy's logs may go: they hold their runs' output only.
/// EngineHook keeps its saves, their copies, its settings and its keys in `data`, beside its logs.
const KEPT: [&str; 36] = [
    "enginehook\\data\\saves",
    "enginehook\\data\\save-copies",
    "enginehook\\data\\enginehook-settings.ini",
    "enginehook\\data\\enginehook-keys.ini",
    "enginehook\\bin\\enginehook.exe",
    "enginehook\\engine.txt",
    "enginehook\\cache.txt",
    "larp\\data",
    "larp\\save-backups",
    "larp\\mods",
    "larp\\achievements",
    "larp\\logs",
    "larp\\bin\\larp.exe",
    "larp\\engine.txt",
    "larp\\options.ini",
    "larp\\bindings.ini",
    "larp\\controls.ini",
    "vodka\\data",
    "vodka\\mods",
    "vodka\\bin\\vodka.exe",
    "vodka\\engine.txt",
    "bogdy\\data",
    "bogdy\\bin\\victory-amd.exe",
    "bogdy\\bin\\mods",
    "bogdy\\engine.txt",
    "bogdy\\adopted.txt",
    "bogdy\\prepared.json",
    "mandy\\data",
    "mandy\\bin\\leonida.exe",
    "mandy\\bin\\mods",
    "mandy\\engine.txt",
    "mandy\\adopted.txt",
    "mandy\\prepared.json",
    "mandy\\launch.ini",
    "logs",
    "config.bat",
];

/// A symbolic link or a junction (any reparse point): never followed.
fn link(md: &fs::Metadata) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    md.file_type().is_symlink() || md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// The bytes under `path` and when the newest file there was written. Links
/// are not followed and count for nothing.
pub(crate) fn measure(path: &Path) -> (u64, Option<SystemTime>) {
    let (mut size, mut newest) = (0, None);
    let mut todo = vec![path.to_path_buf()];
    let mut first = true;
    while let Some(p) = todo.pop() {
        // The first one by its own data; what a folder holds by its entries',
        // which Windows gives with the listing.
        let md = if first { fs::symlink_metadata(&p) } else { Err(std::io::ErrorKind::Other.into()) };
        first = false;
        match md {
            Ok(md) if link(&md) => continue,
            Ok(md) if md.is_file() => {
                size += md.len();
                newest = newest.max(md.modified().ok());
                continue;
            }
            _ => {}
        }
        for e in fs::read_dir(&p).into_iter().flatten().flatten() {
            let Ok(md) = e.metadata() else { continue };
            if link(&md) {
            } else if md.is_dir() {
                todo.push(e.path());
            } else {
                size += md.len();
                newest = newest.max(md.modified().ok());
            }
        }
    }
    (size, newest)
}

/// The entries of a folder that are not links: name, whether a folder.
fn entries(dir: &Path) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let md = e.metadata().ok()?;
            (!link(&md)).then(|| (e.file_name().to_string_lossy().into_owned(), md.is_dir()))
        })
        .collect();
    out.sort_by_key(|(n, _)| n.to_lowercase());
    out
}

/// A folder of compiled pipelines (larp-gpu `pipeline/blobs.rs`): `blobs`
/// (an engine before the folders by driver, or Wine), or `blobs-` and the
/// graphics card, its driver and the mode (`blobs-windows-v1-…`), or the
/// vkd3d-proton host.
fn blobs_dir(name: &str) -> bool {
    name == "blobs" || name.starts_with("blobs-")
}

/// A launcher kept from before an update: `… Launcher … (avant ….exe`.
fn launcher_before(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".exe") && n.contains("launcher") && n.contains("(avant ")
}

/// What is on disk under `root` (the folder of the launcher and `larp`).
/// `exe` is the running launcher, never listed.
///
/// What counts as old:
/// - in `larp\cache\pipelines`, every folder of compiled pipelines but the one
///   written last: the engine names that folder after the graphics card and
///   its driver, and reads no other;
/// - `larp\bin_avant_maj`, `larp\bin\larp.exe.bak_avant_maj` and `larp\update`,
///   which our own updates of the engine leave;
/// - `cache` and `vkd3d-proton.cache` of the engine family from before Larp
///   (beside the launcher or in `_ancien_moteur`), once Larp is installed:
///   Larp is given `larp\cache` and reads nothing else;
/// - the launchers kept from before an update.
///
/// The translated shaders, the lists of pipelines, the game's images and
/// the game data are keyed by content inside their files, which tell nothing
/// by their names: they are current, whole.
pub fn scan(root: &Path, exe: Option<&Path>) -> Storage {
    let mut items = Vec::new();
    let mut add = |rel: &[&str], kind: &'static str, state: State, size: u64| {
        let engine = match rel.first() {
            Some(&"larp") => "larp",
            Some(&"vodka") => "vodka",
            Some(&"bogdy") => "bogdy",
            Some(&"mandy") => "mandy",
            Some(&"enginehook") => "enginehook",
            _ => "",
        };
        items.push(Item { id: rel.join("\\"), kind, state, size, engine });
    };
    let larp = root.join("larp");
    let installed = larp.join("bin").join("larp.exe").is_file();

    // The installed engine's caches.
    caches(root, "larp", State::Current, &mut add);

    // The engine, and what its updates and hands left beside it.
    let bin = larp.join("bin");
    let mut engine = measure(&bin).0;
    for (name, dir) in entries(&bin) {
        if dir || !name.to_lowercase().starts_with("larp.exe.bak_") {
            continue;
        }
        let size = measure(&bin.join(&name)).0;
        engine = engine.saturating_sub(size);
        let ours = name == "larp.exe.bak_avant_maj";
        add(&["larp", "bin", &name], if ours { "exe" } else { "backup" }, if ours { State::Old } else { State::Other }, size);
    }
    for (name, kind) in [("bin_avant_maj", "engine"), ("update", "update")] {
        if entries(&larp).iter().any(|(n, d)| *d && n == name) {
            add(&["larp", name], kind, State::Old, measure(&larp.join(name)).0);
        }
    }

    // Vodka, VIctory Bogdy and Mandy, the other engines, laid out as Larp is: their caches (read by
    // them while they are installed, left behind otherwise), the engine an update replaced and
    // what an interrupted one left (old), and their logs, which only the player removes. Their
    // saves, settings and mods are never listed.
    let mut others = [("vodka", "vodka.exe", None), ("bogdy", "victory-amd.exe", None), ("mandy", "leonida.exe", None), ("enginehook", "enginehook.exe", None)];
    for (name, exe, size) in &mut others {
        let home = root.join(*name);
        if !fs::symlink_metadata(&home).is_ok_and(|md| md.is_dir() && !link(&md)) {
            continue;
        }
        let bin = home.join("bin");
        let here = bin.join(*exe).is_file();
        caches(root, name, if here { State::Current } else { State::Old }, &mut add);
        let found = entries(&home);
        for (part, kind, state) in [("bin_avant_maj", "engine", State::Old), ("update", "update", State::Old), ("logs", "logs", State::Other)] {
            if found.iter().any(|(n, d)| *d && n == part) {
                let size = measure(&home.join(part)).0;
                if size > 0 || state == State::Old {
                    add(&[name, part], kind, state, size);
                }
            }
        }
        // EngineHook writes its own logs beside its saves (`data\logs`): a run's output only.
        if *name == "enginehook" {
            let size = measure(&home.join("data").join("logs")).0;
            if size > 0 {
                add(&[name, "data", "logs"], "logs", State::Other, size);
            }
        }
        *size = here.then(|| measure(&bin).0);
    }
    let (vodka_engine, bogdy_engine, mandy_engine, enginehook_engine) = (others[0].2, others[1].2, others[2].2, others[3].2);

    // Beside the launcher: the engine family from before, launchers from before, backups made by hand.
    let family = if installed { State::Old } else { State::Current };
    let aside = "_ancien_moteur";
    let here = entries(root);
    for (name, dir) in &here {
        let path = root.join(name);
        if (*dir && name == "cache") || (!*dir && name == "vkd3d-proton.cache") {
            add(&[name], "family", family, measure(&path).0);
        } else if *dir && name == aside {
            for (n, d) in entries(&path) {
                if (d && n == "cache") || (!d && n == "vkd3d-proton.cache") {
                    add(&[name, &n], "family", family, measure(&path.join(&n)).0);
                }
            }
            add(&[name], "folder", State::Other, measure(&path).0);
        } else if *dir && name.to_lowercase().starts_with("sauvegarde") {
            add(&[name], "backup", State::Other, measure(&path).0);
        } else if !*dir && !same(&path, exe) && (launcher_before(name) || exe.is_some_and(|e| same(&path, Some(&e.with_extension("old"))))) {
            // A copy named by hand is a backup of the player's; the `.old` an update left is ours.
            add(&[name], "launcher", if launcher_before(name) { State::Other } else { State::Old }, measure(&path).0);
        }
    }
    // What the launcher itself keeps for the player: removed only when asked, one at a time.
    for (rel, kind) in [(&["captures"][..], "captures"), (&["logs", "reports"][..], "reports")] {
        let path = rel.iter().fold(root.to_path_buf(), |p, part| p.join(part));
        if fs::symlink_metadata(&path).is_ok_and(|md| md.is_dir() && !link(&md)) {
            let size = measure(&path).0;
            if size > 0 {
                add(rel, kind, State::Other, size);
            }
        }
    }
    Storage { engine, vodka: vodka_engine, bogdy: bogdy_engine, mandy: mandy_engine, enginehook: enginehook_engine, items }
}

/// An engine's caches (`<engine>\cache`): each folder as what it is, in
/// `pipelines` every folder of compiled pipelines but the one written last
/// apart and old (the engine names that folder after the graphics card and its
/// driver, and reads no other). `state` is what the rest is: current for the
/// installed engine.
fn caches(root: &Path, engine: &str, state: State, add: &mut impl FnMut(&[&str], &'static str, State, u64)) {
    let cache = root.join(engine).join("cache");
    for (name, dir) in entries(&cache) {
        if !(dir && name == "pipelines") {
            let kind = ["shaders", "images", "dstorage"].into_iter().find(|k| dir && *k == name).unwrap_or("cache");
            add(&[engine, "cache", &name], kind, state, measure(&cache.join(&name)).0);
            continue;
        }
        let pipelines = cache.join(&name);
        let (mut rest, mut blobs) = (0, Vec::new());
        for (n, d) in entries(&pipelines) {
            let (size, newest) = measure(&pipelines.join(&n));
            if d && blobs_dir(&n) {
                blobs.push((n, size, newest));
            } else {
                rest += size;
            }
        }
        // The folder written last is the one in use; when none holds a file, none is told apart.
        let last = blobs.iter().filter_map(|b| b.2).max();
        let in_use = blobs.iter().position(|b| b.2 == last);
        let mut old = Vec::new();
        for (i, (n, size, _)) in blobs.into_iter().enumerate() {
            if last.is_none() || Some(i) == in_use {
                rest += size;
            } else {
                old.push((n, size));
            }
        }
        add(&[engine, "cache", &name], "pipelines", state, rest);
        for (n, size) in old {
            add(&[engine, "cache", &name, &n], "blobs", State::Old, size);
        }
    }
}

/// Whether two paths name the same file.
fn same(a: &Path, b: Option<&Path>) -> bool {
    b.is_some_and(|b| a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b))
}

/// The launcher's own archives of logs, the one folder under `logs` that may go.
const REPORTS: &str = "logs\\reports";

/// Whether an item's path is one of [`KEPT`], inside one, or holds one.
fn kept(id: &str) -> bool {
    let id = id.to_lowercase();
    if id == REPORTS {
        return false;
    }
    KEPT.iter().any(|k| id == *k || id.starts_with(&format!("{k}\\")) || k.starts_with(&format!("{id}\\")))
}

/// The path of an item to remove, if it may be: named by plain folder and
/// file names under `root`, none of [`KEPT`], reached through no link or
/// junction, and really inside `root` once resolved.
pub fn checked(root: &Path, id: &str) -> Result<PathBuf, String> {
    let refused = || format!("Suppression refusée : {id}");
    let rel = Path::new(id);
    if id.is_empty() || id.contains(['/', ':']) || kept(id) || !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(refused());
    }
    let mut path = root.to_path_buf();
    for part in rel.components() {
        path.push(part);
        if !fs::symlink_metadata(&path).is_ok_and(|md| !link(&md)) {
            return Err(refused());
        }
    }
    let (root, real) = (fs::canonicalize(root).map_err(|_| refused())?, fs::canonicalize(&path).map_err(|_| refused())?);
    match real.strip_prefix(&root) {
        Ok(under) if under.components().count() == rel.components().count() => Ok(path),
        _ => Err(refused()),
    }
}

/// Removes the items of these ids, or every old one (`all_old`), and returns
/// the bytes freed. The list is made again first: an id that is not in it,
/// or that the engine reads, refuses the whole request before anything is
/// removed.
pub fn remove(root: &Path, exe: Option<&Path>, ids: &[String], all_old: bool) -> Result<u64, String> {
    let found = scan(root, exe).items;
    let wanted: Vec<&Item> = if all_old {
        found.iter().filter(|i| i.state == State::Old).collect()
    } else {
        ids.iter()
            .map(|id| found.iter().find(|i| i.id == *id && i.state != State::Current).ok_or(format!("Suppression refusée : {id}")))
            .collect::<Result<_, _>>()?
    };
    let paths = wanted.iter().map(|i| checked(root, &i.id)).collect::<Result<Vec<_>, _>>()?;
    let mut freed = 0;
    for (item, path) in wanted.iter().zip(paths) {
        // One inside another removed just before (a cache in a folder) is gone already.
        let Ok(md) = fs::symlink_metadata(&path) else { continue };
        // `remove_dir_all` removes a link found inside, not what it points to.
        let done = if md.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
        done.map_err(|e| format!("Non supprimé : {} ({e})", item.id))?;
        freed += item.size;
    }
    Ok(freed)
}

#[link(name = "kernel32")]
extern "system" {
    fn GetDiskFreeSpaceExW(dir: *const u16, free_to_caller: *mut u64, total: *mut u64, free_total: *mut u64) -> i32;
}

/// The space left on the disk that holds `dir`, in bytes, as Windows gives it to this user; None
/// when the folder cannot be read (a disk gone, a path that does not exist).
pub fn free_space(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    if !dir.is_dir() {
        return None;
    }
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let (mut free, mut total, mut all) = (0u64, 0u64, 0u64);
    // SAFETY: a path ended by a zero, and three numbers the call writes.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut all) };
    (ok != 0 && total > 0).then_some(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EngineHook's folder: its engine measured, its logs offered, its saves, settings and keys never.
    #[test]
    fn enginehook_is_measured_and_only_its_logs_may_go() {
        let root = std::env::temp_dir().join(format!("cta-storage-hook-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |rel: &str, bytes: usize| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![0u8; bytes]).unwrap();
        };
        put("larp\\bin\\larp.exe", 10);
        put("enginehook\\bin\\enginehook.exe", 40);
        put("enginehook\\bin\\enginehook.toml", 2);
        put("enginehook\\engine.txt", 3);
        put("enginehook\\cache.txt", 3);
        put("enginehook\\logs\\play.log", 5);
        put("enginehook\\data\\logs\\enginehook-play-1.log", 7);
        put("enginehook\\data\\enginehook-settings.ini", 9);
        put("enginehook\\data\\enginehook-keys.ini", 9);
        put("enginehook\\data\\saves\\7952987A\\saves\\u\\slot", 11);
        put("enginehook\\data\\save-copies\\a", 1);
        put("enginehook\\cache\\shaders\\a", 13);
        let s = scan(&root, None);
        assert_eq!(s.enginehook, Some(42));
        let of: Vec<_> = s.items.iter().filter(|i| i.engine == "enginehook").map(|i| (i.id.as_str(), i.kind, i.state, i.size)).collect();
        assert_eq!(of, [("enginehook\\cache\\shaders", "shaders", State::Current, 13), ("enginehook\\logs", "logs", State::Other, 5), ("enginehook\\data\\logs", "logs", State::Other, 7)]);
        for bad in ["enginehook", "enginehook\\bin", "enginehook\\data", "enginehook\\data\\saves", "enginehook\\data\\save-copies", "enginehook\\data\\enginehook-settings.ini", "enginehook\\data\\enginehook-keys.ini", "enginehook\\engine.txt", "enginehook\\cache.txt"] {
            assert!(checked(&root, bad).is_err(), "{bad}");
            assert!(remove(&root, None, &[bad.to_string()], false).is_err(), "{bad}");
        }
        assert_eq!(remove(&root, None, &["enginehook\\data\\logs".to_string(), "enginehook\\logs".to_string()], false).unwrap(), 12);
        assert!(root.join("enginehook").join("data").join("saves").join("7952987A").join("saves").join("u").join("slot").is_file() && !root.join("enginehook").join("data").join("logs").exists());
        // Without its program, what its folder still holds of caches is left behind: old.
        fs::remove_file(root.join("enginehook").join("bin").join("enginehook.exe")).unwrap();
        let s = scan(&root, None);
        assert!(s.enginehook.is_none() && s.items.iter().any(|i| i.id == "enginehook\\cache\\shaders" && i.state == State::Old));
        let _ = fs::remove_dir_all(&root);
    }

    /// A game folder as an install that went through updates leaves it.
    fn tree(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cta-storage-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |rel: &str, bytes: usize| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![0u8; bytes]).unwrap();
        };
        put("config.bat", 1);
        put("Claude Theft Auto Launcher.exe", 100);
        put("Claude Theft Auto Launcher.old", 90);
        put("Claude Theft Auto Launcher (avant 0.6.0).exe", 80);
        put("logs\\launcher\\settings.json", 5);
        put("larp\\engine.txt", 10);
        put("larp\\options.ini", 10);
        put("larp\\bin\\larp.exe", 1000);
        put("larp\\bin\\D3D12\\D3D12Core.dll", 500);
        put("larp\\bin\\larp.exe.bak_avant_maj", 900);
        put("larp\\bin\\larp.exe.bak_avant_essai", 800);
        put("larp\\bin_avant_maj\\larp.exe", 700);
        put("larp\\update\\engine.zip", 600);
        put("larp\\data\\7952987A\\save.bin", 50);
        put("larp\\save-backups\\2026-12-12_18-40-05\\saves\\s", 51);
        put("larp\\mods\\palmline.dll", 40);
        put("larp\\logs\\play.log", 30);
        put("larp\\cache\\shaders\\00\\a", 11);
        put("larp\\cache\\images\\larp-image-b99f876b74d4a77f.dll", 12);
        put("larp\\cache\\dstorage\\data.bin", 13);
        put("larp\\cache\\pipelines\\created-shaders.bin", 14);
        put("larp\\cache\\pipelines\\blobs\\00\\a", 15);
        put("larp\\cache\\pipelines\\blobs-windows-v1-aa-0001-plain\\00\\a", 16);
        std::thread::sleep(std::time::Duration::from_millis(30));
        put("larp\\cache\\pipelines\\blobs-windows-v1-aa-0002-plain\\00\\a", 17);
        put("cache\\shaders\\x", 21);
        put("vkd3d-proton.cache", 22);
        put("_ancien_moteur\\cache\\shaders\\x", 23);
        put("_ancien_moteur\\saves-backup\\s", 24);
        put("sauvegarde_avant_1.3.1\\data\\s", 25);
        put("captures\\2026-12-13_00-09-25_game.jpg", 30);
        put("logs\\reports\\CTA rapport.zip", 31);
        root
    }

    fn got(s: &Storage) -> Vec<(&str, &str, State, u64)> {
        s.items.iter().map(|i| (i.id.as_str(), i.kind, i.state, i.size)).collect()
    }

    #[test]
    fn caches_engines_and_backups_are_told_apart() {
        let root = tree("scan");
        let exe = root.join("Claude Theft Auto Launcher.exe");
        let s = scan(&root, Some(&exe));
        use State::*;
        assert_eq!(s.engine, 1500);
        assert_eq!(
            got(&s),
            [
                ("larp\\cache\\dstorage", "dstorage", Current, 13),
                ("larp\\cache\\images", "images", Current, 12),
                // The lists and the folder of the driver in use; the two other folders apart, old.
                ("larp\\cache\\pipelines", "pipelines", Current, 14 + 17),
                ("larp\\cache\\pipelines\\blobs", "blobs", Old, 15),
                ("larp\\cache\\pipelines\\blobs-windows-v1-aa-0001-plain", "blobs", Old, 16),
                ("larp\\cache\\shaders", "shaders", Current, 11),
                ("larp\\bin\\larp.exe.bak_avant_essai", "backup", Other, 800),
                ("larp\\bin\\larp.exe.bak_avant_maj", "exe", Old, 900),
                ("larp\\bin_avant_maj", "engine", Old, 700),
                ("larp\\update", "update", Old, 600),
                ("_ancien_moteur\\cache", "family", Old, 23),
                ("_ancien_moteur", "folder", Other, 47),
                ("cache", "family", Old, 21),
                ("Claude Theft Auto Launcher (avant 0.6.0).exe", "launcher", Other, 80),
                ("Claude Theft Auto Launcher.old", "launcher", Old, 90),
                ("sauvegarde_avant_1.3.1", "backup", Other, 25),
                ("vkd3d-proton.cache", "family", Old, 22),
                ("captures", "captures", Other, 30),
                ("logs\\reports", "reports", Other, 31),
            ]
        );
        // Nothing of the saves, the mods, the logs, the settings, nor the launcher that runs.
        assert!(s.items.iter().all(|i| !kept(&i.id) && i.id != "Claude Theft Auto Launcher.exe"));
        // Without Vodka, nothing of it.
        assert_eq!(s.vodka, None);
        assert!(s.items.iter().all(|i| i.engine != "vodka" && (i.engine == "larp") == i.id.starts_with("larp\\")));
        let _ = fs::remove_dir_all(&root);
    }

    /// The same folder with Vodka installed beside Larp, and updated once.
    fn with_vodka(name: &str) -> PathBuf {
        let root = tree(name);
        let put = |rel: &str, bytes: usize| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![0u8; bytes]).unwrap();
        };
        put("vodka\\engine.txt", 10);
        put("vodka\\bin\\vodka.exe", 2000);
        put("vodka\\bin\\shader-replace\\a", 100);
        put("vodka\\bin_avant_maj\\vodka.exe", 1900);
        put("vodka\\update\\vodka.zip", 300);
        put("vodka\\data\\7952987A\\saves\\s", 60);
        put("vodka\\data\\7952987A\\settings.ini", 6);
        put("vodka\\mods\\m.dll", 7);
        put("vodka\\logs\\play.log", 41);
        put("vodka\\cache\\shaders\\00\\a", 42);
        put("vodka\\cache\\pipelines\\list.bin", 43);
        put("vodka\\cache\\pipelines\\blobs-windows-v1-bb-0001-plain\\a", 44);
        std::thread::sleep(std::time::Duration::from_millis(30));
        put("vodka\\cache\\pipelines\\blobs-windows-v1-bb-0002-plain\\a", 45);
        root
    }

    #[test]
    fn vodkas_caches_its_old_engine_and_its_logs_are_listed_beside_larps() {
        let root = with_vodka("vodka");
        let s = scan(&root, None);
        use State::*;
        assert_eq!(s.engine, 1500, "Larp's engine is still Larp's alone");
        assert_eq!(s.vodka, Some(2100));
        let of_vodka: Vec<_> = s.items.iter().filter(|i| i.engine == "vodka").map(|i| (i.id.as_str(), i.kind, i.state, i.size)).collect();
        assert_eq!(
            of_vodka,
            [
                ("vodka\\cache\\pipelines", "pipelines", Current, 43 + 45),
                ("vodka\\cache\\pipelines\\blobs-windows-v1-bb-0001-plain", "blobs", Old, 44),
                ("vodka\\cache\\shaders", "shaders", Current, 42),
                ("vodka\\bin_avant_maj", "engine", Old, 1900),
                ("vodka\\update", "update", Old, 300),
                ("vodka\\logs", "logs", Other, 41),
            ]
        );
        // Larp's list is what it was without Vodka.
        assert_eq!(s.items.iter().filter(|i| i.engine == "larp").count(), 10);
        // Its saves, settings, mods and engine are never listed nor removed.
        assert!(s.items.iter().all(|i| !kept(&i.id)));
        for bad in ["vodka", "vodka\\bin", "vodka\\bin\\vodka.exe", "vodka\\data", "vodka\\data\\7952987A", "vodka\\mods", "vodka\\engine.txt"] {
            assert!(checked(&root, bad).is_err(), "{bad}");
        }
        let ids = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(remove(&root, None, &ids(&["vodka\\cache\\shaders"]), false).is_err(), "what the installed Vodka reads stays");
        // Its logs one by one, then every old item of both engines.
        assert_eq!(remove(&root, None, &ids(&["vodka\\logs"]), false), Ok(41));
        let freed = remove(&root, None, &[], true).unwrap();
        assert_eq!(freed, 15 + 16 + 900 + 700 + 600 + 21 + 22 + 23 + 44 + 1900 + 300);
        for gone in ["vodka\\logs", "vodka\\bin_avant_maj", "vodka\\update", "vodka\\cache\\pipelines\\blobs-windows-v1-bb-0001-plain", "larp\\bin_avant_maj"] {
            assert!(!root.join(gone).exists(), "{gone}");
        }
        for stays in ["vodka\\bin\\vodka.exe", "vodka\\engine.txt", "vodka\\data\\7952987A\\saves\\s", "vodka\\data\\7952987A\\settings.ini", "vodka\\mods\\m.dll", "vodka\\cache\\shaders\\00\\a", "vodka\\cache\\pipelines\\list.bin", "vodka\\cache\\pipelines\\blobs-windows-v1-bb-0002-plain\\a", "larp\\bin\\larp.exe", "larp\\cache\\shaders\\00\\a"] {
            assert!(root.join(stays).is_file(), "{stays}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn victory_bogdys_engine_logs_and_leftovers_are_listed_and_its_own_stay() {
        let root = std::env::temp_dir().join(format!("cta-storage-bogdy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |rel: &str, n: usize| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![0u8; n]).unwrap();
        };
        put("larp\\bin\\larp.exe", 1000);
        put("bogdy\\engine.txt", 10);
        put("bogdy\\adopted.txt", 5);
        put("bogdy\\bin\\victory-amd.exe", 3000);
        put("bogdy\\bin\\mods\\ViceHook.dll", 30);
        put("bogdy\\bin_avant_maj\\victory-amd.exe", 2900);
        put("bogdy\\data\\7952987A\\saves\\s", 60);
        put("bogdy\\logs\\play.log", 41);
        put("bogdy\\cache\\shaders\\00\\a", 42);
        let s = scan(&root, None);
        assert_eq!((s.vodka, s.bogdy), (None, Some(3030)));
        let of: Vec<_> = s.items.iter().filter(|i| i.engine == "bogdy").map(|i| (i.id.as_str(), i.kind, i.state, i.size)).collect();
        use State::*;
        assert_eq!(of, vec![("bogdy\\cache\\shaders", "shaders", Current, 42), ("bogdy\\bin_avant_maj", "engine", Old, 2900), ("bogdy\\logs", "logs", Other, 41)]);
        for bad in ["bogdy", "bogdy\\bin", "bogdy\\bin\\mods", "bogdy\\bin\\mods\\ViceHook.dll", "bogdy\\data", "bogdy\\engine.txt", "bogdy\\adopted.txt", "bogdy\\cache\\shaders"] {
            assert!(remove(&root, None, &[bad.to_string()], false).is_err(), "{bad}");
        }
        assert_eq!(remove(&root, None, &["bogdy\\logs".to_string()], false), Ok(41));
        assert_eq!(remove(&root, None, &[], true), Ok(2900));
        assert!(root.join("bogdy\\bin\\mods\\ViceHook.dll").is_file() && root.join("bogdy\\data\\7952987A\\saves\\s").is_file() && root.join("bogdy\\cache\\shaders\\00\\a").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mandys_engine_logs_and_leftovers_are_listed_and_its_own_stay() {
        let root = std::env::temp_dir().join(format!("cta-storage-mandy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |rel: &str, n: usize| {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, vec![0u8; n]).unwrap();
        };
        put("mandy\\engine.txt", 10);
        put("mandy\\launch.ini", 5);
        put("mandy\\bin\\leonida.exe", 3000);
        put("mandy\\bin\\mods\\palmline.dll", 30);
        put("mandy\\bin_avant_maj\\leonida.exe", 2900);
        put("mandy\\data\\7952987A\\saves\\s", 60);
        put("mandy\\logs\\play.log", 41);
        put("mandy\\cache\\pipelines\\list", 42);
        let s = scan(&root, None);
        assert_eq!((s.bogdy, s.mandy), (None, Some(3030)));
        let of: Vec<_> = s.items.iter().filter(|i| i.engine == "mandy").map(|i| (i.id.as_str(), i.kind, i.state)).collect();
        use State::*;
        assert!(of.contains(&("mandy\\bin_avant_maj", "engine", Old)) && of.contains(&("mandy\\logs", "logs", Other)), "{of:?}");
        for bad in ["mandy", "mandy\\bin", "mandy\\bin\\mods", "mandy\\data", "mandy\\engine.txt", "mandy\\launch.ini"] {
            assert!(remove(&root, None, &[bad.to_string()], false).is_err(), "{bad}");
        }
        assert_eq!(remove(&root, None, &["mandy\\logs".to_string()], false), Ok(41));
        assert_eq!(remove(&root, None, &[], true), Ok(2900));
        assert!(root.join("mandy\\bin\\mods\\palmline.dll").is_file() && root.join("mandy\\data\\7952987A\\saves\\s").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vodkas_caches_are_old_once_its_engine_is_gone() {
        let root = with_vodka("vodka-gone");
        fs::remove_dir_all(root.join("vodka\\bin")).unwrap();
        let s = scan(&root, None);
        assert_eq!(s.vodka, None);
        let of = |id: &str| s.items.iter().find(|i| i.id == id).map(|i| i.state);
        assert_eq!((of("vodka\\cache\\shaders"), of("vodka\\cache\\pipelines")), (Some(State::Old), Some(State::Old)));
        remove(&root, None, &[], true).unwrap();
        assert!(!root.join("vodka\\cache\\shaders").exists() && !root.join("vodka\\cache\\pipelines").exists());
        assert!(root.join("vodka\\data\\7952987A\\saves\\s").is_file() && root.join("vodka\\mods\\m.dll").is_file());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn unsure_is_current() {
        let root = tree("unsure");
        // One folder of pipelines only: the one in use. Without Larp, the older family's cache may be the one read.
        fs::remove_dir_all(root.join("larp\\cache\\pipelines\\blobs")).unwrap();
        fs::remove_dir_all(root.join("larp\\cache\\pipelines\\blobs-windows-v1-aa-0001-plain")).unwrap();
        fs::remove_file(root.join("larp\\bin\\larp.exe")).unwrap();
        // A cache the launcher does not know by name, and a link among the caches.
        fs::create_dir_all(root.join("larp\\cache\\later")).unwrap();
        fs::write(root.join("larp\\cache\\later\\f"), b"12345").unwrap();
        let s = scan(&root, None);
        let of = |id: &str| s.items.iter().find(|i| i.id == id).map(|i| (i.kind, i.state, i.size));
        assert_eq!(of("larp\\cache\\pipelines"), Some(("pipelines", State::Current, 31)));
        assert!(!s.items.iter().any(|i| i.kind == "blobs"));
        assert_eq!(of("cache"), Some(("family", State::Current, 21)));
        assert_eq!(of("_ancien_moteur\\cache"), Some(("family", State::Current, 23)));
        assert_eq!(of("larp\\cache\\later"), Some(("cache", State::Current, 5)));
        // Folders of pipelines that hold no file: none is called old.
        let p = root.join("larp\\cache\\pipelines");
        fs::remove_dir_all(&p).unwrap();
        fs::create_dir_all(p.join("blobs")).unwrap();
        fs::create_dir_all(p.join("blobs-pix")).unwrap();
        assert!(!scan(&root, None).items.iter().any(|i| i.kind == "blobs"));
        let _ = fs::remove_dir_all(&root);
    }

    /// A junction, made as Windows' own `mklink /J` does (no rights needed).
    fn junction(at: &Path, to: &Path) -> bool {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success())
    }

    #[test]
    fn only_listed_paths_inside_the_folder_are_removed() {
        let root = tree("safe");
        let out = std::env::temp_dir().join(format!("cta-storage-outside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out);
        fs::create_dir_all(out.join("cache")).unwrap();
        fs::write(out.join("cache").join("precious"), b"x").unwrap();

        assert_eq!(checked(&root, "larp\\bin_avant_maj"), Ok(root.join("larp\\bin_avant_maj")));
        for bad in [
            "",
            "..",
            "..\\x",
            "larp\\bin_avant_maj\\..\\data",
            "larp/bin_avant_maj",
            "C:\\Windows",
            "\\\\server\\share\\x",
            "larp\\absent",
            "larp",
            "larp\\bin",
            "larp\\BIN\\larp.exe",
            "larp\\data",
            "larp\\Data\\7952987A",
            "larp\\save-backups",
            "larp\\save-backups\\2026-12-12_18-40-05",
            "larp\\mods",
            "larp\\mods\\palmline.dll",
            "larp\\logs\\play.log",
            "larp\\options.ini",
            "larp\\engine.txt",
            "logs",
            "logs\\launcher",
            "config.bat",
        ] {
            assert!(checked(&root, bad).is_err(), "{bad}");
        }

        // What the list does not hold, or holds as read by the engine, refuses the whole request.
        let ids = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for bad in [&["larp\\cache\\shaders"][..], &["larp\\bin\\D3D12"], &["larp\\bin_avant_maj", "larp\\cache\\pipelines"], &["Claude Theft Auto Launcher.exe"], &["larp\\bin_avant_maj\\larp.exe"]] {
            assert!(remove(&root, None, &ids(bad), false).is_err(), "{bad:?}");
        }
        assert!(root.join("larp\\bin_avant_maj\\larp.exe").is_file() && root.join("larp\\cache\\shaders\\00\\a").is_file());

        // A junction to the outside in place of a listed folder: not listed, not followed, refused by name.
        fs::remove_dir_all(root.join("cache")).unwrap();
        if junction(&root.join("cache"), &out.join("cache")) {
            assert!(!scan(&root, None).items.iter().any(|i| i.id == "cache"));
            assert!(checked(&root, "cache").is_err());
            assert!(remove(&root, None, &ids(&["cache"]), false).is_err());
        }
        // One inside a folder that is removed: the junction goes, what it points to stays.
        let inner = junction(&root.join("larp\\bin_avant_maj\\link"), &out.join("cache"));
        assert!(checked(&root, "larp\\bin_avant_maj\\link").is_err());

        // One by one: an old one and one made by hand.
        assert_eq!(remove(&root, None, &ids(&["larp\\bin_avant_maj", "larp\\bin\\larp.exe.bak_avant_essai"]), false), Ok(1500));
        assert!(!root.join("larp\\bin_avant_maj").exists() && !root.join("larp\\bin\\larp.exe.bak_avant_essai").exists());
        // All the old ones: what the engine reads, the saves, the mods and the backups made by hand stay.
        let exe = root.join("Claude Theft Auto Launcher.exe");
        let freed = remove(&root, Some(&exe), &[], true).unwrap();
        assert_eq!(freed, 15 + 16 + 900 + 600 + 23 + 90 + 22);
        for gone in ["larp\\cache\\pipelines\\blobs", "larp\\bin\\larp.exe.bak_avant_maj", "larp\\update", "_ancien_moteur\\cache", "vkd3d-proton.cache", "Claude Theft Auto Launcher.old"] {
            assert!(!root.join(gone).exists(), "{gone}");
        }
        for stays in [
            "Claude Theft Auto Launcher.exe",
            "Claude Theft Auto Launcher (avant 0.6.0).exe",
            "config.bat",
            "logs\\launcher\\settings.json",
            "larp\\bin\\larp.exe",
            "larp\\data\\7952987A\\save.bin",
            "larp\\save-backups\\2026-12-12_18-40-05\\saves\\s",
            "larp\\mods\\palmline.dll",
            "larp\\logs\\play.log",
            "larp\\cache\\shaders\\00\\a",
            "larp\\cache\\dstorage\\data.bin",
            "larp\\cache\\pipelines\\created-shaders.bin",
            "larp\\cache\\pipelines\\blobs-windows-v1-aa-0002-plain\\00\\a",
            "_ancien_moteur\\saves-backup\\s",
            "sauvegarde_avant_1.3.1\\data\\s",
        ] {
            assert!(root.join(stays).is_file(), "{stays}");
        }
        assert!(!scan(&root, Some(&exe)).items.iter().any(|i| i.state == State::Old));
        assert!(out.join("cache").join("precious").is_file(), "what a junction pointed to, inner junction made: {inner}");
        let _ = fs::remove_dir(root.join("cache"));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&out);
    }

    /// What the list is on a real install, read only: `CTA_STORAGE_ROOT=<game folder> cargo test real_install -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_install() {
        let Ok(root) = std::env::var("CTA_STORAGE_ROOT") else { return };
        let at = std::time::Instant::now();
        let s = scan(Path::new(&root), Some(&Path::new(&root).join("Claude Theft Auto Launcher.exe")));
        println!("engine {}", s.engine);
        for i in &s.items {
            println!("{:?}\t{}\t{}\t{}", i.state, i.kind, i.size, i.id);
        }
        println!("scan: {:?}", at.elapsed());
    }

    /// The space left is read for a folder that exists, and not for one that does not.
    #[test]
    fn free_space_is_read() {
        let dir = std::env::temp_dir();
        assert!(free_space(&dir).is_some_and(|n| n > 0));
        assert_eq!(free_space(&dir.join(format!("cta-no-such-dir-{}", std::process::id()))), None);
    }
}
