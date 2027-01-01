//! The reckoning of the free flight and of a teleport: which way, and when it is over. Nothing of the game here.
//!
//! After Mandy 2.2.6 `apps/leonida/src/game_actions/flight.rs` (GPL-3.0-or-later), whose flight follows ViceHook's menu
//! (MIT, (c) 2026 Ethan Aldrich).

use std::time::Duration;

/// Which way the player asks to go, each from -1 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wish {
    pub ahead: f32,
    pub right: f32,
    pub up: f32,
    pub faster: bool,
}

/// Metres a second, and with Faster held; the longest step, in seconds, so that a pause throws nobody far.
const SPEED: f32 = 15.0;
const FASTER: f32 = 60.0;
pub const STEP: f32 = 0.1;

/// Where a flight from `here`, seen from `camera`, is after `seconds`; none when nothing is asked.
pub fn flown(here: [f32; 3], camera: [f32; 3], wish: Wish, seconds: f32) -> Option<[f32; 3]> {
    if (wish.ahead, wish.right, wish.up) == (0.0, 0.0, 0.0) || seconds <= 0.0 {
        return None;
    }
    let look: [f32; 3] = std::array::from_fn(|i| here[i] - camera[i]);
    let flat = look[0].hypot(look[1]);
    let far = flat.hypot(look[2]);
    let mut way = [0.0, 0.0, wish.up];
    // A camera in the player's eyes or right above says no way: up and down only.
    if far > 0.05 && flat > 0.01 {
        for (w, l) in way.iter_mut().zip(look) {
            *w += l / far * wish.ahead;
        }
        way[0] += look[1] / flat * wish.right;
        way[1] -= look[0] / flat * wish.right;
    }
    let len = way.iter().map(|w| w * w).sum::<f32>().sqrt();
    if len <= 0.0 {
        return None;
    }
    // Two ways at once are not faster than one.
    let step = if wish.faster { FASTER } else { SPEED } * seconds.min(STEP) * len.min(1.0) / len;
    Some(std::array::from_fn(|i| here[i] + way[i] * step))
}

/// Farther than this along the ground, the game's own teleport takes the player: to set a far place from its update
/// hung or stopped the game now and then (Mandy 2.2.6).
const ACROSS: f32 = 150.0;

pub fn away(from: [f32; 3], to: [f32; 3]) -> f32 {
    (from[0] - to[0]).hypot(from[1] - to[1])
}

pub fn across(from: [f32; 3], to: [f32; 3]) -> bool {
    away(from, to) > ACROSS
}

const GROUND_WAIT: Duration = Duration::from_secs(8);
const FAR_WAIT: Duration = Duration::from_millis(700);

/// Whether a player held at the new place since `waited` is let go: the ground is there, or it never will be.
pub fn landed(ground: bool, far: bool, waited: Duration) -> bool {
    waited >= GROUND_WAIT || ground && (!far || waited >= FAR_WAIT)
}

/// The game's own teleport, under way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Travel {
    took: Duration,
    asked: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Wait,
    Ask,
    There,
    Lost,
}

impl Travel {
    const LONGEST: Duration = Duration::from_secs(30);
    const AGAIN: Duration = Duration::from_secs(2);
    const NEAR: f32 = 15.0;

    /// `active`: the game says it is under way; `away`: how far from the place the player is; `step`: since last time.
    pub fn next(&mut self, active: bool, away: f32, step: Duration) -> Next {
        self.took += step.min(Duration::from_millis(250));
        let there = away <= Self::NEAR;
        if self.took >= Self::LONGEST {
            return if there { Next::There } else { Next::Lost };
        }
        // (While it is under way the player can be at the place and be put back again.)
        if active {
            return Next::Wait;
        }
        if there {
            return Next::There;
        }
        if self.took - self.asked < Self::AGAIN {
            return Next::Wait;
        }
        self.asked = self.took;
        Next::Ask
    }

    pub fn seconds(&self) -> f32 {
        self.took.as_secs_f32()
    }
}

/// The heading in radians of a forward axis, 0 to the north, growing to the west.
pub fn heading(forward: [f32; 3]) -> f32 {
    (0.0 - forward[0]).atan2(forward[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Option<[f32; 3]>, b: [f32; 3]) -> bool {
        a.is_some_and(|a| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-3))
    }

    #[test]
    fn a_flight_goes_the_way_the_camera_looks() {
        let (here, cam) = ([10.0, 10.0, 5.0], [10.0, 5.0, 5.0]);
        let go = |ahead, right, up, faster| flown(here, cam, Wish { ahead, right, up, faster }, 0.1);
        assert!(near(go(1.0, 0.0, 0.0, false), [10.0, 11.5, 5.0]));
        assert!(near(go(-1.0, 0.0, 0.0, true), [10.0, 4.0, 5.0]));
        assert!(near(go(0.0, 1.0, 0.0, false), [11.5, 10.0, 5.0]), "the right of the north is the east");
        assert!(near(go(0.0, 0.0, -1.0, false), [10.0, 10.0, 3.5]));
        let both = go(1.0, 1.0, 0.0, false).unwrap();
        assert!((away(here, both) - 1.5).abs() < 1.0e-3);
        assert_eq!(go(0.0, 0.0, 0.0, true), None);
        // A long pause is one step; a camera right above gives up and down only.
        assert!(near(flown(here, cam, Wish { ahead: 1.0, ..Wish::default() }, 60.0), [10.0, 11.5, 5.0]));
        assert_eq!(flown(here, [10.0, 10.0, 9.0], Wish { ahead: 1.0, ..Wish::default() }, 0.1), None);
    }

    #[test]
    fn a_far_teleport_is_over_when_the_game_says_so_and_the_player_is_there() {
        let ms = Duration::from_millis;
        let mut t = Travel::default();
        assert_eq!([(false, 4800.0), (true, 4800.0), (true, 2.0), (true, 4800.0), (false, 3.0)].map(|(on, far)| t.next(on, far, ms(16))), [
            Next::Wait,
            Next::Wait,
            Next::Wait,
            Next::Wait,
            Next::There
        ]);
        // It never begins: asked again every two seconds, then given up.
        let mut t = Travel::default();
        let said: Vec<Next> = (0..120).map(|_| t.next(false, 900.0, ms(250))).collect();
        assert_eq!((said[6], said[7], said[8], said[15], said[119]), (Next::Wait, Next::Ask, Next::Wait, Next::Ask, Next::Lost));
        // A pause of the game is not counted.
        assert_eq!(Travel::default().next(false, 900.0, Duration::from_secs(3600)), Next::Wait);
    }

    #[test]
    fn the_player_is_let_go_on_the_ground_or_after_eight_seconds() {
        let ms = Duration::from_millis;
        assert!(landed(true, false, ms(1)) && !landed(true, true, ms(699)) && landed(true, true, ms(700)));
        assert!(!landed(false, false, ms(7999)) && landed(false, true, ms(8000)));
        assert!(across([0.0; 3], [151.0, 0.0, 0.0]) && !across([0.0; 3], [5.0, 0.0, 900.0]));
        assert!((heading([0.0, 1.0, 0.0])).abs() < 1e-6 && (heading([-1.0, 0.0, 0.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }
}
