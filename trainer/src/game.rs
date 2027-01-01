//! What the menu asks, done in the game's own update.
//!
//! How each thing is asked of the game follows Mandy 2.2.6 (GPL-3.0-or-later): `apps/leonida/src/game_actions.rs` and
//! its `effects.rs`, `flight.rs`, `peds.rs`, `world.rs`. Nothing here is called from another thread than the game's,
//! but `ask`, `take_said`, `seen` and the switches.

use std::collections::VecDeque;

use crate::pattern::Pattern;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate::flight::{self, Next, Travel, Wish};
use crate::mem;
use crate::names::joaat;
use crate::natives::{self as n, Natives};
use crate::places::{self, Site, Sites};

/// What stays on until it is turned off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Toggle {
    God,
    NeverWanted,
    Ignored,
    Invisible,
    NoRagdoll,
    Stamina,
    Ammo,
    Fly,
    VehicleGod,
    ClockStopped,
}

pub const TOGGLES: [Toggle; 10] = {
    use Toggle::*;
    [God, NeverWanted, Ignored, Invisible, NoRagdoll, Stamina, Ammo, Fly, VehicleGod, ClockStopped]
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Switch(Toggle, bool),
    /// One of the game's own typed cheats, by its number.
    Cheat(u32),
    Wanted(i32),
    ToWaypoint,
    Forward(f32),
    GoTo([f32; 3]),
    /// The place kept under this number.
    Save(usize),
    Spawn(u64),
    Repair,
    Wash,
    Upright,
    Push(f32),
    Time(i32, i32),
    Hours(i32),
    Weather(&'static str),
    WeatherFreeze,
    WeatherFree,
    Speed(f32),
    /// A line in the log with all that is known now, for a test.
    Mark,
    /// Everything back as the game has it.
    AllOff,
}

/// What the game's thread has to say to ours.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    Done(String),
    Failed(String),
    /// For the log alone.
    Note(String),
    Saved(usize, [f32; 3]),
}

/// What is known of the game, a few times a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub place: Option<[f32; 3]>,
    /// In degrees, 0 to the north.
    pub heading: Option<f32>,
    pub clock: Option<(i32, i32, i32)>,
    pub weather: Option<String>,
    pub wanted: Option<i32>,
    pub updates_a_second: f32,
}

impl Seen {
    pub fn line(&self) -> String {
        let mut s = Vec::new();
        match self.place {
            Some([x, y, z]) => s.push(format!("X {x:.1}  Y {y:.1}  Z {z:.1}")),
            None => s.push("pas de joueur".into()),
        }
        if let Some(h) = self.heading {
            s.push(format!("cap {:.0}°", h.round() % 360.0));
        }
        if let Some((h, m, _)) = self.clock {
            s.push(format!("{h:02}:{m:02}"));
        }
        if let Some(w) = &self.weather {
            s.push(w.clone());
        }
        if let Some(w) = self.wanted {
            s.push(format!("{w} étoile{}", if w > 1 { "s" } else { "" }));
        }
        s.push(format!("{:.0} màj/s", self.updates_a_second));
        s.join("   ")
    }
}

/// The weather types with a known name (modpapi/scripthook-vi's lists, CC BY 4.0, through Mandy 2.2.6), and ours in French.
pub const WEATHERS: [(&str, &str); 33] = [
    ("sunny", "Ensoleillé"),
    ("am_sunny", "Ensoleillé (b)"),
    ("am_sunny_w", "Ensoleillé (hiver)"),
    ("highpressure", "Grand beau"),
    ("am_highpressure_su", "Grand beau (été)"),
    ("am_clear", "Dégagé"),
    ("am_clear_au", "Dégagé (automne)"),
    ("am_mixed", "Variable"),
    ("clouds", "Nuageux"),
    ("overcast", "Couvert"),
    ("am_overcast", "Couvert (b)"),
    ("overcastdark", "Couvert sombre"),
    ("misty", "Brume"),
    ("fog", "Brouillard"),
    ("am_fog", "Brouillard (b)"),
    ("am_veryfoggy", "Brouillard épais"),
    ("drizzle", "Bruine"),
    ("rain", "Pluie"),
    ("shower", "Averse"),
    ("am_heavyrain", "Forte pluie"),
    ("thunder", "Tonnerre"),
    ("thunderstorm", "Orage"),
    ("am_thunder_storm", "Orage (b)"),
    ("am_thunder_storm_au", "Orage (automne)"),
    ("am_thunder_thick_au", "Orage épais (automne)"),
    ("am_thunder_lightning_au", "Éclairs (automne)"),
    ("am_thunder_lightning_su", "Éclairs (été)"),
    ("am_tropical_storm", "Tempête tropicale"),
    ("am_tropical_storm_au", "Tempête tropicale (automne)"),
    ("hurricane", "Ouragan"),
    ("am_hurricane", "Ouragan (b)"),
    ("hail", "Grêle"),
    ("sandstorm", "Tempête de sable"),
];

/// What the game's deferred call takes: a word given, the function, how the word is copied, how the copy is dropped.
#[repr(C)]
struct Closure {
    data: *mut u32,
    call: unsafe extern "win64" fn(*mut u32),
    copy: unsafe extern "win64" fn(*mut u32, *const u32),
    drop: unsafe extern "win64" fn(*mut u32),
}

/// A teleport until the player is let go at its place.
struct Arrival {
    to: [f32; 3],
    /// The height is not the ground's: the player is stood on it once it is known.
    seeks: bool,
    travel: Option<(Travel, Instant)>,
    travelled: bool,
    held: Option<([u64; 2], Instant, bool)>,
}

/// A vehicle asked for: its model first, then the vehicle.
struct Spawn {
    key: u64,
    asked: (u64, Instant),
    /// The update the game's spawn was called at.
    called: Option<u64>,
    /// The id of the vehicle the game's spawn kept before the call, and whether the player was in a vehicle then.
    before: Option<u32>,
    was_in: bool,
    placed: bool,
}

/// Where the game keeps the vehicle its spawn made last (`id`), its function from an id to an entity, and its
/// function from an entity to a script's reference. After Mandy 2.2.6 `apps/leonida/src/game_actions.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnedPlaces {
    pub id: usize,
    pub entity_of: usize,
    pub reference_of: usize,
}

/// The id the game keeps when it has no spawned vehicle (the low 17 bits all set).
const NO_SPAWNED: u32 = 0x1FFFF;

fn found_once(code: &[u8], pattern: &str) -> Option<usize> {
    let found = Pattern::parse(pattern)?.find(code, 2);
    (found.len() == 1).then(|| found[0])
}

/// What the 32-bit distance at `code[field..]` reaches, counted from `end`; `code` is at `at`.
fn reach(code: &[u8], at: usize, field: usize, end: usize) -> Option<usize> {
    let rel = i32::from_le_bytes(code.get(field..field + 4)?.try_into().ok()?);
    (at + end).checked_add_signed(rel as isize)
}

/// [`SpawnedPlaces`] from the game's own code, `read` giving so many bytes at a place: in the spawn, `mov ecx,
/// [id]; call entity_of; test rax, rax` and `or dword [id], 1FFFFh` (the same id); in GET_CLOSEST_VEHICLE's handler,
/// the search it calls, and in that search the call that gives a script its reference of an entity.
pub fn spawned_places(read: impl Fn(usize, usize) -> Option<Vec<u8>>, spawn: usize, closest: usize) -> Option<SpawnedPlaces> {
    let code = read(spawn, 0x80)?;
    let t = found_once(&code, "8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 85 C0")?;
    let (id, entity_of) = (reach(&code, spawn, t + 2, t + 6)?, reach(&code, spawn, t + 7, t + 11)?);
    let f = found_once(&code, "81 0D ?? ?? ?? ?? FF FF 01 00")?;
    if reach(&code, spawn, f + 2, f + 10)? != id {
        return None;
    }
    let code = read(closest, 0x60)?;
    let c = found_once(&code, "48 89 D9 E8 ?? ?? ?? ?? C5 F8 10 03")?;
    let search = reach(&code, closest, c + 4, c + 8)?;
    let code = read(search, 0x180)?;
    let c = found_once(&code, "4C 89 F1 48 89 DA 41 B8 02 00 00 00 E8 ?? ?? ?? ??")?;
    Some(SpawnedPlaces { id, entity_of, reference_of: reach(&code, search, c + 13, c + 17)? })
}

/// A spawn waits for its model at least so many updates and so long; the vehicle is made over the updates after the
/// call, and another asked meanwhile left the first in the air (Mandy 2.2.6).
const MODEL_UPDATES: u64 = 300;
const MODEL_TIME: Duration = Duration::from_secs(30);
const SPAWN_SETTLES: u64 = 90;
/// How long the vehicle made is looked for, to be stood on the ground.
const SPAWN_LOOKED_FOR: u64 = 600;

/// What only the game's thread touches.
#[derive(Default)]
struct State {
    given: [bool; TOGGLES.len()],
    max_wanted: Option<u64>,
    clock: Option<(i32, i32, i32)>,
    flying: Option<([u64; 2], Instant)>,
    arrival: Option<Arrival>,
    spawn: Option<Spawn>,
    speed: Option<f32>,
    counted: Option<(u64, Instant)>,
}

pub struct Game {
    pub base: usize,
    pub size: usize,
    pub sites: Sites,
    pub natives: Natives,
    /// What the call that is ours now named.
    pub named: usize,
    spawned: OnceLock<Option<SpawnedPlaces>>,
    state: Mutex<State>,
}

pub static GAME: OnceLock<Game> = OnceLock::new();
static UPDATES: AtomicU64 = AtomicU64::new(0);
static BROKEN: AtomicBool = AtomicBool::new(false);
/// The menu or the line of numbers is shown: what they say is looked at.
pub static LOOKING: AtomicBool = AtomicBool::new(false);
/// Not 0 while the game's controls are held off (the menu is open): read by the game's own check, through our page.
pub static BLOCKED: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static ON: [AtomicBool; TOGGLES.len()] = [const { AtomicBool::new(false) }; TOGGLES.len()];
static QUEUE: Mutex<VecDeque<Cmd>> = Mutex::new(VecDeque::new());
static SAID: Mutex<Vec<Said>> = Mutex::new(Vec::new());
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
/// Ahead, right, up, faster.
static WISH: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
static TICKET: AtomicU32 = AtomicU32::new(0);

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn say(what: Said) {
    let mut said = locked(&SAID);
    if said.len() < 200 {
        said.push(what);
    }
}

pub fn ask(cmd: Cmd) {
    if let Cmd::Switch(t, on) = cmd {
        ON[t as usize].store(on, Relaxed);
    }
    let mut q = locked(&QUEUE);
    if q.len() < 64 {
        q.push_back(cmd);
    }
}

pub fn take_said() -> Vec<Said> {
    std::mem::take(&mut *locked(&SAID))
}

pub fn seen() -> Option<Seen> {
    locked(&SEEN).clone()
}

pub fn is_on(t: Toggle) -> bool {
    ON[t as usize].load(Relaxed)
}

pub fn broken() -> bool {
    BROKEN.load(Relaxed)
}

pub fn updates() -> u64 {
    UPDATES.load(Relaxed)
}

pub fn wish(w: Wish) {
    for (kept, now) in WISH.iter().zip([w.ahead, w.right, w.up, f32::from(u8::from(w.faster))]) {
        kept.store(now.to_bits(), Relaxed);
    }
}

fn wished() -> Wish {
    let [ahead, right, up, faster] = [0, 1, 2, 3].map(|i| f32::from_bits(WISH[i].load(Relaxed)));
    Wish { ahead, right, up, faster: faster > 0.5 }
}

type Pressed = unsafe extern "win64" fn(u64, u32, f32, u32) -> u8;

/// The game's look at a button, once in each update: it gets the answer it would have had, then we have our turn.
pub extern "win64" fn frame_hook(button: u64, kind: u32, least: f32, options: u32) -> u8 {
    let Some(game) = GAME.get() else { return 0 };
    // SAFETY: what the game called here, with what it gave.
    let pressed = unsafe { std::mem::transmute::<usize, Pressed>(game.named)(button, kind, least, options) };
    let update = UPDATES.fetch_add(1, Relaxed) + 1;
    if !BROKEN.load(Relaxed) && game.waits(update) {
        if let Some(defer) = game.at(Site::Defer) {
            let closure = Closure { data: TICKET.as_ptr(), call: deferred, copy: copy_ticket, drop: drop_ticket };
            // SAFETY: the game's deferred call, as it calls it here for a typed cheat; it copies the closure.
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(u32, *const Closure)>(defer)(places::CHEAT_QUEUE, &closure) };
        }
    }
    pressed
}

unsafe extern "win64" fn deferred(_: *mut u32) {
    let Some(game) = GAME.get() else { return };
    if BROKEN.load(Relaxed) {
        return;
    }
    // SAFETY: this is the game's deferred call.
    if catch_unwind(AssertUnwindSafe(|| unsafe { game.turn(UPDATES.load(Relaxed)) })).is_err() {
        BROKEN.store(true, Relaxed);
        say(Said::Failed("une erreur du menu : il ne fait plus rien jusqu'au prochain lancement".into()));
    }
}

unsafe extern "win64" fn copy_ticket(to: *mut u32, from: *const u32) {
    if !to.is_null() && !from.is_null() {
        to.write_unaligned(from.read_unaligned());
    }
}

unsafe extern "win64" fn drop_ticket(_: *mut u32) {}

fn slots([x, y, z]: [f32; 3]) -> [u64; 2] {
    [u64::from(x.to_bits()) | u64::from(y.to_bits()) << 32, u64::from(z.to_bits())]
}

fn float(v: f32) -> u64 {
    u64::from(v.to_bits())
}

/// A place as a native gives it.
fn place(out: [u64; 4]) -> Option<[f32; 3]> {
    let at = [out[0] as u32, (out[0] >> 32) as u32, out[1] as u32].map(f32::from_bits);
    at.iter().all(|c| c.is_finite() && c.abs() < 1.0e6).then_some(at)
}

/// A height as a native writes it: not 0, not junk.
fn height(bits: u64) -> Option<f32> {
    let z = f32::from_bits(bits as u32);
    (z.is_finite() && z.abs() > 1.0e-3 && z.abs() < 5000.0).then_some(z)
}

/// Where a vehicle cheat's code at `at` calls, if it is one: `sub rsp, 28h; mov rcx, key; call`.
pub fn spawn_target(code: &[u8; 19], at: usize) -> Option<usize> {
    let fits = code[..6] == [0x48, 0x83, 0xEC, 0x28, 0x48, 0xB9] && code[14] == 0xE8;
    let rel = i32::from_le_bytes(code[15..].try_into().unwrap());
    fits.then(|| (at + 19).wrapping_add_signed(rel as isize))
}

impl Game {
    pub fn new(base: usize, size: usize, sites: Sites, natives: Natives, named: usize) -> Game {
        Game { base, size, sites, natives, named, spawned: OnceLock::new(), state: Mutex::default() }
    }

    fn at(&self, site: Site) -> Option<usize> {
        self.sites.get(site).map(|rva| self.base.wrapping_add(rva))
    }

    fn need(&self, site: Site) -> Result<usize, String> {
        self.at(site).ok_or_else(|| "pas trouvé dans cette version du jeu".into())
    }

    fn inside(&self, at: usize) -> bool {
        (self.base..self.base + self.size).contains(&at)
    }

    /// The player's ped, when there is one.
    fn ped(&self) -> Option<usize> {
        mem::read_u64(self.at(Site::PlayerPed)?).map(|p| p as usize).filter(|p| *p > 0x1_0000)
    }

    fn forward(&self) -> Option<[f32; 3]> {
        mem::read_vector(self.ped()? + places::ENTITY_FORWARD_AT)
    }

    fn clock(&self) -> Option<(i32, i32, i32)> {
        let b: [u8; 12] = mem::read(self.at(Site::ClockTime)?)?;
        let [h, m, s] = [0, 4, 8].map(|i| i32::from_le_bytes(b[i..i + 4].try_into().unwrap()));
        ((0..24).contains(&h) && (0..60).contains(&m) && (0..60).contains(&s)).then_some((h, m, s))
    }

    /// The hashes of the weather types, in order.
    fn weathers(&self) -> Option<Vec<u32>> {
        let count = mem::read_u32(self.at(Site::WeatherCount)?)? as usize;
        let types = mem::read_u64(self.at(Site::WeatherTypes)?)? as usize;
        if count == 0 || count > 256 {
            return None;
        }
        (0..count).map(|i| mem::read_u32(types + i * places::WEATHER_STRIDE)).collect()
    }

    fn weather_name(&self) -> Option<String> {
        let next = mem::read_u32(self.at(Site::WeatherNext)?)? as usize;
        let types = mem::read_u64(self.at(Site::WeatherTypes)?)? as usize;
        let hash = (next < 256).then(|| mem::read_u32(types + next * places::WEATHER_STRIDE))??;
        let known = WEATHERS.iter().find(|(name, _)| joaat(name) == hash);
        Some(known.map_or_else(|| format!("météo n°{next}"), |(_, fr)| (*fr).into()))
    }

    /// Whether there is something to do at this update.
    fn waits(&self, update: u64) -> bool {
        let every = |many: u64| update % many == 0;
        QUEUE.try_lock().is_ok_and(|q| !q.is_empty())
            || is_on(Toggle::Fly)
            || (every(15) && LOOKING.load(Relaxed))
            || (every(30) && ON.iter().any(|t| t.load(Relaxed)))
            // Never held by another thread than the game's: a teleport, a vehicle, a speed under way.
            || self.state.try_lock().is_ok_and(|s| {
                let owed = || s.speed.is_some() || TOGGLES.iter().any(|t| s.given[*t as usize] != is_on(*t));
                s.arrival.is_some() || s.spawn.is_some() || (every(30) && owed())
            })
    }

    // From here on: on the game's thread, from its deferred call.

    unsafe fn native(&self, hash: u64, args: &[u64]) -> Result<[u64; 4], String> {
        let rva = self.natives.find(hash).ok_or_else(|| format!("{} : pas trouvé dans cette version du jeu", n::name_of(hash)))?;
        Ok(n::call(self.base + rva as usize, args))
    }

    unsafe fn on(&self, hash: u64, [a, b]: [u64; 2], rest: &[u64]) -> Result<(), String> {
        self.native(hash, &[&[a, b][..], rest].concat()).map(|_| ())
    }

    unsafe fn player(&self) -> Result<[u64; 2], String> {
        let me = self.native(n::PLAYER_PED_ID, &[])?;
        (me[0] != 0).then_some([me[0], me[1]]).ok_or_else(|| "pas de joueur dans le monde".into())
    }

    unsafe fn vehicle(&self) -> Result<[u64; 2], String> {
        let [a, b] = self.player()?;
        let car = self.native(n::GET_VEHICLE_PED_IS_USING, &[a, b, 0])?;
        (car[0] != 0).then_some([car[0], car[1]]).ok_or_else(|| "tu n'es pas dans un véhicule".into())
    }

    /// The vehicle, or the player on foot.
    unsafe fn moved(&self) -> Result<[u64; 2], String> {
        self.vehicle().or_else(|_| self.player())
    }

    unsafe fn here(&self) -> Result<[f32; 3], String> {
        let [a, b] = self.player()?;
        place(self.native(n::GET_ENTITY_COORDS, &[a, b, 1])?).ok_or_else(|| "la position ne se lit pas".into())
    }

    unsafe fn ground(&self, from: [f32; 3]) -> Option<f32> {
        #[repr(C, align(16))]
        struct Out([u64; 4]);
        let (mut at, mut normal) = (Out([0; 4]), Out([0; 4]));
        let [a, b] = slots(from);
        let hit = self.native(n::GET_GROUND_Z, &[a, b, &raw mut at.0 as u64, &raw mut normal.0 as u64]).ok()?;
        (hit[0] as u32 != 0).then(|| height(at.0[1]).or_else(|| height(at.0[0])))?
    }

    unsafe fn put(&self, to: [f32; 3]) -> Result<(), String> {
        let [a, b] = slots(to);
        self.on(n::SET_ENTITY_COORDS, self.moved()?, &[a, b, 0, 0, 0, 1, 0])
    }

    unsafe fn wanted(&self) -> Option<i32> {
        let get: unsafe extern "win64" fn(u32) -> usize = std::mem::transmute(self.at(Site::WantedGet)?);
        let state = get(mem::read_u32(self.ped()? + places::ENTITY_ID_AT)?);
        mem::read_u32(state.checked_add(self.sites.get(Site::WantedLevelAt)?)?).map(|l| l as i32)
    }

    unsafe fn turn(&self, update: u64) {
        let Ok(mut state) = self.state.try_lock() else { return };
        let state = &mut *state;
        let asked: Vec<Cmd> = locked(&QUEUE).drain(..).collect();
        let there = self.ped().is_some();
        for cmd in asked {
            // A switch is only noted here: it is given once there is a player.
            let done = if there || matches!(cmd, Cmd::AllOff | Cmd::Switch(..)) { self.perform(cmd, state, update) } else { Err("pas encore de joueur dans le monde".into()) };
            match done {
                Ok(line) => say(Said::Done(line)),
                Err(why) => say(Said::Failed(why)),
            }
        }
        if there {
            for t in TOGGLES {
                let (on, given) = (is_on(t), state.given[t as usize]);
                if on != given || on && update % 30 == 0 {
                    // Kept up without a word: no vehicle now, one later.
                    let done = self.give(t, on, state);
                    if on != given {
                        if let Err(why) = done {
                            say(Said::Failed(why));
                        }
                    }
                    state.given[t as usize] = on;
                }
            }
            if let Some(speed) = state.speed.filter(|_| update % 30 == 0) {
                let _ = self.native(n::SET_TIME_SCALE, &[float(speed)]);
            }
            if is_on(Toggle::Fly) {
                if let Err(why) = self.fly(state) {
                    ON[Toggle::Fly as usize].store(false, Relaxed);
                    say(Said::Failed(format!("vol libre arrêté : {why}")));
                }
            }
            if let Some(mut going) = state.arrival.take() {
                match self.arrive(&mut going) {
                    Ok(None) => state.arrival = Some(going),
                    Ok(Some(line)) => say(Said::Done(line)),
                    Err(why) => say(Said::Failed(format!("téléportation : {why}"))),
                }
            }
            self.spawn(state, update);
        }
        if update % 15 == 0 && LOOKING.load(Relaxed) {
            let now = self.look(state, update);
            *locked(&SEEN) = Some(now);
        }
    }

    unsafe fn look(&self, state: &mut State, update: u64) -> Seen {
        let now = Instant::now();
        let before = state.counted.replace((update, now));
        let rate = before.map_or(0.0, |(u, at)| (update - u) as f32 / (now - at).as_secs_f32().max(1.0e-3));
        let there = self.ped().is_some();
        Seen {
            place: if there { self.here().ok() } else { None },
            heading: self.forward().map(|f| flight::heading(f).to_degrees().rem_euclid(360.0)),
            clock: self.clock(),
            weather: self.weather_name(),
            wanted: if there { self.wanted() } else { None },
            updates_a_second: rate,
        }
    }

    unsafe fn perform(&self, cmd: Cmd, state: &mut State, update: u64) -> Result<String, String> {
        match cmd {
            // Given just after, with the ones that are on.
            Cmd::Switch(t, on) => Ok(format!("{} : {}", crate::menu::label(t), if on { "activé" } else { "désactivé" })),
            Cmd::Cheat(number) => {
                let (dispatch, table) = (self.need(Site::CheatDispatch)?, self.need(Site::CheatTable)?);
                let handler = mem::read_u64(table + number as usize * 8).unwrap_or(0) as usize;
                if number as usize >= places::CHEATS || !self.inside(handler) {
                    return Err("ce code du jeu n'est pas là où il devrait".into());
                }
                std::mem::transmute::<usize, unsafe extern "win64" fn(*const u32)>(dispatch)(&number);
                Ok(format!("code n°{number} du jeu lancé"))
            }
            Cmd::Wanted(level) => {
                let ped = self.ped().ok_or("pas de joueur")?;
                let set: unsafe extern "win64" fn(usize, i32, u32, u32, u32) = std::mem::transmute(self.need(Site::WantedSet)?);
                let now = self.wanted().ok_or("le niveau de recherche ne se lit pas")?;
                if now != level {
                    // As the game's own two cheats: (0, 1, 1) to raise, (1, 1, 1) to lower.
                    set(ped, level, u32::from(level < now), 1, 1);
                    if level == 0 {
                        self.on(n::CLEAR_PLAYER_WANTED_LEVEL, self.player()?, &[])?;
                    } else if self.wanted().is_some_and(|after| after < level) {
                        self.on(n::RAISE_PLAYER_WANTED_LEVEL, self.player()?, &[level as u64])?;
                    }
                }
                Ok(format!("étoiles : {now} -> {}", self.wanted().map_or("?".into(), |w| w.to_string())))
            }
            Cmd::ToWaypoint => {
                if self.native(n::IS_WAYPOINT_ACTIVE, &[])?[0] as u32 == 0 {
                    return Err("aucun repère posé sur la carte".into());
                }
                let [x, y, z] = place(self.native(n::GET_WAYPOINT_COORDS, &[])?)
                    .filter(|p| (p[0], p[1]) != (0.0, 0.0))
                    .ok_or("le repère de la carte ne se lit pas")?;
                let known = self.ground([x, y, 1000.0]).or(height(float(z)));
                let to = [x, y, known.unwrap_or(self.here()?[2]) + 1.0];
                self.go(state, to, true);
                Ok(format!("vers le repère ({x:.0}, {y:.0})"))
            }
            Cmd::Forward(far) => {
                let [x, y, z] = self.here()?;
                let way = self.forward().ok_or("la direction ne se lit pas")?;
                let flat = way[0].hypot(way[1]);
                if flat < 1.0e-3 {
                    return Err("la direction ne se lit pas".into());
                }
                self.put([x + way[0] / flat * far, y + way[1] / flat * far, z + 0.5])?;
                Ok(format!("{far:.0} m en avant"))
            }
            Cmd::GoTo(to) => {
                self.go(state, to, false);
                Ok(format!("vers ({:.0}, {:.0}, {:.0})", to[0], to[1], to[2]))
            }
            Cmd::Save(slot) => {
                let at = self.here()?;
                say(Said::Saved(slot, at));
                Ok(format!("position {} gardée ({:.1}, {:.1}, {:.1})", slot + 1, at[0], at[1], at[2]))
            }
            Cmd::Spawn(key) => {
                self.spawn_function()?;
                if state.spawn.as_ref().is_some_and(|s| s.called.is_some()) {
                    return Err("le véhicule d'avant est encore en train d'apparaître : réessaie dans deux secondes".into());
                }
                for (hash, no) in [(n::IS_MODEL_IN_CDIMAGE, "ce véhicule n'est pas dans le jeu"), (n::IS_MODEL_A_VEHICLE, "ce n'est pas un véhicule")] {
                    if self.native(hash, &[key])?[0] as u32 == 0 {
                        return Err(no.into());
                    }
                }
                self.native(n::REQUEST_MODEL, &[key, 0])?;
                let before = state.spawn.replace(Spawn { key, asked: (update, Instant::now()), called: None, before: None, was_in: false, placed: false });
                if let Some(before) = before.filter(|b| b.key != key) {
                    self.native(n::SET_MODEL_AS_NO_LONGER_NEEDED, &[before.key])?;
                }
                Ok("véhicule demandé, le jeu charge son modèle".into())
            }
            Cmd::Repair => self.on(n::SET_VEHICLE_FIXED, self.vehicle()?, &[]).map(|()| "véhicule réparé".into()),
            Cmd::Wash => self.on(n::SET_VEHICLE_DIRT_LEVEL, self.vehicle()?, &[float(0.0)]).map(|()| "véhicule lavé".into()),
            Cmd::Upright => self.on(n::SET_VEHICLE_ON_GROUND_PROPERLY, self.vehicle()?, &[1, 0, 0]).map(|()| "véhicule remis droit".into()),
            Cmd::Push(speed) => self.on(n::SET_VEHICLE_FORWARD_SPEED, self.vehicle()?, &[float(speed), 0]).map(|()| format!("{:.0} km/h", speed * 3.6)),
            Cmd::Time(hour, minute) => self.set_clock(state, hour, minute),
            Cmd::Hours(by) => {
                let (h, m, _) = self.clock().ok_or("l'heure ne se lit pas")?;
                self.set_clock(state, (h + by).rem_euclid(24), m)
            }
            Cmd::Weather(name) => {
                let hash = joaat(name);
                let index = self.weathers().ok_or("la table des météos ne se lit pas")?.iter().position(|h| *h == hash);
                self.force(index.ok_or("cette météo n'est pas dans la table du jeu")? as u32)?;
                Ok(format!("météo : {}", WEATHERS.iter().find(|w| w.0 == name).map_or(name, |w| w.1)))
            }
            Cmd::WeatherFreeze => {
                let count = self.weathers().ok_or("la table des météos ne se lit pas")?.len();
                let next = mem::read_u32(self.need(Site::WeatherNext)?).filter(|w| (*w as usize) < count).ok_or("la météo ne se lit pas")?;
                self.force(next)?;
                Ok("météo figée telle quelle".into())
            }
            Cmd::WeatherFree => {
                std::mem::transmute::<usize, unsafe extern "win64" fn()>(self.need(Site::WeatherClear)?)();
                Ok("la météo change de nouveau toute seule".into())
            }
            Cmd::Speed(speed) => {
                self.native(n::SET_TIME_SCALE, &[float(speed)])?;
                state.speed = (speed != 1.0).then_some(speed);
                Ok(format!("vitesse du jeu : {:.0} %", speed * 100.0))
            }
            Cmd::Mark => {
                // (Its rate is the mean since the last look or the last mark.)
                let line = self.look(state, update).line();
                say(Said::Note(format!("REPERE màj {update} : {line}")));
                Ok("repère noté dans le journal".into())
            }
            Cmd::AllOff => {
                ON.iter().for_each(|t| t.store(false, Relaxed));
                if state.speed.take().is_some() {
                    self.native(n::SET_TIME_SCALE, &[float(1.0)])?;
                }
                Ok("tout est remis comme le jeu le veut (la météo figée se libère à part)".into())
            }
        }
    }

    unsafe fn set_clock(&self, state: &mut State, hour: i32, minute: i32) -> Result<String, String> {
        if !(0..24).contains(&hour) || !(0..60).contains(&minute) {
            return Err("ce n'est pas une heure".into());
        }
        std::mem::transmute::<usize, unsafe extern "win64" fn(i32, i32, i32)>(self.need(Site::ClockSet)?)(hour, minute, 0);
        if let Some(held) = &mut state.clock {
            *held = (hour, minute, 0);
        }
        Ok(format!("il est {hour:02}:{minute:02}"))
    }

    unsafe fn force(&self, index: u32) -> Result<(), String> {
        std::mem::transmute::<usize, unsafe extern "win64" fn(u32, u32)>(self.need(Site::WeatherForce)?)(index, 0);
        Ok(())
    }

    /// Gives the game what a switch says.
    unsafe fn give(&self, t: Toggle, on: bool, state: &mut State) -> Result<(), String> {
        let (yes, no) = (u64::from(on), u64::from(!on));
        match t {
            Toggle::God => self.on(n::SET_ENTITY_INVINCIBLE, self.player()?, &[yes]),
            Toggle::Ignored => self.on(n::SET_EVERYONE_IGNORE_PLAYER, self.player()?, &[yes]),
            Toggle::Invisible => self.on(n::SET_ENTITY_VISIBLE, self.player()?, &[no]),
            Toggle::NoRagdoll => self.on(n::SET_PED_CAN_RAGDOLL, self.player()?, &[no]),
            Toggle::Ammo => self.on(n::SET_PED_INFINITE_AMMO_CLIP, self.player()?, &[yes]),
            Toggle::Stamina if on => self.on(n::RESTORE_PED_STAMINA, self.player()?, &[float(100.0)]),
            Toggle::Stamina => Ok(()),
            Toggle::VehicleGod => self.on(n::SET_ENTITY_INVINCIBLE, self.vehicle()?, &[yes]),
            Toggle::NeverWanted => {
                let me = self.player()?;
                if on && state.max_wanted.is_none() {
                    state.max_wanted = Some(u64::from((self.native(n::GET_MAX_WANTED_LEVEL, &[])?[0] as u32).clamp(1, 6)));
                }
                self.on(n::SET_DISABLE_PLAYER_WANTED_LEVEL, me, &[yes])?;
                self.on(n::SET_POLICE_IGNORE_PLAYER, me, &[yes])?;
                if let Some(max) = if on { Some(0) } else { state.max_wanted.take() } {
                    self.native(n::SET_MAX_WANTED_LEVEL, &[max])?;
                }
                if on {
                    self.on(n::CLEAR_PLAYER_WANTED_LEVEL, me, &[])?;
                }
                Ok(())
            }
            Toggle::ClockStopped => {
                if !on {
                    state.clock = None;
                } else if state.clock.is_none() {
                    state.clock = Some(self.clock().ok_or("l'heure ne se lit pas")?);
                }
                if let Some((h, m, s)) = state.clock {
                    std::mem::transmute::<usize, unsafe extern "win64" fn(i32, i32, i32)>(self.need(Site::ClockSet)?)(h, m, s);
                }
                // The game's own switch as well.
                mem::write(self.need(Site::ClockPaused)?, &[u8::from(on)]);
                Ok(())
            }
            // At each update while on; let go here.
            Toggle::Fly if on => Ok(()),
            Toggle::Fly => state.flying.take().map_or(Ok(()), |(entity, _)| self.hold(entity, false)),
        }
    }

    /// Frozen and through walls, or not.
    unsafe fn hold(&self, entity: [u64; 2], held: bool) -> Result<(), String> {
        self.on(n::FREEZE_ENTITY_POSITION, entity, &[u64::from(held)])?;
        self.on(n::SET_ENTITY_COLLISION, entity, &[u64::from(!held), u64::from(!held), 0])
    }

    unsafe fn fly(&self, state: &mut State) -> Result<(), String> {
        let (entity, now) = (self.moved()?, Instant::now());
        let seconds = match state.flying {
            Some((was, at)) if was == entity => (now - at).as_secs_f32(),
            // In or out of a vehicle: the one before is let go.
            Some((was, _)) => {
                let _ = self.hold(was, false);
                0.0
            }
            None => 0.0,
        };
        state.flying = Some((entity, now));
        self.hold(entity, true)?;
        if state.arrival.is_some() {
            return Ok(());
        }
        let here = place(self.native(n::GET_ENTITY_COORDS, &[entity[0], entity[1], 1])?).ok_or("la position ne se lit pas")?;
        let camera = place(self.native(n::GET_GAMEPLAY_CAM_COORD, &[])?).ok_or("la caméra ne se lit pas")?;
        if let Some(to) = flight::flown(here, camera, wished(), seconds) {
            let [a, b] = slots(to);
            self.on(n::SET_ENTITY_COORDS_NO_OFFSET, entity, &[a, b, 0, 0, 0, 0])?;
        }
        Ok(())
    }

    /// Another place while one is under way takes over: what it held is let go when it is over.
    unsafe fn go(&self, state: &mut State, to: [f32; 3], seeks: bool) {
        if let Some((entity, ..)) = state.arrival.take().and_then(|a| a.held) {
            let _ = self.on(n::FREEZE_ENTITY_POSITION, entity, &[0]);
        }
        state.arrival = Some(Arrival { to, seeks, travel: None, travelled: false, held: None });
    }

    unsafe fn travel(&self, to: [f32; 3]) -> Result<(), String> {
        let with = u64::from(self.vehicle().is_ok());
        let heading = self.forward().map_or(0.0, flight::heading);
        let [a, b] = slots(to);
        self.native(n::START_PLAYER_TELEPORT, &[0, a, b, float(heading), with, 0, 0, 0, 0]).map(|_| ())
    }

    unsafe fn arrive(&self, going: &mut Arrival) -> Result<Option<String>, String> {
        let now = Instant::now();
        if let Some((travel, last)) = &mut going.travel {
            let active = self.native(n::IS_PLAYER_TELEPORT_ACTIVE, &[])?[0] & 0xFF != 0;
            let away = self.here().map_or(f32::MAX, |here| flight::away(here, going.to));
            let next = travel.next(active, away, now - *last);
            *last = now;
            match next {
                Next::Wait => {}
                Next::Ask => self.travel(going.to)?,
                Next::There => {
                    say(Said::Note(format!("téléportation du jeu finie en {:.1} s", travel.seconds())));
                    (going.travel, going.travelled) = (None, true);
                }
                Next::Lost => {
                    self.native(n::STOP_PLAYER_TELEPORT, &[])?;
                    return Err("le jeu n'y est pas arrivé en 30 secondes".into());
                }
            }
            return Ok(None);
        }
        let [x, y, z] = going.to;
        let Some((entity, since, far)) = going.held else {
            let from = self.here()?;
            if !going.travelled && flight::across(from, going.to) {
                self.travel(going.to)?;
                going.travel = Some((Travel::default(), now));
                return Ok(None);
            }
            let entity = self.moved()?;
            self.put(going.to)?;
            self.on(n::FREEZE_ENTITY_POSITION, entity, &[1])?;
            going.held = Some((entity, now, flight::across(from, going.to)));
            return Ok(None);
        };
        let ground = self.ground([x, y, if going.seeks { 1000.0 } else { z + 2.0 }]);
        if !flight::landed(ground.is_some(), far || going.travelled, since.elapsed()) {
            return Ok(None);
        }
        let stood = match ground {
            Some(g) if going.seeks => self.put([x, y, g + 0.2]),
            _ => Ok(()),
        };
        // Let go whatever came of it, but for the flight.
        self.on(n::FREEZE_ENTITY_POSITION, entity, &[u64::from(is_on(Toggle::Fly))])?;
        stood?;
        Ok(Some(match ground {
            Some(g) => format!("arrivé en ({x:.0}, {y:.0}), sol à {g:.1}"),
            None => format!("arrivé en ({x:.0}, {y:.0}), mais le sol n'est pas connu"),
        }))
    }

    /// The function the game's vehicle cheats call with a model's key: the same one in two of them at least.
    pub fn spawn_function(&self) -> Result<usize, String> {
        let table = self.need(Site::CheatTable)?;
        let mut targets = (0..places::CHEATS).filter_map(|i| {
            let handler = mem::read_u64(table + i * 8).map(|h| h as usize).filter(|h| self.inside(*h))?;
            spawn_target(&mem::read(handler)?, handler)
        });
        let why = "la fonction du jeu qui fait apparaître un véhicule n'a pas été trouvée";
        let first = targets.next().filter(|t| self.inside(*t)).ok_or(why)?;
        let others: Vec<usize> = targets.collect();
        (!others.is_empty() && others.iter().all(|t| *t == first)).then_some(first).ok_or_else(|| why.into())
    }

    /// Where the spawned vehicle is read, found once in the game's code; all of it inside the game, or nothing.
    fn spawned_places(&self) -> Option<SpawnedPlaces> {
        *self.spawned.get_or_init(|| {
            let read = |at: usize, n: usize| {
                let mut b = vec![0; n];
                mem::read_into(at, &mut b).then_some(b)
            };
            let closest = self.base + self.natives.find(n::GET_CLOSEST_VEHICLE)? as usize;
            spawned_places(read, self.spawn_function().ok()?, closest).filter(|p| [p.id, p.entity_of, p.reference_of].iter().all(|at| self.inside(*at)))
        })
    }

    /// The vehicle the game's spawn made, as a script sees it, once it is another than the one `before`.
    unsafe fn spawned_car(&self, before: Option<u32>) -> Option<[u64; 2]> {
        let p = self.spawned_places()?;
        let id = mem::read_u32(p.id)?;
        if id & NO_SPAWNED == NO_SPAWNED || Some(id) == before {
            return None;
        }
        // As the game's spawn calls it on this thread; it answers 0 for an id with no entity.
        let entity = std::mem::transmute::<usize, unsafe extern "win64" fn(u32) -> usize>(p.entity_of)(id);
        // The entity must be the one with this id.
        if entity < 0x1_0000 || mem::read_u32(entity.checked_add(places::ENTITY_ID_AT)?) != Some(id) {
            return None;
        }
        #[repr(C, align(16))]
        struct Two([u64; 2]);
        let mut slots = Two([0; 2]);
        // As the game's vehicle search calls it: the entity, where its two slots go, and 2 (made when there is none).
        std::mem::transmute::<usize, unsafe extern "win64" fn(usize, *mut [u64; 2], u32)>(p.reference_of)(entity, &mut slots.0, 2);
        (slots.0 != [0, 0]).then_some(slots.0)
    }

    /// Stands a vehicle on the ground so far ahead of the player, facing the player's way.
    unsafe fn stand(&self, car: [u64; 2], ahead: f32) -> Result<[f32; 3], String> {
        let here = self.here()?;
        let way = self.forward().ok_or("la direction du joueur ne se lit pas")?;
        let flat = (way[0] * way[0] + way[1] * way[1]).sqrt();
        if !(flat > 0.1) {
            return Err("la direction du joueur ne se lit pas".into());
        }
        let to = [here[0] + way[0] / flat * ahead, here[1] + way[1] / flat * ahead, here[2] + 0.5];
        let [a, b] = slots(to);
        self.on(n::SET_ENTITY_COORDS, car, &[a, b, 0, 0, 0, 0, 0])?;
        let [p0, p1] = self.player()?;
        if let Ok(heading) = self.native(n::GET_ENTITY_HEADING, &[p0, p1]) {
            let _ = self.on(n::SET_ENTITY_HEADING, car, &[heading[0] & 0xFFFF_FFFF]);
        }
        self.on(n::SET_VEHICLE_ON_GROUND_PROPERLY, car, &[0, 0, 0])?;
        Ok(to)
    }

    unsafe fn spawn(&self, state: &mut State, update: u64) {
        let Some(s) = &mut state.spawn else { return };
        if let Some(called) = s.called {
            if !s.placed {
                if let Some(car) = self.spawned_car(s.before) {
                    s.placed = true;
                    match crate::data::ahead(s.key).filter(|_| !s.was_in) {
                        Some(ahead) => match self.stand(car, ahead) {
                            Ok(to) => say(Said::Done(format!("véhicule posé devant toi ({:.0}, {:.0}, {:.0})", to[0], to[1], to[2]))),
                            Err(why) => say(Said::Failed(format!("le véhicule est là, mais n'a pas pu être posé au sol : {why}"))),
                        },
                        None => say(Said::Note("véhicule laissé où le jeu l'a mis (bateau, avion, train, ou tu étais déjà dans un véhicule)".into())),
                    }
                }
            }
            let waited = update - called;
            if waited >= SPAWN_LOOKED_FOR || s.placed && waited >= SPAWN_SETTLES {
                if !s.placed {
                    say(Said::Note("le véhicule apparu n'a pas été retrouvé : il reste où le jeu l'a mis".into()));
                }
                let _ = self.native(n::SET_MODEL_AS_NO_LONGER_NEEDED, &[s.key]);
                state.spawn = None;
            }
            return;
        }
        let done = match self.native(n::HAS_MODEL_LOADED, &[s.key]) {
            Ok(out) if out[0] as u32 != 0 => self.spawn_function().map(|f| {
                s.before = self.spawned_places().and_then(|p| mem::read_u32(p.id));
                s.was_in = self.vehicle().is_ok();
                std::mem::transmute::<usize, unsafe extern "win64" fn(u64)>(f)(s.key);
                s.called = Some(update);
            }),
            Ok(_) if update - s.asked.0 < MODEL_UPDATES || s.asked.1.elapsed() < MODEL_TIME => return,
            Ok(_) => Err("le jeu n'a pas chargé ce véhicule en 30 secondes".into()),
            Err(why) => Err(why),
        };
        match done {
            Ok(()) => say(Said::Done("véhicule demandé au jeu".into())),
            Err(why) => {
                let _ = self.native(n::SET_MODEL_AS_NO_LONGER_NEEDED, &[s.key]);
                state.spawn = None;
                say(Said::Failed(why));
            }
        }
    }
}

#[cfg(test)]
mod tests;
