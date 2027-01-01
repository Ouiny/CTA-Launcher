//! `cta-trainer.ini`, and the places kept in `cta-trainer-positions.txt`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub on: bool,
    /// The key that opens and closes the menu.
    pub open: u16,
    /// The arrows, Enter and Backspace move in the menu too.
    pub arrows: bool,
    /// The line of numbers is shown from the start.
    pub line: bool,
    /// The game's controls are held off while the menu is open.
    pub block: bool,
}

impl Default for Config {
    fn default() -> Config {
        Config { on: true, open: 0x7B, arrows: true, line: false, block: true }
    }
}

pub const DEFAULT: &str = "\
; Menu de test de Claude Theft Auto Launcher. Lu au lancement du jeu.\r\n\
; actif=non : le menu ne fait rien du tout.\r\n\
actif=oui\r\n\
; Touche du menu : F1 à F12, Inser, Suppr, Debut, Fin, PageHaut, PageBas.\r\n\
touche=F12\r\n\
; Les flèches, Entrée et Retour marchent aussi dans le menu (le jeu les reçoit quand même).\r\n\
fleches=oui\r\n\
; La ligne de chiffres (position, heure, météo) affichée dès le départ.\r\n\
chiffres=non\r\n\
; Les commandes du jeu (clavier et manette) coupées pendant que le menu est ouvert.\r\n\
bloquer=oui\r\n";

const KEYS: [(&str, u16); 6] = [("inser", 0x2D), ("suppr", 0x2E), ("debut", 0x24), ("fin", 0x23), ("pagehaut", 0x21), ("pagebas", 0x22)];

pub fn key(name: &str) -> Option<u16> {
    let name = name.trim().to_lowercase().replace('é', "e");
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=12).contains(&n).then(|| 0x6F + n);
    }
    KEYS.iter().find(|(k, _)| *k == name).map(|(_, vk)| *vk)
}

pub fn key_name(vk: u16) -> String {
    match vk {
        0x70..=0x7B => format!("F{}", vk - 0x6F),
        _ => KEYS.iter().find(|(_, k)| *k == vk).map_or_else(|| "?".into(), |(n, _)| (*n).into()),
    }
}

/// The settings of the text, and what in it is not understood (its default is kept).
pub fn parse(text: &str) -> (Config, Vec<String>) {
    let (mut c, mut bad) = (Config::default(), Vec::new());
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with([';', '#', '['])) {
        let (name, value) = line.split_once('=').map_or((line, ""), |(a, b)| (a.trim(), b.trim()));
        let yes = match value.to_lowercase().as_str() {
            "oui" | "1" => Some(true),
            "non" | "0" => Some(false),
            _ => None,
        };
        let taken = match name.to_lowercase().as_str() {
            "actif" => yes.map(|y| c.on = y),
            "touche" => key(value).map(|k| c.open = k),
            "fleches" | "flèches" => yes.map(|y| c.arrows = y),
            "chiffres" => yes.map(|y| c.line = y),
            "bloquer" => yes.map(|y| c.block = y),
            _ => None,
        };
        if taken.is_none() {
            bad.push(line.to_owned());
        }
    }
    (c, bad)
}

pub const SLOTS: usize = 10;
pub type Kept = [Option<[f32; 3]>; SLOTS];

pub fn places_text(kept: &Kept) -> String {
    let line = |(i, p): (usize, &Option<[f32; 3]>)| p.map(|[x, y, z]| format!("{} {x:.3} {y:.3} {z:.3}\r\n", i + 1));
    kept.iter().enumerate().filter_map(line).collect()
}

pub fn places_of(text: &str) -> Kept {
    let mut kept = Kept::default();
    for line in text.lines() {
        let numbers: Vec<f32> = line.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        if let [slot, x, y, z] = numbers[..] {
            let place = [x, y, z];
            if place.iter().all(|c| c.is_finite() && c.abs() < 1.0e5) && (1.0..=SLOTS as f32).contains(&slot) {
                kept[slot as usize - 1] = Some(place);
            }
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_written_at_first_says_the_defaults() {
        assert_eq!(parse(DEFAULT), (Config::default(), vec![]));
        assert_eq!(parse(""), (Config::default(), vec![]));
    }

    #[test]
    fn what_is_not_understood_is_said_and_its_default_kept() {
        let (c, bad) = parse("\u{feff}actif = non\ntouche= Fin\nfleches=peut-être\nrien\n;x=1\nchiffres=1");
        assert_eq!(c, Config { on: false, open: 0x23, arrows: true, line: true, block: true });
        assert_eq!(bad, ["fleches=peut-être", "rien"]);
        assert_eq!((key("F12"), key("f1"), key("F13"), key("Début"), key("A")), (Some(0x7B), Some(0x70), None, Some(0x24), None));
        assert_eq!((key_name(0x7B), key_name(0x23)), ("F12".into(), "fin".into()));
    }

    #[test]
    fn the_places_come_back_as_they_were_kept() {
        let mut kept = Kept::default();
        kept[0] = Some([1.5, -2.25, 3.0]);
        kept[9] = Some([-6361.1, 3588.8, 7.72]);
        assert_eq!(places_of(&places_text(&kept)), kept);
        assert_eq!(places_of("0 1 2 3\n11 1 2 3\n2 NaN 1 1\n3 1 2\nn'importe quoi"), Kept::default());
    }
}
