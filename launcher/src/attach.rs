//! An engine the player already has on this PC, taken as the launcher's:
//! the folder they name is looked at for Larp (`bin\larp.exe`) or Vodka
//! (`bin\vodka.exe`), and its program files are copied where the launcher
//! keeps that engine. Nothing is downloaded, nothing of the folder named is
//! changed, and the saves stay where they are (the Saves page moves them).

use crate::backend;
use std::fs;
use std::path::{Path, PathBuf};

/// The engines by the launcher's folder for each and the program inside `bin`.
const ENGINES: [(&str, &str); 4] = [("larp", "larp.exe"), ("vodka", "vodka.exe"), ("bogdy", "victory-amd.exe"), ("mandy", "leonida.exe")];

/// An engine found: which one, the folder of its program files, and the folder that may hold `engine.txt`.
#[derive(Debug, PartialEq, Clone)]
pub struct Found {
    pub engine: &'static str,
    pub bin: PathBuf,
    pub home: PathBuf,
}

/// The engine at what was named: the program itself (`larp.exe`, `vodka.exe`), its folder, the folder
/// above (when `bin` was named) or one just inside (an archive unpacked as it came). The program is
/// either in a `bin` folder, as the launcher keeps it, or beside the rest, as Vodka's own install has it.
pub fn find(named: &Path) -> Option<Found> {
    let named = if named.is_file() { named.parent()? } else { named };
    let inside = fs::read_dir(named).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    let places: Vec<PathBuf> = [named.to_path_buf()].into_iter().chain(named.parent().map(Path::to_path_buf)).chain(inside).collect();
    let in_bin = places.iter().find_map(|p| ENGINES.iter().find(|(_, exe)| p.join("bin").join(exe).is_file()).map(|(engine, _)| Found { engine, bin: p.join("bin"), home: p.clone() }));
    // Beside the rest: only the folder named or one just inside, never the one above (it would take a folder of anything).
    let beside = || places.iter().filter(|p| Some(p.as_path()) != named.parent()).find_map(|p| ENGINES.iter().find(|(_, exe)| p.join(exe).is_file()).map(|(engine, _)| Found { engine, bin: p.clone(), home: p.clone() }));
    in_bin.or_else(beside)
}

/// The engines installed on this PC by their own installer, where those put them, that the launcher has
/// not yet: offered before any question about a folder.
pub fn known(root: &Path) -> Vec<Found> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    // VIctory Bogdy's own launcher keeps each version in a folder of its own: the one it has selected.
    // Mandy's own launcher names the folder it installed its engine in, in its settings.
    known_in(root, local.iter().flat_map(|l| [l.join("VODKA"), l.join("Programs").join("VODKA")]).chain(crate::bogdy::their_dir()).chain(crate::mandy::theirs().map(|t| t.bin)).collect())
}

fn known_in(root: &Path, places: Vec<PathBuf>) -> Vec<Found> {
    places.iter().filter_map(|p| find(p)).filter(|f| !root.join(f.engine).join("bin").join(ENGINES.iter().find(|e| e.0 == f.engine).map_or("", |e| e.1)).is_file()).collect()
}

/// Takes the engine named as the launcher's: its program files copied to `<root>\<engine>\bin`, the ones
/// that were there kept beside as `bin.bak_<date>`, and `engine.txt` (which build it is) copied when
/// there is one, removed otherwise: the launcher then shows an engine put there by hand. Which engine.
pub fn attach(root: &Path, named: &Path) -> Result<&'static str, String> {
    let Found { engine, bin: from, home } = find(named).ok_or("Aucun moteur ici : il faut larp.exe, vodka.exe, victory-amd.exe ou leonida.exe, ou le dossier qui le contient.")?;
    // VIctory Bogdy is a package kept whole, with its scripts: laid as an install of it is.
    if engine == "bogdy" {
        return crate::bogdy::take(root, &from).map(|_| engine);
    }
    // Mandy is taken without its own launcher; from that launcher's install, its saves, settings and cache come along.
    if engine == "mandy" {
        let theirs = crate::mandy::theirs().is_some_and(|t| matches!((t.bin.canonicalize(), from.canonicalize()), (Ok(a), Ok(b)) if a == b));
        return if theirs { crate::mandy::import(root) } else { crate::mandy::take(root, &from) }.map(|_| engine);
    }
    let to = root.join(engine);
    let same = |a: &Path, b: &Path| matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b);
    let bin = to.join("bin");
    if same(&from, &bin) {
        return Err("Ce dossier est déjà celui du launcher pour ce moteur.".into());
    }
    if bin.exists() {
        let aside = to.join(format!("bin.bak_{}", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S")));
        fs::rename(&bin, &aside).map_err(|e| format!("Le moteur déjà là n'a pas pu être mis de côté : {e}"))?;
    }
    backend::copy_dir(&from, &bin).map_err(|e| format!("Copie du moteur : {e}"))?;
    let note = to.join("engine.txt");
    match fs::read(home.join("engine.txt")).ok().filter(|_| home != from) {
        Some(text) => fs::write(&note, text).map_err(|e| format!("engine.txt : {e}"))?,
        None => {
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
        let there = Some(Found { engine: "vodka", bin: d.join("vodka-win64").join("bin"), home: d.join("vodka-win64") });
        assert_eq!(find(&d), there);
        assert_eq!(find(&d.join("vodka-win64")), there);
        assert_eq!(find(&d.join("vodka-win64").join("bin")), there);
        // The program itself named, as a file dialog gives it.
        assert_eq!(find(&d.join("vodka-win64").join("bin").join("vodka.exe")), there);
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

    #[test]
    fn vodkas_own_install_is_taken_with_its_program_beside_the_rest_and_offered_until_it_is() {
        let (root, own) = (folder("root-v"), folder("own-v"));
        fs::create_dir_all(own.join("shader-replace")).unwrap();
        fs::write(own.join("vodka.exe"), b"v").unwrap();
        fs::write(own.join("shader-replace").join("a"), b"s").unwrap();
        let there = Found { engine: "vodka", bin: own.clone(), home: own.clone() };
        assert_eq!((find(&own), find(&own.join("vodka.exe"))), (Some(there.clone()), Some(there.clone())));
        // A folder above is never taken for the engine's.
        assert_eq!(find(&own.join("shader-replace")), None);
        assert_eq!(known_in(&root, vec![own.clone(), root.join("nothing")]), [there]);
        assert_eq!(attach(&root, &own), Ok("vodka"));
        assert!(root.join("vodka").join("bin").join("vodka.exe").is_file() && root.join("vodka").join("bin").join("shader-replace").join("a").is_file());
        assert!(known_in(&root, vec![own.clone()]).is_empty());
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&own));
    }
}
