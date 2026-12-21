//! One value for the player across engines: the options that mean the same thing in several
//! engines, and how a value chosen under one of them is said in another's settings file.
//!
//! Every engine keeps its own list and its own file; the page shows only the list of the
//! engine chosen to play. A change made there goes to that engine's file, then to each other
//! installed engine that has the same option ([`fan_out`]), under that engine's own key and in
//! its own words, and only for a value that engine lists itself.
//!
//! Read in the engines' own files, never guessed:
//! - Larp (LarpCity 1.4) and Mandy 2.1.2 (leonida, `mandy-settings-2.1.2.json`) name their options
//!   alike; Vodka 0.8.1 and VIctory Bogdy 3.0 (`settings.schema.json`) alike too. The same key in two
//!   engines is the same option: Vodka is a Larp, VIctory Bogdy is derived from Vodka, Mandy from
//!   LarpCity. Where LarpCity renamed an option, the two names are one line of [`RENAMED`], told
//!   by the same label and values in both files.
//! - [`APART`]: a key two engines share that does not mean the same thing, never carried.
//! - [`WORDS`]: a value an engine says otherwise.
//! - `default` (the engine's own value) is a value only Larp's and Vodka's files list
//!   ([`DEFAULT_WORD`]); the launcher offers it for VIctory Bogdy and Mandy without their file
//!   naming it, so it is carried only between Larp and Vodka.

/// The engines, in the order of [`RENAMED`]'s columns.
pub const ENGINES: [&str; 4] = ["larp", "vodka", "bogdy", "mandy"];

/// The engines whose own settings file lists `default` as a value.
const DEFAULT_WORD: [&str; 2] = ["larp", "vodka"];

/// One option under each engine's key: `[larp, vodka, bogdy, mandy]`. The engines of the
/// same naming keep the same key (VIctory Bogdy Vodka's, Mandy LarpCity's) even where one of
/// them does not have the option: it is then simply not found in that engine's list.
pub const RENAMED: &[[&str; 4]] = &[
    ["object_detail_distance", "lod_scale", "lod_scale", "object_detail_distance"],
    ["texture_distance_all", "tex_lod_scale_global", "tex_lod_scale_global", "texture_distance_all"],
    ["texture_distance_high_mat", "tex_lod_scale_mat_high", "tex_lod_scale_mat_high", "texture_distance_high_mat"],
    ["texture_distance_medium_mat", "tex_lod_scale_mat_med", "tex_lod_scale_mat_med", "texture_distance_medium_mat"],
    ["texture_distance_low_mat", "tex_lod_scale_mat_low", "tex_lod_scale_mat_low", "texture_distance_low_mat"],
    ["texture_distance_buildings", "tex_lod_scale_buildings", "tex_lod_scale_buildings", "texture_distance_buildings"],
    ["texture_distance_objects", "tex_lod_scale_objects", "tex_lod_scale_objects", "texture_distance_objects"],
    ["texture_distance_hd_models", "tex_lod_scale_hd", "tex_lod_scale_hd", "texture_distance_hd_models"],
    ["texture_distance_lone_hd", "tex_lod_scale_orphan_hd", "tex_lod_scale_orphan_hd", "texture_distance_lone_hd"],
    ["texture_distance_distant", "tex_lod_scale_lod", "tex_lod_scale_lod", "texture_distance_distant"],
    ["texture_distance_far_1", "tex_lod_scale_slod1", "tex_lod_scale_slod1", "texture_distance_far_1"],
    ["texture_distance_far_2", "tex_lod_scale_slod2", "tex_lod_scale_slod2", "texture_distance_far_2"],
    ["texture_distance_far_3", "tex_lod_scale_slod3", "tex_lod_scale_slod3", "texture_distance_far_3"],
    ["texture_distance_far_4", "tex_lod_scale_slod4", "tex_lod_scale_slod4", "texture_distance_far_4"],
    ["people_texture_limit", "ped_max_texture_quality", "ped_max_texture_quality", "people_texture_limit"],
    ["people_props_texture_limit", "ped_prop_max_texture_quality", "ped_prop_max_texture_quality", "people_props_texture_limit"],
    ["vehicle_texture_limit", "vehicle_max_texture_quality", "vehicle_max_texture_quality", "vehicle_texture_limit"],
    ["weapon_texture_limit", "weapon_max_texture_quality", "weapon_max_texture_quality", "weapon_texture_limit"],
    ["decoration_texture_shift", "decoration_resolution_shift", "decoration_resolution_shift", "decoration_texture_shift"],
    ["texture_level_bias", "manual_mip_bias", "manual_mip_bias", "texture_level_bias"],
    ["texture_upgrades_a_frame", "max_tex_upgrades_per_frame", "max_tex_upgrades_per_frame", "texture_upgrades_a_frame"],
    // The display's peak brightness in nits, as the title is told it (Vodka offers more steps).
    ["hdr_peak_nits", "hdr_peak_brightness", "hdr_peak_nits", "hdr_peak_nits"],
    // DLSS Ray Reconstruction (Mandy's `dlss_rr` sets the same target, `settings.rs`).
    ["ray_reconstruction", "ray_reconstruction", "ray_reconstruction", "dlss_rr"],
];

/// Keys an engine has under a name another uses for something else: never carried to or from
/// that engine. VIctory Bogdy's `language` is its own menus' and overlay's, not the game's; its
/// `ultrawide` reshapes the picture, the HUD and the menus, more than Larp's interface option.
/// The controller's lines (`pad_*`, `ds_*`) are kept once in the launcher's settings for every
/// engine (`pad_options`), not here.
const APART: &[(&str, &str)] = &[("bogdy", "language"), ("bogdy", "ultrawide")];

/// A value an engine says in its own word: `(engine, key, the others' word, its word)`.
/// Mandy names Intel's frame generator `xefg` (`settings.rs`, "XeSS frame generation").
pub const WORDS: &[(&str, &str, &str, &str)] = &[("mandy", "frame_generator", "xess", "xefg")];

fn column(engine: &str) -> Option<usize> {
    ENGINES.iter().position(|e| *e == engine)
}

fn apart(engine: &str, key: &str) -> bool {
    key.starts_with("pad_") || key.starts_with("ds_") || APART.contains(&(engine, key))
}

/// The key `to` has for `from`'s option `key`; `None` for one never carried.
pub fn key_in(from: &str, key: &str, to: &str) -> Option<String> {
    let (f, t) = (column(from)?, column(to)?);
    if f == t || apart(from, key) {
        return None;
    }
    let found = match RENAMED.iter().find(|row| row[f] == key) {
        Some(row) => row[t],
        // A key another engine uses for a renamed option is not that engine's same option.
        None if RENAMED.iter().any(|row| row.contains(&key)) => return None,
        None => key,
    };
    (!apart(to, found)).then(|| found.to_string())
}

/// `value` of `from`'s `key` in `to`'s words for its key `to_key`; `None` where it has none.
pub fn word_in(from: &str, key: &str, value: &str, to: &str, to_key: &str) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    if value == "default" {
        return (DEFAULT_WORD.contains(&from) && DEFAULT_WORD.contains(&to)).then(|| value.to_string());
    }
    let common = WORDS.iter().find(|(e, k, _, w)| *e == from && *k == key && *w == value).map_or(value, |(_, _, c, _)| c);
    let own = WORDS.iter().find(|(e, k, c, _)| *e == to && *k == to_key && *c == common).map_or(common, |(_, _, _, w)| w);
    Some(own.to_string())
}

/// What `from`'s `key = value` becomes in each engine of `to`: `(engine, key, value)`, for each
/// that has a key and a word for it. Whether that engine lists the key and the value is for
/// its own list to say.
pub fn fan_out<'a>(from: &str, key: &str, value: &str, to: &[&'a str]) -> Vec<(&'a str, String, String)> {
    to.iter().filter_map(|e| key_in(from, key, e).and_then(|k| word_in(from, key, value, e, &k).map(|w| (*e, k, w)))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_renamed_option_maps_both_ways_between_every_pair() {
        for row in RENAMED {
            for (i, a) in ENGINES.iter().enumerate() {
                for (j, b) in ENGINES.iter().enumerate().filter(|(j, _)| *j != i) {
                    assert_eq!(key_in(a, row[i], b), Some(row[j].to_string()), "{a}:{} -> {b}", row[i]);
                    assert_eq!(key_in(b, row[j], a), Some(row[i].to_string()), "{b}:{} -> {a}", row[j]);
                }
            }
        }
        // A key is in one line at most, per engine.
        for i in 0..ENGINES.len() {
            let keys: Vec<_> = RENAMED.iter().map(|r| r[i]).collect();
            assert!(keys.iter().enumerate().all(|(n, k)| !keys[n + 1..].contains(k)), "{}", ENGINES[i]);
        }
    }

    #[test]
    fn the_same_key_is_the_same_option_unless_it_is_kept_apart() {
        assert_eq!(key_in("larp", "frame_rate", "vodka").as_deref(), Some("frame_rate"));
        assert_eq!(key_in("mandy", "resolution", "bogdy").as_deref(), Some("resolution"));
        // Larp's key for its renamed option is not Vodka's, and a Vodka name from Larp is nothing.
        assert_eq!(key_in("larp", "texture_distance_all", "vodka").as_deref(), Some("tex_lod_scale_global"));
        assert_eq!(key_in("larp", "lod_scale", "vodka"), None);
        // VIctory Bogdy's menus' language is not the game's; the controller is kept elsewhere.
        assert_eq!((key_in("larp", "language", "bogdy"), key_in("bogdy", "language", "mandy"), key_in("larp", "language", "mandy")), (None, None, Some("language".to_string())));
        assert_eq!((key_in("bogdy", "ds_triggers", "vodka"), key_in("vodka", "pad_a", "bogdy")), (None, None));
        assert_eq!(key_in("larp", "frame_rate", "larp"), None);
        assert_eq!(key_in("nobody", "frame_rate", "larp"), None);
    }

    #[test]
    fn a_value_goes_in_each_engines_own_words_and_default_only_where_files_list_it() {
        assert_eq!(word_in("larp", "frame_generator", "xess", "mandy", "frame_generator"), Some("xefg".into()));
        assert_eq!(word_in("mandy", "frame_generator", "xefg", "vodka", "frame_generator"), Some("xess".into()));
        assert_eq!(word_in("mandy", "frame_generator", "xefg", "bogdy", "frame_generator"), Some("xess".into()));
        assert_eq!(word_in("vodka", "upscaler", "fsr", "mandy", "upscaler"), Some("fsr".into()));
        assert_eq!(word_in("larp", "hdr", "default", "vodka", "hdr"), Some("default".into()));
        assert_eq!((word_in("larp", "hdr", "default", "bogdy", "hdr"), word_in("mandy", "hdr", "default", "larp", "hdr")), (None, None));
        assert_eq!(word_in("larp", "hdr", "", "vodka", "hdr"), None);
        // Every word line maps back.
        for (e, k, c, w) in WORDS {
            for other in ENGINES.iter().filter(|o| *o != e) {
                assert_eq!(word_in(other, k, c, e, k).as_deref(), Some(*w));
                assert_eq!(word_in(e, k, w, other, k).as_deref(), Some(*c));
            }
        }
    }

    #[test]
    fn one_change_fans_out_to_every_engine_that_has_the_option() {
        let all = ["larp", "vodka", "bogdy", "mandy"];
        let to: Vec<&str> = all.iter().copied().filter(|e| *e != "vodka").collect();
        assert_eq!(
            fan_out("vodka", "tex_lod_scale_global", "2", &to),
            [("larp", "texture_distance_all".to_string(), "2".to_string()), ("bogdy", "tex_lod_scale_global".into(), "2".into()), ("mandy", "texture_distance_all".into(), "2".into())]
        );
        assert_eq!(fan_out("larp", "frame_generator", "xess", &["vodka", "mandy"]), [("vodka", "frame_generator".to_string(), "xess".to_string()), ("mandy", "frame_generator".into(), "xefg".into())]);
        assert_eq!(fan_out("larp", "upscaler", "default", &["vodka", "bogdy", "mandy"]), [("vodka", "upscaler".to_string(), "default".to_string())]);
        assert!(fan_out("bogdy", "language", "es", &["larp", "vodka", "mandy"]).is_empty());
    }
}
