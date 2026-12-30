//! The Friends panel of the home screen: the player's Discord friends who also
//! use the launcher, whether they are online, in game and since when, what
//! they are doing, and how many achievements they have.
//!
//! The data comes from the Discord Social SDK ([`crate::discord_sdk`]), once
//! the player has linked his Discord account in the launcher: the SDK gives
//! the friends list with each friend's online status, and each friend's
//! activity for this application only (the one [`crate::discord`] sends from
//! his own launcher). Without the SDK's file the account is never linked.
//!
//! What the page gets, as `window.host(msg)`:
//!
//! ```json
//! {"type":"friends","state":"off"|"unlinked"|"unavailable"|"ok","items":[…]}
//! ```
//!
//! where each item is an [`Item`]. `off`: the Discord activity is turned off
//! (`display.discord` is not "1"), the panel is not shown and nothing is asked
//! of any source. `unlinked`: the activity is on but the account is not
//! linked. `unavailable`: linked, but Discord cannot be reached (not running).
//! `ok`: the list, sorted by [`sort`], maybe empty.
//!
//! Privacy comes first: a friend's details are read only when the player has
//! turned the Discord activity on and linked his account, they are kept in
//! memory only, and nothing about them is written anywhere.

use serde::Serialize;
use serde_json::{json, Value};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// The longest text kept from a friend's activity: Discord's own limit.
const TEXT_MOST: usize = 128;
/// The largest achievement count believed: anything above is not ours.
const COUNT_MOST: u32 = 1000;
/// The only place an avatar may come from: Discord's own image server.
const AVATAR_HOST: &str = "https://cdn.discordapp.com/";

/// What the panel can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The Discord activity is turned off: no panel at all.
    Off,
    /// The activity is on, the Discord account is not linked.
    Unlinked,
    /// Linked, but Discord cannot be reached (not running, or refusing).
    Unavailable,
    /// Linked and reached: the list.
    Ok,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            State::Off => "off",
            State::Unlinked => "unlinked",
            State::Unavailable => "unavailable",
            State::Ok => "ok",
        }
    }
}

/// Our application's activity on a friend's profile, as the SDK gives it: the
/// texts and the start time his own launcher sent (see [`crate::discord::activity`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Activity {
    pub details: Option<String>,
    pub state: Option<String>,
    /// `timestamps.start`, in Unix seconds.
    pub start: Option<u64>,
    /// The online session he is in: how many are there, how many it takes.
    pub party: Option<(u32, u32)>,
}

/// One friend as the SDK gives him.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Friend {
    /// The Discord user id (a number too large for the page's numbers, so a text).
    pub id: String,
    /// The name he shows on Discord.
    pub name: String,
    /// His avatar's address on Discord's image server, when he has one.
    pub avatar: Option<String>,
    /// Online, idle or busy: anything but offline.
    pub online: bool,
    /// His activity in this application, when he has the launcher open.
    pub activity: Option<Activity>,
    /// When he was last seen online, when something remembers it.
    pub last_seen: Option<u64>,
}

/// One line of the panel, as the page reads it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// An address on Discord's image server, or null: the page draws the
    /// name's initial in a circle in either case for now.
    pub avatar: Option<String>,
    pub online: bool,
    /// In the game: an activity of ours with a start time.
    pub playing: bool,
    /// When the game started, in Unix seconds; the page counts the time from it.
    pub since: Option<u64>,
    /// What he is doing, in his own language, as his launcher wrote it.
    pub details: Option<String>,
    pub achievements: Option<u32>,
    pub achievements_total: Option<u32>,
    pub last_seen: Option<u64>,
    /// `[players, most]` of the online session he is in, left out without one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub party: Option<(u32, u32)>,
}

/// A text kept from a friend's activity: trimmed, cut to 128 characters on a
/// character boundary, none when empty.
fn text(t: Option<&str>) -> Option<String> {
    let cut: String = t?.trim().chars().take(TEXT_MOST).collect();
    let cut = cut.trim_end();
    (!cut.is_empty()).then(|| cut.to_string())
}

/// The achievements in an activity's `state`, as [`crate::discord`] writes it
/// in each language ("12/55 succès", "12/55 achievements", "12/55 logros"),
/// with anything after a " · " left aside. None for anything else.
pub fn achievements(state: &str) -> Option<(u32, u32)> {
    let first = state.split('·').next()?.trim();
    let (count, word) = first.split_once(' ')?;
    if !["succès", "achievements", "logros"].contains(&word.trim()) {
        return None;
    }
    let (n, total) = count.split_once('/')?;
    let digits = |s: &str| (!s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u32>().ok()).flatten();
    let (n, total) = (digits(n)?, digits(total)?);
    (total > 0 && total <= COUNT_MOST && n <= total).then_some((n, total))
}

/// The line for one friend. An activity counts only while he is online; he is
/// in the game when it has a start time, since that time.
pub fn item(f: &Friend) -> Item {
    let a = f.activity.as_ref().filter(|_| f.online);
    let since = a.and_then(|a| a.start).filter(|&t| t > 0);
    let count = a.and_then(|a| a.state.as_deref()).and_then(achievements);
    let name = text(Some(&f.name)).unwrap_or_else(|| f.id.clone());
    let avatar = f.avatar.as_ref().map(|u| u.trim()).filter(|u| u.starts_with(AVATAR_HOST) && u.len() <= 512 && !u.contains(['"', '\'', '<', '>', ' '])).map(str::to_string);
    Item {
        id: f.id.clone(),
        name,
        avatar,
        online: f.online,
        playing: since.is_some(),
        since,
        details: a.and_then(|a| text(a.details.as_deref())),
        achievements: count.map(|c| c.0),
        achievements_total: count.map(|c| c.1),
        last_seen: f.last_seen.filter(|_| !f.online),
        party: a.and_then(|a| a.party).filter(|&(n, most)| n >= 1 && n <= most && most <= 64),
    }
}

/// The panel's order: in the game first, the longest session first; then
/// online; then offline; each group by name.
pub fn sort(items: &mut [Item]) {
    let rank = |i: &Item| if i.playing { 0 } else if i.online { 1 } else { 2 };
    let by_name = |a: &Item, b: &Item| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id));
    items.sort_by(|a, b| {
        rank(a).cmp(&rank(b)).then_with(|| match (a.playing, a.since, b.since) {
            // An earlier start is a longer session.
            (true, Some(x), Some(y)) => x.cmp(&y),
            (true, Some(_), None) => Ordering::Less,
            (true, None, Some(_)) => Ordering::Greater,
            _ => Ordering::Equal,
        })
        .then_with(|| by_name(a, b))
    });
}

/// Where the friends come from: the Social SDK's snapshot
/// ([`crate::discord_sdk::SdkSource`]). It is asked only while the Discord
/// activity is on.
pub trait Source {
    /// Linked or not, Discord reached or not.
    fn state(&self) -> State;
    /// The friends, read only when [`Source::state`] says `Ok`.
    fn list(&self) -> Vec<Friend>;
}

/// The message for the page. With the Discord activity off the source is not
/// asked anything at all.
pub fn message(discord_on: bool, src: &dyn Source) -> Value {
    let state = if discord_on { src.state() } else { State::Off };
    let mut items: Vec<Item> = if state == State::Ok { src.list().iter().map(item).collect() } else { Vec::new() };
    sort(&mut items);
    json!({ "type": "friends", "state": state.word(), "items": items })
}

/// The message as the settings make it (`display.discord` = "1" turns the
/// activity on), from the Social SDK's snapshot: not linked while its thread
/// does not run (no SDK file, or no account linked yet).
pub fn current(display: &BTreeMap<String, String>) -> Value {
    message(display.get("discord").map(|v| v.trim()) == Some("1"), &crate::discord_sdk::SdkSource)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discord::{activity, Game, View, ACHIEVEMENTS_TOTAL as TOTAL};
    use std::cell::Cell;

    /// What a friend's launcher sends, made by the same code as ours.
    fn sent(lang: &str, unlocked: Option<u32>, started: u64) -> Activity {
        let a = activity(&View { lang: lang.into(), game: Some(Game { engine: "Larp".into(), console: "series-x".into(), started, unlocked, story: None }), warming: false, art: None, party: None });
        Activity { details: Some(a.details), state: a.state, start: a.start, party: None }
    }

    fn friend(id: &str, name: &str, online: bool, activity: Option<Activity>) -> Friend {
        Friend { id: id.into(), name: name.into(), avatar: None, online, activity, last_seen: None }
    }

    #[test]
    fn the_achievements_are_read_back_in_the_three_languages() {
        for lang in ["fr", "en", "es"] {
            let a = sent(lang, Some(12), 1_765_800_000);
            assert_eq!(achievements(a.state.as_deref().unwrap()), Some((12, TOTAL)), "{lang}");
        }
        assert_eq!(achievements("0/55 succès"), Some((0, 55)));
        assert_eq!(achievements("  42/55 logros · 63 % histoire "), Some((42, 55)));
    }

    #[test]
    fn anything_else_in_the_state_leaves_the_numbers_out_without_a_panic() {
        for bad in ["", " ", "12/55", "12 succès", "/55 succès", "12/ succès", "a/55 succès", "12/55 trophées", "56/55 succès", "1/0 succès", "-1/55 succès", "99999/99999 succès", "1/2000 succès", "·", "12/55/3 succès", "½/55 succès", "１２/55 succès"] {
            assert_eq!(achievements(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_friend_in_game_is_playing_since_his_start_with_his_details_and_count() {
        for (lang, details) in [("fr", "En jeu · Larp · Series X"), ("en", "Playing · Larp · Series X"), ("es", "Jugando · Larp · Series X")] {
            let i = item(&friend("1", "Mathis", true, Some(sent(lang, Some(12), 1_765_800_000))));
            assert_eq!(
                i,
                Item { id: "1".into(), name: "Mathis".into(), avatar: None, online: true, playing: true, since: Some(1_765_800_000), details: Some(details.into()), achievements: Some(12), achievements_total: Some(55), last_seen: None, party: None }
            );
        }
    }

    #[test]
    fn missing_parts_leave_their_fields_out() {
        // In the launcher: no start, so not playing.
        let launcher = Activity { details: Some("Dans le launcher".into()), state: None, start: None, party: None };
        let i = item(&friend("2", "Kaylan", true, Some(launcher)));
        assert_eq!((i.playing, i.since, i.details.as_deref(), i.achievements), (false, None, Some("Dans le launcher"), None));
        // In game without a count kept, and with empty or garbage texts.
        let i = item(&friend("3", "Sofiane", true, Some(Activity { details: Some("   ".into()), state: Some("\u{0}garbage".into()), start: Some(5), party: None })));
        assert_eq!((i.playing, i.since, i.details, i.achievements, i.achievements_total), (true, Some(5), None, None, None));
        // A start of zero is no start.
        assert!(!item(&friend("4", "Z", true, Some(Activity { start: Some(0), ..Activity::default() }))).playing);
        // Online without any activity of ours.
        let i = item(&friend("5", "Léa", true, None));
        assert_eq!((i.online, i.playing, i.details), (true, false, None));
        // A very long text is cut to Discord's limit.
        let i = item(&friend("6", "L", true, Some(Activity { details: Some("é".repeat(300)), ..Activity::default() })));
        assert_eq!(i.details.unwrap().chars().count(), 128);
    }

    #[test]
    fn offline_an_activity_is_not_believed_and_last_seen_is_kept() {
        let f = Friend { last_seen: Some(1_765_000_000), ..friend("7", "Sofiane", false, Some(sent("fr", Some(1), 1_765_800_000))) };
        let i = item(&f);
        assert_eq!((i.online, i.playing, i.since, i.details, i.achievements, i.last_seen), (false, false, None, None, None, Some(1_765_000_000)));
        // Online, a last time seen means nothing.
        assert_eq!(item(&Friend { last_seen: Some(5), ..friend("8", "A", true, None) }).last_seen, None);
    }

    #[test]
    fn a_friends_session_is_told_only_while_he_is_online_and_when_its_size_makes_sense() {
        let with = |online, party| item(&friend("1", "A", online, Some(Activity { start: Some(5), party: Some(party), ..Activity::default() }))).party;
        assert_eq!((with(true, (1, 2)), with(true, (2, 2)), with(false, (1, 2))), (Some((1, 2)), Some((2, 2)), None));
        assert_eq!((with(true, (0, 2)), with(true, (3, 2)), with(true, (1, 900))), (None, None, None));
        assert_eq!(serde_json::to_value(item(&friend("1", "A", true, Some(Activity { party: Some((1, 4)), ..Activity::default() })))).unwrap()["party"], json!([1, 4]));
    }

    #[test]
    fn a_name_is_trimmed_and_an_empty_one_is_the_id_and_only_discords_avatars_are_kept() {
        assert_eq!(item(&friend("9", "  Tom  ", true, None)).name, "Tom");
        assert_eq!(item(&friend("123456789012345678", " ", true, None)).name, "123456789012345678");
        let with = |u: &str| item(&Friend { avatar: Some(u.into()), ..friend("1", "A", true, None) }).avatar;
        assert_eq!(with("https://cdn.discordapp.com/avatars/1/abc.png").as_deref(), Some("https://cdn.discordapp.com/avatars/1/abc.png"));
        for bad in ["", "http://cdn.discordapp.com/a.png", "https://example.com/a.png", "https://cdn.discordapp.com.evil.com/a.png", "file:///C:/a.png", "https://cdn.discordapp.com/a\".png"] {
            assert_eq!(with(bad), None, "{bad}");
        }
    }

    #[test]
    fn playing_first_longest_session_first_then_online_then_offline_by_name() {
        let play = |id: &str, name: &str, start: u64| friend(id, name, true, Some(Activity { start: Some(start), ..Activity::default() }));
        let mut items: Vec<Item> = [
            friend("a", "zoé", false, None),
            friend("b", "Bob", true, None),
            play("c", "Carl", 300),
            friend("d", "alice", false, None),
            play("e", "Eve", 100),
            friend("f", "Abel", true, Some(Activity { details: Some("Dans le launcher".into()), ..Activity::default() })),
            play("g", "Gus", 200),
        ]
        .iter()
        .map(item)
        .collect();
        sort(&mut items);
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Eve", "Gus", "Carl", "Abel", "Bob", "alice", "zoé"]);
    }

    #[test]
    fn the_message_and_an_item_have_the_shape_the_page_reads() {
        let i = item(&Friend { last_seen: Some(9), ..friend("1", "Sofiane", false, None) });
        assert_eq!(
            serde_json::to_value(&i).unwrap(),
            json!({"id": "1", "name": "Sofiane", "avatar": null, "online": false, "playing": false, "since": null, "details": null, "achievements": null, "achievements_total": null, "last_seen": 9})
        );
        struct Two;
        impl Source for Two {
            fn state(&self) -> State {
                State::Ok
            }
            fn list(&self) -> Vec<Friend> {
                vec![friend("1", "Bob", true, None), friend("2", "Ann", true, Some(Activity { start: Some(7), state: Some("3/55 achievements".into()), ..Activity::default() }))]
            }
        }
        let m = message(true, &Two);
        assert_eq!((m["type"].as_str(), m["state"].as_str()), (Some("friends"), Some("ok")));
        assert_eq!(m["items"][0], json!({"id": "2", "name": "Ann", "avatar": null, "online": true, "playing": true, "since": 7, "details": null, "achievements": 3, "achievements_total": 55, "last_seen": null}));
        assert_eq!(m["items"][1]["name"], "Bob");
        assert_eq!(m.as_object().unwrap().len(), 3);
    }

    #[test]
    fn with_the_activity_off_the_source_is_not_asked_and_other_states_carry_no_one() {
        struct Counted(Cell<u32>, State);
        impl Source for Counted {
            fn state(&self) -> State {
                self.0.set(self.0.get() + 1);
                self.1
            }
            fn list(&self) -> Vec<Friend> {
                self.0.set(self.0.get() + 100);
                vec![friend("1", "Bob", true, None)]
            }
        }
        let off = Counted(Cell::new(0), State::Ok);
        assert_eq!(message(false, &off), json!({"type": "friends", "state": "off", "items": []}));
        assert_eq!(off.0.get(), 0);
        for st in [State::Unlinked, State::Unavailable] {
            let src = Counted(Cell::new(0), st);
            assert_eq!(message(true, &src), json!({"type": "friends", "state": st.word(), "items": []}));
            assert_eq!(src.0.get(), 1, "the list is not read");
        }
    }

    #[test]
    fn the_settings_say_off_or_unlinked() {
        let d = |v: Option<&str>| v.map(|v| ("discord".to_string(), v.to_string())).into_iter().collect::<BTreeMap<_, _>>();
        assert_eq!(current(&d(None)), json!({"type": "friends", "state": "off", "items": []}));
        assert_eq!(current(&d(Some("0")))["state"], "off");
        assert_eq!(current(&d(Some("yes")))["state"], "off");
        assert_eq!(current(&d(Some("1"))), json!({"type": "friends", "state": "unlinked", "items": []}));
        assert_eq!(current(&d(Some(" 1 ")))["state"], "unlinked");
    }
}
