//! The game's script functions ("natives"), found by the shape of their handlers: no address written here.
//!
//! A handler takes one call context and first checks its count of arguments (`cmp dword [rcx + 10h], 0`); a negative
//! one sends it to an error block that stores its own 64-bit hash. The hash names the handler; one found at two
//! handlers names neither. The method is Mandy 2.2.6's `crates/leonida-loader/src/natives.rs` (GPL-3.0-or-later), on
//! kylepelham/El1xr's findings (GPL-3.0). The hashes and what each native takes: modpapi/scripthook-vi's native
//! database (CC BY 4.0), as named and called in Mandy 2.2.6 `apps/leonida/src/game_actions.rs` and
//! `game_actions/{effects,flight,peds,world}.rs`.

macro_rules! natives {
    ($($(#[$m:meta])* $name:ident = $hash:literal;)*) => {
        $($(#[$m])* pub const $name: u64 = $hash;)*
        /// All that the menu may call, with their names.
        pub const USED: &[(&str, u64)] = &[$((stringify!($name), $name)),*];
    };
}

// An entity (ped, vehicle) is two slots; a place is two slots (x and y packed, then z); a float is the low 32 bits.
natives! {
    /// () -> Ped
    PLAYER_PED_ID = 0x6471_F11F_F69D_8A77;
    /// (Entity, BOOL) -> Vector3
    GET_ENTITY_COORDS = 0x6C66_0BB2_5792_A0F9;
    /// (Entity, Vector3, BOOL, BOOL, BOOL, BOOL, float): the feet's place
    SET_ENTITY_COORDS = 0xF9F5_FD94_F97B_C258;
    /// (Entity, Vector3, BOOL, BOOL, BOOL, float): the entity's own place
    SET_ENTITY_COORDS_NO_OFFSET = 0x53E2_5C7A_DC65_CCAE;
    /// (0: the player, Vector3, float heading in radians, BOOL with the vehicle, four BOOLs)
    START_PLAYER_TELEPORT = 0xA122_59A4_2077_DD3A;
    IS_PLAYER_TELEPORT_ACTIVE = 0x787C_014A_F7A1_1514;
    STOP_PLAYER_TELEPORT = 0xB99F_E417_F7A7_479E;
    /// (Entity, BOOL)
    SET_ENTITY_INVINCIBLE = 0x3BD9_0347_5A3C_78C9;
    SET_ENTITY_VISIBLE = 0x37B2_7ED0_E86B_4B03;
    FREEZE_ENTITY_POSITION = 0x294E_68AB_8261_0485;
    /// (Entity, BOOL, BOOL, BOOL)
    SET_ENTITY_COLLISION = 0xF6BA_C473_0990_7DF6;
    /// (Ped, BOOL)
    SET_PED_CAN_RAGDOLL = 0xA95A_B1D5_4ED7_C88F;
    SET_EVERYONE_IGNORE_PLAYER = 0x76DA_47AD_CB9C_F589;
    SET_DISABLE_PLAYER_WANTED_LEVEL = 0xC6E0_04E4_798B_2EC7;
    SET_POLICE_IGNORE_PLAYER = 0x3CDC_5451_252F_7504;
    SET_PED_INFINITE_AMMO_CLIP = 0x4943_58BE_0455_E1F9;
    /// (Ped, float)
    RESTORE_PED_STAMINA = 0x7640_5DE0_98A9_7F2F;
    /// (int), () -> int
    SET_MAX_WANTED_LEVEL = 0x11DC_91E6_D75B_42D3;
    GET_MAX_WANTED_LEVEL = 0x1D48_67B5_2FB3_052E;
    /// (Ped), (Ped, int)
    CLEAR_PLAYER_WANTED_LEVEL = 0x6D73_8559_B1B4_6693;
    RAISE_PLAYER_WANTED_LEVEL = 0x88C9_7E5E_37D8_2C5F;
    /// (Ped, BOOL) -> Vehicle
    GET_VEHICLE_PED_IS_USING = 0xE5D1_5782_9F6B_52FE;
    /// (Vehicle)
    SET_VEHICLE_FIXED = 0x562E_51A9_867E_ED7D;
    /// (Vehicle, float)
    SET_VEHICLE_DIRT_LEVEL = 0x116E_A2F5_8A73_CB9F;
    /// (Entity) -> float, (Entity, float)
    GET_ENTITY_HEADING = 0x91D0_AAF8_3DCF_226A;
    SET_ENTITY_HEADING = 0xBA3B_9AE4_30D4_63F9;
    /// Only its handler is read: it leads to how a script gets its reference of a vehicle.
    GET_CLOSEST_VEHICLE = 0xC9BA_E7E4_AD0B_A2FC;
    /// (Vehicle, BOOL, int, BOOL)
    SET_VEHICLE_ON_GROUND_PROPERLY = 0xFE1F_80AD_8D9C_CCDA;
    /// (Vehicle, float, BOOL)
    SET_VEHICLE_FORWARD_SPEED = 0x60ED_0918_0606_D50B;
    /// (model key[, BOOL])
    REQUEST_MODEL = 0x9DB9_03CF_05D7_01C5;
    HAS_MODEL_LOADED = 0x622A_2E49_ED7C_4747;
    SET_MODEL_AS_NO_LONGER_NEEDED = 0xD742_B065_B526_9106;
    IS_MODEL_IN_CDIMAGE = 0x8E93_0071_290C_4928;
    IS_MODEL_A_VEHICLE = 0xD218_24F5_CAB0_9D98;
    IS_WAYPOINT_ACTIVE = 0x3954_A11B_DFD4_E440;
    /// () -> Vector3
    GET_WAYPOINT_COORDS = 0x3C08_78C4_D64C_F2F8;
    /// (Vector3, Vector3* ground, Vector3* normal) -> BOOL
    GET_GROUND_Z = 0x9CE6_1954_D5D6_3565;
    /// () -> Vector3
    GET_GAMEPLAY_CAM_COORD = 0xF467_A691_A6AC_DFDF;
    /// (float)
    SET_TIME_SCALE = 0xAF7A_B7A9_697D_509F;
}

pub fn name_of(hash: u64) -> &'static str {
    USED.iter().find(|(_, h)| *h == hash).map_or("?", |(n, _)| n)
}

const COUNT_CHECK: [u8; 4] = [0x83, 0x79, 0x10, 0x00];
/// How far into its function a handler's check may lie.
const MOST_BEFORE: u32 = 0x20;

#[derive(Clone, Debug, Default)]
pub struct Natives {
    list: Vec<(u64, u32)>,
}

impl Natives {
    pub fn of(mut list: Vec<(u64, u32)>) -> Natives {
        list.sort_unstable();
        Natives { list }
    }

    /// The handler's offset in the image.
    pub fn find(&self, hash: u64) -> Option<u32> {
        self.list.binary_search_by_key(&hash, |e| e.0).ok().map(|i| self.list[i].1)
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

/// The hash an error block stores: `mov rax, [r]`; `mov r2, imm64`; `mov [rax], r2`.
fn error_hash(block: &[u8]) -> Option<u64> {
    let b = block.get(..16)?;
    let load = b[..2] == [0x48, 0x8B] && b[2] & 0xF8 == 0 && !matches!(b[2], 4 | 5);
    let movabs = b[3] == 0x48 && (0xB8..=0xBF).contains(&b[4]);
    let store = b[13..15] == [0x48, 0x89] && b[15] & 0xC7 == 0 && b[15] >> 3 == b[4].wrapping_sub(0xB8);
    (load && movabs && store).then(|| u64::from_le_bytes(b[5..13].try_into().unwrap()))
}

/// Where the `js` within ten bytes after a check at `at` goes.
fn error_target(code: &[u8], at: usize) -> Option<usize> {
    let tail = code.get(at + 4..at + 14)?;
    for k in 0..tail.len() {
        if tail[k] == 0x78 {
            return (at + 4 + k + 2).checked_add_signed(*tail.get(k + 1)? as i8 as isize);
        }
        if tail[k] == 0x0F && tail.get(k + 1) == Some(&0x88) {
            let rel = i32::from_le_bytes(tail.get(k + 2..k + 6)?.try_into().ok()?);
            return (at + 4 + k + 6).checked_add_signed(rel as isize);
        }
    }
    None
}

/// The functions of an unwind table (`.pdata`), as (begin, end), sorted.
pub fn functions_of(pdata: &[u8]) -> Vec<(u32, u32)> {
    let word = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap());
    let mut f: Vec<_> = pdata.chunks_exact(12).map(|e| (word(&e[..4]), word(&e[4..8]))).filter(|(a, b)| a < b).collect();
    f.sort_unstable();
    f
}

fn function_start(functions: &[(u32, u32)], rva: u32) -> Option<u32> {
    let (begin, end) = functions[functions.partition_point(|f| f.0 <= rva).checked_sub(1)?];
    (rva < end).then_some(begin)
}

/// The natives of an image, from its code (offset, bytes) and its functions.
pub fn scan(code: &[(usize, Vec<u8>)], functions: &[(u32, u32)]) -> Natives {
    let mut found: Vec<(u64, u32)> = Vec::new();
    for (start, bytes) in code {
        let mut from = 0;
        while let Some(k) = bytes.get(from..).and_then(|rest| rest.windows(4).position(|w| w == COUNT_CHECK)) {
            let at = from + k;
            from = at + 1;
            let hash = error_target(bytes, at).and_then(|t| bytes.get(t..)).and_then(error_hash);
            let (Some(hash), Ok(rva)) = (hash, u32::try_from(start + at)) else { continue };
            if let Some(begin) = function_start(functions, rva).filter(|b| rva - b <= MOST_BEFORE) {
                found.push((hash, begin));
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    Natives { list: found.chunk_by(|a, b| a.0 == b.0).filter(|g| g.len() == 1).map(|g| g[0]).collect() }
}

const SLOTS: usize = 32;

/// What a handler is given: the arguments, where its results go, and the count.
#[repr(C)]
struct Context {
    args: *mut u64,
    ret: *mut u64,
    count: i32,
    rest: [u32; 23],
}

#[repr(C, align(16))]
struct Slots([u64; SLOTS]);

/// Calls the handler at `entry`; its first four result slots.
///
/// # Safety
/// `entry` is a native's handler, called where the game runs its own cheats, with what that native takes.
pub unsafe fn call(entry: usize, args: &[u64]) -> [u64; 4] {
    let mut slots = Slots([0; SLOTS]);
    let n = args.len().min(SLOTS);
    slots.0[..n].copy_from_slice(&args[..n]);
    let mut ret = Slots([0; SLOTS]);
    let mut context = Context { args: slots.0.as_mut_ptr(), ret: ret.0.as_mut_ptr(), count: n as i32, rest: [0; 23] };
    let handler: unsafe extern "win64" fn(*mut Context) = std::mem::transmute(entry);
    handler(&mut context);
    [ret.0[0], ret.0[1], ret.0[2], ret.0[3]]
}

#[cfg(test)]
pub mod fake {
    //! Handlers of ours that keep what they were given, to see what the menu asks of the game.
    use std::cell::RefCell;
    use std::collections::HashMap;

    thread_local! {
        pub static CALLS: RefCell<Vec<(&'static str, Vec<u64>)>> = const { RefCell::new(Vec::new()) };
        pub static ANSWERS: RefCell<HashMap<u64, [u64; 2]>> = RefCell::new(HashMap::new());
    }

    extern "win64" fn handler<const HASH: u64>(c: *mut super::Context) {
        let args = unsafe { std::slice::from_raw_parts((*c).args, (*c).count as usize) }.to_vec();
        let out = ANSWERS.with(|a| a.borrow().get(&HASH).copied()).unwrap_or_default();
        // The ground is written where the third argument says, as a place.
        if HASH == super::GET_GROUND_Z && out[0] != 0 {
            unsafe { (args[2] as *mut u64).add(1).write(out[1]) };
        }
        CALLS.with(|k| k.borrow_mut().push((super::name_of(HASH), args)));
        unsafe { std::slice::from_raw_parts_mut((*c).ret, 2) }.copy_from_slice(&out);
    }

    macro_rules! all { ($base:expr, $($n:ident)*) => { vec![$((super::$n, (handler::<{ super::$n }> as *const () as usize - $base) as u32)),*] } }

    /// All of `USED`, as offsets from `base` (below this program's code).
    pub fn natives(base: usize) -> super::Natives {
        super::Natives::of(all!(base, PLAYER_PED_ID GET_ENTITY_COORDS SET_ENTITY_COORDS SET_ENTITY_COORDS_NO_OFFSET
            START_PLAYER_TELEPORT IS_PLAYER_TELEPORT_ACTIVE STOP_PLAYER_TELEPORT SET_ENTITY_INVINCIBLE SET_ENTITY_VISIBLE
            FREEZE_ENTITY_POSITION SET_ENTITY_COLLISION SET_PED_CAN_RAGDOLL SET_EVERYONE_IGNORE_PLAYER
            SET_DISABLE_PLAYER_WANTED_LEVEL SET_POLICE_IGNORE_PLAYER SET_PED_INFINITE_AMMO_CLIP RESTORE_PED_STAMINA
            SET_MAX_WANTED_LEVEL GET_MAX_WANTED_LEVEL CLEAR_PLAYER_WANTED_LEVEL RAISE_PLAYER_WANTED_LEVEL
            GET_VEHICLE_PED_IS_USING SET_VEHICLE_FIXED SET_VEHICLE_DIRT_LEVEL SET_VEHICLE_ON_GROUND_PROPERLY
            GET_ENTITY_HEADING SET_ENTITY_HEADING GET_CLOSEST_VEHICLE
            SET_VEHICLE_FORWARD_SPEED REQUEST_MODEL HAS_MODEL_LOADED SET_MODEL_AS_NO_LONGER_NEEDED IS_MODEL_IN_CDIMAGE
            IS_MODEL_A_VEHICLE IS_WAYPOINT_ACTIVE GET_WAYPOINT_COORDS GET_GROUND_Z GET_GAMEPLAY_CAM_COORD SET_TIME_SCALE))
    }

    pub fn anchor() -> usize {
        (handler::<{ super::PLAYER_PED_ID }> as *const () as usize) & !0xFFF_FFFF
    }

    pub fn answer(hash: u64, out: [u64; 2]) {
        ANSWERS.with(|a| a.borrow_mut().insert(hash, out));
    }

    pub fn taken() -> Vec<(&'static str, Vec<u64>)> {
        CALLS.with(|k| std::mem::take(&mut *k.borrow_mut()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A handler as the game's are.
    fn handler(hash: u64, far: bool) -> Vec<u8> {
        let mut code = vec![0x56, 0x57, 0x48, 0x83, 0xEC, 0x28];
        code.extend(COUNT_CHECK);
        code.extend([0x48, 0x89, 0xCE]);
        if far {
            code.extend([0x0F, 0x88, 1, 0, 0, 0]);
        } else {
            code.extend([0x78, 0x01]);
        }
        code.extend([0xC3, 0x48, 0x8B, 0x06, 0x48, 0xB9]);
        code.extend(hash.to_le_bytes());
        code.extend([0x48, 0x89, 0x08, 0xC3]);
        code
    }

    #[test]
    fn a_native_is_named_by_its_hash_and_a_repeated_one_is_left_out() {
        let (mut code, mut functions) = (Vec::new(), Vec::new());
        for (hash, far) in [(0x11, false), (0x22, true), (0x33, false), (0x33, false)] {
            let begin = 0x1000 + code.len() as u32;
            let h = handler(hash, far);
            functions.push((begin, begin + h.len() as u32));
            code.extend(h);
            code.resize(code.len().next_multiple_of(64), 0xCC);
        }
        let n = scan(&[(0x1000, code)], &functions);
        assert_eq!((n.find(0x11), n.find(0x22), n.find(0x33), n.len()), (Some(0x1000), Some(0x1040), None, 2));
    }

    #[test]
    fn no_hash_is_written_twice() {
        let mut all: Vec<u64> = USED.iter().map(|(_, h)| *h).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), USED.len());
        assert_eq!(fake::natives(fake::anchor()).len(), USED.len());
    }

    #[test]
    fn a_call_passes_its_slots_and_gives_its_results() {
        fake::taken();
        fake::answer(GET_ENTITY_COORDS, [7, 9]);
        let base = fake::anchor();
        let at = base + fake::natives(base).find(GET_ENTITY_COORDS).unwrap() as usize;
        assert_eq!(unsafe { call(at, &[1, 2, 3]) }, [7, 9, 0, 0]);
        assert_eq!(fake::taken(), [("GET_ENTITY_COORDS", vec![1, 2, 3])]);
    }
}
