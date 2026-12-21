//! The controller options the launcher keeps once for every engine: chosen in the page's
//! "Clavier, souris et manette" section, kept in the launcher's settings (`display`, keys
//! `pad_*`), and given at each start to the engine that runs, in its own words.
//!
//! What each engine takes was read in the engines themselves, never guessed:
//! - LarpCity 1.4 (`larp.exe`, larp-hle's settings menu): the start options of its menu's own
//!   file (`menu_style.ini` beside `settings.ini`), each taken from a variable first when the
//!   environment sets it: `controls` `LARP_CONTROLS`, `prompts` `LARP_PROMPTS`, `ds_triggers`
//!   `LARP_DS_TRIGGERS`, `ds_trigger_strength` `LARP_DS_TRIGGER_STRENGTH`, `ds_lightbar`
//!   `LARP_DS_LIGHTBAR`, `ds_haptics` `LARP_DS_HAPTICS`, `haptics_gain` `LARP_HAPTICS_GAIN_DB`.
//! - Vodka 0.8.1 (`vodka.exe`): the DualSense variables only (`LARP_DS_TRIGGERS`, `..._STRENGTH`
//!   with strong, medium and weak, `LARP_DS_HAPTICS`, `LARP_HAPTICS_GAIN_DB` within -24..+24 dB);
//!   its light bar's colours and its prompts' words are not named in it, so nothing is passed for them.
//! - VIctory Bogdy 3.0 (`settings.schema.json`): its settings file, group `controller`:
//!   `ds_triggers` and `ds_haptics` (on, off, auto), `ds_lightbar` (colours or off). Its 3.0
//!   scripts take a game setting from that file only, so the value is written there, through the
//!   same writer as its other settings.
//! - Mandy 2.1.2 (leonida, `apps/leonida/src/run.rs` `menu_choices`): LarpCity's start options
//!   under `LEONIDA_*` names, the same values.
//!
//! A value left at the game's own (the key absent or empty) passes nothing: the engine's menu
//! keeps its say. A value chosen goes before the menu's for that start, as the engines take a
//! variable before their file.

use std::collections::BTreeMap;

/// The options, by their key in the launcher's settings, and the values the page offers
/// (in the words of LarpCity's menu file, which every engine's mapping starts from).
pub const OPTIONS: [(&str, &[&str]); 7] = [
    ("pad_controls", &["pad", "mnk"]),
    ("pad_prompts", &["xbox", "playstation", "keys"]),
    ("pad_triggers", &["1", "0"]),
    ("pad_strength", &["strong", "medium", "weak", "off"]),
    ("pad_haptics", &["1", "0"]),
    ("pad_gain", &["0", "4", "6", "8", "10", "12", "14"]),
    ("pad_lightbar", &["dynamic", "off", "blue", "red", "amber", "magenta", "white"]),
];

/// Where an engine takes an option: a variable at its start, or a key of its settings file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    Env(&'static str),
    File(&'static str),
}

/// Each engine's own place for each option it has; an option an engine has not is not listed.
///
/// Mandy's lines are the hook for the lot that adds that engine: its start passes
/// `env("mandy", &settings.display)` as it passes its other variables (nothing else to plug in;
/// its menu file is the engine's own and left to it, as LarpCity's).
pub const TABLE: &[(&str, &str, Store)] = &[
    ("larp", "pad_controls", Store::Env("LARP_CONTROLS")),
    ("larp", "pad_prompts", Store::Env("LARP_PROMPTS")),
    ("larp", "pad_triggers", Store::Env("LARP_DS_TRIGGERS")),
    ("larp", "pad_strength", Store::Env("LARP_DS_TRIGGER_STRENGTH")),
    ("larp", "pad_haptics", Store::Env("LARP_DS_HAPTICS")),
    ("larp", "pad_gain", Store::Env("LARP_HAPTICS_GAIN_DB")),
    ("larp", "pad_lightbar", Store::Env("LARP_DS_LIGHTBAR")),
    ("vodka", "pad_triggers", Store::Env("LARP_DS_TRIGGERS")),
    ("vodka", "pad_strength", Store::Env("LARP_DS_TRIGGER_STRENGTH")),
    ("vodka", "pad_haptics", Store::Env("LARP_DS_HAPTICS")),
    ("vodka", "pad_gain", Store::Env("LARP_HAPTICS_GAIN_DB")),
    ("bogdy", "pad_triggers", Store::File("ds_triggers")),
    ("bogdy", "pad_haptics", Store::File("ds_haptics")),
    ("bogdy", "pad_lightbar", Store::File("ds_lightbar")),
    // Mandy (leonida): the hook, see above.
    ("mandy", "pad_controls", Store::Env("LEONIDA_CONTROLS")),
    ("mandy", "pad_prompts", Store::Env("LEONIDA_PROMPTS")),
    ("mandy", "pad_triggers", Store::Env("LEONIDA_DS_TRIGGERS")),
    ("mandy", "pad_strength", Store::Env("LEONIDA_DS_TRIGGER_STRENGTH")),
    ("mandy", "pad_haptics", Store::Env("LEONIDA_DS_HAPTICS")),
    ("mandy", "pad_gain", Store::Env("LEONIDA_HAPTICS_GAIN_DB")),
    ("mandy", "pad_lightbar", Store::Env("LEONIDA_DS_LIGHTBAR")),
];

/// The value of `option` in `engine`'s words; `None` where that engine has no word for it.
fn word(engine: &str, option: &str, value: &str) -> Option<String> {
    if !OPTIONS.iter().any(|(k, values)| *k == option && values.contains(&value)) {
        return None;
    }
    Some(match (engine, option, value) {
        // VIctory Bogdy says on and off; its light bar left to the game is its `default`.
        ("bogdy", "pad_triggers" | "pad_haptics", "1") => "on".into(),
        ("bogdy", "pad_triggers" | "pad_haptics", "0") => "off".into(),
        ("bogdy", "pad_lightbar", "dynamic") => "default".into(),
        // Vodka names strong, medium and weak; off is not read in it.
        ("vodka", "pad_strength", "off") => return None,
        (_, _, v) => v.into(),
    })
}

/// What `engine`'s start passes or writes for the options chosen in `display`.
fn chosen(engine: &str, display: &BTreeMap<String, String>) -> Vec<(Store, String)> {
    TABLE
        .iter()
        .filter(|(e, _, _)| *e == engine)
        .filter_map(|(_, option, store)| display.get(*option).filter(|v| !v.is_empty()).and_then(|v| word(engine, option, v)).map(|w| (*store, w)))
        .collect()
}

/// The variables `engine` is started with for the options chosen.
pub fn env(engine: &str, display: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    chosen(engine, display).into_iter().filter_map(|(s, v)| if let Store::Env(var) = s { Some((var, v)) } else { None }).collect()
}

/// The settings-file keys written for `engine` before its start, for the options chosen.
pub fn file(engine: &str, display: &BTreeMap<String, String>) -> Vec<(&'static str, String)> {
    chosen(engine, display).into_iter().filter_map(|(s, v)| if let Store::File(key) = s { Some((key, v)) } else { None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn one_choice_goes_to_every_engine_that_has_it_in_its_own_words() {
        let d = display(&[("pad_triggers", "0"), ("pad_strength", "off"), ("pad_lightbar", "dynamic"), ("pad_prompts", "playstation"), ("pad_gain", "10"), ("pad_haptics", "")]);
        assert_eq!(
            env("larp", &d),
            [("LARP_PROMPTS", "playstation".to_string()), ("LARP_DS_TRIGGERS", "0".into()), ("LARP_DS_TRIGGER_STRENGTH", "off".into()), ("LARP_HAPTICS_GAIN_DB", "10".into()), ("LARP_DS_LIGHTBAR", "dynamic".into())]
        );
        // Vodka: no prompts, no light bar, no "off" strength.
        assert_eq!(env("vodka", &d), [("LARP_DS_TRIGGERS", "0".to_string()), ("LARP_HAPTICS_GAIN_DB", "10".into())]);
        // VIctory Bogdy: its file, in its words; no variable.
        assert!(env("bogdy", &d).is_empty());
        assert_eq!(file("bogdy", &d), [("ds_triggers", "off".to_string()), ("ds_lightbar", "default".into())]);
        assert!(file("larp", &d).is_empty() && file("vodka", &d).is_empty());
    }

    #[test]
    fn mandys_hook_names_leonidas_variables() {
        let d = display(&[("pad_controls", "pad"), ("pad_prompts", "xbox"), ("pad_triggers", "1"), ("pad_strength", "weak"), ("pad_haptics", "0"), ("pad_gain", "4"), ("pad_lightbar", "magenta")]);
        assert_eq!(
            env("mandy", &d),
            [
                ("LEONIDA_CONTROLS", "pad".to_string()),
                ("LEONIDA_PROMPTS", "xbox".into()),
                ("LEONIDA_DS_TRIGGERS", "1".into()),
                ("LEONIDA_DS_TRIGGER_STRENGTH", "weak".into()),
                ("LEONIDA_DS_HAPTICS", "0".into()),
                ("LEONIDA_HAPTICS_GAIN_DB", "4".into()),
                ("LEONIDA_DS_LIGHTBAR", "magenta".into()),
            ]
        );
        assert!(TABLE.iter().filter(|(e, _, _)| *e == "mandy").all(|(_, o, s)| OPTIONS.iter().any(|(k, _)| k == o) && matches!(s, Store::Env(v) if v.starts_with("LEONIDA_"))));
    }

    #[test]
    fn nothing_is_passed_for_the_games_own_or_a_word_the_page_does_not_offer() {
        assert!(env("larp", &display(&[("pad_triggers", ""), ("pad_controls", "")])).is_empty());
        assert!(env("larp", &display(&[("pad_triggers", "yes"), ("pad_gain", "99"), ("pad_prompts", "nintendo")])).is_empty());
        assert!(env("nobody", &display(&[("pad_triggers", "1")])).is_empty());
        // Every option of the table is one the page offers.
        assert!(TABLE.iter().all(|(_, o, _)| OPTIONS.iter().any(|(k, _)| k == o)));
    }
}
