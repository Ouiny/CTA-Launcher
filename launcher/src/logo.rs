//! The engines' own logos, and ours.
//!
//! An engine's logo is never shipped with the launcher: it is read on the player's PC from the icon its
//! authors put in a program of theirs that is installed here (the engine's exe, or the launcher that came
//! with it), and shown as it is. An engine with no such icon has none, and the page writes its name.
//!
//! Ours (the window's icon) is drawn here: the "VI" cut on the slant, as in the page.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The programs an engine's icon is looked for in, in order, under the launcher's folder.
const OURS: [(&str, &[&str]); 5] = [
    ("larp", &["larp\\bin\\larp.exe"]),
    ("vodka", &["vodka\\bin\\vodka.exe", "vodka\\bin\\vodka-launcher.exe"]),
    ("bogdy", &["bogdy\\bin\\victory-amd.exe"]),
    ("mandy", &["mandy\\bin\\leonida.exe", "mandy\\bin\\mandy-launcher.exe"]),
    ("enginehook", &["enginehook\\bin\\enginehook.exe"]),
];
/// Vodka's own launcher where its installer puts it, under `%LOCALAPPDATA%`: the engine's exe has no icon.
const VODKA_THEIRS: &str = "VODKA\\vodka-launcher.exe";
/// The most a program is read for its icon, and the most an icon may weigh in the page.
const EXE_MOST: u64 = 256 << 20;
const PNG_MOST: usize = 200 << 10;
/// The side asked for: the tile draws it at about 40 px, twice that on a dense screen.
const SIDE: u32 = 128;

fn u16_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize)
}
fn u32_at(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// The PNG icons of a Windows program (its `RT_ICON` resources stored as PNG), each with its side.
/// Icons stored as bitmaps are left out: the page cannot show them as they are.
pub fn png_icons(exe: &[u8]) -> Vec<(u32, &[u8])> {
    fn entries(b: &[u8], rsrc: usize, dir: usize) -> Vec<(usize, usize)> {
        let at = rsrc + dir;
        let n = u16_at(b, at + 12).unwrap_or(0) + u16_at(b, at + 14).unwrap_or(0);
        (0..n.min(4096)).filter_map(|i| Some((u32_at(b, at + 16 + 8 * i)?, u32_at(b, at + 20 + 8 * i)?))).collect()
    }
    let found = (|| {
        let pe = u32_at(exe, 0x3c)?;
        if exe.get(pe..pe + 4)? != b"PE\0\0" {
            return None;
        }
        let (sections, optional) = (u16_at(exe, pe + 6)?, u16_at(exe, pe + 20)?);
        let first = pe + 24 + optional;
        (0..sections).find_map(|i| {
            let s = first + 40 * i;
            (exe.get(s..s + 8)? == b".rsrc\0\0\0").then_some(())?;
            Some((u32_at(exe, s + 12)?, u32_at(exe, s + 20)?))
        })
    })();
    let Some((va, raw)) = found else { return Vec::new() };
    let mut out = Vec::new();
    const SUB: usize = 0x8000_0000;
    for (kind, names) in entries(exe, raw, 0) {
        if kind != 3 || names & SUB == 0 {
            continue;
        }
        for (_, langs) in entries(exe, raw, names & !SUB) {
            if langs & SUB == 0 {
                continue;
            }
            for (_, data) in entries(exe, raw, langs & !SUB) {
                let Some((rva, size)) = u32_at(exe, raw + data).zip(u32_at(exe, raw + data + 4)) else { continue };
                let Some(bytes) = rva.checked_sub(va).and_then(|o| exe.get(raw + o..raw + o + size)) else { continue };
                if bytes.len() > 24 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"IHDR" {
                    out.push((u32::from_be_bytes(bytes[16..20].try_into().unwrap()), bytes));
                }
            }
        }
    }
    out
}

/// The icon to show among a program's: the smallest of at least [`SIDE`], else the largest.
pub fn pick<'a>(icons: &[(u32, &'a [u8])]) -> Option<&'a [u8]> {
    let fit = icons.iter().filter(|(s, b)| *s >= SIDE && b.len() <= PNG_MOST).min_by_key(|(s, _)| *s);
    fit.or_else(|| icons.iter().filter(|(_, b)| b.len() <= PNG_MOST).max_by_key(|(s, _)| *s)).map(|(_, b)| *b)
}

/// The logo of an engine, as its authors drew it, read from the first program of theirs here that has one.
pub fn of_files(files: &[PathBuf]) -> Option<Vec<u8>> {
    files.iter().find_map(|f| {
        if fs::metadata(f).ok()?.len() > EXE_MOST {
            return None;
        }
        let exe = fs::read(f).ok()?;
        pick(&png_icons(&exe)).map(<[u8]>::to_vec)
    })
}

/// Where an engine's icon is looked for: its files in the launcher's folder, then what is told of its own
/// launcher's (`local`, the player's `%LOCALAPPDATA%`).
pub fn files(root: &Path, local: Option<&Path>, engine: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = OURS.iter().filter(|(e, _)| *e == engine).flat_map(|(_, f)| f.iter().map(|f| root.join(f))).collect();
    if let ("vodka", Some(l)) = (engine, local) {
        out.push(l.join(VODKA_THEIRS));
    }
    out
}

/// What the page is sent: `{"type":"engine_logos","logos":{"<engine>":"data:image/png;base64,..."}}`, with
/// only the engines that have one.
pub fn message(root: &Path, base64: fn(&[u8]) -> String) -> Value {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let mut logos = serde_json::Map::new();
    for (engine, _) in OURS {
        if let Some(png) = of_files(&files(root, local.as_deref(), engine)) {
            logos.insert(engine.to_string(), json!(format!("data:image/png;base64,{}", base64(&png))));
        }
    }
    json!({"type": "engine_logos", "logos": logos})
}

/// Our mark, 64x64 RGBA: the "VI" cut on the slant, the upper part pale and the lower pink, each pushed
/// apart along the cut, on a dark rounded tile so that it reads on a light taskbar too.
pub fn mark64() -> Vec<u8> {
    // The letters, in a 64-unit square: the V's outline, then the I's.
    const V: [(f32, f32); 7] = [(2.0, 8.0), (17.5, 8.0), (23.0, 28.31), (28.5, 8.0), (44.0, 8.0), (31.0, 56.0), (15.0, 56.0)];
    const I: [(f32, f32); 4] = [(47.5, 8.0), (62.0, 8.0), (62.0, 56.0), (47.5, 56.0)];
    fn inside(poly: &[(f32, f32)], x: f32, y: f32) -> bool {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1) {
                odd = !odd;
            }
        }
        odd
    }
    let letters = |x: f32, y: f32| inside(&V, x, y) || inside(&I, x, y);
    // The cut: a line falling from left to right, with a gap between the two parts.
    let slope = (16.48 - 46.32) / 82.0;
    let upper = |x: f32, y: f32| y < 46.32 + (x + 9.0) * slope;
    let lower = |x: f32, y: f32| y > 49.52 + (x + 9.0) * slope;
    // The letters take the middle of the tile.
    let (scale, off) = (0.74f32, 64.0 * 0.13);
    let tile = |x: f32, y: f32| {
        let (r, cx, cy) = (13.0f32, x.clamp(13.0, 51.0), y.clamp(13.0, 51.0));
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
    };
    let mut out = Vec::with_capacity(64 * 64 * 4);
    for py in 0..64 {
        for px in 0..64 {
            let (mut rgb, mut alpha) = ([0f32; 3], 0f32);
            for s in 0..16 {
                let (x, y) = (px as f32 + (s % 4) as f32 / 4.0 + 0.125, py as f32 + (s / 4) as f32 / 4.0 + 0.125);
                if !tile(x, y) {
                    continue;
                }
                let (lx, ly) = ((x - off) / scale, (y - off) / scale);
                let c = if upper(lx - 1.9, ly + 0.7) && letters(lx - 1.9, ly + 0.7) {
                    [244.0, 238.0, 252.0]
                } else if lower(lx + 1.9, ly - 0.7) && letters(lx + 1.9, ly - 0.7) {
                    [255.0, 79.0, 163.0]
                } else {
                    [20.0, 10.0, 30.0]
                };
                (0..3).for_each(|i| rgb[i] += c[i]);
                alpha += 1.0;
            }
            if alpha == 0.0 {
                out.extend([0, 0, 0, 0]);
            } else {
                out.extend([(rgb[0] / alpha) as u8, (rgb[1] / alpha) as u8, (rgb[2] / alpha) as u8, (alpha * 255.0 / 16.0) as u8]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(side: u32, fill: usize) -> Vec<u8> {
        let mut p = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        p.extend(side.to_be_bytes());
        p.extend(side.to_be_bytes());
        p.extend(vec![7u8; fill]);
        p
    }

    /// A program with a resource section holding the given icons (type 3), and one other resource.
    fn exe(icons: &[Vec<u8>]) -> Vec<u8> {
        let (va, raw) = (0x4000u32, 0x400usize);
        let mut b = vec![0u8; raw];
        b[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        b[0x86..0x88].copy_from_slice(&1u16.to_le_bytes());
        b[0x94..0x96].copy_from_slice(&0u16.to_le_bytes());
        let s = 0x80 + 24;
        b[s..s + 8].copy_from_slice(b".rsrc\0\0\0");
        b[s + 12..s + 16].copy_from_slice(&va.to_le_bytes());
        b[s + 20..s + 24].copy_from_slice(&(raw as u32).to_le_bytes());
        // Root: two types (3 = icons, 16 = version) ; each icon: a name directory, a language directory, a data entry.
        let n = icons.len();
        let dir = |count: usize| {
            let mut d = vec![0u8; 16];
            d[14..16].copy_from_slice(&(count as u16).to_le_bytes());
            d
        };
        let root_len = 16 + 16;
        let names_at = root_len;
        let langs_at = names_at + 16 + 8 * n;
        let data_at = langs_at + n * 24;
        let bytes_at = data_at + n * 16;
        let mut r = dir(2);
        r.extend(3u32.to_le_bytes());
        r.extend((0x8000_0000u32 | names_at as u32).to_le_bytes());
        r.extend(16u32.to_le_bytes());
        r.extend(0u32.to_le_bytes());
        r.extend(dir(n));
        for i in 0..n {
            r.extend((i as u32 + 1).to_le_bytes());
            r.extend((0x8000_0000u32 | (langs_at + 24 * i) as u32).to_le_bytes());
        }
        for i in 0..n {
            r.extend(dir(1));
            r.extend(1033u32.to_le_bytes());
            r.extend(((data_at + 16 * i) as u32).to_le_bytes());
        }
        let mut at = bytes_at;
        for p in icons {
            r.extend((va + at as u32).to_le_bytes());
            r.extend((p.len() as u32).to_le_bytes());
            r.extend([0u8; 8]);
            at += p.len();
        }
        icons.iter().for_each(|p| r.extend(p));
        b.extend(r);
        b
    }

    #[test]
    fn the_icons_of_a_program_and_the_one_shown() {
        let bitmap = vec![40u8; 64];
        let e = exe(&[png(16, 20), bitmap, png(256, 90), png(128, 60), png(64, 30)]);
        let found = png_icons(&e);
        assert_eq!(found.iter().map(|(s, _)| *s).collect::<Vec<_>>(), [16, 256, 128, 64]);
        // The smallest that is large enough, whole.
        assert_eq!(pick(&found), Some(&png(128, 60)[..]));
        // None large enough: the largest. None at all, or no program: none.
        let e = exe(&[png(16, 20), png(48, 30)]);
        assert_eq!(pick(&png_icons(&e)), Some(&png(48, 30)[..]));
        assert!(png_icons(&exe(&[])).is_empty() && png_icons(b"MZ").is_empty() && png_icons(&[]).is_empty());
        assert_eq!(pick(&[]), None);
        // One too heavy for the page is not shown.
        let heavy = png(256, PNG_MOST);
        assert_eq!(pick(&[(256, &heavy[..]), (64, &png(64, 30)[..])]), Some(&png(64, 30)[..]));
        // A cut program is read without a fault.
        let e = exe(&[png(128, 60)]);
        (0..e.len()).for_each(|n| {
            png_icons(&e[..n]);
        });
    }

    #[test]
    fn an_engine_s_logo_comes_from_its_own_files_here() {
        let d = std::env::temp_dir().join(format!("cta-logo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (root, local) = (d.join("game"), d.join("local"));
        let put = |p: PathBuf, b: &[u8]| {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b).unwrap();
        };
        // Mandy's engine has no icon, the launcher that came with it has; Vodka's is in its own launcher's folder.
        put(root.join("mandy\\bin\\leonida.exe"), &exe(&[]));
        put(root.join("mandy\\bin\\mandy-launcher.exe"), &exe(&[png(256, 40)]));
        put(root.join("vodka\\bin\\vodka.exe"), b"MZ");
        put(local.join(VODKA_THEIRS), &exe(&[png(128, 50)]));
        put(root.join("larp\\bin\\larp.exe"), &exe(&[]));
        assert_eq!(of_files(&files(&root, Some(&local), "mandy")), Some(png(256, 40)));
        assert_eq!(of_files(&files(&root, Some(&local), "vodka")), Some(png(128, 50)));
        assert_eq!(of_files(&files(&root, None, "vodka")), None);
        assert_eq!(of_files(&files(&root, Some(&local), "larp")), None);
        assert_eq!(of_files(&files(&root, Some(&local), "bogdy")), None);
        assert!(files(&root, Some(&local), "other").is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn our_mark_is_a_64_tile_with_both_colours() {
        let m = mark64();
        if let Some(out) = std::env::var_os("CTA_MARK_OUT") {
            fs::write(out, &m).unwrap();
        }
        assert_eq!(m.len(), 64 * 64 * 4);
        let px = |x: usize, y: usize| &m[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        // Clear corners, a full middle, and both parts of the cut letters.
        assert_eq!(px(0, 0)[3], 0);
        assert_eq!(px(32, 4)[3], 255);
        assert!(m.chunks(4).any(|p| p[..3] == [244, 238, 252]) && m.chunks(4).any(|p| p[..3] == [255, 79, 163]));
        assert!(m.chunks(4).filter(|p| p[..3] == [20, 10, 30]).count() > 1000);
    }
}
