//! The game's achievements as our engine keeps them on this PC
//! (`LARP_ACHIEVEMENTS=1`): `achievements.txt` beside the saves, one line
//! per achievement, `id <tab> percent <tab> when (Unix seconds)`.

use serde::Serialize;
use std::path::Path;

/// One achievement: how far it is and when it got there.
#[derive(Debug, PartialEq, Serialize)]
pub struct Achievement {
    pub id: String,
    pub percent: u32,
    /// Milliseconds since 1970, 0 when the file does not say.
    pub at: u64,
}

fn parse(text: &str) -> Vec<Achievement> {
    let mut all: Vec<Achievement> = text
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let id = parts.next()?.trim();
            let percent: u32 = parts.next()?.trim().parse().ok()?;
            let at: u64 = parts.next().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
            (!id.is_empty() && !id.starts_with('#')).then(|| Achievement { id: id.to_string(), percent: percent.min(100), at: at.saturating_mul(1000) })
        })
        .collect();
    // The last reached first.
    all.sort_by(|a, b| b.at.cmp(&a.at).then(a.id.cmp(&b.id)));
    all
}

/// What the engine has kept, the last reached first; none without the file.
pub fn list(root: &Path) -> Vec<Achievement> {
    std::fs::read_to_string(crate::saves::title_dir(root).join("achievements.txt")).map(|t| parse(&t)).unwrap_or_default()
}

/// Where the player may put a picture per achievement: `1.png` for the
/// first of the game's list, and so on (`.jpg` and `.webp` too).
pub fn pictures_dir(root: &Path) -> std::path::PathBuf {
    root.join("logs").join("launcher").join("achievements")
}

/// A picture's kind from its name, when the name is a number and a kind the
/// page shows: `7.png`. Nothing else is ever read from the folder.
pub fn picture_kind(name: &str) -> Option<&'static str> {
    let (number, kind) = name.rsplit_once('.')?;
    let sound = !number.is_empty() && number.len() <= 3 && number.bytes().all(|b| b.is_ascii_digit());
    sound.then_some(())?;
    match kind.to_ascii_lowercase().as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// The pictures there are, by achievement number: the file's name.
pub fn pictures(root: &Path) -> std::collections::BTreeMap<String, String> {
    let Ok(dir) = std::fs::read_dir(pictures_dir(root)) else { return Default::default() };
    dir.flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            picture_kind(&name)?;
            Some((name.rsplit_once('.')?.0.trim_start_matches('0').to_string(), name))
        })
        .collect()
}

/// A picture's bytes and kind, for the page; none for any other name.
pub fn picture(root: &Path, name: &str) -> Option<(Vec<u8>, &'static str)> {
    let kind = picture_kind(name)?;
    let file = pictures_dir(root).join(name);
    // A picture, not a film: nothing over 4 MB is read.
    (std::fs::metadata(&file).ok()?.len() <= 4 << 20).then_some(())?;
    Some((std::fs::read(file).ok()?, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_numbered_pictures_are_served() {
        assert_eq!([picture_kind("7.png"), picture_kind("12.JPG"), picture_kind("055.webp")], [Some("image/png"), Some("image/jpeg"), Some("image/webp")]);
        for no in ["", "7", ".png", "a.png", "7.exe", "..\\7.png", "../7.png", "7.png.txt", "1234.png", "7 .png"] {
            assert_eq!(picture_kind(no), None, "{no}");
        }
        let root = std::env::temp_dir().join(format!("cta-ach-{}", std::process::id()));
        std::fs::create_dir_all(pictures_dir(&root)).unwrap();
        std::fs::write(pictures_dir(&root).join("07.png"), b"x").unwrap();
        std::fs::write(pictures_dir(&root).join("notes.txt"), b"x").unwrap();
        assert_eq!(pictures(&root), [("7".to_string(), "07.png".to_string())].into());
        assert_eq!(picture(&root, "07.png"), Some((b"x".to_vec(), "image/png")));
        assert_eq!(picture(&root, "notes.txt"), None);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_engines_file_is_read_last_first() {
        let all = parse("# id\tpercent\twhen (Unix seconds)\n7\t100\t30\n12\t50\t40\nbad line\n3\t250\n");
        let got: Vec<(&str, u32, u64)> = all.iter().map(|a| (a.id.as_str(), a.percent, a.at)).collect();
        assert_eq!(got, [("12", 50, 40_000), ("7", 100, 30_000), ("3", 100, 0)]);
    }
}
