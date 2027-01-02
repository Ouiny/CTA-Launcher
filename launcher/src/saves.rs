//! The game's saves as the engine keeps them, and the launcher's copies of
//! them: made by hand or before a start, put back, removed, exported and
//! imported.
//!
//! Larp keeps a title's data in `larp\data\<title id>` (`LARP_DATA_DIR`,
//! larp-hle `runtime.rs`): `saves` holds the connected-storage containers the
//! game writes (`saves\<user>\<service config id>\<container>~<hash>\v<n>\`,
//! each version a `manifest` and its numbered blobs); beside it are the
//! engine's own files: `settings.ini` (the engine's options, F10),
//! `menu_style.ini`, `controls.ini`, `crashes.log`, `temp` (crash dumps,
//! telemetry) and `storage` (the title's persistent local storage, which
//! holds this game's `settings.xml` and caches, no progress). Only `saves`
//! is progress: it is what is copied and what a restore replaces, whole.
//!
//! The copies live in `larp\save-backups\<date>`: beside the engine's data
//! but not in it (the engine never reads them), on the same disk as the saves
//! (a copy is quick) and with the install (moved with it). Each holds
//! `saves` and `backup.json` (when, what kind, the label, the fingerprint of
//! what was copied). A copy is made under a name starting with a dot and
//! renamed once whole, so an interrupted one is never listed.
//!
//! Nothing here follows a link or a junction, nor works outside the game's
//! folder ([`inside`]); the callers hold the launcher's `RUNNING` flag, so
//! nothing is written while the game runs.

use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod session;
pub mod share;

/// The title the launcher runs (Larp names its data folder after it).
pub const TITLE: &str = "7952987A";
/// The copies' folder under the game's folder.
pub const BACKUPS: [&str; 2] = ["larp", "save-backups"];
/// What a copy says of itself.
const META: &str = "backup.json";
/// Kept automatic copies when the settings say nothing.
pub const KEEP_DEFAULT: usize = 5;

/// The engines that keep saves, by the folder each has in the game's; the
/// first is the one the copies are made for.
pub const ENGINES: [&str; 5] = ["larp", "vodka", "bogdy", "mandy", "enginehook"];

/// The title's data folder (`larp\data\<title>`).
pub fn title_dir(root: &Path) -> PathBuf {
    title_dir_of(root, ENGINES[0])
}

/// The title's data folder as an engine keeps it (`<engine>\data\<title>`):
/// Vodka, derived from Larp, lays it out the same. EngineHook keeps it one
/// folder further (`enginehook\data\saves\<title>`), with the same `saves`
/// inside: a version it writes carries a `check` file where the others
/// write `blobs`, and each reads the other's (Larp takes a version without
/// its count, EngineHook took over versions written by the others).
fn title_dir_of(root: &Path, engine: &str) -> PathBuf {
    let data = root.join(engine).join("data");
    if engine == "enginehook" { data.join("saves").join(TITLE) } else { data.join(TITLE) }
}

/// Where the game's saves are.
pub fn saves_dir(root: &Path) -> PathBuf {
    title_dir(root).join("saves")
}

/// Where the copies are.
pub fn backups_dir(root: &Path) -> PathBuf {
    BACKUPS.iter().fold(root.to_path_buf(), |p, part| p.join(part))
}

/// A symbolic link or a junction (any reparse point): never followed.
fn link(md: &fs::Metadata) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    md.file_type().is_symlink() || md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn ms(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// `path` if it is under `root`, reached from it by plain names through no
/// link or junction (the parts that exist), and inside it once resolved.
pub fn inside(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let refused = || format!("Chemin refusé : {}", path.display());
    let rel = path.strip_prefix(root).map_err(|_| refused())?;
    if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(refused());
    }
    let mut at = root.to_path_buf();
    for part in rel.components() {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(md) if link(&md) => return Err(refused()),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    // The deepest part that exists, resolved, must stay under the root.
    let mut real = path.to_path_buf();
    while !real.exists() {
        if !real.pop() {
            return Err(refused());
        }
    }
    let (r, p) = (fs::canonicalize(root).map_err(|_| refused())?, fs::canonicalize(&real).map_err(|_| refused())?);
    if p.starts_with(&r) {
        Ok(path.to_path_buf())
    } else {
        Err(refused())
    }
}

/// Every file under `dir` (links skipped): its path from `dir`, size, when written.
fn files(dir: &Path) -> Vec<(String, u64, u64)> {
    let mut out = Vec::new();
    let mut todo = vec![(dir.to_path_buf(), String::new())];
    while let Some((p, rel)) = todo.pop() {
        for e in fs::read_dir(&p).into_iter().flatten().flatten() {
            let Ok(md) = e.metadata() else { continue };
            if link(&md) {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { name } else { format!("{rel}\\{name}") };
            if md.is_dir() {
                todo.push((e.path(), r));
            } else {
                out.push((r, md.len(), md.modified().map(ms).unwrap_or(0)));
            }
        }
    }
    out.sort();
    out
}

/// Bytes, newest write and a fingerprint (FNV-1a of the names, sizes and
/// times) of the files under `dir`. Copies keep the times, so a copy and its
/// source have the same fingerprint.
fn measure(dir: &Path) -> (u64, u64, String) {
    let all = files(dir);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for (r, size, t) in &all {
        for b in format!("{}\t{size}\t{t}\n", r.to_lowercase()).bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    let size = all.iter().map(|f| f.1).sum();
    let newest = all.iter().map(|f| f.2).max().unwrap_or(0);
    (size, newest, if all.is_empty() { String::new() } else { format!("{h:016x}") })
}

/// Copies `from` into `to` (made), links skipped; the bytes copied.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<u64> {
    fs::create_dir_all(to)?;
    let mut bytes = 0;
    for e in fs::read_dir(from)? {
        let e = e?;
        let md = e.metadata()?;
        if link(&md) {
            continue;
        }
        let dest = to.join(e.file_name());
        if md.is_dir() {
            bytes += copy_tree(&e.path(), &dest)?;
        } else {
            // Windows' copy keeps the time of the last write.
            bytes += fs::copy(e.path(), &dest)?;
        }
    }
    Ok(bytes)
}

/// One container of the saves (`Player`, `SARC0015`, ...), its size and newest write.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Container {
    pub name: String,
    pub size: u64,
    pub modified: u64,
}

/// The saves as they are now.
#[derive(Serialize, Debug, Default, Clone)]
pub struct Current {
    pub containers: Vec<Container>,
    pub size: u64,
    /// Newest write, ms since 1970; 0 without saves.
    pub modified: u64,
    pub print: String,
}

/// What a copy says of itself.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Meta {
    /// When made, ms since 1970.
    pub made: u64,
    /// `manual`, `auto` (before a start), `restore` (before a restore), `import`.
    pub kind: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub print: String,
    /// When the saves copied were last written, ms since 1970.
    #[serde(default)]
    pub saved: u64,
    /// Whose saves these are, for the copies that say it (`share`, `safety`, a copy put aside by a
    /// repair); empty for the others (Larp's, or the engine the label names).
    #[serde(default)]
    pub engine: String,
}

impl Meta {
    /// Automatic copies are the ones removed past the number kept.
    fn automatic(&self) -> bool {
        matches!(self.kind.as_str(), "auto" | "restore")
    }
}

/// One copy: its folder's name, what it says, its size.
#[derive(Serialize, Debug, Clone)]
pub struct Backup {
    pub id: String,
    #[serde(flatten)]
    pub meta: Meta,
    pub size: u64,
}

/// The saves and the copies, as the page shows them.
#[derive(Serialize, Debug)]
pub struct Saves {
    /// Whether the engine's data folder for the title exists.
    pub there: bool,
    pub current: Current,
    /// Newest first.
    pub backups: Vec<Backup>,
    /// The saves each engine of [`ENGINES`] keeps, by its name.
    pub engines: std::collections::BTreeMap<&'static str, EngineSaves>,
}

/// The saves one engine keeps, as they are now.
#[derive(Serialize, Debug, Default)]
pub struct EngineSaves {
    /// Whether the engine's data folder for the title exists.
    pub there: bool,
    /// Whether they are saves of this game, laid out as it writes them ([`held`]).
    pub held: bool,
    #[serde(flatten)]
    pub current: Current,
}

/// The containers under a `saves` folder: the folders three levels down
/// (user, service config, container) named `<name>~<hash>`; when the layout
/// is not that one, the whole as one.
fn containers(saves: &Path) -> Vec<Container> {
    let mut out: Vec<Container> = Vec::new();
    let dirs = |p: &Path| -> Vec<PathBuf> {
        fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.metadata().is_ok_and(|m| m.is_dir() && !link(&m)))
            .map(|e| e.path())
            .collect()
    };
    for user in dirs(saves) {
        for scid in dirs(&user) {
            for c in dirs(&scid) {
                let file = c.file_name().unwrap_or_default().to_string_lossy().into_owned();
                let name = file.split('~').next().unwrap_or(&file).to_string();
                let (size, modified, _) = measure(&c);
                match out.iter_mut().find(|x| x.name == name) {
                    Some(x) => {
                        x.size += size;
                        x.modified = x.modified.max(modified);
                    }
                    None => out.push(Container { name, size, modified }),
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// The saves an engine keeps as they are now, unless their folder is outside
/// the game's or reached through a link. Reads only.
pub fn engine_saves(root: &Path, engine: &str) -> EngineSaves {
    if !ENGINES.contains(&engine) {
        return EngineSaves::default();
    }
    let saves = session::solo_dir(root, engine);
    let safe = inside(root, &saves).is_ok();
    let current = if safe && saves.is_dir() {
        let (size, modified, print) = measure(&saves);
        let mut list = containers(&saves);
        if list.is_empty() && size > 0 {
            list.push(Container { name: String::new(), size, modified });
        }
        Current { containers: list, size, modified, print }
    } else {
        Current::default()
    };
    let held = safe && !current.print.is_empty() && looks_like_saves(&saves);
    EngineSaves { there: safe && title_dir_of(root, engine).is_dir(), held, current }
}

/// What is there now: Larp's saves as `current`, and each engine's apart. Reads only.
pub fn scan(root: &Path) -> Saves {
    let engines: std::collections::BTreeMap<&'static str, EngineSaves> = ENGINES.iter().map(|e| (*e, engine_saves(root, e))).collect();
    let larp = &engines[ENGINES[0]];
    Saves { there: larp.there, current: larp.current.clone(), backups: backups(root), engines }
}

/// A copy's folder name: the date and time, a number when two are made in the same second, and for
/// the copies that say whose saves they hold, the engine and why (`..._vodka_share`).
fn valid_id(id: &str) -> bool {
    id.len() >= 19 && id.starts_with(|c: char| c.is_ascii_digit()) && id.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '_' || c.is_ascii_lowercase())
}

/// The copies, newest first: folders of plain names holding `backup.json`
/// and `saves`. What an interrupted copy left (a name with a dot) is not one.
pub fn backups(root: &Path) -> Vec<Backup> {
    let dir = backups_dir(root);
    if inside(root, &dir).is_err() {
        return Vec::new();
    }
    let mut out: Vec<Backup> = fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let md = e.metadata().ok()?;
            if !valid_id(&id) || !md.is_dir() || link(&md) || !e.path().join("saves").is_dir() {
                return None;
            }
            let meta: Meta = serde_json::from_str(&fs::read_to_string(e.path().join(META)).ok()?).ok()?;
            let size = measure(&e.path()).0;
            Some(Backup { id, meta, size })
        })
        .collect();
    out.extend(engine_copies(root).into_iter().map(|(b, _)| b));
    out.sort_by(|a, b| b.meta.made.cmp(&a.meta.made).then(b.id.cmp(&a.id)));
    out
}

pub const ENGINE_OWN: &str = "Suppression non faite : cette copie est celle du moteur, il la gère lui-même.";

/// The kind of the copies an engine made by itself: listed and put back as ours are, never removed by the launcher.
pub const ENGINE_KIND: &str = "engine";

/// The copies EngineHook makes of its saves by itself (`enginehook\data\save-copies\<title>\<date>-<why>`, each
/// with its `saves` and a `copy.txt` saying `kind=` and `made=` in seconds), and where each is. Their id is the
/// folder's name, which is not shaped as ours are (`2026-12-31_17-28-29…`).
fn engine_copies(root: &Path) -> Vec<(Backup, PathBuf)> {
    let dir = root.join("enginehook").join("data").join("save-copies").join(TITLE);
    if inside(root, &dir).is_err() {
        return Vec::new();
    }
    fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| {
        let id = e.file_name().to_string_lossy().into_owned();
        let md = e.metadata().ok()?;
        let saves = e.path().join("saves");
        if !valid_id(&id) || id.contains('_') || !md.is_dir() || link(&md) || !saves.is_dir() {
            return None;
        }
        let note = fs::read_to_string(e.path().join("copy.txt")).unwrap_or_default();
        let word = |k: &str| note.lines().find_map(|l| l.strip_prefix(k)).map(str::trim).unwrap_or("").to_string();
        let (size, saved, print) = measure(&saves);
        let made = word("made=").parse::<u64>().map_or(ms(md.modified().unwrap_or(SystemTime::UNIX_EPOCH)), |s| s * 1000);
        let meta = Meta { made, kind: ENGINE_KIND.into(), label: word("kind=").chars().take(60).collect(), title: TITLE.into(), print, saved, engine: "enginehook".into() };
        Some((Backup { id, meta, size }, e.path()))
    }).collect()
}

/// Takes back what an interrupted restore or copy left: the saves put back
/// where they were when the new ones did not take their place, and the
/// half-made folders removed. First, the player's own saves put back when a session's were left in
/// their place ([`session`]); `Err` while a game still runs on those: nothing may be done to the saves then.
fn recover(root: &Path) -> Result<(), String> {
    session::settle(root)?;
    for engine in ENGINES {
        let t = title_dir_of(root, engine);
        let (saves, old, new) = (t.join("saves"), t.join(".cta-saves-old"), t.join(".cta-saves-new"));
        if old.is_dir() && inside(root, &old).is_ok() {
            if !saves.exists() {
                let _ = fs::rename(&old, &saves);
            } else {
                // The new saves went in: the old ones go, once a copy holds them (kept aside when it cannot be made).
                let print = measure(&old).2;
                if print.is_empty() || backups(root).iter().any(|b| b.meta.print == print) || store_as(root, &old, "restore", engine_name(engine), engine).is_ok() {
                    let _ = fs::remove_dir_all(&old);
                }
            }
        }
        if new.is_dir() && inside(root, &new).is_ok() {
            let _ = fs::remove_dir_all(&new);
        }
    }
    let dir = backups_dir(root);
    if inside(root, &dir).is_ok() {
        for e in fs::read_dir(&dir).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().starts_with(".tmp-") && e.metadata().is_ok_and(|m| m.is_dir() && !link(&m)) {
                let _ = fs::remove_dir_all(e.path());
            }
        }
    }
    Ok(())
}

/// Copies the saves folder `from` into a new copy of this kind and label; its id.
fn store(root: &Path, from: &Path, kind: &str, label: &str) -> Result<String, String> {
    store_as(root, from, kind, label, "")
}

/// [`store`] saying whose saves they are (`engine`, when not empty): its folder named after it and the kind too.
fn store_as(root: &Path, from: &Path, kind: &str, label: &str, engine: &str) -> Result<String, String> {
    let dir = backups_dir(root);
    fs::create_dir_all(&dir).map_err(|e| format!("Copie non faite : {e}"))?;
    inside(root, &dir)?;
    let now = chrono::Local::now();
    let mut base = now.format("%Y-%m-%d_%H-%M-%S").to_string();
    if ENGINES.contains(&engine) {
        base = format!("{base}_{engine}_{kind}");
    }
    let id = (1..)
        .map(|n| if n == 1 { base.clone() } else { format!("{base}_{n}") })
        .find(|id| !dir.join(id).exists() && !dir.join(format!(".tmp-{id}")).exists())
        .unwrap_or(base);
    let tmp = dir.join(format!(".tmp-{id}"));
    let (_, saved, print) = measure(from);
    let made = (|| -> std::io::Result<()> {
        copy_tree(from, &tmp.join("saves"))?;
        // The achievements the engine keeps beside the saves go with them.
        let reached = title_dir(root).join(crate::achievements::FILE);
        if reached.metadata().is_ok_and(|m| m.is_file() && !link(&m)) {
            fs::copy(&reached, tmp.join(crate::achievements::FILE))?;
        }
        let meta = Meta { made: ms(SystemTime::now()), kind: kind.into(), label: label.chars().take(60).collect(), title: TITLE.into(), print, saved, engine: engine.into() };
        fs::write(tmp.join(META), serde_json::to_string_pretty(&meta).unwrap_or_default())?;
        fs::rename(&tmp, dir.join(&id))
    })();
    if let Err(e) = made {
        let _ = fs::remove_dir_all(&tmp);
        return Err(format!("Copie non faite : {e}"));
    }
    Ok(id)
}

/// The saves as they are, checked: inside the game's folder and holding a file.
fn current_saves(root: &Path) -> Result<PathBuf, String> {
    let saves = inside(root, &saves_dir(root))?;
    if measure(&saves).2.is_empty() {
        return Err("Aucune sauvegarde à copier.".into());
    }
    Ok(saves)
}

/// A copy of the saves now (by hand); its id.
pub fn backup(root: &Path, label: &str) -> Result<String, String> {
    recover(root)?;
    let saves = current_saves(root)?;
    store(root, &saves, "manual", label)
}

/// Removes the automatic copies past the newest `keep`, never `spare`; copies made by hand stay.
fn rotate(root: &Path, keep: usize, spare: Option<&str>) {
    for b in backups(root).iter().filter(|b| b.meta.automatic()).skip(keep) {
        if Some(b.id.as_str()) != spare {
            if let Ok(p) = inside(root, &backups_dir(root).join(&b.id)) {
                let _ = fs::remove_dir_all(p);
            }
        }
    }
}

/// Before a start: a copy of the saves when no copy holds them as they are,
/// then the automatic ones past `keep` removed. The new copy's id, `None`
/// when there was nothing to copy or nothing new.
#[cfg(test)]
pub fn auto_backup(root: &Path, keep: usize) -> Result<Option<String>, String> {
    auto_backup_of(root, ENGINES[0], keep)
}

/// The name of an engine as a copy's label says it.
fn engine_name(engine: &str) -> &'static str {
    match engine {
        "vodka" => "Vodka",
        "bogdy" => "VIctory Bogdy",
        "mandy" => "Mandy",
        "enginehook" => "EngineHook",
        _ => "Larp",
    }
}

/// [`auto_backup`] for the saves an engine keeps: the copy of another
/// engine's than Larp says whose it is.
pub fn auto_backup_of(root: &Path, engine: &str, keep: usize) -> Result<Option<String>, String> {
    if !ENGINES.contains(&engine) {
        return Err("Moteur inconnu".into());
    }
    recover(root)?;
    let saves = inside(root, &title_dir_of(root, engine).join("saves"))?;
    let print = measure(&saves).2;
    if print.is_empty() || backups(root).iter().any(|b| b.meta.print == print) {
        return Ok(None);
    }
    let id = store(root, &saves, "auto", if engine == ENGINES[0] { "" } else { engine_name(engine) })?;
    rotate(root, keep.max(1), None);
    Ok(Some(id))
}

/// A copy of the saves an engine keeps, before that engine is removed: made
/// by hand's kind (`manual`), so that no number of automatic copies ever
/// takes it away, and labelled with the engine. None is made when there is
/// nothing to copy, or when a copy of that kind already holds them as they
/// are. Its id, if one was made.
pub fn keep_copy_of(root: &Path, engine: &str) -> Result<Option<String>, String> {
    if !ENGINES.contains(&engine) {
        return Err("Moteur inconnu".into());
    }
    recover(root)?;
    let saves = inside(root, &title_dir_of(root, engine).join("saves"))?;
    session::keep_copies(root, engine)?;
    let print = measure(&saves).2;
    if print.is_empty() || backups(root).iter().any(|b| b.meta.print == print && !b.meta.automatic()) {
        return Ok(None);
    }
    store(root, &saves, "manual", engine_name(engine)).map(Some)
}

/// A listed copy's folder.
fn backup_path(root: &Path, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) || !backups(root).iter().any(|b| b.id == id) {
        return Err(format!("Copie introuvable : {id}"));
    }
    if let Some((_, at)) = engine_copies(root).into_iter().find(|(b, _)| b.id == id) {
        return inside(root, &at);
    }
    inside(root, &backups_dir(root).join(id))
}

/// Puts the copy `id` back as the game's saves: Larp's, or those of the
/// engine the copy says it holds. The saves there are first copied (kind
/// `restore`) unless a copy already holds them as they are; only `saves` is
/// replaced, the engine's settings beside it are not touched. The id of that
/// copy, if one was made.
pub fn restore(root: &Path, id: &str, keep: usize) -> Result<Option<String>, String> {
    recover(root)?;
    let from = backup_path(root, id)?.join("saves");
    let whose = backups(root).into_iter().find(|b| b.id == id).map(|b| b.meta.engine).filter(|e| ENGINES.contains(&e.as_str()));
    let engine = whose.as_deref().unwrap_or(ENGINES[0]);
    let t = inside(root, &title_dir_of(root, engine))?;
    let saves = inside(root, &t.join("saves"))?;
    let print = measure(&saves).2;
    let undo = if !print.is_empty() && !backups(root).iter().any(|b| b.meta.print == print) {
        Some(match whose {
            Some(_) => store_as(root, &saves, "restore", engine_name(engine), engine)?,
            None => store(root, &saves, "restore", "")?,
        })
    } else {
        None
    };
    fs::create_dir_all(&t).map_err(|e| format!("Restauration non faite : {e}"))?;
    let (new, old) = (t.join(".cta-saves-new"), t.join(".cta-saves-old"));
    copy_tree(&from, &new).map_err(|e| {
        let _ = fs::remove_dir_all(&new);
        format!("Restauration non faite : {e}")
    })?;
    let had = saves.exists();
    if had {
        fs::rename(&saves, &old).map_err(|e| {
            let _ = fs::remove_dir_all(&new);
            format!("Restauration non faite : {e}")
        })?;
    }
    if let Err(e) = fs::rename(&new, &saves) {
        if had {
            let _ = fs::rename(&old, &saves);
        }
        let _ = fs::remove_dir_all(&new);
        return Err(format!("Restauration non faite : {e}"));
    }
    if had {
        let _ = fs::remove_dir_all(&old);
    }
    // The copy's achievements: what it holds further than now comes back,
    // nothing reached since is lost.
    if let Ok(kept) = backup_path(root, id).map(|p| p.join(crate::achievements::FILE)) {
        if kept.is_file() {
            let _ = crate::achievements::merge(root, &kept);
        }
    }
    rotate(root, keep.max(1), Some(id));
    Ok(undo)
}

/// Whether an engine holds saves of this game (a file at least, laid out as the game's).
pub fn held(root: &Path, engine: &str) -> bool {
    ENGINES.contains(&engine) && inside(root, &session::solo_dir(root, engine)).is_ok_and(|s| !measure(&s).2.is_empty() && looks_like_saves(&s))
}

/// Puts the saves of engine `from` in place of engine `to`'s: both keep them
/// the same way, so the whole `saves` folder is carried and nothing else
/// (each engine's settings stay its own). The saves `to` had are first
/// copied (kind `restore`, labelled with the engine) unless a copy already
/// holds them as they are; `from` is left as it is. The id of that copy,
/// if one was made.
pub fn transfer(root: &Path, from: &str, to: &str) -> Result<Option<String>, String> {
    if from == to || ![from, to].iter().all(|e| ENGINES.contains(e)) {
        return Err("Moteur inconnu".into());
    }
    recover(root)?;
    if !held(root, from) {
        return Err(format!("Aucune sauvegarde à transférer depuis {}.", engine_name(from)));
    }
    let source = inside(root, &title_dir_of(root, from).join("saves"))?;
    let t = inside(root, &title_dir_of(root, to))?;
    let saves = inside(root, &t.join("saves"))?;
    let print = measure(&saves).2;
    if print == measure(&source).2 {
        return Ok(None);
    }
    let undo = if !print.is_empty() && !backups(root).iter().any(|b| b.meta.print == print) {
        Some(store(root, &saves, "restore", engine_name(to))?)
    } else {
        None
    };
    let failed = |e: std::io::Error| format!("Transfert non fait : {e}");
    fs::create_dir_all(&t).map_err(failed)?;
    let (new, old) = (t.join(".cta-saves-new"), t.join(".cta-saves-old"));
    copy_tree(&source, &new).map_err(|e| {
        let _ = fs::remove_dir_all(&new);
        failed(e)
    })?;
    let had = saves.exists();
    if had {
        fs::rename(&saves, &old).map_err(|e| {
            let _ = fs::remove_dir_all(&new);
            failed(e)
        })?;
    }
    if let Err(e) = fs::rename(&new, &saves) {
        if had {
            let _ = fs::rename(&old, &saves);
        }
        let _ = fs::remove_dir_all(&new);
        return Err(failed(e));
    }
    if had {
        let _ = fs::remove_dir_all(&old);
    }
    Ok(undo)
}

/// Removes the copy `id`; the bytes freed.
pub fn delete(root: &Path, id: &str) -> Result<u64, String> {
    let p = backup_path(root, id)?;
    if engine_copies(root).iter().any(|(b, _)| b.id == id) {
        return Err(ENGINE_OWN.into());
    }
    let size = measure(&p).0;
    fs::remove_dir_all(&p).map_err(|e| format!("Suppression non faite : {e}"))?;
    Ok(size)
}

/// Copies the copy `id` into the folder `to` (the player's choice, anywhere)
/// as `CTA saves <id>`; the folder made.
pub fn export(root: &Path, id: &str, to: &Path) -> Result<PathBuf, String> {
    let from = backup_path(root, id)?;
    if !to.is_dir() {
        return Err(format!("Export non fait : {} introuvable", to.display()));
    }
    let name = (1..)
        .map(|n| if n == 1 { format!("CTA saves {id}") } else { format!("CTA saves {id} ({n})") })
        .find(|n| !to.join(n).exists())
        .unwrap_or_default();
    let (tmp, dest) = (to.join(format!(".{name}.tmp")), to.join(&name));
    let done = copy_tree(&from, &tmp).and_then(|_| fs::rename(&tmp, &dest));
    if let Err(e) = done {
        let _ = fs::remove_dir_all(&tmp);
        return Err(format!("Export non fait : {e}"));
    }
    Ok(dest)
}

/// Whether `dir` is a `saves` folder of this title: somewhere three levels
/// down, a container (`<name>~<hash>`) under a service config id ending with
/// the title's id, holding a version with its `manifest`.
pub fn looks_like_saves(dir: &Path) -> bool {
    let title = TITLE.to_lowercase();
    let sub = |p: &Path| -> Vec<(String, PathBuf)> {
        fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.metadata().is_ok_and(|m| m.is_dir() && !link(&m)))
            .map(|e| (e.file_name().to_string_lossy().to_lowercase(), e.path()))
            .collect()
    };
    sub(dir).iter().any(|(_, user)| {
        sub(user).iter().filter(|(n, _)| n.ends_with(&title)).any(|(_, scid)| {
            sub(scid).iter().filter(|(n, _)| n.contains('~')).any(|(_, c)| {
                sub(c).iter().any(|(v, p)| v.starts_with('v') && p.join("manifest").is_file())
            })
        })
    })
}

/// Takes in the saves of folder `from` (a copy exported, a `saves` folder,
/// the title's data folder or the engine's `data`) as a new copy, after
/// checking they are this title's. Nothing is put back: the copy is listed
/// and restored as any other. Its id.
pub fn import(root: &Path, from: &Path) -> Result<String, String> {
    recover(root)?;
    let found = [from.to_path_buf(), from.join("saves"), from.join(TITLE).join("saves"), from.join("data").join(TITLE).join("saves")]
        .into_iter()
        .find(|p| fs::symlink_metadata(p).is_ok_and(|m| !link(&m)) && looks_like_saves(p))
        .ok_or_else(|| format!("Pas de sauvegardes de ce jeu dans ce dossier : {}", from.display()))?;
    // An exported copy keeps its label; else the folder's name says where it came from.
    let label = fs::read_to_string(from.join(META))
        .ok()
        .and_then(|t| serde_json::from_str::<Meta>(&t).ok())
        .map(|m| m.label)
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    store(root, &found, "import", &label)
}

/// A Windows folder dialog in front of the launcher; `None` when cancelled.
pub fn pick_folder(title: &str) -> Option<PathBuf> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{{TopMost=$true}}; \
         $d=New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description='{}'; $d.ShowNewFolderButton=$true; \
         if($d.ShowDialog($o) -eq 'OK'){{$d.SelectedPath}}",
        title.replace('\'', "''")
    );
    let out = Command::new("powershell").args(["-NoProfile", "-STA", "-Command", &script]).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCID: &str = "0009000000000001\\00000000-0000-0000-0000-00007952987a";

    /// A game folder with the engine's data as the real install has it.
    fn tree(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cta-saves-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let t = root.join("larp\\data\\7952987A");
        for (rel, text) in [
            (format!("saves\\{SCID}\\Player~333dc56ddffd8ea0\\v370\\0"), "player-1"),
            (format!("saves\\{SCID}\\Player~333dc56ddffd8ea0\\v370\\manifest"), "m"),
            (format!("saves\\{SCID}\\SARC0015~f3ad35e1a05a7da0\\v952\\0"), "slot-1"),
            (format!("saves\\{SCID}\\SARC0015~f3ad35e1a05a7da0\\v952\\manifest"), "m"),
            ("settings.ini".into(), "frame_rate = 60"),
            ("menu_style.ini".into(), "style = new"),
            ("storage\\settings\\settings.xml".into(), "<s/>"),
        ] {
            let p = t.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
        root
    }

    fn slot(root: &Path) -> PathBuf {
        saves_dir(root).join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v952\\0")
    }

    #[test]
    fn saves_go_from_one_engine_to_the_other_and_what_was_there_is_kept_as_a_copy() {
        let root = tree("transfer");
        let vodka = root.join("vodka\\data\\7952987A");
        assert!(held(&root, "larp") && !held(&root, "vodka") && !held(&root, "other"));
        assert!(transfer(&root, "vodka", "larp").is_err(), "nothing to carry from an engine without saves");
        assert!(transfer(&root, "larp", "larp").is_err() && transfer(&root, "larp", "other").is_err());
        // To an engine that has none yet: carried whole, no copy to make.
        assert_eq!(transfer(&root, "larp", "vodka"), Ok(None));
        let there = vodka.join("saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v952\\0");
        assert_eq!(fs::read_to_string(&there).unwrap(), "slot-1");
        assert!(!vodka.join("settings.ini").exists(), "only the saves are carried");
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-1", "the source is left as it is");
        assert_eq!(transfer(&root, "larp", "vodka"), Ok(None), "the same saves on both sides: nothing to do");
        // Played further with Vodka, then back: Larp's saves are kept as a copy named after it.
        fs::write(&there, "slot-2 with vodka").unwrap();
        fs::write(vodka.join("settings.ini"), "its own").unwrap();
        let undo = transfer(&root, "vodka", "larp").unwrap().expect("the saves replaced are copied first");
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-2 with vodka");
        assert_eq!(fs::read_to_string(title_dir(&root).join("settings.ini")).unwrap(), "frame_rate = 60", "Larp's settings are not Vodka's");
        let kept = backups(&root).into_iter().find(|b| b.id == undo).unwrap();
        assert_eq!((kept.meta.kind.as_str(), kept.meta.label.as_str()), ("restore", "Larp"));
        assert_eq!(fs::read_to_string(backups_dir(&root).join(&undo).join("saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v952\\0")).unwrap(), "slot-1");
        assert!(!title_dir(&root).join(".cta-saves-old").exists() && !title_dir(&root).join(".cta-saves-new").exists());
        // Before a start with Vodka its saves are copied as Larp's are, the copy saying whose it is.
        fs::write(&there, "slot-3 with vodka").unwrap();
        let auto = auto_backup_of(&root, "vodka", 5).unwrap().expect("saves no copy holds");
        assert_eq!(backups(&root).into_iter().find(|b| b.id == auto).unwrap().meta.label, "Vodka");
        assert_eq!(auto_backup_of(&root, "vodka", 5), Ok(None));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn each_engines_saves_are_told_apart_beside_the_current_ones() {
        let root = tree("engines");
        let s = scan(&root);
        assert_eq!(s.engines.keys().copied().collect::<Vec<_>>(), ["bogdy", "enginehook", "larp", "mandy", "vodka"]);
        let (larp, vodka) = (&s.engines["larp"], &s.engines["vodka"]);
        assert!(larp.there && larp.held);
        assert_eq!((larp.current.size, larp.current.print.as_str()), (s.current.size, s.current.print.as_str()), "Larp's are the current ones");
        assert_eq!(larp.current.containers, s.current.containers);
        assert!(!vodka.there && !vodka.held && vodka.current.print.is_empty() && vodka.current.containers.is_empty());
        // Carried to Vodka, then played further there: told on its own.
        transfer(&root, "larp", "vodka").unwrap();
        let there = root.join("vodka\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v952\\0");
        fs::write(&there, "slot-2 with vodka").unwrap();
        let s = scan(&root);
        let vodka = &s.engines["vodka"];
        assert!(vodka.there && vodka.held);
        assert_eq!(vodka.current.size, 9 + 18);
        assert_eq!(vodka.current.containers.iter().map(|c| (c.name.as_str(), c.size)).collect::<Vec<_>>(), [("Player", 9), ("SARC0015", 18)]);
        assert_ne!(vodka.current.print, s.engines["larp"].current.print);
        // As the page receives it: the summary flattened, by engine.
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["engines"]["vodka"]["size"], 27);
        assert!(v["engines"]["larp"]["containers"].is_array() && v["engines"]["vodka"]["held"] == true && v["current"]["size"] == 16);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_engines_saves_are_kept_as_a_copy_no_rotation_takes_away() {
        let root = tree("keep");
        assert!(keep_copy_of(&root, "other").is_err());
        assert_eq!(keep_copy_of(&root, "vodka"), Ok(None), "no saves, no copy");
        transfer(&root, "larp", "vodka").unwrap();
        // An automatic copy holding them does not count: it would go with the next ones.
        let auto = auto_backup_of(&root, "vodka", 1).unwrap().expect("saves no copy holds");
        let id = keep_copy_of(&root, "vodka").unwrap().expect("only an automatic copy held them");
        assert_ne!(id, auto);
        let b = backups(&root).into_iter().find(|b| b.id == id).unwrap();
        assert_eq!((b.meta.kind.as_str(), b.meta.label.as_str()), ("manual", "Vodka"));
        assert_eq!(keep_copy_of(&root, "vodka"), Ok(None), "kept already");
        for i in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            fs::write(slot(&root), format!("slot-{i}")).unwrap();
            auto_backup(&root, 1).unwrap();
        }
        assert!(backups(&root).iter().any(|b| b.id == id));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_saves_and_their_containers() {
        let root = tree("scan");
        let s = scan(&root);
        assert!(s.there);
        let names: Vec<_> = s.current.containers.iter().map(|c| (c.name.as_str(), c.size)).collect();
        assert_eq!(names, [("Player", 9), ("SARC0015", 7)]);
        assert_eq!(s.current.size, 16);
        assert!(s.current.modified > 0 && !s.current.print.is_empty());
        assert!(s.backups.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    /// EngineHook's own copies are listed with ours, put back on its saves, exported, never removed.
    #[test]
    fn an_engines_own_copy_is_listed_and_put_back_not_removed() {
        let root = tree("engine-copy");
        let own = root.join("enginehook\\data\\save-copies").join(TITLE).join("20261231-172829-new-version");
        let inner = "saves\\0009000000000001\\00000000-0000-0000-0000-00007952987a\\Player~1\\v1";
        fs::create_dir_all(own.join(inner)).unwrap();
        fs::write(own.join(inner).join("manifest"), "kept").unwrap();
        fs::write(own.join("copy.txt"), "kind=new-version\nmade=1798738109\nprogram=3.3.0\n").unwrap();
        // A folder that is not a copy (no `saves`) is not one.
        fs::create_dir_all(own.with_file_name("20270101-000000-half")).unwrap();
        let b = backups(&root).into_iter().find(|b| b.meta.kind == ENGINE_KIND).expect("listed");
        assert_eq!((b.id.as_str(), b.meta.label.as_str(), b.meta.engine.as_str(), b.meta.made), ("20261231-172829-new-version", "new-version", "enginehook", 1_798_738_109_000));
        assert_eq!(backups(&root).iter().filter(|b| b.meta.kind == ENGINE_KIND).count(), 1);
        // Never removed by us, nor by the count of automatic copies kept.
        assert_eq!(delete(&root, &b.id).unwrap_err(), ENGINE_OWN);
        rotate(&root, 1, None);
        assert!(own.join("copy.txt").is_file());
        // Put back: on EngineHook's saves, the ones there copied first.
        let mine = title_dir_of(&root, "enginehook").join("saves");
        fs::create_dir_all(mine.join("a\\b\\Player~1\\v2")).unwrap();
        fs::write(mine.join("a\\b\\Player~1\\v2\\manifest"), "now").unwrap();
        let undo = restore(&root, &b.id, 5).unwrap().expect("the saves replaced are copied first");
        assert_eq!(fs::read_to_string(mine.join(&inner[6..]).join("manifest")).unwrap(), "kept");
        assert!(!mine.join("a").exists() && own.join(inner).join("manifest").is_file());
        assert_eq!(backups(&root).into_iter().find(|x| x.id == undo).unwrap().meta.engine, "enginehook");
        // Larp's saves were not touched.
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-1");
    }

    #[test]
    fn backup_change_restore() {
        let root = tree("round");
        let reached = title_dir(&root).join(crate::achievements::FILE);
        fs::write(&reached, "1\t100\t5\n2\t30\t6\n").unwrap();
        let id = backup(&root, "before the mission").unwrap();
        assert!(backups_dir(&root).join(&id).join(crate::achievements::FILE).is_file());
        // One lost and one gone further since the copy: the restore below brings the lost one back only.
        fs::write(&reached, "2\t80\t9\n").unwrap();
        let b = backups(&root)[0].clone();
        assert_eq!((b.id.as_str(), b.meta.kind.as_str(), b.meta.label.as_str()), (id.as_str(), "manual", "before the mission"));
        // The saves and the description beside them.
        assert!(b.size > 16 && b.size < 1000);
        assert_eq!(b.meta.print, scan(&root).current.print);
        // The game saves again, and its settings change.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(slot(&root), "slot-2-longer").unwrap();
        fs::write(title_dir(&root).join("settings.ini"), "frame_rate = 30").unwrap();
        let changed = scan(&root).current.print;
        assert_ne!(changed, b.meta.print);
        // Back: the slot as it was, the saves changed kept in a copy of their own, the settings as they are now.
        let undo = restore(&root, &id, 5).unwrap().expect("the saves replaced are copied first");
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-1");
        assert_eq!(scan(&root).current.print, b.meta.print);
        assert_eq!(fs::read_to_string(title_dir(&root).join("settings.ini")).unwrap(), "frame_rate = 30");
        assert_eq!(fs::read_to_string(title_dir(&root).join("menu_style.ini")).unwrap(), "style = new");
        assert!(title_dir(&root).join("storage\\settings\\settings.xml").is_file());
        let u = backups(&root).into_iter().find(|b| b.id == undo).unwrap();
        assert_eq!((u.meta.kind.as_str(), u.meta.print.as_str()), ("restore", changed.as_str()));
        // Undone: the changed saves back.
        assert_eq!(restore(&root, &undo, 5).unwrap(), None, "what is there is in a copy already");
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-2-longer");
        assert!(!title_dir(&root).join(".cta-saves-old").exists() && !title_dir(&root).join(".cta-saves-new").exists());
        // Removed: the size told.
        assert_eq!(delete(&root, &id), Ok(b.size));
        assert!(backups(&root).iter().all(|b| b.id != id));
        assert!(delete(&root, &id).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn automatic_copies_are_kept_to_their_number_and_hand_ones_all() {
        let root = tree("rotate");
        let manual = [backup(&root, "a").unwrap(), backup(&root, "b").unwrap()];
        // Nothing new since the last copy: none made.
        assert_eq!(auto_backup(&root, 3), Ok(None));
        let mut autos = Vec::new();
        for i in 0..5 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            fs::write(slot(&root), format!("slot-{i}")).unwrap();
            autos.push(auto_backup(&root, 3).unwrap().expect("saves changed"));
            assert_eq!(auto_backup(&root, 3), Ok(None), "the same saves twice");
        }
        let left: Vec<String> = backups(&root).into_iter().map(|b| b.id).collect();
        for id in &manual {
            assert!(left.contains(id), "{id} made by hand stays");
        }
        assert_eq!(left.iter().filter(|id| autos.contains(id)).count(), 3);
        for id in &autos[2..] {
            assert!(left.contains(id), "the newest {id} stays");
        }
        // No saves: nothing copied.
        fs::remove_dir_all(saves_dir(&root)).unwrap();
        assert_eq!(auto_backup(&root, 3), Ok(None));
        assert!(backup(&root, "").is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_interrupted_copy_is_not_one() {
        let root = tree("cut");
        let id = backup(&root, "").unwrap();
        let dir = backups_dir(&root);
        // A copy cut short (no description, or still under its temporary name), and an odd folder.
        copy_tree(&dir.join(&id), &dir.join(".tmp-2026-12-12_18-40-05")).unwrap();
        fs::create_dir_all(dir.join("2026-12-12_18-40-06\\saves")).unwrap();
        fs::create_dir_all(dir.join("notes\\saves")).unwrap();
        fs::write(dir.join("notes\\backup.json"), "{}").unwrap();
        assert_eq!(backups(&root).iter().map(|b| b.id.as_str()).collect::<Vec<_>>(), [id.as_str()]);
        assert!(restore(&root, "2026-12-12_18-40-06", 5).is_err() && delete(&root, ".tmp-2026-12-12_18-40-05").is_err());
        // The next copy takes away what the cut one left.
        backup(&root, "").unwrap();
        assert!(!dir.join(".tmp-2026-12-12_18-40-05").exists());
        // A restore cut between its two renames: the saves are put back first.
        let t = title_dir(&root);
        fs::rename(saves_dir(&root), t.join(".cta-saves-old")).unwrap();
        fs::create_dir_all(t.join(".cta-saves-new\\half")).unwrap();
        assert!(auto_backup(&root, 5).is_ok());
        assert_eq!(fs::read_to_string(slot(&root)).unwrap(), "slot-1");
        assert!(!t.join(".cta-saves-old").exists() && !t.join(".cta-saves-new").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// A junction, made as Windows' own `mklink /J` does (no rights needed).
    fn junction(at: &Path, to: &Path) -> bool {
        Command::new("cmd").args(["/C", "mklink", "/J"]).arg(at).arg(to).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success())
    }

    #[test]
    fn nothing_outside_the_folder() {
        let root = tree("out");
        let out = std::env::temp_dir().join(format!("cta-saves-outside-{}", std::process::id()));
        let _ = fs::remove_dir_all(&out);
        fs::create_dir_all(&out).unwrap();
        fs::write(out.join("precious"), "x").unwrap();
        for bad in ["..\\x", "larp\\save-backups\\..\\..\\x", "larp\\..\\larp"] {
            assert!(inside(&root, &root.join(bad)).is_err(), "{bad}");
        }
        assert!(inside(&root, Path::new("C:\\Windows")).is_err());
        assert!(inside(&root, &saves_dir(&root)).is_ok() && inside(&root, &backups_dir(&root)).is_ok());
        assert!(restore(&root, "..\\..", 5).is_err() && delete(&root, "..").is_err());
        // The copies' folder a junction to the outside: nothing listed there, nothing written there.
        fs::create_dir_all(root.join("larp")).unwrap();
        if junction(&backups_dir(&root), &out) {
            assert!(backup(&root, "").is_err());
            assert!(backups(&root).is_empty());
            assert_eq!(auto_backup(&root, 5).map(|_| ()).ok(), None);
            fs::remove_dir(backups_dir(&root)).unwrap();
        }
        // The saves a junction to the outside: not read, not replaced.
        let id = backup(&root, "").unwrap();
        fs::rename(saves_dir(&root), root.join("moved")).unwrap();
        if junction(&saves_dir(&root), &out) {
            assert!(!scan(&root).there && scan(&root).current.print.is_empty());
            assert!(restore(&root, &id, 5).is_err());
            assert!(out.join("precious").is_file() && fs::read_dir(&out).unwrap().count() == 1);
            fs::remove_dir(saves_dir(&root)).unwrap();
        }
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&out);
    }

    #[test]
    fn export_and_import() {
        let root = tree("move");
        let other = std::env::temp_dir().join(format!("cta-saves-picked-{}", std::process::id()));
        let _ = fs::remove_dir_all(&other);
        fs::create_dir_all(&other).unwrap();
        let id = backup(&root, "keep").unwrap();
        let out = export(&root, &id, &other).unwrap();
        assert!(out.join("saves").is_dir() && !other.join(format!(".CTA saves {id}.tmp")).exists());
        assert_ne!(export(&root, &id, &other).unwrap(), out, "a second export beside the first");
        // In again, from the folder exported, from a data folder, and refused from another game's or none.
        let a = import(&root, &out).unwrap();
        let got = backups(&root).into_iter().find(|b| b.id == a).unwrap();
        assert_eq!((got.meta.kind.as_str(), got.meta.label.as_str()), ("import", "keep"));
        assert_eq!(measure(&backups_dir(&root).join(&a).join("saves")).0, 16);
        assert!(import(&root, &root.join("larp")).is_ok());
        let foreign = other.join("foreign\\saves\\0009000000000001\\00000000-0000-0000-0000-000012345678\\Slot~ab\\v1");
        fs::create_dir_all(&foreign).unwrap();
        fs::write(foreign.join("manifest"), "m").unwrap();
        assert!(import(&root, &other.join("foreign")).is_err());
        assert!(import(&root, &other.join("absent")).is_err());
        assert!(import(&root, &title_dir(&root).join("storage")).is_err());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&other);
    }

    /// What is there on a real install, read only: `CTA_SAVES_ROOT=<game folder> cargo test real_saves -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_saves() {
        let Ok(root) = std::env::var("CTA_SAVES_ROOT") else { return };
        let s = scan(Path::new(&root));
        println!("{}", serde_json::to_string_pretty(&s).unwrap());
        println!("looks like saves: {}", looks_like_saves(&saves_dir(Path::new(&root))));
    }
}
