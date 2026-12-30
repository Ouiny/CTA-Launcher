//! Mandy's mouse and keyboard keys (`controls.ini`), shown and changed in the same page as
//! LarpCity's. Its file is LarpCity's kind (`crates/leonida-hle/src/modules/gameinput/mouse.rs` of
//! Mandy 2.1.2): the same actions under the same names, the same key names, the same profiles
//! (Classic, Modern, Custom), so the reading and writing of LarpCity's file is used as it is
//! ([`backend`]'s `city_*`); what differs is Mandy's Classic profile (its flight keys), the earlier
//! Classic profiles it still takes as Classic, and the keys it keeps for itself.
//!
//! The file is named to the engine at each start (`LEONIDA_CONTROLS_INI`, [`crate::mandy::controls_file`]),
//! so it is the one its menu (F1) writes too.

use crate::backend::{self, LarpBinding, LarpBindings, CITY_CONTROLS};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Mandy's Classic PC profile (`CLASSIC_PRESET`), its default: what a file without bindings means.
const CLASSIC: &[(&str, &str)] = &[
    ("move_up", "W"), ("move_down", "S"), ("move_left", "A"), ("move_right", "D"), ("walk", "G"),
    ("sprint", "SPACE"), ("jump", "B"), ("crouch", "SHIFT"), ("reload", "CTRL"), ("enter_vehicle", "F, E"),
    ("interact", "none"), ("weapon_wheel", "TAB"), ("cover", "Q, MOUSE3"), ("look_behind", "C"), ("focus", "CAPSLOCK"),
    ("confirm", "ENTER"), ("cancel", "BACKSPACE"), ("view", "V, M"), ("menu", "ESC"), ("pause", "P"), ("map", "none"),
    ("dpad_up", "UP, T"), ("dpad_down", "DOWN"), ("dpad_left", "LEFT"), ("dpad_right", "RIGHT"), ("aim_key", "Z"),
    ("shoot_key", "X"), ("handbrake", "SPACE"), ("right_stick_mouse", "ALT"), ("horn", "G"), ("radio_wheel", "Q"),
    ("headlights", "H"), ("left_stick_drag", "MOUSE4"), ("right_stick_drag", "R, MOUSE5"),
    ("flight_throttle_up", "MOUSE1, NUMADD"), ("flight_throttle_down", "MOUSE2, NUMSUBTRACT"), ("flight_yaw_left", "Q, NUM7"),
    ("flight_yaw_right", "E, NUM9"), ("flight_pitch_down", "W, NUM8"), ("flight_pitch_up", "S, NUM5"),
    ("flight_roll_left", "A, NUM4"), ("flight_roll_right", "D, NUM6"), ("flight_fire", "SPACE, NUM0"), ("flight_gear", "G"),
];

/// Classic keys added after the profile first shipped (`PRESET_ADDITIONS`): a Classic file without them is still Classic.
const ADDITIONS: [&str; 12] = [
    "left_stick_drag", "right_stick_drag", "flight_throttle_up", "flight_throttle_down", "flight_yaw_left", "flight_yaw_right",
    "flight_pitch_down", "flight_pitch_up", "flight_roll_left", "flight_roll_right", "flight_fire", "flight_gear",
];

/// The flight keys of earlier Classic profiles (`PREVIOUS_CLASSIC_FLIGHT`, `CLASSIC_FLIGHT_210`): a file with them is Classic.
const EARLIER_FLIGHT: [&[(&str, &str)]; 2] = [
    &[("flight_throttle_up", "NUMADD"), ("flight_throttle_down", "NUMSUBTRACT"), ("flight_yaw_left", "Q, NUM7"), ("flight_yaw_right", "E, NUM9"),
      ("flight_pitch_down", "W, NUM8"), ("flight_pitch_up", "S, NUM5"), ("flight_roll_left", "A, NUM4"), ("flight_roll_right", "D, NUM6")],
    &[("flight_throttle_up", "W, NUMADD"), ("flight_throttle_down", "S, NUMSUBTRACT"), ("flight_yaw_left", "A, NUM7"), ("flight_yaw_right", "D, NUM9"),
      ("flight_pitch_down", "NUM8, I"), ("flight_pitch_up", "NUM5, K"), ("flight_roll_left", "NUM4, J"), ("flight_roll_right", "NUM6, L")],
];

/// The keys the engine keeps for itself (F1 its menu, F3 its panel, F4 its trainer, F5 on foot, F6 the
/// mouse, F8 the camera, `[` `]` the mouse's speed, 1 to 4 the D-pad), F7 the captures of its
/// diagnostic builds, and the launcher's over it: F2 the quick menu, F9 the launcher, F11 a picture.
fn reserved(vk: u8) -> bool {
    (0x70..=0x78).contains(&vk) || matches!(vk, 0x7A | 0xDB | 0xDD | b'1'..=b'4')
}

/// A key the engine can read and that is not its own: a mouse button, or a keyboard key it polls, the Windows keys apart.
fn key_ok(vk: u8) -> bool {
    matches!(vk, 0x01 | 0x02 | 0x04..=0x06) || ((0x08..=0xFE).contains(&vk) && !matches!(vk, 0x5B | 0x5C) && !reserved(vk))
}

fn preset(p: &[(&str, &str)]) -> HashMap<String, String> {
    p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn has(entries: &HashMap<String, String>, key: &str) -> bool {
    CITY_CONTROLS.iter().find(|c| c.key == key).is_some_and(|c| c.names.iter().any(|n| entries.contains_key(*n)))
}

/// Whether the file presses the Classic keys, as now or as earlier versions of the profile were (`matches_preset`,
/// `matches_previous_classic`).
fn is_classic(entries: &HashMap<String, String>) -> bool {
    let mut filled = entries.clone();
    for (k, v) in CLASSIC.iter().filter(|(k, _)| ADDITIONS.contains(k) && !has(entries, k)) {
        filled.insert(k.to_string(), v.to_string());
    }
    let classic = preset(CLASSIC);
    if backend::city_layout(&classic) == backend::city_layout(&filled) {
        return true;
    }
    // Before the puzzle drag changed (R added) and before Mouse3 moved from melee to cover.
    let before_drag = |mut actual: HashMap<String, String>, mut previous: HashMap<String, String>| {
        previous.insert("right_stick_drag".into(), "MOUSE5".into());
        if !entries.contains_key("right_stick_drag") {
            actual.insert("right_stick_drag".into(), "MOUSE5".into());
        }
        let actual = backend::city_layout(&actual);
        let mut same = actual == backend::city_layout(&previous);
        previous.insert("cover".into(), "Q".into());
        previous.insert("jump".into(), "MOUSE3, B".into());
        same |= actual == backend::city_layout(&previous);
        previous.insert("jump".into(), "none".into());
        previous.insert("melee".into(), "MOUSE3, B".into());
        same || actual == backend::city_layout(&previous)
    };
    if before_drag(filled.clone(), classic.clone()) {
        return true;
    }
    EARLIER_FLIGHT.iter().any(|flight| {
        let (mut previous, mut actual) = (classic.clone(), filled.clone());
        for (k, v) in flight.iter() {
            previous.insert(k.to_string(), v.to_string());
            if !has(entries, k) {
                actual.insert(k.to_string(), v.to_string());
            }
        }
        backend::city_layout(&actual) == backend::city_layout(&previous) || before_drag(actual, previous)
    })
}

/// The profile the engine takes the file as (`infer_profile`).
fn profile(entries: &HashMap<String, String>) -> &'static str {
    let named = match entries.get("profile").map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("classic") => Some("classic"),
        Some("modern" | "default") => Some("modern"),
        Some("custom") => Some("custom"),
        _ => None,
    };
    let bound = CITY_CONTROLS.iter().flat_map(|c| c.names.iter()).any(|n| entries.contains_key(*n));
    match named {
        Some("classic") | None if !bound || is_classic(entries) => "classic",
        Some("modern") | None if backend::city_layout(entries) == backend::city_layout(&HashMap::new()) => "modern",
        _ => "custom",
    }
}

/// The file written when there is none: the Classic profile, as the engine takes a missing file.
fn default_text() -> String {
    let mut t = String::from("; Mouse and keyboard keys for Mandy (leonida.exe), read when the game starts.\n; The game's menu (F1) and the launcher both write this file.\nprofile = classic\nkeyboard_driving = 1\n");
    for (k, v) in CLASSIC {
        t.push_str(&format!("{k} = {v}\n"));
    }
    t
}

/// `text` with a profile's keys (Classic's, or none for Modern's built-in ones), its other options kept.
fn apply(text: &str, keys: &[(&str, &str)], profile: &str) -> String {
    let mut t = text.to_string();
    for c in &CITY_CONTROLS {
        let aliases: Vec<&str> = c.names.iter().copied().filter(|n| *n != c.key).collect();
        t = match keys.iter().find(|(k, _)| *k == c.key) {
            Some((k, v)) => backend::city_upsert(&t, k, &aliases, v),
            None => backend::city_remove(&t, c.names),
        };
    }
    backend::city_upsert(&t, "profile", &[], profile)
}

/// `text` with each action of `changes` bound to its keys (the page's names; none unbinds it); the profile the
/// file was taken as written out first, then Custom, as a change in the engine's menu makes it.
fn rebind(text: &str, changes: &[(String, Vec<String>)]) -> Result<String, String> {
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let entries = backend::city_entries(body);
    let was = profile(&entries);
    let mut t = if was == "classic" { apply(body, CLASSIC, "classic") } else { body.to_string() };
    if !entries.contains_key("keyboard_driving") {
        t = backend::city_upsert(&t, "keyboard_driving", &[], if was == "classic" { "1" } else { "0" });
    }
    for (control, keys) in changes {
        let c = CITY_CONTROLS.iter().find(|c| c.key == control.trim() && c.key != "melee").ok_or(format!("Commande inconnue : {control}"))?;
        let mut vks: Vec<u8> = Vec::new();
        for k in keys {
            let vk = backend::city_vk(k).ok_or(format!("Touche refusée par le moteur : {k}"))?;
            if !key_ok(vk) {
                return Err(format!("Touche réservée par le moteur : {k}"));
            }
            if !vks.contains(&vk) {
                vks.push(vk);
            }
        }
        if c.single && vks.len() > 1 {
            return Err(format!("Une seule touche pour {}", c.key));
        }
        let value = if vks.is_empty() { "none".to_string() } else { vks.iter().map(|&v| backend::city_name(v)).collect::<Vec<_>>().join(", ") };
        let mut aliases: Vec<&str> = c.names.iter().copied().filter(|n| *n != c.key).collect();
        if c.key == "jump" {
            aliases.push("melee");
        }
        t = backend::city_upsert(&t, c.key, &aliases, &value);
    }
    Ok(format!("{bom}{}", backend::city_upsert(&t, "profile", &[], "custom")))
}

/// The keys as the page shows them, of the profile the engine will take; the first value it cannot read, by line.
fn parse(text: &str) -> LarpBindings {
    let entries = backend::city_entries(text);
    let was = profile(&entries);
    let shown = if was == "classic" { preset(CLASSIC) } else { entries.clone() };
    let melee = CITY_CONTROLS.iter().find(|c| c.key == "melee").expect("melee is one of the actions");
    let mut items: Vec<LarpBinding> = Vec::new();
    for c in CITY_CONTROLS.iter().filter(|c| c.key != "melee") {
        let mut vks = backend::city_resolve(&shown, c);
        if c.key == "jump" {
            let more: Vec<u8> = backend::city_resolve(&shown, melee).into_iter().filter(|v| !vks.contains(v)).collect();
            vks.extend(more);
        }
        items.push(LarpBinding { control: c.key.to_string(), keys: vks.into_iter().map(backend::city_page_name).collect(), note: String::new() });
    }
    let names: Vec<&str> = CITY_CONTROLS.iter().flat_map(|c| c.names.iter().copied()).collect();
    let problem = text.trim_start_matches('\u{feff}').lines().enumerate().find_map(|(i, l)| {
        let (k, v) = backend::city_line(l)?;
        let bad = names.contains(&k.as_str()) && !backend::city_none(&v) && v.split(',').any(|p| backend::city_vk(p).is_none());
        bad.then(|| format!("{} : {}", i + 1, l.trim()))
    });
    let driving = entries.get("keyboard_driving").map_or(was == "classic", |v| ["1", "true", "on"].contains(&v.to_ascii_lowercase().as_str()));
    LarpBindings { items, file: true, problem, model: Some("city"), profile: Some(was), driving: Some(driving) }
}

fn file(root: &Path) -> Result<PathBuf, String> {
    crate::mandy::dir(root).map(|h| crate::mandy::controls_file(&h)).ok_or_else(|| "Moteur Mandy introuvable (mandy\\bin\\leonida.exe)".to_string())
}

/// The file's text, or the default one when it is missing.
fn text(path: &Path) -> Result<(String, bool), String> {
    match fs::read(path) {
        Ok(b) => Ok((String::from_utf8_lossy(&b).into_owned(), true)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((default_text(), false)),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Writes the file through a new one put in its place, its folder made when missing.
fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = path.parent() {
        fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    backend::city_write(path, text)
}

/// Mandy's keys, as the page shows LarpCity's.
pub fn bindings(root: &Path) -> LarpBindings {
    let Ok(path) = file(root) else {
        return LarpBindings { items: Vec::new(), file: false, problem: None, model: None, profile: None, driving: None };
    };
    let (t, here) = text(&path).unwrap_or_else(|_| (default_text(), false));
    LarpBindings { file: here, ..parse(&t) }
}

/// Binds each action of `changes` to its keys in Mandy's file.
pub fn set(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let path = file(root)?;
    let (t, _) = text(&path)?;
    write(&path, &rebind(&t, changes)?)
}

/// Turns keyboard driving on or off; the rest of the file kept.
pub fn set_driving(root: &Path, on: bool) -> Result<(), String> {
    let path = file(root)?;
    let (t, _) = text(&path)?;
    let (bom, body) = t.strip_prefix('\u{feff}').map_or(("", t.as_str()), |b| ("\u{feff}", b));
    write(&path, &format!("{bom}{}", backend::city_upsert(body, "keyboard_driving", &[], if on { "1" } else { "0" })))
}

/// Puts a profile's keys back (Classic's, or Modern's built-in ones), the file before kept as `controls.ini.bak`.
pub fn reset(root: &Path, which: &str) -> Result<(), String> {
    let keys: &[(&str, &str)] = match which {
        "classic" => CLASSIC,
        "modern" => &[],
        _ => return Err(format!("Profil inconnu : {which}")),
    };
    let path = file(root)?;
    let (t, here) = text(&path)?;
    if here {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("controls.ini.bak: {e}"))?;
    }
    let (bom, body) = t.strip_prefix('\u{feff}').map_or(("", t.as_str()), |b| ("\u{feff}", b));
    let entries = backend::city_entries(body);
    let mut out = apply(body, keys, which);
    if !entries.contains_key("keyboard_driving") {
        out = backend::city_upsert(&out, "keyboard_driving", &[], if profile(&entries) == "classic" { "1" } else { "0" });
    }
    write(&path, &format!("{bom}{out}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(b: &LarpBindings, control: &str) -> Vec<String> {
        b.items.iter().find(|i| i.control == control).map(|i| i.keys.clone()).unwrap_or_default()
    }

    #[test]
    fn a_file_without_keys_is_mandys_classic_profile_with_its_flight_keys() {
        let b = parse("profile = classic\nsensitivity = 1.0\n");
        assert_eq!((b.profile, b.driving, b.model), (Some("classic"), Some(true), Some("city")));
        assert_eq!(b.items.len(), CITY_CONTROLS.len() - 1);
        let flight_up = keys(&b, "flight_throttle_up");
        assert_eq!(flight_up.len(), 2, "{flight_up:?}");
        assert_eq!(keys(&b, "flight_yaw_right").len(), 2);
        // The file its default writes is that profile too.
        assert_eq!(parse(&default_text()).profile, Some("classic"));
    }

    #[test]
    fn its_earlier_classic_profiles_are_still_classic() {
        for flight in EARLIER_FLIGHT {
            let mut text = String::new();
            for (k, v) in CLASSIC {
                let v = flight.iter().find(|(f, _)| f == k).map_or(*v, |(_, v)| *v);
                text.push_str(&format!("{k} = {v}\n"));
            }
            assert_eq!(profile(&backend::city_entries(&text)), "classic");
        }
        assert_eq!(profile(&backend::city_entries("move_up = Y\n")), "custom");
    }

    #[test]
    fn a_change_makes_the_file_custom_and_the_engines_keys_are_refused() {
        let out = rebind("; mine\nprofile = classic\n", &[("jump".to_string(), vec!["K".to_string()])]).unwrap();
        let b = parse(&out);
        assert_eq!((b.profile, keys(&b, "jump")), (Some("custom"), vec!["K".to_string()]));
        assert_eq!(keys(&b, "move_up"), keys(&parse(""), "move_up"), "the other keys stay Classic's");
        assert!(out.starts_with("; mine\n"));
        for k in ["F3", "F4", "F1", "1", "F9", "F11"] {
            assert!(rebind("", &[("jump".to_string(), vec![k.to_string()])]).is_err(), "{k}");
        }
        assert!(rebind("", &[("aim_key".to_string(), vec!["Z".into(), "Y".into()])]).is_err() && rebind("", &[("nothing".to_string(), vec![])]).is_err());
        assert!(rebind("", &[("jump".to_string(), vec!["F10".to_string()])]).is_ok(), "F10 is not the engine's nor the launcher's");
    }

    #[test]
    fn its_file_is_read_changed_and_put_back_in_its_data_folder() {
        let root = std::env::temp_dir().join(format!("cta-mandy-keys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert!(bindings(&root).items.is_empty() && set(&root, &[]).is_err(), "no engine: nothing");
        fs::create_dir_all(root.join("mandy\\bin")).unwrap();
        fs::write(root.join("mandy\\bin\\leonida.exe"), b"e").unwrap();
        let b = bindings(&root);
        assert!(!b.file && b.profile == Some("classic"));
        set(&root, &[("horn".to_string(), vec!["J".to_string()])]).unwrap();
        let path = root.join("mandy\\data\\7952987A\\controls.ini");
        assert!(fs::read_to_string(&path).unwrap().contains("horn = J"));
        set_driving(&root, false).unwrap();
        assert_eq!(bindings(&root).driving, Some(false));
        reset(&root, "classic").unwrap();
        assert!(path.with_extension("ini.bak").is_file() && bindings(&root).profile == Some("classic"));
        assert!(reset(&root, "other").is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
