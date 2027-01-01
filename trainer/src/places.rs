//! Where the game keeps what the menu uses: found in its code by the bytes around it, no address written here.
//!
//! The patterns, what is read in each and what each function takes come from Mandy 2.2.6
//! `crates/leonida-loader/src/game_actions.rs` (GPL-3.0-or-later). A place that is not there exactly once gives
//! nothing, and what depends on it is refused by name.

use crate::pattern::{Pattern, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Site {
    /// The last call of the function that reads the cheat buttons, passed once in each update.
    HookCall,
    /// The deferred call its typed cheats go through.
    Defer,
    CheatDispatch,
    CheatTable,
    /// A pointer to the player's ped.
    PlayerPed,
    WantedSet,
    WantedGet,
    /// Not an address: where the level is in what `WantedGet` gives.
    WantedLevelAt,
    ClockSet,
    ClockTime,
    ClockPaused,
    WeatherForce,
    WeatherCount,
    WeatherPrev,
    WeatherNext,
    WeatherForced,
    WeatherClear,
    WeatherTypes,
    /// The one place where the game decides whether a control is read or held off: what all its reads of a
    /// button, a stick or a key end in.
    ControlRead,
}

pub const SITES: usize = Site::ControlRead as usize + 1;

/// What `ControlRead` begins with: `movzx edx, byte [rcx+46h]` (held off for this update), `mov eax, r8d`.
pub const CONTROL_READ_BEGINS: [u8; 7] = [0x0F, 0xB6, 0x51, 0x46, 0x44, 0x89, 0xC0];

/// The queue the typed cheats are deferred to (`mov ecx, 4` in the pattern of `Defer`).
pub const CHEAT_QUEUE: u32 = 4;
pub const CHEATS: usize = 16;
/// Where an entity keeps its id and its forward axis (read in the patterns of `WantedSet` and `PlayerPed`).
pub const ENTITY_ID_AT: usize = 0x9c;
pub const ENTITY_FORWARD_AT: usize = 0x50;
/// The size of a weather type; its name's hash comes first.
pub const WEATHER_STRIDE: usize = 0x38;

#[derive(Clone, Copy)]
enum Take {
    At(usize),
    /// So many bytes before, at a multiple of 16 as the game's functions are.
    Back(usize),
    /// What the 32-bit distance at the first points to, counted from the second.
    Rel(usize, usize),
    Number(usize),
}
use Take::*;

struct Place {
    what: &'static str,
    pattern: &'static str,
    takes: &'static [(Site, Take)],
}

const PLACES: &[Place] = &[
    Place {
        what: "the deferred call of a typed cheat",
        pattern: "B9 04 00 00 00 4C 8D 0D ?? ?? ?? ?? C6 05 ?? ?? ?? ?? 01 48 89 02 4C 89 42 08 4C 8D 05 ?? ?? ?? ?? \
                  4C 89 4A 10 C7 00 00 00 00 00 4C 89 42 18 E8 ?? ?? ?? ??",
        takes: &[(Site::Defer, Rel(48, 52))],
    },
    Place {
        what: "the cheat dispatcher",
        pattern: "8B 01 48 8D 48 F0 48 83 F9 03 73 0C 48 8D 0D ?? ?? ?? ?? 80 34 08 01 C3 48 8D 0D ?? ?? ?? ?? 48 FF 24 C1",
        takes: &[(Site::CheatDispatch, At(0)), (Site::CheatTable, Rel(27, 31))],
    },
    Place {
        what: "the function that gives the player's position",
        pattern: "48 83 EC 38 48 8B 05 ?? ?? ?? ?? 48 89 CA 48 85 C0 74 1B C5 F8 28 40 70",
        takes: &[(Site::PlayerPed, Rel(7, 11))],
    },
    Place {
        what: "the function that sets a wanted level",
        pattern: "8B 9E 9C 00 00 00 40 8A AC 24 ?? ?? ?? ?? 89 D7 45 89 C7 45 89 CD 89 D9 E8 ?? ?? ?? ?? 48 85 C0 \
                  0F 84 ?? ?? ?? ?? 44 8B A0 ?? ?? 00 00",
        takes: &[(Site::WantedSet, Back(39)), (Site::WantedGet, Rel(25, 29)), (Site::WantedLevelAt, Number(41))],
    },
    Place {
        what: "the function that sets the time of day",
        pattern: "56 57 53 48 83 EC 50 C5 FC 10 05 ?? ?? ?? ?? 45 89 C1 41 89 D0 89 CA 48 8D 74 24 30 48 8D 0D ?? ?? ?? ?? 48 8D 3D",
        takes: &[(Site::ClockSet, At(0)), (Site::ClockTime, Rel(31, 35))],
    },
    Place {
        what: "the function that gives the length of a game minute",
        pattern: "80 3D ?? ?? ?? ?? 00 8B 05 ?? ?? ?? ?? 75 ?? C5 FA 10 05 ?? ?? ?? ?? C5 F0 57 C9 31 C9 C5 FA 59",
        takes: &[(Site::ClockPaused, Rel(2, 7))],
    },
    Place {
        what: "the function that forces a weather type",
        pattern: "56 57 48 83 EC 28 39 0D ?? ?? ?? ?? 76 ?? 89 D6 89 CF E8 ?? ?? ?? ?? 89 F2 89 F9 C7 05 ?? ?? ?? ?? \
                  00 00 00 00 83 E2 02 D1 EA E8 ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? \
                  89 3D ?? ?? ?? ?? 89 3D ?? ?? ?? ?? 89 3D ?? ?? ?? ??",
        takes: &[
            (Site::WeatherForce, At(0)),
            (Site::WeatherCount, Rel(8, 12)),
            (Site::WeatherPrev, Rel(61, 65)),
            (Site::WeatherNext, Rel(67, 71)),
            (Site::WeatherForced, Rel(73, 77)),
        ],
    },
    Place {
        what: "the function that lets the weather run again",
        pattern: "48 83 EC 28 C5 F0 57 C9 B9 FF FF FF FF 41 B0 01 C7 05 ?? ?? ?? ?? FF FF FF FF E8",
        takes: &[(Site::WeatherClear, At(0))],
    },
    Place {
        what: "the game's check that a control is not held off",
        pattern: "0F B6 51 46 44 89 C0 C5 F8 57 C0 83 E0 08 C1 E8 03 80 F2 01 22 51 45 08 D0 C5 F8 2E C1",
        takes: &[(Site::ControlRead, At(0))],
    },
    Place {
        what: "a read of the weather type's name",
        pattern: "48 8B 0D ?? ?? ?? ?? 48 8D 54 24 ?? 66 41 B8 00 80 C5 F8 2E 05 ?? ?? ?? ?? 0F 97 C0 48 81 C6 ?? ?? ?? ?? \
                  8B 84 87 ?? ?? 00 00 48 6B C0 38 8B 04 01",
        takes: &[(Site::WeatherTypes, Rel(3, 7))],
    },
];

/// The end of the cheat input function: its last look at a button. The call's distance is left open, for a mod or
/// the engine may have made it its own; whoever it names is called by us.
const LAST_LOOK: Shape = Shape { len: 40, fixed: &[(0, 9), (13, 14), (31, 9)], hash: 0xe5ae_d715_d85b_18cc, lead: 15, mixed: 0x6b6d };

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sites {
    found: [Option<usize>; SITES],
    pub missing: Vec<String>,
}

impl Sites {
    pub fn get(&self, site: Site) -> Option<usize> {
        self.found[site as usize]
    }

    pub fn count(&self) -> usize {
        self.found.iter().flatten().count()
    }

    #[cfg(test)]
    pub fn of(all: &[(Site, usize)]) -> Sites {
        let mut s = Sites::default();
        all.iter().for_each(|&(site, at)| s.found[site as usize] = Some(at));
        s
    }
}

/// The section and the offset in the image of what `find` finds, if it is there exactly once.
fn once(find: impl Fn(&[u8], usize) -> Vec<usize>, code: &[(usize, Vec<u8>)]) -> Result<(usize, usize), &'static str> {
    let mut found = None;
    for (section, (start, bytes)) in code.iter().enumerate() {
        for offset in find(bytes, 2) {
            if found.replace((section, start + offset)).is_some() {
                return Err("there more than once");
            }
        }
    }
    found.ok_or("not there")
}

fn take(take: Take, at: usize, here: &[u8], image_size: usize) -> Option<usize> {
    let word = |o: usize| Some(u32::from_le_bytes(here.get(o..o + 4)?.try_into().ok()?));
    match take {
        At(o) => Some(at + o),
        Back(o) => at.checked_sub(o).filter(|a| a % 16 == 0),
        Rel(o, next) => (at + next).checked_add_signed(word(o)? as i32 as isize).filter(|t| *t > 0 && *t < image_size),
        Number(o) => word(o).map(|n| n as usize),
    }
}

/// The sites of an image: its code (offset in the image, bytes) and its size.
pub fn resolve(code: &[(usize, Vec<u8>)], image_size: usize) -> Sites {
    let mut sites = Sites::default();
    let mut keep = |what: &str, takes: &[(Site, Take)], found: Result<(usize, usize), &str>| {
        let (section, at) = match found {
            Ok(f) => f,
            Err(why) => return sites.missing.push(format!("{what}: {why}")),
        };
        let here = &code[section].1[at - code[section].0..];
        let values: Option<Vec<_>> = takes.iter().map(|&(site, t)| Some((site, take(t, at, here, image_size)?))).collect();
        match values {
            Some(v) => v.into_iter().for_each(|(site, value)| sites.found[site as usize] = Some(value)),
            None => sites.missing.push(format!("{what}: it does not lead where it should")),
        }
    };
    for p in PLACES {
        let pattern = Pattern::parse(p.pattern).expect("a pattern of ours");
        keep(p.what, p.takes, once(|b, n| pattern.find(b, n), code));
    }
    keep("the last look at a cheat button", &[(Site::HookCall, At(8))], once(|b, n| LAST_LOOK.find(b, n), code));
    sites
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pattern's bytes, any byte 0.
    fn made(pattern: &str) -> Vec<u8> {
        pattern.split_ascii_whitespace().map(|t| u8::from_str_radix(t, 16).unwrap_or(0)).collect()
    }

    #[test]
    fn a_place_gives_what_it_names_when_it_is_there_once() {
        let mut code = vec![0xCC; 0x400];
        let clock = made(PLACES[4].pattern);
        code[0x100..0x100 + clock.len()].copy_from_slice(&clock);
        code[0x100 + 31..0x100 + 35].copy_from_slice(&0x2000i32.to_le_bytes());
        let sites = resolve(&[(0x1000, code.clone())], 0x10000);
        assert_eq!((sites.get(Site::ClockSet), sites.get(Site::ClockTime)), (Some(0x1100), Some(0x3123)));
        assert_eq!((sites.count(), sites.missing.len()), (2, PLACES.len()));
        // Outside the image, or there twice: nothing.
        assert_eq!(resolve(&[(0x1000, code.clone())], 0x3000).count(), 0);
        code[0x200..0x200 + clock.len()].copy_from_slice(&clock);
        assert_eq!(resolve(&[(0x1000, code)], 0x10000).count(), 0);
    }

    #[test]
    fn a_function_found_from_inside_starts_on_sixteen() {
        for (at, there) in [(0x127usize, true), (0x128, false)] {
            let mut code = vec![0xCC; 0x400];
            let wanted = made(PLACES[3].pattern);
            code[at..at + wanted.len()].copy_from_slice(&wanted);
            assert_eq!(resolve(&[(0x1000, code)], 0x10000).get(Site::WantedSet), there.then_some(0x1100));
        }
    }
}
