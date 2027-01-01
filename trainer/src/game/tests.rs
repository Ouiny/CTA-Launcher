//! What each thing of the menu asks of the game, against handlers of ours.

use super::*;
use crate::natives::fake;

static ALONE: Mutex<()> = Mutex::new(());

/// A ped of ours: its id and its forward axis, the north.
#[repr(C, align(16))]
struct Ped([u8; 0x100]);

/// A game made of our handlers. (The switches and the queue are the program's: one test at a time.)
struct Made {
    game: Game,
    _alone: MutexGuard<'static, ()>,
}

fn made() -> Made {
    let alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    ON.iter().for_each(|t| t.store(false, Relaxed));
    LOOKING.store(false, Relaxed);
    locked(&QUEUE).clear();
    take_said();
    fake::taken();
    let mut ped = Ped([0; 0x100]);
    ped.0[0x54..0x58].copy_from_slice(&1.0f32.to_le_bytes());
    let ped = Box::leak(Box::new(ped)) as *mut Ped as u64;
    let holder = Box::leak(Box::new(ped)) as *const u64 as usize;
    // Its places are counted from 0 here, its natives from this program's own code.
    let base = fake::anchor();
    let sites = Sites::of(&[(Site::PlayerPed, holder.wrapping_sub(base))]);
    let game = Game::new(base, usize::MAX - base, sites, fake::natives(base), 0);
    fake::ANSWERS.with(|a| a.borrow_mut().clear());
    fake::answer(n::PLAYER_PED_ID, [0xA, 0xB]);
    at([100.0, 200.0, 10.0]);
    Made { game, _alone: alone }
}

fn at(place: [f32; 3]) {
    fake::answer(n::GET_ENTITY_COORDS, slots(place));
}

impl Made {
    /// One turn; what was asked of the game but the questions, and what was said.
    fn turn(&self, update: u64) -> (Vec<(&'static str, Vec<u64>)>, Vec<Said>) {
        fake::taken();
        unsafe { self.game.turn(update) };
        let asks = |name: &str| ["GET_", "IS_", "HAS_", "PLAYER_PED_ID"].iter().any(|q| name.starts_with(q));
        (fake::taken().into_iter().filter(|(name, _)| !asks(name)).collect(), take_said())
    }
}

#[test]
fn a_switch_is_given_kept_up_and_taken_back() {
    let m = made();
    let calls = |update| m.turn(update).0;
    assert!(!m.game.waits(30));
    ask(Cmd::Switch(Toggle::God, true));
    assert!(m.game.waits(1));
    assert_eq!(calls(1), [("SET_ENTITY_INVINCIBLE", vec![0xA, 0xB, 1])]);
    assert!(!m.game.waits(2) && m.game.waits(30));
    assert_eq!((calls(2).len(), calls(30)), (0, vec![("SET_ENTITY_INVINCIBLE", vec![0xA, 0xB, 1])]));
    ask(Cmd::Switch(Toggle::God, false));
    assert_eq!(calls(31), [("SET_ENTITY_INVINCIBLE", vec![0xA, 0xB, 0])]);
    assert_eq!(calls(60), []);
}

#[test]
fn never_wanted_gives_back_the_most_stars_there_were() {
    let m = made();
    fake::answer(n::GET_MAX_WANTED_LEVEL, [5, 0]);
    ask(Cmd::Switch(Toggle::NeverWanted, true));
    assert_eq!(m.turn(1).0, [
        ("SET_DISABLE_PLAYER_WANTED_LEVEL", vec![0xA, 0xB, 1]),
        ("SET_POLICE_IGNORE_PLAYER", vec![0xA, 0xB, 1]),
        ("SET_MAX_WANTED_LEVEL", vec![0]),
        ("CLEAR_PLAYER_WANTED_LEVEL", vec![0xA, 0xB]),
    ]);
    // Ours by now: not taken for the game's.
    fake::answer(n::GET_MAX_WANTED_LEVEL, [0, 0]);
    m.turn(30);
    ask(Cmd::AllOff);
    assert!(m.turn(31).0.contains(&("SET_MAX_WANTED_LEVEL", vec![5])));
}

#[test]
fn a_near_place_is_set_held_and_let_go_on_its_ground() {
    let m = made();
    ask(Cmd::GoTo([110.0, 200.0, 10.0]));
    let [a, b] = slots([110.0, 200.0, 10.0]);
    assert_eq!(m.turn(1).0, [("SET_ENTITY_COORDS", vec![0xA, 0xB, a, b, 0, 0, 0, 1, 0]), ("FREEZE_ENTITY_POSITION", vec![0xA, 0xB, 1])]);
    assert!(m.game.waits(2));
    assert_eq!(m.turn(2).0, []);
    fake::answer(n::GET_GROUND_Z, [1, float(9.0)]);
    let (calls, said) = m.turn(3);
    assert_eq!(calls, [("FREEZE_ENTITY_POSITION", vec![0xA, 0xB, 0])]);
    assert!(matches!(&said[..], [Said::Done(_)]));
    assert!(!m.game.waits(4));
}

#[test]
fn a_far_place_is_gone_to_by_the_game_s_own_teleport() {
    let m = made();
    fake::answer(n::GET_VEHICLE_PED_IS_USING, [7, 8]);
    ask(Cmd::GoTo([5000.0, 200.0, 10.0]));
    let [a, b] = slots([5000.0, 200.0, 10.0]);
    assert_eq!(m.turn(1).0, [("START_PLAYER_TELEPORT", vec![0, a, b, 0, 1, 0, 0, 0, 0])]);
    fake::answer(n::IS_PLAYER_TELEPORT_ACTIVE, [1, 0]);
    assert_eq!(m.turn(2).0, []);
    fake::answer(n::IS_PLAYER_TELEPORT_ACTIVE, [0, 0]);
    at([5001.0, 200.0, 10.0]);
    assert_eq!(m.turn(3).0, []);
    // What is left is a small move, of the vehicle.
    let names: Vec<_> = m.turn(4).0.into_iter().map(|(name, args)| (name, args[0])).collect();
    assert_eq!(names, [("SET_ENTITY_COORDS", 7), ("FREEZE_ENTITY_POSITION", 7)]);
}

#[test]
fn a_waypoint_is_needed_and_forward_is_where_the_player_looks() {
    let m = made();
    ask(Cmd::ToWaypoint);
    assert!(matches!(&m.turn(1).1[..], [Said::Failed(_)]));
    ask(Cmd::Forward(10.0));
    let [a, b] = slots([100.0, 210.0, 10.5]);
    assert_eq!(m.turn(2).0, [("SET_ENTITY_COORDS", vec![0xA, 0xB, a, b, 0, 0, 0, 1, 0])]);
    fake::answer(n::IS_WAYPOINT_ACTIVE, [1, 0]);
    fake::answer(n::GET_WAYPOINT_COORDS, slots([120.0, 210.0, 33.0]));
    ask(Cmd::ToWaypoint);
    let [a, b] = slots([120.0, 210.0, 34.0]);
    assert_eq!(m.turn(3).0[0], ("SET_ENTITY_COORDS", vec![0xA, 0xB, a, b, 0, 0, 0, 1, 0]));
}

#[test]
fn the_flight_moves_the_player_and_lets_go() {
    let m = made();
    fake::answer(n::GET_GAMEPLAY_CAM_COORD, slots([100.0, 195.0, 10.0]));
    wish(Wish { ahead: 1.0, ..Wish::default() });
    ask(Cmd::Switch(Toggle::Fly, true));
    m.turn(1);
    std::thread::sleep(Duration::from_millis(5));
    let (calls, _) = m.turn(2);
    assert_eq!(calls[0], ("FREEZE_ENTITY_POSITION", vec![0xA, 0xB, 1]));
    assert_eq!(calls[1], ("SET_ENTITY_COLLISION", vec![0xA, 0xB, 0, 0, 0]));
    assert_eq!(calls[2].0, "SET_ENTITY_COORDS_NO_OFFSET");
    let to = place([calls[2].1[2], calls[2].1[3], 0, 0]).unwrap();
    assert!(to[1] > 200.0 && to[1] <= 201.5 && to[0] == 100.0, "{to:?}");
    ask(Cmd::Switch(Toggle::Fly, false));
    assert_eq!(m.turn(3).0, [("FREEZE_ENTITY_POSITION", vec![0xA, 0xB, 0]), ("SET_ENTITY_COLLISION", vec![0xA, 0xB, 1, 1, 0])]);
    wish(Wish::default());
}

#[test]
fn what_needs_a_vehicle_or_a_place_not_found_is_refused_by_name() {
    let m = made();
    for cmd in [Cmd::Repair, Cmd::Upright, Cmd::Wash, Cmd::Push(10.0), Cmd::Wanted(2), Cmd::Cheat(2), Cmd::Time(3, 0), Cmd::Weather("rain"), Cmd::WeatherFree, Cmd::Spawn(1)] {
        ask(cmd);
        let (calls, said) = m.turn(1);
        assert!(calls.is_empty() && matches!(&said[..], [Said::Failed(_)]), "{cmd:?}: {calls:?} {said:?}");
    }
    fake::answer(n::GET_VEHICLE_PED_IS_USING, [7, 8]);
    ask(Cmd::Repair);
    assert_eq!(m.turn(2).0, [("SET_VEHICLE_FIXED", vec![7, 8])]);
}

#[test]
fn with_no_player_nothing_is_asked_of_the_game() {
    let mut m = made();
    m.game.sites = Sites::default();
    ask(Cmd::Switch(Toggle::God, true));
    ask(Cmd::Forward(5.0));
    let (calls, said) = m.turn(1);
    assert!(calls.is_empty());
    assert!(matches!(&said[..], [Said::Done(_), Said::Failed(_)]), "{said:?}");
}

#[test]
fn the_speed_is_kept_up_and_a_mark_is_a_line_of_the_log() {
    let m = made();
    ask(Cmd::Speed(0.5));
    assert_eq!(m.turn(1).0, [("SET_TIME_SCALE", vec![float(0.5)])]);
    assert_eq!(m.turn(30).0, [("SET_TIME_SCALE", vec![float(0.5)])]);
    ask(Cmd::AllOff);
    assert_eq!(m.turn(31).0, [("SET_TIME_SCALE", vec![float(1.0)])]);
    assert_eq!(m.turn(60).0, []);
    ask(Cmd::Mark);
    let (_, said) = m.turn(61);
    assert!(matches!(&said[0], Said::Note(l) if l.contains("X 100.0  Y 200.0  Z 10.0") && l.contains("cap 0°")), "{said:?}");
}

#[test]
fn a_vehicle_cheat_names_the_function_it_calls() {
    let mut code = [0u8; 19];
    code[..6].copy_from_slice(&[0x48, 0x83, 0xEC, 0x28, 0x48, 0xB9]);
    code[14] = 0xE8;
    code[15..].copy_from_slice(&(-0x100i32).to_le_bytes());
    assert_eq!(spawn_target(&code, 0x2000), Some(0x1F13));
    code[14] = 0xE9;
    assert_eq!(spawn_target(&code, 0x2000), None);
}
