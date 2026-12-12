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

/// Where the achievements' pictures are kept, beside the engine: `1.png` for
/// the first of the game's list, and so on. The launcher has none of its
/// own; the player brings them ([`import`]).
pub fn pictures_dir(root: &Path) -> std::path::PathBuf {
    root.join("larp").join("achievements")
}

/// The side of a kept picture, in pixels: enough for the list and the card.
const SIDE: u32 = 192;

/// The numbered pictures of `from` (`7.png`, `.jpg`…) made into small square
/// ones in the launcher's folder: a wide picture (a 16:9 screen with its
/// subject framed in the middle) keeps the middle 76 % of its height, a
/// square one is kept whole. How many were made. Windows does the drawing
/// (`System.Drawing`), as it does the launcher's dialogs.
pub fn import(root: &Path, from: &Path) -> Result<usize, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let to = pictures_dir(root);
    std::fs::create_dir_all(&to).map_err(|e| e.to_string())?;
    let script = format!(
        "$ErrorActionPreference='Stop'; Add-Type -AssemblyName System.Drawing; $n=0; \
         Get-ChildItem -LiteralPath $env:CTA_FROM -File | Where-Object {{ $_.Name -match '^0*([1-9][0-9]{{0,2}})\\.(png|jpe?g)$' }} | ForEach-Object {{ \
           $num=$Matches[1]; $src=[System.Drawing.Image]::FromFile($_.FullName); \
           try {{ $w=$src.Width; $h=$src.Height; if($w -gt $h*1.3){{ $s=[int]($h*0.76) }} else {{ $s=[Math]::Min($w,$h) }}; \
             $dst=New-Object System.Drawing.Bitmap {side},{side}; $g=[System.Drawing.Graphics]::FromImage($dst); \
             $g.InterpolationMode='HighQualityBicubic'; $g.PixelOffsetMode='HighQuality'; \
             $g.DrawImage($src,(New-Object System.Drawing.Rectangle 0,0,{side},{side}),[int](($w-$s)/2),[int](($h-$s)/2),$s,$s,[System.Drawing.GraphicsUnit]::Pixel); \
             $g.Dispose(); $dst.Save((Join-Path $env:CTA_TO ($num+'.png')),[System.Drawing.Imaging.ImageFormat]::Png); $dst.Dispose(); $n++ }} \
           finally {{ $src.Dispose() }} }}; $n",
        side = SIDE
    );
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .env("CTA_FROM", from)
        .env("CTA_TO", &to)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    let said = String::from_utf8_lossy(&out.stdout);
    match said.lines().last().and_then(|l| l.trim().parse::<usize>().ok()) {
        Some(n) if out.status.success() => Ok(n),
        _ => Err(String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("pictures not made").to_string()),
    }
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

    /// Windows draws a wide picture's middle and a square one whole, each to
    /// the kept size; what is not a numbered picture is left.
    #[test]
    fn pictures_are_brought_in_small_and_square() {
        use std::os::windows::process::CommandExt;
        let base = std::env::temp_dir().join(format!("cta-ach-in-{}", std::process::id()));
        let (root, from) = (base.join("root"), base.join("from"));
        std::fs::create_dir_all(&from).unwrap();
        let make = format!(
            "Add-Type -AssemblyName System.Drawing; foreach($p in @(@('07.png',1920,1080),@('3.png',150,150),@('cover.png',64,64))){{ \
             $b=New-Object System.Drawing.Bitmap $p[1],$p[2]; $b.Save((Join-Path '{}' $p[0])); $b.Dispose() }}",
            from.display()
        );
        assert!(std::process::Command::new("powershell").args(["-NoProfile", "-Command", &make]).creation_flags(0x0800_0000).status().unwrap().success());
        assert_eq!(import(&root, &from), Ok(2));
        assert_eq!(pictures(&root), [("3".to_string(), "3.png".to_string()), ("7".to_string(), "7.png".to_string())].into());
        let png = std::fs::read(pictures_dir(&root).join("7.png")).unwrap();
        assert_eq!((&png[16..20], &png[20..24]), (&SIDE.to_be_bytes()[..], &SIDE.to_be_bytes()[..]));
        std::fs::remove_dir_all(&base).unwrap();
    }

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
