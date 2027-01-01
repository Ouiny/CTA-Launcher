//! The saves an online session plays on, apart from the player's own ("solo").
//!
//! Menyoo Online never touches the save files, but it plays in the story the game loaded and lets
//! the game save as usual: the missions done together, the money a dedicated server hands out on
//! arrival (0 for a newcomer), the place one was taken to would all end in the solo save. So a start
//! that carries an online request runs on a set of its own, one per engine and per part played:
//! `host` for the sessions created, `guest` for those joined (its state is the others' doing, it
//! must not reach the one the creator goes on with).
//!
//! Everything is in the engine's title folder, on one disk, and goes by renames only:
//!
//! - `.cta-session-<who>`: the set, while no session runs.
//! - `.cta-solo-<who>`: the player's own `saves`, put aside while `saves` is that set. The name is
//!   the whole record: as long as this folder is there, `saves` is not the solo save. Empty when
//!   the player had no save yet.
//! - `.cta-session-new`: a set being copied. `.cta-session.lock`: held open by the launcher whose
//!   session runs, let go by Windows however that launcher ends.
//!
//! The solo saves are renamed, never copied over nor written: at any cut they are whole under one
//! of their two names, and [`settle`] (at the launcher's start, before every start and every work
//! on the saves) puts them back, unless the game still runs on the session's.

use super::share::{copy_flushed, entries, rotate_each};
use super::*;
use serde_json::{json, Value};
use std::os::windows::fs::OpenOptionsExt;
use std::time::Duration;

/// The copies of the session sets kept per engine (kind `session`).
const KEEP: usize = 5;
const NEW: &str = ".cta-session-new";
const LOCK: &str = ".cta-session.lock";
const PLAYING: &str = "Une session tourne encore avec sa propre sauvegarde : ferme le jeu d'abord.";

/// The part played in a session.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Who {
    Host,
    Guest,
}

impl Who {
    const ALL: [Who; 2] = [Who::Host, Who::Guest];

    pub fn name(self) -> &'static str {
        match self {
            Who::Host => "host",
            Who::Guest => "guest",
        }
    }

    pub fn of(name: &str) -> Option<Who> {
        Who::ALL.into_iter().find(|w| w.name() == name)
    }

    /// Its set and the solo saves put aside for it, in the title's folder.
    fn dirs(self, title: &Path) -> (PathBuf, PathBuf) {
        (title.join(format!(".cta-session-{}", self.name())), title.join(format!(".cta-solo-{}", self.name())))
    }
}

/// The part whose session the solo saves are put aside for, if any.
fn aside(title: &Path) -> Option<Who> {
    Who::ALL.into_iter().find(|w| w.dirs(title).1.is_dir())
}

/// Where the player's own saves are now: `saves`, or where a session put them.
pub fn solo_dir(root: &Path, engine: &str) -> PathBuf {
    let t = title_dir_of(root, engine);
    aside(&t).map_or_else(|| t.join("saves"), |w| w.dirs(&t).1)
}

/// Whether an engine's `saves` are a session's now.
pub fn on(root: &Path, engine: &str) -> bool {
    aside(&title_dir_of(root, engine)).is_some()
}

/// Whether an engine's `saves` are a session's now, for one of them.
pub fn pending(root: &Path) -> bool {
    ENGINES.iter().any(|e| on(root, e))
}

#[cfg(not(test))]
fn running(engine: &str) -> bool {
    let exe = match engine {
        "vodka" => "vodka.exe",
        "bogdy" => "victory-amd.exe",
        "mandy" => "leonida.exe",
        "enginehook" => crate::enginehook::EXE,
        _ => "larp.exe",
    };
    crate::sysstats::processes().iter().any(|(_, _, name)| name.eq_ignore_ascii_case(exe))
}

#[cfg(test)]
thread_local!(static PLAYS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
fn running(_: &str) -> bool {
    PLAYS.get()
}

/// A rename to a name not taken, tried again for two seconds: an antivirus may hold a file just written.
fn mv(from: &Path, to: &Path) -> Result<(), String> {
    if fs::symlink_metadata(to).is_ok() {
        return Err(format!("{} existe déjà", to.display()));
    }
    let mut left = 20;
    loop {
        match fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if left == 0 || !from.exists() => return Err(e.to_string()),
            Err(_) => left -= 1,
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn empty(dir: &Path) -> bool {
    files(dir).is_empty()
}

fn failed(e: String) -> String {
    format!("Sauvegarde des sessions : {e}")
}

/// Held while a session runs: no other launcher takes its saves for a crash's.
fn lock(title: &Path) -> Result<fs::File, String> {
    fs::OpenOptions::new().write(true).create(true).truncate(false).share_mode(0).open(title.join(LOCK)).map_err(|_| PLAYING.to_string())
}

/// The solo saves of every engine put back where a session that ended badly left its own.
pub fn settle(root: &Path) -> Result<(), String> {
    for e in ENGINES {
        let t = title_dir_of(root, e);
        if aside(&t).is_none() {
            continue;
        }
        inside(root, &t)?;
        if running(e) {
            return Err(PLAYING.into());
        }
        let _held = lock(&t)?;
        back(root, e, &mut |_| false)?;
    }
    Ok(())
}

/// The steps of a session's start and end, each a point where a cut is tested.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// The set copied from the solo saves, under `.cta-session-new`.
    Copied,
    /// The set under its own name.
    Made,
    /// The solo saves put aside.
    Aside,
    /// The set in their place.
    In,
    /// The game over, the set put away.
    Away,
}

type Cut<'a> = &'a mut dyn FnMut(Step) -> bool;

/// Puts the set away and the solo saves back, from whatever state a session or a cut left.
fn back(root: &Path, engine: &str, cut: Cut) -> Result<(), String> {
    let t = title_dir_of(root, engine);
    let Some(who) = aside(&t) else { return Ok(()) };
    let ((set, solo), saves) = (who.dirs(&t), t.join("saves"));
    for p in [&set, &solo, &saves] {
        inside(root, p)?;
    }
    if saves.exists() {
        if empty(&saves) {
            // Nothing was saved: no set yet, the next start asks again.
            fs::remove_dir_all(&saves).map_err(|e| failed(e.to_string()))?;
        } else if set.exists() {
            // A cut before the set went in, then a game started outside the launcher: kept as a copy.
            store_as(root, &saves, "session", engine_name(engine), engine)?;
            fs::remove_dir_all(&saves).map_err(|e| failed(e.to_string()))?;
        } else {
            mv(&saves, &set).map_err(failed)?;
        }
    }
    if cut(Step::Away) {
        return Err("cut".into());
    }
    if empty(&solo) {
        return fs::remove_dir_all(&solo).map_err(|e| failed(e.to_string()));
    }
    mv(&solo, &saves).map_err(failed)
}

/// A session's saves in place, until [`Held::end`] (or the drop, whatever ends the start).
#[derive(Debug)]
pub struct Held {
    root: PathBuf,
    engine: String,
    lock: Option<fs::File>,
}

impl Held {
    /// The game is over: the solo saves back. A process that lingers is waited for ten seconds;
    /// past that they stay aside, and [`settle`] puts them back once it is gone.
    pub fn end(mut self) -> Result<(), String> {
        self.close()
    }

    fn close(&mut self) -> Result<(), String> {
        let Some(_lock) = self.lock.take() else { return Ok(()) };
        let mut left = if cfg!(test) { 0 } else { 40 };
        while running(&self.engine) {
            if left == 0 {
                return Err(PLAYING.into());
            }
            left -= 1;
            std::thread::sleep(Duration::from_millis(250));
        }
        back(&self.root, &self.engine, &mut |_| false)
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

/// Before a start with a session: engine `engine`'s set for `who` in place of the solo saves. The
/// first time it is made from the solo saves of `from` (this engine, or the one the shared save
/// would take), unless `new`: then the game starts without any save. Later the set goes on, a copy
/// of it kept. `Err` leaves the solo saves in place.
pub fn begin(root: &Path, engine: &str, who: Who, from: &str, new: bool) -> Result<Held, String> {
    begin_cut(root, engine, who, from, new, &mut |_| false)
}

/// [`begin`], stopping dead (no cleaning up) after the step for which `cut` says true.
fn begin_cut(root: &Path, engine: &str, who: Who, from: &str, new: bool, cut: Cut) -> Result<Held, String> {
    if ![engine, from].iter().all(|e| ENGINES.contains(e)) {
        return Err("Moteur inconnu".into());
    }
    recover(root)?;
    let t = inside(root, &title_dir_of(root, engine))?;
    fs::create_dir_all(&t).map_err(|e| failed(e.to_string()))?;
    let ((set, solo), saves, tmp) = (who.dirs(&t), t.join("saves"), t.join(NEW));
    for p in [&set, &solo, &saves, &tmp] {
        inside(root, p)?;
    }
    let held = lock(&t)?;
    if tmp.is_dir() {
        fs::remove_dir_all(&tmp).map_err(|e| failed(e.to_string()))?;
    }
    if set.is_dir() {
        keep(root, engine, &set)?;
        rotate_each(root, "session", engine, KEEP);
    } else if !new {
        let source = inside(root, &title_dir_of(root, from).join("saves"))?;
        let wanted = entries(&source);
        if !wanted.is_empty() {
            let copied = copy_flushed(&source, &tmp).map_err(|e| e.to_string()).and_then(|_| {
                let got = entries(&tmp);
                let same = wanted.len() == got.len() && wanted.iter().zip(&got).all(|(a, b)| a.path == b.path && a.size == b.size && a.hash == b.hash && !a.hash.is_empty());
                same.then_some(()).ok_or_else(|| "la copie ne correspond pas à l'original".to_string())
            });
            if let Err(e) = copied {
                let _ = fs::remove_dir_all(&tmp);
                return Err(failed(e));
            }
            if cut(Step::Copied) {
                return Err("cut".into());
            }
            mv(&tmp, &set).map_err(failed)?;
        }
    }
    if cut(Step::Made) {
        return Err("cut".into());
    }
    if saves.exists() {
        mv(&saves, &solo).map_err(failed)?;
    } else {
        fs::create_dir(&solo).map_err(|e| failed(e.to_string()))?;
    }
    if cut(Step::Aside) {
        return Err("cut".into());
    }
    if set.is_dir() {
        if let Err(e) = mv(&set, &saves) {
            let _ = back(root, engine, &mut |_| false);
            return Err(failed(e));
        }
    }
    if cut(Step::In) {
        return Err("cut".into());
    }
    Ok(Held { root: root.to_path_buf(), engine: engine.to_string(), lock: Some(held) })
}

/// A copy of a set (kind `session`), unless a copy holds it as it is.
fn keep(root: &Path, engine: &str, set: &Path) -> Result<(), String> {
    let print = measure(set).2;
    if print.is_empty() || backups(root).iter().any(|b| b.meta.print == print) {
        return Ok(());
    }
    store_as(root, set, "session", engine_name(engine), engine).map(|_| ())
}

/// Copies of an engine's sets, before that engine is removed.
pub(super) fn keep_copies(root: &Path, engine: &str) -> Result<(), String> {
    let t = title_dir_of(root, engine);
    for who in Who::ALL {
        let set = who.dirs(&t).0;
        if set.is_dir() && inside(root, &set).is_ok() {
            keep(root, engine, &set)?;
        }
    }
    Ok(())
}

/// Forgets a set, a copy of it kept: the next session of that kind starts from the solo saves again.
pub fn reset(root: &Path, engine: &str, who: Who) -> Result<(), String> {
    if !ENGINES.contains(&engine) {
        return Err("Moteur inconnu".into());
    }
    recover(root)?;
    let set = inside(root, &who.dirs(&title_dir_of(root, engine)).0)?;
    if !set.is_dir() {
        return Ok(());
    }
    keep(root, engine, &set)?;
    rotate_each(root, "session", engine, KEEP);
    fs::remove_dir_all(&set).map_err(|e| failed(e.to_string()))
}

/// An engine's sets for the page: whether each is there and its newest write, and whether there is
/// a solo save to start one from. Reads only.
pub fn state(root: &Path, engine: &str) -> Value {
    let t = title_dir_of(root, engine);
    let now = aside(&t);
    let of = |who: Who| {
        // The set of the session that runs is in the place of the solo saves.
        let dir = if now == Some(who) { t.join("saves") } else { who.dirs(&t).0 };
        let newest = if inside(root, &dir).is_ok() { measure(&dir).1 } else { 0 };
        json!({"there": newest > 0, "saved": newest})
    };
    json!({"host": of(Who::Host), "guest": of(Who::Guest), "solo": held(root, engine)})
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: &str = "0009000000000001\\00000000-0000-0000-0000-00007952987a\\SARC0015~f3\\v1\\0";

    fn root(name: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("cta-session-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        fs::create_dir_all(&r).unwrap();
        r
    }

    fn title(r: &Path) -> PathBuf {
        title_dir_of(r, "vodka")
    }

    /// The game (or a player's past games) writing its save.
    fn put(r: &Path, engine: &str, text: &str) {
        let p = title_dir_of(r, engine).join("saves").join(SLOT);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p.with_file_name("manifest"), "m").unwrap();
        fs::write(p, text).unwrap();
    }

    fn slot(dir: PathBuf) -> Option<String> {
        fs::read_to_string(dir.join(SLOT)).ok()
    }

    fn solo(r: &Path) -> Option<String> {
        slot(title(r).join("saves"))
    }

    fn set(r: &Path, who: Who) -> Option<String> {
        slot(who.dirs(&title(r)).0)
    }

    /// Nothing of a session left in the way.
    fn clean(r: &Path) -> bool {
        !pending(r) && !title(r).join(NEW).exists()
    }

    #[test]
    fn a_session_plays_on_its_own_set_and_the_solo_saves_come_back_untouched() {
        let r = root("host");
        put(&r, "vodka", "solo");
        fs::write(title(&r).join("settings.ini"), "its own").unwrap();
        let before = entries(&title(&r).join("saves"));
        let h = begin(&r, "vodka", Who::Host, "vodka", false).unwrap();
        assert_eq!(solo(&r).as_deref(), Some("solo"), "starts from a copy of the solo save");
        put(&r, "vodka", "together 1");
        // Meanwhile what is told of the engine's saves is the solo's, not the session's.
        assert!(on(&r, "vodka") && !on(&r, "larp") && held(&r, "vodka"));
        assert_eq!(slot(solo_dir(&r, "vodka")).as_deref(), Some("solo"));
        assert_eq!(state(&r, "vodka")["host"]["there"], true);
        h.end().unwrap();
        assert_eq!(entries(&title(&r).join("saves")), before, "not one file of the solo save changed, nor its time");
        assert_eq!((set(&r, Who::Host).as_deref(), clean(&r)), (Some("together 1"), true));
        // The next one goes on from there, whatever is asked; the solo save went on too.
        put(&r, "vodka", "solo 2");
        let h = begin(&r, "vodka", Who::Host, "vodka", true).unwrap();
        assert_eq!(solo(&r).as_deref(), Some("together 1"));
        put(&r, "vodka", "together 2");
        drop(h);
        assert_eq!((solo(&r).as_deref(), set(&r, Who::Host).as_deref()), (Some("solo 2"), Some("together 2")), "a start that ends any other way puts them back too");
        assert!(backups(&r).iter().any(|b| b.meta.kind == "session" && b.meta.engine == "vodka"), "the set is copied before it goes on");
        assert_eq!(fs::read_to_string(title(&r).join("settings.ini")).unwrap(), "its own");
        // A guest's is another set: neither the solo's nor the one he creates sessions with.
        let h = begin(&r, "vodka", Who::Guest, "vodka", false).unwrap();
        assert_eq!(solo(&r).as_deref(), Some("solo 2"));
        put(&r, "vodka", "no money left");
        h.end().unwrap();
        assert_eq!((solo(&r).as_deref(), set(&r, Who::Host).as_deref(), set(&r, Who::Guest).as_deref()), (Some("solo 2"), Some("together 2"), Some("no money left")));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_new_story_or_a_player_without_saves() {
        let r = root("new");
        put(&r, "vodka", "solo");
        let h = begin(&r, "vodka", Who::Host, "vodka", true).unwrap();
        assert!(!title(&r).join("saves").exists(), "the game finds no save");
        h.end().unwrap();
        assert_eq!(state(&r, "vodka")["host"]["there"], false, "nothing saved: asked again next time");
        assert_eq!(solo(&r).as_deref(), Some("solo"));
        let h = begin(&r, "vodka", Who::Host, "vodka", true).unwrap();
        put(&r, "vodka", "chapter 1");
        h.end().unwrap();
        assert_eq!((solo(&r).as_deref(), set(&r, Who::Host).as_deref()), (Some("solo"), Some("chapter 1")));
        // No solo save at all: none appears.
        let n = root("none");
        let h = begin(&n, "vodka", Who::Guest, "vodka", false).unwrap();
        put(&n, "vodka", "first");
        h.end().unwrap();
        assert!(!title(&n).join("saves").exists() && clean(&n));
        assert_eq!(set(&n, Who::Guest).as_deref(), Some("first"));
        // From the engine the shared save would take, that engine's left as it is.
        put(&r, "larp", "larp's");
        let h = begin(&r, "vodka", Who::Guest, "larp", false).unwrap();
        assert_eq!(solo(&r).as_deref(), Some("larp's"));
        h.end().unwrap();
        assert_eq!((solo(&r).as_deref(), slot(title_dir_of(&r, "larp").join("saves")).as_deref()), (Some("solo"), Some("larp's")));
        assert!(begin(&r, "other", Who::Host, "vodka", false).is_err());
        let _ = (fs::remove_dir_all(&r), fs::remove_dir_all(&n));
    }

    #[test]
    fn a_cut_at_any_step_of_the_start_or_the_end_gives_the_solo_saves_back() {
        for had in [true, false] {
            for step in [Step::Copied, Step::Made, Step::Aside, Step::In] {
                // The first session (its set just made) and a later one.
                for later in [false, true] {
                    if step == Step::Copied && (later || !had) {
                        continue;
                    }
                    let what = format!("{step:?}, solo {had}, later {later}");
                    let r = root("cut");
                    if had {
                        put(&r, "vodka", "solo");
                    }
                    if later {
                        let h = begin(&r, "vodka", Who::Host, "vodka", false).unwrap();
                        put(&r, "vodka", "together");
                        h.end().unwrap();
                    }
                    assert_eq!(begin_cut(&r, "vodka", Who::Host, "vodka", false, &mut |s| s == step).unwrap_err(), "cut", "{what}");
                    if step == Step::In {
                        put(&r, "vodka", "played, then the PC stopped");
                    }
                    assert_eq!(slot(solo_dir(&r, "vodka")).is_some(), had, "whole under one of its names: {what}");
                    settle(&r).unwrap();
                    assert_eq!(solo(&r).as_deref(), had.then_some("solo"), "{what}");
                    assert!(!pending(&r), "{what}");
                    let want = if step == Step::In { Some("played, then the PC stopped") } else if later { Some("together") } else if had && step != Step::Copied { Some("solo") } else { None };
                    assert_eq!(set(&r, Who::Host).as_deref(), want, "{what}");
                    settle(&r).unwrap();
                    begin(&r, "vodka", Who::Host, "vodka", false).unwrap().end().unwrap();
                    assert!(clean(&r) && solo(&r).as_deref() == had.then_some("solo"), "goes through afterwards: {what}");
                    let _ = fs::remove_dir_all(&r);
                }
            }
            // Cut while putting back: the set away, the solo not yet there.
            let r = root("cut-away");
            if had {
                put(&r, "vodka", "solo");
            }
            assert!(begin_cut(&r, "vodka", Who::Guest, "vodka", false, &mut |s| s == Step::In).is_err());
            put(&r, "vodka", "together");
            assert!(back(&r, "vodka", &mut |s| s == Step::Away).is_err());
            settle(&r).unwrap();
            assert_eq!((solo(&r).as_deref(), set(&r, Who::Guest).as_deref(), clean(&r)), (had.then_some("solo"), Some("together"), true));
            let _ = fs::remove_dir_all(&r);
        }
    }

    #[test]
    fn nothing_moves_while_the_game_still_runs_or_another_launcher_holds_it() {
        let r = root("runs");
        put(&r, "vodka", "solo");
        assert!(begin_cut(&r, "vodka", Who::Host, "vodka", false, &mut |s| s == Step::In).is_err());
        put(&r, "vodka", "together");
        // The launcher was killed, the game goes on: nothing is put back, no work on the saves is done.
        PLAYS.set(true);
        assert!(settle(&r).is_err() && begin(&r, "vodka", Who::Host, "vodka", false).is_err());
        assert!(backup(&r, "").is_err() && auto_backup_of(&r, "vodka", 5).is_err() && transfer(&r, "vodka", "larp").is_err() && reset(&r, "vodka", Who::Host).is_err());
        assert_eq!((solo(&r).as_deref(), slot(solo_dir(&r, "vodka")).as_deref()), (Some("together"), Some("solo")));
        PLAYS.set(false);
        // Any work on the saves heals first: the copy made is the solo's.
        let id = auto_backup_of(&r, "vodka", 5).unwrap().unwrap();
        assert_eq!(slot(backups_dir(&r).join(id).join("saves")).as_deref(), Some("solo"));
        assert_eq!((solo(&r).as_deref(), set(&r, Who::Host).as_deref(), clean(&r)), (Some("solo"), Some("together"), true));
        // A second launcher opened while the first starts its game: the lock says it is no crash.
        let h = begin(&r, "vodka", Who::Host, "vodka", false).unwrap();
        assert!(settle(&r).is_err() && on(&r, "vodka"));
        // The game outlives its launcher's wait: left aside, put back once it is gone.
        PLAYS.set(true);
        assert!(h.end().is_err() && on(&r, "vodka"));
        PLAYS.set(false);
        settle(&r).unwrap();
        assert_eq!((solo(&r).as_deref(), clean(&r)), (Some("solo"), true));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_game_started_outside_the_launcher_after_a_cut_loses_nothing() {
        let r = root("stray");
        put(&r, "vodka", "solo");
        assert!(begin_cut(&r, "vodka", Who::Host, "vodka", false, &mut |s| s == Step::Aside).is_err());
        put(&r, "vodka", "stray");
        settle(&r).unwrap();
        assert_eq!((solo(&r).as_deref(), set(&r, Who::Host).as_deref()), (Some("solo"), Some("solo")));
        let b = backups(&r).into_iter().find(|b| b.meta.kind == "session").expect("kept as a copy");
        assert_eq!(slot(backups_dir(&r).join(b.id).join("saves")).as_deref(), Some("stray"));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_set_forgotten_is_kept_as_a_copy_and_an_engine_removed_keeps_its_sets_too() {
        let r = root("reset");
        put(&r, "vodka", "solo");
        let play = |text: &str| {
            let h = begin(&r, "vodka", Who::Host, "vodka", false).unwrap();
            put(&r, "vodka", text);
            h.end().unwrap();
        };
        let copies = || backups(&r).into_iter().filter(|b| b.meta.kind == "session").filter_map(|b| slot(backups_dir(&r).join(b.id).join("saves"))).collect::<Vec<_>>();
        play("together");
        reset(&r, "vodka", Who::Host).unwrap();
        reset(&r, "vodka", Who::Host).unwrap();
        assert_eq!((set(&r, Who::Host), copies()), (None, vec!["together".to_string()]));
        assert_eq!((solo(&r).as_deref(), &state(&r, "vodka")["host"]["there"], &state(&r, "vodka")["solo"]), (Some("solo"), &json!(false), &json!(true)));
        play("again");
        keep_copy_of(&r, "vodka").unwrap();
        assert!(copies().contains(&"again".to_string()));
        for i in 0..8 {
            play(&format!("more {i}, {}", "x".repeat(i)));
        }
        assert_eq!(copies().len(), KEEP, "the oldest go");
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn the_shared_save_never_sees_a_session() {
        let r = root("shared");
        put(&r, "vodka", "solo");
        let before = share::side(&r, "vodka");
        let h = begin(&r, "vodka", Who::Host, "vodka", false).unwrap();
        put(&r, "vodka", "together");
        assert_eq!(share::side(&r, "vodka"), before);
        h.end().unwrap();
        assert_eq!(share::side(&r, "vodka"), before);
        let _ = fs::remove_dir_all(&r);
    }
}
