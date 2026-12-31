//! EngineHook's mouse and keyboard keys (`data\enginehook-keys.ini`), shown and changed in the same
//! page as the other engines'. The file is the kind larp-amd's `bindings.ini` was (`Name = key, key`),
//! with more actions, each acting in one place (always, on foot, in a vehicle, flying...), and `none`
//! for an action without a key: a line left out means the action's default. Names, defaults, key words
//! and rules are those of its `crates/enginehook-keys` at tag 3.3 (GPL-3.0-or-later, like this launcher).
//! The program reads the file again when it is saved, also while the game runs.

use crate::backend::{LarpBinding, LarpBindings};
use std::fs;
use std::path::{Path, PathBuf};

/// The actions in the file's order: name, where it acts, default keys.
pub const CONTROLS: [(&str, &str, &str); 68] = [
    ("MoveUp", "all", "W"), ("MoveDown", "all", "S"), ("MoveLeft", "all", "A"), ("MoveRight", "all", "D"), ("RT", "all", "Mouse1"), ("LT", "all", "Mouse2"),
    ("Sprint", "all", "Shift"), ("Jump", "all", "Space"), ("Reload", "all", "R"), ("Crouch", "all", "Ctrl"), ("RB", "all", "Q, Mouse5"), ("Interact", "all", "E"),
    ("Y", "all", "F"), ("LB", "all", "Tab"), ("NextWeapon", "all", "WheelDown"), ("PreviousWeapon", "all", "WheelUp"), ("Throw", "all", "G"), ("LookBehind", "all", "C"),
    ("Focus", "all", "CapsLock, Mouse4"), ("Camera", "all", "V"), ("FirstPerson", "all", "B"), ("View", "all", "M"), ("Radar", "all", "Z"), ("SwitchCharacter", "all", "Alt"),
    ("Waink", "all", "T"), ("DpadUp", "all", "Up"), ("DpadDown", "all", "Down"), ("DpadLeft", "all", "Left"), ("DpadRight", "all", "Right"), ("Menu", "all", "Esc, P"),
    ("A", "all", "Enter"), ("B", "all", "Backspace"), ("X", "all", "none"), ("LS", "all", "none"), ("RS", "all", "Mouse3"), ("RightStickMouse", "all", "N"),
    ("LookUp", "all", "I"), ("LookDown", "all", "K"), ("LookLeft", "all", "J"), ("LookRight", "all", "L"), ("Headlights", "all", "H"),
    ("Shoulder", "foot", "X"),
    ("Radio", "ride", "Q"), ("RadioNext", "ride", "Period"), ("RadioPrevious", "ride", "Comma"), ("Duck", "ride", "X"),
    ("Handbrake", "drive", "Space"), ("Horn", "drive", "E"), ("LeanForward", "drive", "Shift"), ("LeanBack", "drive", "Ctrl"),
    ("AircraftPitchForward", "fly", "Num8, Shift"), ("AircraftPitchBack", "fly", "Num5, Ctrl"), ("AircraftRollLeft", "fly", "Num4, Q"), ("AircraftRollRight", "fly", "Num6, E"),
    ("AircraftYawLeft", "fly", "A"), ("AircraftYawRight", "fly", "D"), ("AircraftFire", "fly", "Space"), ("AircraftGear", "fly", "G"),
    ("MenuBack", "menu", "Esc"),
    ("Reel", "fish", "Space"), ("ReelOut", "fish", "Shift"),
    ("SwitchToJason", "choose", "Q, Mouse4"), ("SwitchToLucia", "choose", "E, Mouse5"), ("SwitchToPartnerInDanger", "choose", "X"), ("MeetPartner", "choose", "F"),
    ("HandOverBag", "choose", "G"), ("AskPartner", "choose", "T"), ("TakeWeapon", "choose", "C"),
];

/// The key words of the file with their virtual keys (letters and digits are themselves).
const WORDS: [(&str, u8); 60] = [
    ("Mouse1", 0x01), ("Mouse2", 0x02), ("Mouse3", 0x04), ("Mouse4", 0x05), ("Mouse5", 0x06), ("WheelUp", 0x0E), ("WheelDown", 0x0F),
    ("Backspace", 0x08), ("Tab", 0x09), ("Enter", 0x0D), ("Shift", 0x10), ("Ctrl", 0x11), ("Alt", 0x12), ("CapsLock", 0x14), ("Esc", 0x1B), ("Space", 0x20),
    ("PageUp", 0x21), ("PageDown", 0x22), ("End", 0x23), ("Home", 0x24), ("Left", 0x25), ("Up", 0x26), ("Right", 0x27), ("Down", 0x28), ("Insert", 0x2D), ("Delete", 0x2E),
    ("Num0", 0x60), ("Num1", 0x61), ("Num2", 0x62), ("Num3", 0x63), ("Num4", 0x64), ("Num5", 0x65), ("Num6", 0x66), ("Num7", 0x67), ("Num8", 0x68), ("Num9", 0x69),
    ("NumMultiply", 0x6A), ("NumAdd", 0x6B), ("NumSubtract", 0x6D), ("NumDecimal", 0x6E), ("NumDivide", 0x6F),
    ("F1", 0x70), ("F2", 0x71), ("F3", 0x72), ("F4", 0x73), ("F5", 0x74), ("F12", 0x7B),
    ("LeftShift", 0xA0), ("RightShift", 0xA1), ("LeftCtrl", 0xA2), ("RightCtrl", 0xA3), ("LeftAlt", 0xA4), ("RightAlt", 0xA5),
    ("Semicolon", 0xBA), ("Equals", 0xBB), ("Comma", 0xBC), ("Minus", 0xBD), ("Period", 0xBE), ("Slash", 0xBF), ("Backquote", 0xC0),
];
const MORE_WORDS: [(&str, u8); 2] = [("Backslash", 0xDC), ("Quote", 0xDE)];

/// The names the page has for a key (the others go as `0x` and the virtual key).
const PAGE_NAMES: [&str; 19] = ["Mouse1", "Mouse2", "Mouse3", "Mouse4", "Mouse5", "WheelUp", "WheelDown", "Backspace", "Tab", "Enter", "Shift", "Ctrl", "Alt", "Esc", "Space", "Left", "Up", "Right", "Down"];

/// The most keys the program takes for one action.
const MOST_KEYS: usize = 4;

fn words() -> impl Iterator<Item = (&'static str, u8)> {
    WORDS.into_iter().chain(MORE_WORDS)
}

/// A key word of the file, or a key's name from the page, as its virtual key.
fn code(word: &str) -> Option<u8> {
    let w = word.trim();
    if w.len() == 1 && w.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(w.as_bytes()[0].to_ascii_uppercase());
    }
    if let Some(hex) = w.strip_prefix("0x").or_else(|| w.strip_prefix("0X")) {
        return u8::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 255);
    }
    words().find(|(n, _)| n.eq_ignore_ascii_case(w)).map(|(_, v)| v)
}

fn letter(vk: u8) -> bool {
    vk.is_ascii_uppercase() || vk.is_ascii_digit()
}

/// A virtual key as the file writes it.
fn word(vk: u8) -> String {
    if letter(vk) {
        return (vk as char).to_string();
    }
    words().find(|(_, v)| *v == vk).map_or_else(|| format!("0x{vk:02X}"), |(n, _)| n.to_string())
}

/// A virtual key as the page names it.
fn page_name(vk: u8) -> String {
    let w = word(vk);
    if letter(vk) || PAGE_NAMES.contains(&w.as_str()) { w } else { format!("0x{vk:02X}") }
}

/// The program's own keys (F6 to F11, `[` and `]`), and the launcher's over the game (F1, F2).
fn reserved(vk: u8) -> bool {
    (0x75..=0x7A).contains(&vk) || matches!(vk, 0xDB | 0xDD | 0x70 | 0x71)
}

fn control(name: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    CONTROLS.iter().find(|c| c.0.eq_ignore_ascii_case(name.trim()))
}

/// A value's keys: none for `none` or nothing; the word it cannot read otherwise.
fn keys_of(value: &str) -> Result<Vec<u8>, String> {
    let v = value.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for w in v.split(',') {
        let vk = code(w).ok_or_else(|| w.trim().to_string())?;
        if !out.contains(&vk) {
            out.push(vk);
        }
    }
    Ok(out)
}

fn line_of(line: &str) -> Option<(&str, &str)> {
    let code = line.split('#').next().unwrap_or("");
    code.split_once('=').map(|(k, v)| (k.trim(), v.trim()))
}

/// The keys the program will use, as it reads the file: a missing or refused line leaves the
/// action's default, a later line of an action replaces an earlier one. With the first line it refuses.
fn parse(text: &str) -> (Vec<LarpBinding>, Option<String>) {
    let mut held: Vec<Vec<u8>> = CONTROLS.iter().map(|c| keys_of(c.2).unwrap_or_default()).collect();
    let mut problem = None;
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        if line.split('#').next().unwrap_or("").trim().is_empty() {
            continue;
        }
        let mut bad = || if problem.is_none() { problem = Some(format!("{} : {}", i + 1, line.trim())) };
        let Some((name, value)) = line_of(line) else {
            bad();
            continue;
        };
        if name.eq_ignore_ascii_case("Format") {
            continue;
        }
        let Some(at) = CONTROLS.iter().position(|c| c.0.eq_ignore_ascii_case(name)) else {
            bad();
            continue;
        };
        match keys_of(value) {
            Ok(k) if k.len() <= MOST_KEYS && !k.iter().any(|v| (0x75..=0x7A).contains(v) || matches!(v, 0xDB | 0xDD)) => held[at] = k,
            _ => bad(),
        }
    }
    let items = CONTROLS.iter().zip(held).map(|(c, k)| LarpBinding { control: c.0.to_string(), keys: k.into_iter().map(page_name).collect(), note: c.1.to_string() }).collect();
    (items, problem)
}

/// The file's text when there is none: the program's defaults.
fn default_text() -> String {
    let mut t = String::from("# The keyboard and mouse of EngineHook.\n#\n# Name = key, key        none: no key\n\n# Which default keys this file knows. Leave it.\nFormat = 4\n\n");
    for (name, _, keys) in CONTROLS {
        t.push_str(&format!("{name} = {keys}\n"));
    }
    t
}

/// `text` with each action of `changes` at its keys (the page's names; none writes `none`, since a
/// line left out would mean the default): its last line rewritten in place with its comment, its
/// earlier lines dropped, a line added at the end for an action the file lacks.
fn rebind(text: &str, changes: &[(String, Vec<String>)]) -> Result<String, String> {
    let mut want: Vec<(&str, String)> = Vec::new();
    for (name, keys) in changes {
        let c = control(name).ok_or(format!("Commande inconnue : {name}"))?;
        let mut vks: Vec<u8> = Vec::new();
        for k in keys {
            let vk = code(k).ok_or(format!("Touche refusée par le moteur : {k}"))?;
            if reserved(vk) {
                return Err(format!("Touche réservée par le moteur : {k}"));
            }
            if !vks.contains(&vk) {
                vks.push(vk);
            }
        }
        if vks.len() > MOST_KEYS {
            return Err(format!("Quatre touches au plus pour {}", c.0));
        }
        let value = if vks.is_empty() { "none".to_string() } else { vks.into_iter().map(word).collect::<Vec<_>>().join(", ") };
        want.retain(|w| w.0 != c.0);
        want.push((c.0, value));
    }
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let nl = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<Option<String>> = body.lines().map(|l| Some(l.to_string())).collect();
    for (name, value) in want {
        let at: Vec<usize> = lines.iter().enumerate().filter(|(_, l)| l.as_deref().and_then(line_of).is_some_and(|(k, _)| k.eq_ignore_ascii_case(name))).map(|(i, _)| i).collect();
        let code = format!("{name} = {value}");
        match at.split_last() {
            Some((last, earlier)) => {
                let old = lines[*last].clone().unwrap_or_default();
                let note = old.find('#').map(|i| old[i..].trim_end().to_string());
                lines[*last] = Some(note.map_or(code.clone(), |n| format!("{code:<32} {n}")));
                earlier.iter().for_each(|i| lines[*i] = None);
            }
            None => lines.push(Some(code)),
        }
    }
    Ok(format!("{bom}{}{nl}", lines.into_iter().flatten().collect::<Vec<_>>().join(nl)))
}

fn file(root: &Path) -> Result<PathBuf, String> {
    crate::enginehook::dir(root).map(|h| h.join("data").join(crate::enginehook::KEYS)).ok_or_else(|| "Moteur EngineHook introuvable (enginehook\\bin\\enginehook.exe)".to_string())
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
    let new = path.with_extension("ini.cta");
    fs::write(&new, text).map_err(|e| format!("{}: {e}", new.display()))?;
    fs::rename(&new, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// EngineHook's keys as the page shows them (model `hook`): each action with where it acts as its note.
pub fn bindings(root: &Path) -> LarpBindings {
    let Ok(path) = file(root) else {
        return LarpBindings { items: Vec::new(), file: false, problem: None, model: None, profile: None, driving: None };
    };
    let (t, here) = text(&path).unwrap_or_else(|_| (default_text(), false));
    let (items, problem) = parse(&t);
    LarpBindings { items, file: here, problem, model: Some("hook"), profile: None, driving: None }
}

/// Binds each action of `changes` to its keys in its file.
pub fn set(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let path = file(root)?;
    let (t, _) = text(&path)?;
    write(&path, &rebind(&t, changes)?)
}

/// Puts every action back at the program's default keys, the file before kept as `enginehook-keys.ini.bak`.
pub fn reset(root: &Path) -> Result<(), String> {
    let path = file(root)?;
    let (t, here) = text(&path)?;
    if here {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("enginehook-keys.ini.bak: {e}"))?;
    }
    let all: Vec<(String, Vec<String>)> = CONTROLS.iter().map(|c| (c.0.to_string(), keys_of(c.2).unwrap_or_default().into_iter().map(page_name).collect())).collect();
    write(&path, &rebind(&t, &all)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: &str = "# The keyboard and mouse of EngineHook.\r\n\r\n# Which default keys this file knows. Leave it.\r\nFormat = 4\r\n\r\nMoveUp = W                       # Forward, accelerate\r\nRB = Q, Mouse5                   # Cover\r\nX = none                         # X button\r\nRadioNext = Period               # Next station\r\nAircraftPitchForward = Num8, Shift # Nose down\r\nJump = F7\r\nJump = Space\r\nCrouch = Nothing\r\nWhat = Q\r\n";

    #[test]
    fn its_keys_are_read_as_the_program_reads_them() {
        let (items, problem) = parse(HELD);
        let of = |n: &str| items.iter().find(|b| b.control == n).unwrap().keys.join(",");
        assert_eq!(items.len(), 68);
        assert_eq!((of("MoveUp"), of("RB"), of("X"), of("RadioNext"), of("AircraftPitchForward")), ("W".into(), "Q,Mouse5".into(), String::new(), "0xBE".into(), "0x68,Shift".into()));
        assert_eq!((of("Jump"), of("Crouch"), of("Menu"), of("Focus")), ("Space".into(), "Ctrl".into(), "Esc,P".into(), "0x14,Mouse4".into()), "the last line of an action, the default for a refused or missing one");
        assert_eq!(problem.as_deref(), Some("11 : Jump = F7"), "the first line the program refuses");
        assert_eq!(items.iter().find(|b| b.control == "Handbrake").unwrap().note, "drive");
        // Every default is a value the program reads, within its limit, and no reserved key.
        for (name, _, keys) in CONTROLS {
            let k = keys_of(keys).unwrap_or_else(|w| panic!("{name}: {w}"));
            assert!(k.len() <= MOST_KEYS && !k.iter().any(|v| reserved(*v)), "{name}");
            assert_eq!(k.iter().map(|v| code(&page_name(*v))).collect::<Vec<_>>(), k.iter().map(|v| Some(*v)).collect::<Vec<_>>(), "{name}: the page's names come back as the same keys");
        }
        assert!(parse(&default_text()).1.is_none());
    }

    #[test]
    fn a_change_rewrites_the_action_s_line_and_nothing_else() {
        let ch = |c: &str, k: &[&str]| (c.to_string(), k.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let new = rebind(HELD, &[ch("rb", &["0xBE", "Mouse5"]), ch("X", &["0x68"]), ch("MoveUp", &[]), ch("Jump", &["J"]), ch("Horn", &["0xA0"])]).unwrap();
        assert_eq!(new, HELD.replace("RB = Q, Mouse5                   # Cover", "RB = Period, Mouse5              # Cover").replace("X = none                         # X button", "X = Num8                         # X button")
            .replace("MoveUp = W                       # Forward, accelerate", "MoveUp = none                    # Forward, accelerate").replace("Jump = F7\r\nJump = Space", "Jump = J") + "Horn = LeftShift\r\n");
        for (c, k) in [("Nothing", vec!["Q"]), ("Jump", vec!["F6"]), ("Jump", vec!["0x7A"]), ("Jump", vec!["0xDB"]), ("Jump", vec!["F1"]), ("Jump", vec!["Windows"]), ("Jump", vec!["A", "B", "C", "D", "E"])] {
            assert!(rebind(HELD, &[ch(c, &k)]).is_err(), "{c} = {k:?} refused");
        }

        let root = std::env::temp_dir().join(format!("cta_ehkeys_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert!(bindings(&root).items.is_empty() && set(&root, &[ch("Jump", &["J"])]).is_err(), "nothing without the engine");
        let bin = root.join("enginehook").join("bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("enginehook.exe"), b"x").unwrap();
        let b = bindings(&root);
        assert_eq!((b.items.len(), b.file, b.model), (68, false, Some("hook")), "the defaults before the program wrote its file");
        let path = root.join("enginehook").join("data").join(crate::enginehook::KEYS);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, HELD).unwrap();
        set(&root, &[ch("Jump", &["J"])]).unwrap();
        assert_eq!(bindings(&root).items.iter().find(|b| b.control == "Jump").unwrap().keys, ["J"]);
        reset(&root).unwrap();
        assert_eq!(fs::read_to_string(path.with_extension("ini.bak")).unwrap(), HELD.replace("Jump = F7\r\nJump = Space", "Jump = J"));
        let now = fs::read_to_string(&path).unwrap();
        assert!(now.contains("Jump = Space\r\n") && now.contains("Format = 4\r\n") && now.contains("RB = Q, Mouse5                   # Cover\r\n") && now.contains("SwitchToPartnerInDanger = X\r\n") && !now.contains("Nothing"), "{now}");
        let (items, _) = parse(&now);
        let (defaults, _) = parse(&default_text());
        assert!(items.iter().zip(&defaults).all(|(a, b)| a.keys == b.keys));
        let _ = fs::remove_dir_all(&root);
    }
}
