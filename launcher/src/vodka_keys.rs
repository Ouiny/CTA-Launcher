//! Vodka's mouse and keyboard keys: its `bindings.ini` (skuza-oss/vodka v0.7.5, larp-hle
//! `modules/gameinput/mnk.rs`), shown and changed by the page's Touches section.
//!
//! One line a control, `Control = key, key` (`none` unbinds it; `#` starts a comment). The engine
//! skips a name it does not know, but a key it does not know makes it refuse the whole file: mouse
//! and keyboard are then off for that run. So what is written here is only what its `key` reads.
//! The engine makes the file itself when there is none, beside `vodka.exe`, and reads it again when
//! it changes during a game; the launcher still changes it only while no game runs, like the other
//! engines' keys.

use crate::backend::{LarpBinding, LarpBindings};
use std::fs;
use std::path::{Path, PathBuf};

/// One control of the file: its name, the other names the engine reads it by, whether the engine
/// takes one key for it, the keys it has when a file that binds other controls has no line for it,
/// and the keys of the file the engine makes.
struct Control {
    key: &'static str,
    aliases: &'static [&'static str],
    single: bool,
    absent: &'static [u8],
    stock: &'static str,
}

const fn c(key: &'static str, aliases: &'static [&'static str], single: bool, absent: &'static [u8], stock: &'static str) -> Control {
    Control { key, aliases, single, absent, stock }
}

/// The engine's `CONTROLS`, in its order.
const CONTROLS: [Control; 39] = [
    c("MoveUp", &[], false, &[], "W"),
    c("MoveDown", &[], false, &[], "S"),
    c("MoveLeft", &[], false, &[], "A"),
    c("MoveRight", &[], false, &[], "D"),
    c("Sprint", &[], false, &[], "none"),
    c("RT", &[], false, &[], "Mouse1"),
    c("LT", &[], false, &[], "Mouse2"),
    c("A", &[], false, &[], "Shift, Enter"),
    c("B", &[], false, &[], "R, Backspace"),
    c("X", &[], false, &[], "Space, X"),
    c("Y", &[], false, &[], "F"),
    c("LB", &[], false, &[], "Tab"),
    c("RB", &[], false, &[], "Q, Mouse5"),
    c("LS", &[], false, &[], "Ctrl"),
    c("RS", &[], false, &[], "C, Mouse3"),
    c("Focus", &[], false, &[0x14], "CapsLock, Mouse4"),
    c("Menu", &[], false, &[], "Esc"),
    c("View", &[], false, &[], "V"),
    c("DpadUp", &[], false, &[], "Up"),
    c("DpadDown", &[], false, &[], "Down"),
    c("DpadLeft", &[], false, &[], "Left"),
    c("DpadRight", &[], false, &[], "E, Right"),
    c("Horn", &[], true, b"N", "N"),
    c("Handbrake", &[], true, &[0x20], "Space"),
    c("AircraftYawLeft", &["aircraft_yaw_left", "YawLeft"], true, b"Q", "Q"),
    c("AircraftYawRight", &["aircraft_yaw_right", "YawRight"], true, b"E", "E"),
    c("AircraftPitchForward", &[], false, &[], "Shift"),
    c("AircraftPitchBack", &[], false, &[], "Ctrl"),
    c("AircraftGear", &["aircraft_gear", "LandingGear"], true, b"G", "G"),
    c("Headlights", &[], true, b"H", "H"),
    c("QuickThrow", &["quick_throw"], true, b"G", "G"),
    c("SwitchShoulder", &["switch_shoulder"], true, b"X", "X"),
    c("Dive", &[], true, &[0x11], "Ctrl"),
    c("VehicleAim", &["vehicle_aim"], true, &[0x02], "Mouse2"),
    c("RightStickMouse", &["right_stick_mouse"], true, &[0x12], "Alt"),
    c("LookUp", &[], false, &[], "I"),
    c("LookDown", &[], false, &[], "K"),
    c("LookLeft", &[], false, &[], "J"),
    c("LookRight", &[], false, &[], "L"),
];

/// The two pitch directions: with neither in the file, the engine gives them Shift and Ctrl.
const PITCH: [(&str, u8); 2] = [("AircraftPitchForward", 0x10), ("AircraftPitchBack", 0x11)];

/// The file's lines that are settings, not controls, with the value the engine's own file gives each.
const SETTINGS: [(&str, &str); 13] = [
    ("Enabled", ""),
    ("Sensitivity", "0.135"),
    ("NativeAim", "1"),
    ("AimSensitivity", "0.0015"),
    ("InvertY", "0"),
    ("MenuMouse", "1"),
    ("Prompts", "auto"),
    ("AutoPadLayout", "1"),
    ("KeyboardDriving", "1"),
    ("VehicleAutoCenter", "auto"),
    ("NativeActions", "1"),
    ("WheelWeaponSwitch", "1"),
    ("SprintMode", "tap"),
];

/// Other spellings of the settings' names.
const SETTING_ALIASES: [&str; 6] = ["MouseSensitivity", "auto_pad_layout", "keyboard_driving", "vehicle_auto_center", "native_actions", "wheel_weapon_switch"];

fn setting(name: &str) -> bool {
    SETTINGS.iter().map(|s| s.0).chain(SETTING_ALIASES).any(|s| s.eq_ignore_ascii_case(name))
}

fn control(name: &str) -> Option<usize> {
    CONTROLS.iter().position(|c| c.key.eq_ignore_ascii_case(name) || c.aliases.iter().any(|a| a.eq_ignore_ascii_case(name)))
}

fn unbound(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "" | "none" | "unbound" | "off")
}

/// A key name as the engine reads it (`key`): its virtual key; the mouse's buttons are 1, 2, 4, 5
/// and 6, its wheel 0x0E and 0x0F. `None` for a name that makes the engine refuse the file.
fn vk(name: &str) -> Option<u8> {
    let s = name.trim().to_ascii_uppercase();
    if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(s.as_bytes()[0]);
    }
    if let Some(hex) = s.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 255);
    }
    Some(match s.as_str() {
        "MOUSE1" | "LMB" | "LEFTMOUSE" => 1,
        "MOUSE2" | "RMB" | "RIGHTMOUSE" => 2,
        "MOUSE3" | "MMB" => 4,
        "MOUSE4" | "XBUTTON1" => 5,
        "MOUSE5" | "XBUTTON2" => 6,
        "WHEELUP" => 0x0E,
        "WHEELDOWN" => 0x0F,
        "BACKSPACE" | "BACK" => 8,
        "TAB" => 9,
        "ENTER" | "RETURN" => 13,
        "SHIFT" => 16,
        "LSHIFT" | "LEFT_SHIFT" | "LEFTSHIFT" => 0xA0,
        "RSHIFT" | "RIGHT_SHIFT" | "RIGHTSHIFT" => 0xA1,
        "CTRL" | "CONTROL" => 17,
        "LCTRL" | "LCONTROL" | "LEFT_CTRL" | "LEFTCTRL" => 0xA2,
        "RCTRL" | "RCONTROL" | "RIGHT_CTRL" | "RIGHTCTRL" => 0xA3,
        "ALT" | "MENU" => 18,
        "LALT" | "LMENU" | "LEFT_ALT" | "LEFTALT" => 0xA4,
        "RALT" | "RMENU" | "RIGHT_ALT" | "RIGHTALT" => 0xA5,
        "CAPSLOCK" | "CAPS" => 0x14,
        "ESC" | "ESCAPE" => 27,
        "SPACE" | "SPACEBAR" => 32,
        "PAGEUP" | "PGUP" => 0x21,
        "PAGEDOWN" | "PGDN" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "LEFT" | "ARROW_LEFT" => 37,
        "UP" | "ARROW_UP" => 38,
        "RIGHT" | "ARROW_RIGHT" => 39,
        "DOWN" | "ARROW_DOWN" => 40,
        "INSERT" | "INS" => 0x2D,
        "DELETE" | "DEL" => 0x2E,
        "SEMICOLON" => 0xBA,
        "EQUALS" | "PLUS" => 0xBB,
        "COMMA" => 0xBC,
        "MINUS" => 0xBD,
        "PERIOD" | "DOT" => 0xBE,
        "SLASH" => 0xBF,
        "GRAVE" | "TILDE" => 0xC0,
        "LBRACKET" => 0xDB,
        "BACKSLASH" => 0xDC,
        "RBRACKET" => 0xDD,
        "QUOTE" | "APOSTROPHE" => 0xDE,
        f if f.starts_with('F') && f.len() <= 3 && f[1..].bytes().all(|b| b.is_ascii_digit()) && !f[1..].starts_with('0') => {
            return f[1..].parse::<u8>().ok().filter(|n| (1..=12).contains(n)).map(|n| 0x6F + n);
        }
        n if n.starts_with("NUM") => {
            let d = n.strip_prefix("NUMPAD").or_else(|| n.strip_prefix("NUM")).unwrap_or("");
            return (d.len() == 1).then(|| d.parse::<u8>().ok()).flatten().map(|d| 0x60 + d);
        }
        _ => return None,
    })
}

/// A virtual key as the engine's own menu writes it (`vk_name`).
fn name(vk: u8) -> String {
    let named = match vk {
        b'0'..=b'9' | b'A'..=b'Z' => return (vk as char).to_string(),
        0x60..=0x69 => return format!("Num{}", vk - 0x60),
        0x70..=0x7B => return format!("F{}", vk - 0x6F),
        1 => "Mouse1", 2 => "Mouse2", 4 => "Mouse3", 5 => "Mouse4", 6 => "Mouse5", 0x0E => "WheelUp", 0x0F => "WheelDown",
        8 => "Backspace", 9 => "Tab", 13 => "Enter", 16 => "Shift", 0xA0 => "LShift", 0xA1 => "RShift", 17 => "Ctrl", 0xA2 => "LCtrl",
        0xA3 => "RCtrl", 18 => "Alt", 0xA4 => "LAlt", 0xA5 => "RAlt", 0x14 => "CapsLock", 27 => "Esc", 32 => "Space", 0x21 => "PageUp",
        0x22 => "PageDown", 0x23 => "End", 0x24 => "Home", 37 => "Left", 38 => "Up", 39 => "Right", 40 => "Down", 0x2D => "Insert",
        0x2E => "Delete", 0xBA => "Semicolon", 0xBB => "Equals", 0xBC => "Comma", 0xBD => "Minus", 0xBE => "Period", 0xBF => "Slash",
        0xC0 => "Grave", 0xDB => "LBracket", 0xDC => "Backslash", 0xDD => "RBracket", 0xDE => "Quote",
        _ => return format!("0x{vk:02X}"),
    };
    named.to_string()
}

/// A virtual key in the page's spelling: a letter or digit, a few names, `0x` and the key.
fn page_name(vk: u8) -> String {
    let named = match vk {
        b'0'..=b'9' | b'A'..=b'Z' => return (vk as char).to_string(),
        1 => "Mouse1", 2 => "Mouse2", 4 => "Mouse3", 5 => "Mouse4", 6 => "Mouse5", 0x0E => "WheelUp", 0x0F => "WheelDown",
        8 => "Backspace", 9 => "Tab", 13 => "Enter", 16 => "Shift", 17 => "Ctrl", 18 => "Alt", 27 => "Esc", 32 => "Space",
        37 => "Left", 38 => "Up", 39 => "Right", 40 => "Down",
        _ => return format!("0x{vk:02X}"),
    };
    named.to_string()
}

/// Keys the engine keeps for itself during a game: F5 (on-foot keys at the wheel), F6 (the mouse let
/// go), F7 (first person), F8 (the vehicle camera), F9 (its performance panel), F10 (its menu) and the
/// virtual keys of `[` and `]` (the mouse's sensitivity); and the launcher's own over the game, F1 and F2.
fn reserved(vk: u8) -> bool {
    (0x74..=0x79).contains(&vk) || matches!(vk, 0xDB | 0xDD | 0x70 | 0x71)
}

/// A key the launcher gives a control: one the engine can read (a mouse button, its wheel, or a
/// keyboard key it polls), the Windows keys and its own apart.
fn key_ok(vk: u8) -> bool {
    matches!(vk, 1 | 2 | 4..=6 | 0x0E | 0x0F) || ((0x08..=0xFE).contains(&vk) && !matches!(vk, 0x5B | 0x5C) && !reserved(vk))
}

/// A line's code (before `#`), trimmed, and its comment from `#` on.
fn code_and_note(line: &str) -> (&str, &str) {
    line.find('#').map_or((line.trim(), ""), |i| (line[..i].trim(), &line[i..]))
}

/// What the engine makes of a file (`decode_bindings`, `parse_bindings`): every control's keys, the
/// first line it refuses (`number : line`), whether keyboard driving is on, and whether the file
/// binds any control (without one, the engine uses its own file's keys).
struct Read {
    keys: Vec<Vec<u8>>,
    problem: Option<String>,
    driving: bool,
    actions: bool,
}

fn read(text: &str) -> Read {
    let mut lines: Vec<Option<Vec<u8>>> = vec![None; CONTROLS.len()];
    let (mut problem, mut driving) = (None, true);
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let (code, _) = code_and_note(line);
        if code.is_empty() || (code.starts_with('[') && code.ends_with(']')) {
            continue;
        }
        let mut bad = || if problem.is_none() { problem = Some(format!("{} : {}", i + 1, code)) };
        let Some((out, input)) = code.split_once('=') else {
            bad();
            continue;
        };
        let out = out.trim();
        if setting(out) {
            if out.eq_ignore_ascii_case("KeyboardDriving") || out.eq_ignore_ascii_case("keyboard_driving") {
                match input.trim().to_ascii_lowercase().as_str() {
                    "1" | "on" | "true" | "yes" => driving = true,
                    "0" | "off" | "false" | "no" => driving = false,
                    _ => bad(),
                }
            }
            continue;
        }
        let Some(at) = control(out) else { continue };
        let keys: Option<Vec<u8>> = if unbound(input) { Some(Vec::new()) } else { input.split(',').map(vk).collect() };
        let Some(mut keys) = keys else {
            bad();
            continue;
        };
        if CONTROLS[at].single {
            // The first key only, and the last line of the control counts.
            keys.truncate(1);
            lines[at] = Some(keys);
        } else {
            lines[at].get_or_insert_with(Vec::new).extend(keys);
        }
    }
    let actions = lines.iter().any(Option::is_some);
    if !actions {
        let keys = CONTROLS.iter().map(|c| stock(c)).collect();
        return Read { keys, problem, driving, actions };
    }
    let pitch = PITCH.iter().all(|(k, _)| lines[control(k).unwrap_or(0)].is_none());
    let horn_said = lines[control("Horn").unwrap_or(0)].is_some();
    let mut keys: Vec<Vec<u8>> = CONTROLS
        .iter()
        .zip(lines)
        .map(|(c, l)| l.unwrap_or_else(|| PITCH.iter().find(|(k, _)| pitch && *k == c.key).map_or(c.absent.to_vec(), |(_, vk)| vec![*vk])))
        .collect();
    for k in &mut keys {
        let mut seen = Vec::new();
        k.retain(|vk| *vk != 0 && !seen.contains(vk) && { seen.push(*vk); true });
    }
    // A file from before the horn had a line: N stays another control's when it has it.
    if let Some(horn) = control("Horn").filter(|_| !horn_said) {
        if keys.iter().enumerate().any(|(i, k)| i != horn && k.contains(&b'N')) {
            keys[horn].clear();
        }
    }
    Read { keys, problem, driving, actions }
}

/// The keys of the file the engine makes, for one control.
fn stock(c: &Control) -> Vec<u8> {
    if unbound(c.stock) { Vec::new() } else { c.stock.split(',').filter_map(vk).collect() }
}

/// The file written when there is none: the settings and keys of the one the engine makes.
fn default_text() -> String {
    let mut t = String::from("# Mouse and keyboard keys for Vodka (vodka.exe). The game's menu (F10 -> Controls) and the launcher both write this file.\n");
    for (k, v) in SETTINGS.iter().filter(|s| !s.1.is_empty()) {
        t.push_str(&format!("{k} = {v}\n"));
    }
    for c in &CONTROLS {
        t.push_str(&format!("{} = {}\n", c.key, c.stock));
    }
    t
}

/// `text` with the line of `key` (or of one of its other names) saying `value`: its first line
/// rewritten in place, its comment kept, its other lines dropped, a line added at the end when it
/// has none (the engine's `upsert_ini_key`). Every other line is kept.
fn upsert(text: &str, key: &str, aliases: &[&str], value: &str) -> String {
    let (bom, text) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let is = |n: &str| n.trim().eq_ignore_ascii_case(key) || aliases.iter().any(|a| a.eq_ignore_ascii_case(n.trim()));
    let (mut out, mut done) = (String::from(bom), false);
    for line in text.lines() {
        let (code, note) = code_and_note(line);
        if code.split_once('=').is_some_and(|(n, _)| is(n)) {
            if !done {
                out.push_str(&format!("{key} = {value}{}{note}{nl}", if note.is_empty() { "" } else { " " }));
                done = true;
            }
            continue;
        }
        out.push_str(line);
        out.push_str(nl);
    }
    if !done {
        out.push_str(&format!("{key} = {value}{nl}"));
    }
    out
}

/// `text` with each control of `changes` bound to its keys (the page's names for them). A file that
/// binds nothing yet first gets the keys the engine uses for it, as the engine's own menu does; a
/// first pitch direction written brings the other one's key with it, which the engine would
/// otherwise drop. Only keys the engine reads and does not keep for itself are written.
fn rebind(text: &str, changes: &[(String, Vec<String>)]) -> Result<String, String> {
    let mut want: Vec<(usize, Vec<u8>)> = Vec::new();
    for (name, keys) in changes {
        let at = control(name.trim()).ok_or(format!("Commande inconnue : {name}"))?;
        let mut vks: Vec<u8> = Vec::new();
        for k in keys {
            let v = vk(k).filter(|v| *v != 0).ok_or(format!("Touche refusée par le moteur : {k}"))?;
            if reserved(v) {
                return Err(format!("Touche réservée par le moteur : {k}"));
            }
            if !key_ok(v) {
                return Err(format!("Touche refusée par le moteur : {k}"));
            }
            if !vks.contains(&v) {
                vks.push(v);
            }
        }
        if CONTROLS[at].single {
            vks.truncate(1);
        }
        want.push((at, vks));
    }
    let was = read(text);
    let mut t = text.to_string();
    if !was.actions {
        for c in &CONTROLS {
            t = upsert(&t, c.key, c.aliases, c.stock);
        }
    } else if want.iter().any(|(at, _)| PITCH.iter().any(|p| p.0 == CONTROLS[*at].key)) {
        // Both pitch lines, as the engine has them now, before one changes.
        for (k, _) in PITCH {
            let at = control(k).unwrap_or(0);
            t = upsert(&t, k, &[], &value(&was.keys[at]));
        }
    }
    for (at, vks) in want {
        t = upsert(&t, CONTROLS[at].key, CONTROLS[at].aliases, &value(&vks));
    }
    Ok(t)
}

/// A line's value for these keys, in the engine's spelling.
fn value(vks: &[u8]) -> String {
    if vks.is_empty() { "none".to_string() } else { vks.iter().map(|v| name(*v)).collect::<Vec<_>>().join(", ") }
}

/// Where the engine finds the file (`resolve_bindings_path`, with the folders the launcher starts it
/// in): beside its `bin` folder, in it, then in its data folder; the first that is there, else where
/// it would make it.
fn file(home: &Path) -> PathBuf {
    let places = [home.join("bindings.ini"), home.join("bin").join("bindings.ini"), home.join("data").join("larp").join("bindings.ini")];
    if let Some(p) = places.iter().find(|p| p.is_file()) {
        return p.clone();
    }
    let root = home.join("options.ini").is_file() || home.join("series-x.cmd").is_file();
    places[if root { 0 } else { 1 }].clone()
}

fn home(root: &Path) -> Result<PathBuf, String> {
    crate::vodka::dir(root).ok_or_else(|| "Moteur Vodka introuvable".to_string())
}

/// The file's text, or the default one when it is missing.
fn text_of(path: &Path) -> Result<(String, bool), String> {
    match fs::read(path) {
        Ok(b) => Ok((String::from_utf8_lossy(&b).into_owned(), true)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((default_text(), false)),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Writes the file in place, through a new one, as the engine does.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("ini.new");
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).map_err(|e| format!("{}: {e}", path.display()))
}

fn shown(text: &str, file: bool) -> LarpBindings {
    let r = read(text);
    let items = CONTROLS
        .iter()
        .zip(&r.keys)
        .map(|(c, k)| LarpBinding { control: c.key.to_string(), keys: k.iter().map(|v| page_name(*v)).collect(), note: String::new() })
        .collect();
    LarpBindings { items, file, problem: r.problem, model: Some("vodka"), profile: None, driving: Some(r.driving) }
}

/// Vodka's keys, as the engine takes its file; its own file's when there is none. Nothing without the engine.
pub fn bindings(root: &Path) -> LarpBindings {
    let Ok(home) = home(root) else {
        return LarpBindings { items: Vec::new(), file: false, problem: None, model: Some("vodka"), profile: None, driving: None };
    };
    let (text, there) = text_of(&file(&home)).unwrap_or_else(|_| (default_text(), false));
    shown(&text, there)
}

/// Binds controls to keys ([`rebind`]): one, or several at once when a key moves from one to others.
pub fn set(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let path = file(&home(root)?);
    write(&path, &rebind(&text_of(&path)?.0, changes)?)
}

/// Turns keyboard driving on or off; the rest of the file kept.
pub fn set_driving(root: &Path, on: bool) -> Result<(), String> {
    let path = file(&home(root)?);
    write(&path, &upsert(&text_of(&path)?.0, "KeyboardDriving", &["keyboard_driving"], if on { "1" } else { "0" }))
}

/// Puts back the keys of the file the engine makes, for every control; the file's settings stay, and
/// the file before is kept as `bindings.ini.bak`.
pub fn reset(root: &Path) -> Result<(), String> {
    let path = file(&home(root)?);
    let (mut text, there) = text_of(&path)?;
    if there {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("bindings.ini.bak: {e}"))?;
    }
    for c in &CONTROLS {
        text = upsert(&text, c.key, c.aliases, c.stock);
    }
    write(&path, &text)
}

// --- One list of keys for both engines ---
// The page shows LarpCity's actions (its `controls.ini`), whichever engine is there. Most of them are a pad
// button, which is a control of Vodka's file too; Vodka's controls with no such action are shown beside
// them under `vodka:` and their name.

/// LarpCity's actions and the control of Vodka's file each presses, the action that stands for the control first.
const SAME: [(&str, &str); 37] = [
    ("move_up", "MoveUp"), ("move_down", "MoveDown"), ("move_left", "MoveLeft"), ("move_right", "MoveRight"),
    ("sprint", "A"), ("confirm", "A"), ("reload", "B"), ("cancel", "B"), ("jump", "X"), ("melee", "X"),
    ("enter_vehicle", "Y"), ("weapon_wheel", "LB"), ("cover", "RB"), ("crouch", "LS"), ("look_behind", "RS"),
    ("focus", "Focus"), ("aim_key", "LT"), ("shoot_key", "RT"), ("menu", "Menu"), ("pause", "Menu"), ("map", "Menu"),
    ("view", "View"), ("dpad_up", "DpadUp"), ("dpad_down", "DpadDown"), ("dpad_left", "DpadLeft"), ("dpad_right", "DpadRight"),
    ("interact", "DpadRight"), ("handbrake", "Handbrake"), ("horn", "Horn"), ("headlights", "Headlights"),
    ("right_stick_mouse", "RightStickMouse"), ("flight_yaw_left", "AircraftYawLeft"), ("flight_yaw_right", "AircraftYawRight"),
    ("flight_pitch_down", "AircraftPitchForward"), ("flight_pitch_up", "AircraftPitchBack"), ("flight_gear", "AircraftGear"),
    ("radio_wheel", "DpadLeft"),
];

/// The page's name for a control of Vodka's that is no action of LarpCity's.
pub const OWN: &str = "vodka:";

fn own(c: &Control) -> bool {
    !SAME.iter().any(|(_, v)| *v == c.key)
}

/// Vodka's controls that are no action of LarpCity's, with their keys: shown beside Larp's actions.
pub fn extras(root: &Path) -> Vec<LarpBinding> {
    bindings(root).items.into_iter().filter(|b| control(&b.control).is_some_and(|i| own(&CONTROLS[i]))).map(|b| LarpBinding { control: format!("{OWN}{}", b.control), ..b }).collect()
}

/// Vodka's keys under LarpCity's actions, for an install with Vodka alone: each control under the action
/// that stands for it, then its own controls.
pub fn as_actions(root: &Path) -> LarpBindings {
    let b = bindings(root);
    let named = |b: &LarpBinding| SAME.iter().find(|(_, v)| *v == b.control).map(|(a, _)| a.to_string());
    let mut items: Vec<LarpBinding> = b.items.iter().filter_map(|i| Some(LarpBinding { control: named(i)?, ..i.clone() })).collect();
    items.extend(extras(root));
    LarpBindings { items, model: Some("city"), ..b }
}

/// The changes of the page for Vodka's file: an action as the control it presses, a control of its own as itself.
pub fn set_actions(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let named: Vec<(String, Vec<String>)> = changes
        .iter()
        .map(|(c, k)| {
            let to = c.strip_prefix(OWN).or_else(|| SAME.iter().find(|(a, v)| a == c && SAME.iter().find(|(_, w)| w == v).is_some_and(|f| f.0 == *a)).map(|(_, v)| *v));
            to.map(|t| (t.to_string(), k.clone())).ok_or(format!("Commande inconnue : {c}"))
        })
        .collect::<Result<_, _>>()?;
    set(root, &named)
}

/// What Vodka's file says for LarpCity's keys (`actions`, the page's names for keys): each control gets the
/// keys of its actions; the mouse's buttons do there what LarpCity makes them do unasked (the left and right
/// ones the triggers while Shoot and Aim have no mouse button, the others their pad button while they have
/// no action); keys Vodka keeps for itself are left out. The keys are written as pad buttons, so the file
/// says not to move them with the game's layout; keyboard driving follows too.
fn followed(text: &str, actions: &[LarpBinding], driving: Option<bool>) -> Result<String, String> {
    let keys_of = |a: &str| actions.iter().find(|b| b.control == a).map(|b| b.keys.iter().filter_map(|k| vk(k)).collect::<Vec<u8>>());
    let mouse = |v: &u8| matches!(v, 1 | 2 | 4..=6 | 0x0E | 0x0F);
    let used = |v: u8| actions.iter().any(|b| b.keys.iter().any(|k| vk(k) == Some(v)));
    let mut changes = Vec::new();
    for c in CONTROLS.iter().filter(|c| !own(c)) {
        let mut vks: Vec<u8> = Vec::new();
        let mut known = false;
        for (a, _) in SAME.iter().filter(|(_, v)| *v == c.key) {
            if let Some(k) = keys_of(a) {
                known = true;
                vks.extend(k);
            }
        }
        if !known {
            continue;
        }
        let unasked = match c.key {
            "RT" => Some(1).filter(|_| !vks.iter().any(mouse)),
            "LT" => Some(2).filter(|_| !vks.iter().any(mouse)),
            "RS" => Some(4).filter(|v| !used(*v)),
            "LB" => Some(5).filter(|v| !used(*v)),
            "RB" => Some(6).filter(|v| !used(*v)),
            _ => None,
        };
        vks.extend(unasked);
        vks.retain(|v| key_ok(*v));
        changes.push((c.key.to_string(), vks.iter().map(|v| page_name(*v)).collect()));
    }
    let mut t = upsert(&rebind(text, &changes)?, "AutoPadLayout", &["auto_pad_layout"], "0");
    if let Some(on) = driving {
        t = upsert(&t, "KeyboardDriving", &["keyboard_driving"], if on { "1" } else { "0" });
    }
    Ok(t)
}

/// Makes Vodka's file follow LarpCity's keys ([`followed`]), after a change of them; the file before the
/// first time is kept as `bindings.ini.bak`. Nothing without Vodka.
pub fn follow(root: &Path, actions: &LarpBindings) -> Result<(), String> {
    let Ok(home) = home(root) else { return Ok(()) };
    let path = file(&home);
    let (text, there) = text_of(&path)?;
    let new = followed(&text, &actions.items, actions.driving)?;
    let bak = path.with_extension("ini.bak");
    if there && new != text && !bak.exists() {
        fs::copy(&path, &bak).map_err(|e| format!("bindings.ini.bak: {e}"))?;
    }
    write(&path, &new)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The file the engine makes (v0.7.5), as found in a player's install.
    const ENGINE_FILE: &str = "# Save to reload bindings while playing, or use F10 -> Controls.\n# Restart to change Enabled, NativeAim, MenuMouse or prompt icons.\n# Live hotkeys: F5 = on-foot mode, F6 = cursor lock, F8 = auto-center, [/] = AimSensitivity\nSensitivity = 0.135\nNativeAim = 1\nAimSensitivity = 0.0015\nInvertY = 0\nMenuMouse = 1\nPrompts = auto\n# Set to 0 when your on-foot bindings already match the game controller layout.\nAutoPadLayout = 1\nKeyboardDriving = 1\nVehicleAutoCenter = auto\nNativeActions = 1\nWheelWeaponSwitch = 1\nHeadlights = H\nQuickThrow = G\nSwitchShoulder = X\nDive = Ctrl\nVehicleAim = Mouse2\nHorn = N\nHandbrake = Space\nAircraftYawLeft = Q\nAircraftYawRight = E\nAircraftPitchForward = Shift\nAircraftPitchBack = Ctrl\nAircraftGear = G\nFocus = CapsLock, Mouse4\nRightStickMouse = Alt\nMoveUp = W\nMoveDown = S\nMoveLeft = A\nMoveRight = D\nSprint = none\nSprintMode = tap\nRT = Mouse1\nLT = Mouse2\nA = Shift, Enter\nB = R, Backspace\nX = Space, X\nY = F\nLB = Tab\nRB = Q, Mouse5\nLS = Ctrl\nRS = C, Mouse3\nMenu = Esc\nView = V\nDpadUp = Up\nDpadDown = Down\nDpadLeft = Left\nDpadRight = E, Right\nLookUp = I\nLookDown = K\nLookLeft = J\nLookRight = L\n";

    fn keys(text: &str, control: &str) -> Vec<String> {
        shown(text, true).items.into_iter().find(|b| b.control == control).map(|b| b.keys).unwrap_or_default()
    }

    #[test]
    fn the_engines_own_file_is_read_as_it_reads_it() {
        let b = shown(ENGINE_FILE, true);
        assert_eq!((b.items.len(), b.problem.clone(), b.driving, b.model), (39, None, Some(true), Some("vodka")));
        assert_eq!(keys(ENGINE_FILE, "A"), ["Shift", "Enter"]);
        assert_eq!(keys(ENGINE_FILE, "Focus"), ["0x14", "Mouse4"]);
        assert_eq!(keys(ENGINE_FILE, "Sprint"), [] as [&str; 0]);
        assert_eq!(keys(ENGINE_FILE, "VehicleAim"), ["Mouse2"]);
        // Our default file and a file with no control at all give the same keys as the engine's.
        for other in [default_text(), "Sensitivity = 0.2\n".to_string()] {
            assert_eq!(read(&other).keys, read(ENGINE_FILE).keys);
        }
        // Every key name written is one the engine reads back as the same key.
        for v in 1..=254u8 {
            assert_eq!(vk(&name(v)), Some(v), "{v}");
            assert_eq!(vk(&page_name(v)), Some(v), "{v}");
        }
        assert_eq!((vk("F13"), vk("Num10"), vk("NumAdd"), vk("Pause"), vk("f9"), vk("numpad3")), (None, None, None, None, Some(0x78), Some(0x63)));
    }

    #[test]
    fn a_file_is_read_with_the_engines_rules() {
        // Lines of a control add up, one-key controls take the first key of their last line, other names count.
        let t = "A = Shift\nA = Enter, Shift\nHorn = N, H\nHorn = J, K\nLandingGear = P\nkeyboard_driving = off\nOther = 5\n[keys]\n";
        let b = shown(t, true);
        assert_eq!((keys(t, "A"), keys(t, "Horn"), keys(t, "AircraftGear"), b.driving, b.problem), (vec!["Shift".to_string(), "Enter".into()], vec!["J".to_string()], vec!["P".to_string()], Some(false), None));
        // Controls without a line: none for most, the engine's own for the one-key ones and Focus, both pitch keys.
        assert_eq!((keys(t, "B"), keys(t, "Handbrake"), keys(t, "Focus"), keys(t, "AircraftPitchBack")), (vec![], vec!["Space".to_string()], vec!["0x14".to_string()], vec!["Ctrl".to_string()]));
        // One pitch line: the other direction has no key. N on another control: the horn without a line loses it.
        let t = "AircraftPitchForward = Num8\nY = N\n";
        assert_eq!((keys(t, "AircraftPitchForward"), keys(t, "AircraftPitchBack"), keys(t, "Horn")), (vec!["0x68".to_string()], vec![], vec![]));
        // A key the engine does not know, or a line without `=`: the file is refused, and the line said.
        assert_eq!(shown("A = Shift\nB = Pause # mine\n", true).problem.as_deref(), Some("2 : B = Pause"));
        assert_eq!(shown("A = Shift\n\nwhat\n", true).problem.as_deref(), Some("3 : what"));
    }

    #[test]
    fn a_change_rewrites_only_its_lines() {
        let ch = |c: &str, k: &[&str]| (c.to_string(), k.iter().map(|k| k.to_string()).collect::<Vec<_>>());
        let t = rebind(ENGINE_FILE, &[ch("Y", &["0x2D", "Mouse4"]), ch("Focus", &["0x14"]), ch("Horn", &[]), ch("Handbrake", &["B", "C"])]).unwrap();
        assert_eq!((keys(&t, "Y"), keys(&t, "Focus"), keys(&t, "Horn"), keys(&t, "Handbrake")), (vec!["0x2D".to_string(), "Mouse4".into()], vec!["0x14".to_string()], vec![], vec!["B".to_string()]));
        assert!(t.contains("\nY = Insert, Mouse4\n") && t.contains("\nFocus = CapsLock\n") && t.contains("\nHorn = none\n") && t.contains("\nHandbrake = B\n"));
        // Every other line is as it was.
        let same = |a: &str| a.lines().filter(|l| !["Y =", "Focus =", "Horn =", "Handbrake ="].iter().any(|p| l.starts_with(p))).map(str::to_string).collect::<Vec<_>>();
        assert_eq!(same(&t), same(ENGINE_FILE));
        // A line's comment, other names and line ends are kept; a second line of the control goes.
        let t = rebind("\u{feff}LandingGear = P # gear\r\nA = Shift\r\nA = Enter\r\n", &[ch("AircraftGear", &["G"]), ch("a", &["Space"])]).unwrap();
        assert_eq!(t, "\u{feff}AircraftGear = G # gear\r\nA = Space\r\n");
        // A file that binds nothing gets the engine's keys first; a first pitch line brings the other with it.
        let t = rebind("Sensitivity = 0.2\n", &[ch("Y", &["G"])]).unwrap();
        assert!(t.starts_with("Sensitivity = 0.2\nMoveUp = W\n") && keys(&t, "Y") == ["G"] && keys(&t, "B") == ["R", "Backspace"]);
        let t = rebind("A = Shift\n", &[ch("AircraftPitchForward", &["0x68"])]).unwrap();
        assert_eq!((keys(&t, "AircraftPitchForward"), keys(&t, "AircraftPitchBack")), (vec!["0x68".to_string()], vec!["Ctrl".to_string()]));
        // The engine's own keys, the launcher's, the Windows keys and unknown names are refused; so is an unknown control.
        for k in ["0x78", "0x70", "0xDB", "0x5B", "Pause", "0x00"] {
            assert!(rebind(ENGINE_FILE, &[ch("Y", &[k])]).is_err(), "{k}");
        }
        assert!(rebind(ENGINE_FILE, &[ch("Jump", &["G"])]).is_err());
    }

    #[test]
    fn vodkas_file_follows_larps_keys() {
        let act = |c: &str, k: &[&str]| LarpBinding { control: c.to_string(), keys: k.iter().map(|k| k.to_string()).collect(), note: String::new() };
        // Larp's Classic keys for some actions: the pad buttons get them, the mouse its unasked roles.
        let larp = [act("sprint", &["Space"]), act("confirm", &["Enter"]), act("jump", &["B"]), act("melee", &[]), act("crouch", &["Shift"]), act("shoot_key", &["X"]),
            act("aim_key", &["Mouse4"]), act("cover", &["Q", "Mouse3"]), act("look_behind", &["C"]), act("weapon_wheel", &["Tab"]), act("horn", &["G", "H"]), act("dpad_up", &["Up", "1", "0x78"]),
            act("walk", &["G"])];
        let t = followed(ENGINE_FILE, &larp, Some(false)).unwrap();
        let k = |c: &str| keys(&t, c).join(" ");
        assert_eq!((k("A"), k("X"), k("LS"), k("RT"), k("LT")), ("Space Enter".into(), "B".into(), "Shift".into(), "X Mouse1".into(), "Mouse4".into()));
        // Mouse3 has an action (cover) and Mouse4 one (aim): look behind and the weapon wheel do not get them; Mouse5 has none.
        assert_eq!((k("RB"), k("RS"), k("LB"), k("Horn"), k("DpadUp")), ("Q Mouse3 Mouse5".into(), "C".into(), "Tab".into(), "G".into(), "Up 1".into()));
        // Actions Larp did not give stay as they were, and so do Vodka's own controls; the layout is said fixed, driving follows.
        assert_eq!((k("Y"), k("Dive"), k("LookUp")), ("F".into(), "Ctrl".into(), "I".into()));
        assert!(t.contains("\nAutoPadLayout = 0\n") && t.contains("\nKeyboardDriving = 0\n") && t.contains("\nSensitivity = 0.135\n"));
        assert_eq!(read(&t).problem, None);
    }

    #[test]
    fn vodka_alone_is_shown_under_larps_actions() {
        let root = std::env::temp_dir().join(format!("cta-vodka-actions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("vodka").join("bin")).unwrap();
        fs::write(root.join("vodka").join("bin").join("vodka.exe"), b"").unwrap();
        let b = as_actions(&root);
        let k = |b: &LarpBindings, c: &str| b.items.iter().find(|i| i.control == c).map(|i| i.keys.join(" "));
        assert_eq!((b.model, b.items.len(), b.profile), (Some("city"), 39, None));
        assert_eq!((k(&b, "sprint"), k(&b, "confirm"), k(&b, "vodka:Dive"), k(&b, "shoot_key")), (Some("Shift Enter".into()), None, Some("Ctrl".into()), Some("Mouse1".into())));
        assert_eq!(extras(&root).iter().map(|e| e.control.as_str()).collect::<Vec<_>>(), ["vodka:Sprint", "vodka:QuickThrow", "vodka:SwitchShoulder", "vodka:Dive", "vodka:VehicleAim", "vodka:LookUp", "vodka:LookDown", "vodka:LookLeft", "vodka:LookRight"]);
        set_actions(&root, &[("sprint".to_string(), vec!["Space".to_string()]), ("vodka:Dive".to_string(), vec!["C".to_string()])]).unwrap();
        let b = as_actions(&root);
        assert_eq!((k(&b, "sprint"), k(&b, "vodka:Dive")), (Some("Space".into()), Some("C".into())));
        // An action that only adds keys to another's button, or one Vodka has not, is not written.
        assert!(set_actions(&root, &[("confirm".to_string(), vec![])]).is_err() && set_actions(&root, &[("walk".to_string(), vec![])]).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_file_is_found_where_the_engine_looks() {
        let root = std::env::temp_dir().join(format!("cta-vodka-keys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let home = root.join("vodka");
        fs::create_dir_all(home.join("bin")).unwrap();
        assert!(bindings(&root).items.is_empty() && set(&root, &[]).is_err());
        fs::write(home.join("bin").join("vodka.exe"), b"").unwrap();
        // No file: the engine's keys are shown, and it would make the file beside its exe.
        assert_eq!(file(&home), home.join("bin").join("bindings.ini"));
        let b = bindings(&root);
        assert_eq!((b.items.len(), b.file), (39, false));
        // A change makes the file there, whole; turning driving off and putting the keys back keep the rest.
        set(&root, &[("Y".to_string(), vec!["G".to_string()])]).unwrap();
        set_driving(&root, false).unwrap();
        let path = home.join("bin").join("bindings.ini");
        let t = fs::read_to_string(&path).unwrap();
        assert!(t.contains("\nY = G\n") && t.contains("\nKeyboardDriving = 0\n") && t.contains("\nSensitivity = 0.135\n") && t.contains("\nA = Shift, Enter\n"));
        reset(&root).unwrap();
        let after = fs::read_to_string(&path).unwrap();
        assert!(after.contains("\nY = F\n") && after.contains("\nKeyboardDriving = 0\n"));
        assert_eq!(fs::read_to_string(path.with_extension("ini.bak")).unwrap(), t);
        assert_eq!((bindings(&root).file, bindings(&root).driving), (true, Some(false)));
        // A file beside the `bin` folder is the one the engine reads first.
        fs::write(home.join("bindings.ini"), "Y = H\n").unwrap();
        assert_eq!(bindings(&root).items.iter().find(|b| b.control == "Y").unwrap().keys, ["H"]);
        let _ = fs::remove_dir_all(&root);
    }
}
