//! The achievements with an engine we did not build (Vodka): a small file of
//! ours in the engine's mods folder (`succes\` beside `launcher\`, built
//! first: `cargo build --release` there). The engine loads it into the game,
//! where it tells the game the console has internet access and keeps each
//! achievement the game asks to update, as our Larp build does from inside.
//! Both engines then write the same file, the one the launcher reads.

use std::path::{Path, PathBuf};

use crate::backend::Settings;

/// Our file, as built for the game's build 1.0.2.1.
const BYTES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../succes/target/release/cta_succes.dll"));
/// Its name in a mods folder.
pub const NAME: &str = "cta-succes.asi";
/// The variable that names the achievements' file to it.
pub const WHERE: &str = "CTA_ACHIEVEMENTS_FILE";

/// The variable that names the pictures' folder to it.
pub const PHOTO_DIR: &str = "CTA_PHOTO_DIR";
/// The variable that turns the game's own photos off (`0`).
pub const PHOTO_GAME: &str = "CTA_PHOTO_GAME";
/// `0` in this one: the achievements are left to the engine, our file only keeps the progress.
pub const ACHIEVEMENTS: &str = "CTA_ACHIEVEMENTS";
/// Our file's log, beside the achievements' file.
pub fn log(root: &Path) -> PathBuf {
    crate::saves::title_dir(root).join("achievements-plugin.log")
}

fn mods(root: &Path) -> PathBuf {
    root.join("vodka").join("mods")
}

/// The mods of `folder` other than ours (`.dll` and `.asi`, as the engine loads them).
#[cfg(test)]
pub fn others(folder: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(folder)
        .map(|d| d.flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).collect())
        .unwrap_or_default();
    all.retain(|n| !n.eq_ignore_ascii_case(NAME) && [".dll", ".asi"].iter().any(|x| n.to_ascii_lowercase().ends_with(x)));
    all.sort();
    all
}

/// Whether a run with Vodka keeps achievements: asked for, not a run without mods (the engine's switch
/// leaves our file out too), and what it loads allowed by the owner's rule (`modsx`): every folder it
/// loads from, `vodka\bin\mods` and its proxies included.
pub fn kept(root: &Path, s: &Settings) -> bool {
    s.display.get("larp_achievements").map(String::as_str) == Some("1")
        && !crate::modsx::run_off(s)
        && crate::modsx::achievements_with("vodka", &crate::modsx::loaded(root, "vodka", false, false)).0
}

/// Makes Vodka's mods folder as the run wants it: our file there (written
/// when missing or of another build of ours) when achievements are kept, and
/// then the file they go to; taken out otherwise.
pub fn ready(root: &Path, s: &Settings) -> Result<Option<PathBuf>, String> {
    ready_in(&mods(root), kept(root, s), root)
}

/// The same for any engine's mods `folder`: our file there when `keep`, taken out otherwise.
pub fn ready_in(folder: &Path, keep: bool, root: &Path) -> Result<Option<PathBuf>, String> {
    let file = folder.join(NAME);
    if !keep {
        if file.is_file() {
            std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        return Ok(None);
    }
    if std::fs::read(&file).map_or(true, |had| had != BYTES) {
        std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&file, BYTES)).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(Some(crate::saves::title_dir(root).join(crate::achievements::FILE)))
}

#[test]
fn our_file_is_in_vodkas_mods_only_when_achievements_are_kept() {
    let root = std::env::temp_dir().join(format!("cta-succes-l-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let new = || Settings { profile: String::new(), framegen: false, safe: false, cpu_path: String::new(), console: "series-x".into(), overrides: Default::default(), display: Default::default() };
    let (mut on, off) = (new(), new());
    on.display.insert("larp_achievements".into(), "1".into());
    let file = mods(&root).join(NAME);
    // Asked: our file is put there, and the achievements go to the file the launcher reads.
    assert_eq!(ready(&root, &on).unwrap(), Some(root.join("larp").join("data").join("7952987A").join("achievements.txt")));
    assert!(std::fs::read(&file).unwrap() == BYTES && BYTES.starts_with(b"MZ") && kept(&root, &on));
    // An older build of ours is replaced.
    std::fs::write(&file, b"old").unwrap();
    ready(&root, &on).unwrap();
    assert!(std::fs::read(&file).unwrap() == BYTES);
    // Another mod there: no achievements, and ours is taken out.
    std::fs::write(mods(&root).join("Menu.ASI"), b"x").unwrap();
    std::fs::write(mods(&root).join("notes.txt"), b"x").unwrap();
    assert_eq!(others(&mods(&root)), ["Menu.ASI"]);
    assert!(ready(&root, &on).unwrap().is_none() && !file.exists() && !kept(&root, &on));
    std::fs::remove_file(mods(&root).join("Menu.ASI")).unwrap();
    // Not asked: taken out too, and nothing said of it when it was never there.
    ready(&root, &on).unwrap();
    assert!(file.is_file() && ready(&root, &off).unwrap().is_none() && !file.exists() && ready(&root, &off).unwrap().is_none());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn our_file_goes_to_larps_mods_too_and_is_not_one_of_the_players_mods() {
    let root = std::env::temp_dir().join(format!("cta-succes-larp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let folder = crate::backend::mods_dir(&root);
    assert!(ready_in(&folder, true, &root).unwrap().is_some() && folder.join(NAME).is_file());
    // Not listed among the mods, so it does not turn the achievements off by itself.
    assert!(crate::backend::mods(&root).is_empty() && crate::backend::achievements_run(true, false, &crate::backend::mods(&root)));
    assert!(ready_in(&folder, false, &root).unwrap().is_none() && !folder.join(NAME).exists());
    let _ = std::fs::remove_dir_all(&root);
}
