//! An engine the player already has on this PC, taken as the launcher's:
//! the folder they name is looked at for Larp (`bin\larp.exe`) or Vodka
//! (`bin\vodka.exe`), and its program files are copied where the launcher
//! keeps that engine. Nothing is downloaded, nothing of the folder named is
//! changed, and the saves stay where they are (the Saves page moves them).

use crate::backend;
use std::fs;
use std::path::{Path, PathBuf};

/// The engines by the launcher's folder for each and the program inside `bin`.
const ENGINES: [(&str, &str); 2] = [("larp", "larp.exe"), ("vodka", "vodka.exe")];

/// The engine in the folder named: the folder itself, the one above it (when
/// `bin` was named) or one just inside it (an archive unpacked as it came).
pub fn find(named: &Path) -> Option<(&'static str, PathBuf)> {
    let inside = fs::read_dir(named).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    let places: Vec<PathBuf> = [named.to_path_buf()].into_iter().chain(named.parent().map(Path::to_path_buf)).chain(inside).collect();
    places.iter().find_map(|p| ENGINES.iter().find(|(_, exe)| p.join("bin").join(exe).is_file()).map(|(engine, _)| (*engine, p.clone())))
}

/// Takes the engine of the folder named as the launcher's: its `bin` copied to
/// `<root>\<engine>\bin`, the one that was there kept beside it as `bin.bak_<date>`,
/// and `engine.txt` (which build it is) copied when the folder has one, removed
/// otherwise: the launcher then shows an engine put there by hand. Which engine.
pub fn attach(root: &Path, named: &Path) -> Result<&'static str, String> {
    let (engine, from) = find(named).ok_or("Aucun moteur dans ce dossier : il faut celui qui contient bin\\larp.exe ou bin\\vodka.exe.")?;
    let to = root.join(engine);
    let same = |a: &Path, b: &Path| matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b);
    if same(&from, &to) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    let bin = to.join("bin");
    if bin.exists() {
        let aside = to.join(format!("bin.bak_{}", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")));
        fs::rename(&bin, &aside).map_err(|e| format!("Le moteur déjà là n'a pas pu être mis de côté : {e}"))?;
    }
    backend::copy_dir(&from.join("bin"), &bin).map_err(|e| format!("Copie du moteur : {e}"))?;
    let note = to.join("engine.txt");
    match fs::read(from.join("engine.txt")) {
        Ok(text) => fs::write(&note, text).map_err(|e| format!("engine.txt : {e}"))?,
        Err(_) => {
            let _ = fs::remove_file(&note);
        }
    }
    Ok(engine)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-attach-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn an_engine_is_found_in_the_folder_named_above_it_or_just_inside() {
        let d = folder("find");
        fs::create_dir_all(d.join("vodka-win64").join("bin")).unwrap();
        fs::write(d.join("vodka-win64").join("bin").join("vodka.exe"), b"v").unwrap();
        assert_eq!(find(&d), Some(("vodka", d.join("vodka-win64"))));
        assert_eq!(find(&d.join("vodka-win64")), Some(("vodka", d.join("vodka-win64"))));
        assert_eq!(find(&d.join("vodka-win64").join("bin")), Some(("vodka", d.join("vodka-win64"))));
        assert_eq!(find(&std::env::temp_dir().join("cta-attach-nothing-there")), None);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn the_engine_is_copied_the_former_one_kept_and_the_folder_named_untouched() {
        let (root, mine) = (folder("root"), folder("mine"));
        fs::create_dir_all(mine.join("bin").join("shader-replace")).unwrap();
        fs::write(mine.join("bin").join("larp.exe"), b"new").unwrap();
        fs::write(mine.join("bin").join("shader-replace").join("a.txt"), b"s").unwrap();
        fs::create_dir_all(mine.join("data")).unwrap();
        fs::write(mine.join("data").join("save"), b"mine").unwrap();
        fs::create_dir_all(root.join("larp").join("bin")).unwrap();
        fs::write(root.join("larp").join("bin").join("larp.exe"), b"old").unwrap();
        fs::write(root.join("larp").join("engine.txt"), b"city-amd v1.3.1").unwrap();
        assert_eq!(attach(&root, &mine), Ok("larp"));
        assert_eq!(fs::read(root.join("larp").join("bin").join("larp.exe")).unwrap(), b"new");
        assert!(root.join("larp").join("bin").join("shader-replace").join("a.txt").is_file());
        // The saves are not taken, the build is no longer said (none in the folder), the former program is kept.
        assert!(!root.join("larp").join("data").exists() && !root.join("larp").join("engine.txt").exists());
        let kept: Vec<_> = fs::read_dir(root.join("larp")).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("bin.bak_")).collect();
        assert_eq!((kept.len(), fs::read(kept[0].path().join("larp.exe")).unwrap()), (1, b"old".to_vec()));
        assert_eq!(fs::read(mine.join("bin").join("larp.exe")).unwrap(), b"new");
        // The launcher's own folder named: refused; a folder with no engine: refused.
        assert!(attach(&root, &root.join("larp")).is_err() && attach(&root, &mine.join("data")).is_err());
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&mine));
    }
}
