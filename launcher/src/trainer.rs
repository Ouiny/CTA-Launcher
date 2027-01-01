//! Our test menu (`trainer\` beside `launcher\`, built first: `cargo build --release` there): a file the engine
//! loads into the game from its mods folder, like any mod's. It is a mod of the Mods page (`modsx`, a menu by the
//! owner's rule: no achievements while it is on), listed even before it is anywhere; turning it on the first time
//! puts it on every installed engine.

use std::path::{Path, PathBuf};

/// Our file, as built for the game's build 1.0.2.1.
const BYTES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../trainer/target/release/cta_trainer.dll"));
/// Its id in the Mods page and its name in a mods folder.
pub const ID: &str = "cta-trainer";
pub const NAME: &str = "cta-trainer.asi";

/// Where it goes on an engine, and the file it is there now: on, or turned off.
fn copy(root: &Path, engine: &str) -> Option<(PathBuf, Option<PathBuf>)> {
    let dir = crate::backend::engine_mods_dir(root, engine)?;
    let off = dir.join(format!("{NAME}{}", crate::modsx::OFF));
    let now = [dir.join(NAME), off.clone()].into_iter().find(|p| p.is_file());
    Some((off, now))
}

fn write(to: &Path) -> Result<(), String> {
    to.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(to, BYTES)).map_err(|e| format!("{}: {e}", to.display()))
}

/// Puts it, turned off, on every installed engine that has none; an older build of ours is replaced as it is.
pub fn put(root: &Path) -> Result<(), String> {
    for engine in crate::modsx::ENGINES.iter().filter(|e| crate::modsx::has_engine(root, e)) {
        match copy(root, engine) {
            Some((_, Some(now))) if std::fs::read(&now).is_ok_and(|had| had == BYTES) => {}
            Some((_, Some(now))) => write(&now)?,
            Some((off, None)) => write(&off)?,
            None => {}
        }
    }
    Ok(())
}

/// Brings the copies already there to this launcher's build: on or off as they were, none added.
pub fn refresh(root: &Path) {
    for engine in crate::modsx::ENGINES {
        if let Some((_, Some(now))) = copy(root, engine) {
            if std::fs::read(&now).is_ok_and(|had| had != BYTES) {
                let _ = write(&now);
            }
        }
    }
}

#[test]
fn our_menu_is_put_off_where_there_is_none_and_kept_as_it_was_elsewhere() {
    let root = std::env::temp_dir().join(format!("cta-trainer-l-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("vodka").join("bin")).unwrap();
    std::fs::write(root.join("vodka").join("bin").join("vodka.exe"), b"x").unwrap();
    assert!(BYTES.starts_with(b"MZ") && crate::modsx::has_engine(&root, "vodka"));
    let mods = root.join("vodka").join("mods");
    let (on, off) = (mods.join(NAME), mods.join(format!("{NAME}.off")));
    // Listed before it is anywhere, turned off.
    let listed = |root: &Path| crate::modsx::scan(root).into_iter().find(|m| m.id == ID).map(|m| (m.state, m.kind, m.engines.len()));
    assert_eq!(listed(&root), Some(("off", "menu", 0)));
    put(&root).unwrap();
    assert!(std::fs::read(&off).unwrap() == BYTES && !on.exists());
    assert_eq!(listed(&root), Some(("off", "menu", 1)));
    // Turned on as any mod is: the achievements do not count with it.
    crate::modsx::set(&root, ID, true, false).unwrap();
    assert!(on.is_file() && !off.exists());
    assert_eq!(listed(&root), Some(("on", "menu", 1)));
    assert!(!crate::modsx::achievements_with("vodka", &crate::modsx::loaded(&root, "vodka", false, false)).0);
    // An older build of ours is replaced where it is, on or off; put again changes nothing.
    std::fs::write(&on, b"old").unwrap();
    refresh(&root);
    assert!(std::fs::read(&on).unwrap() == BYTES);
    put(&root).unwrap();
    assert!(on.is_file() && !off.exists());
    let _ = std::fs::remove_dir_all(&root);
}
