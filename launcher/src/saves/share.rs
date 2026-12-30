//! The shared save: when the player alternates engines, the saves of the
//! last game played with one engine taken up by the next engine started,
//! when that is plainly newer; and the automatic safety copies after each
//! long game. Both are off unless the player turns them on.
//!
//! What is shared is the whole `saves` folder of an engine's title data
//! (`<engine>\data\<title>\saves`), the same set the Saves page's transfer
//! carries: the game's connected-storage containers (progress, slots, the
//! game's own settings profile). Nothing beside it is ever shared: each
//! engine's `settings.ini`, `controls.ini`, `menu_style.ini`, `storage`,
//! `temp`, logs and caches stay its own.
//!
//! "Newer" is decided from what the launcher saw, never from file times
//! alone: each game run with an engine is recorded (`save_sessions.json` in
//! the launcher's folder) with what its saves held before and after (a print
//! of the files' names, sizes and contents) and what every other engine's
//! held when it ended. Engine B takes A's saves when the last game that
//! changed saves was A's, B has not changed since, B's saves are a state A's
//! went through (or none), and A played 10 minutes or more since that state.
//! Anything else that differs is a conflict: the player is asked, nothing is
//! replaced silently ([`decide`]).
//!
//! The copy is made so that a cut at any moment leaves the old or the new
//! saves whole ([`take`]): copied beside the saves under a dot name,
//! checked file by file, the saves replaced kept as a copy, then two renames;
//! what a cut leaves is put right at the next start ([`super::recover`]).

use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;

/// A game this long or longer is worth sharing, and worth a safety copy (seconds).
pub const MIN_PLAY: u64 = 600;
/// The copies of each kind made here (`share`, `safety`) kept per engine.
pub const KEEP_EACH: usize = 10;
/// The games remembered.
const KEEP_SESSIONS: usize = 200;
/// The record of the games, in the launcher's folder.
const BOOK: &str = "save_sessions.json";

/// One file of an engine's saves: its path from `saves`, size, last write and content.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: String,
    pub size: u64,
    pub modified: u64,
    pub hash: String,
}

/// Two FNV-1a passes over the bytes (different bases), as 32 hex digits; `None` when unreadable.
fn hash_file(p: &Path) -> Option<String> {
    let mut f = fs::File::open(p).ok()?;
    let (mut a, mut b): (u64, u64) = (0xcbf2_9ce4_8422_2325, 0x6c62_272e_07bb_0142);
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        for &x in &buf[..n] {
            a = (a ^ x as u64).wrapping_mul(0x100_0000_01b3);
            b = (b ^ (x ^ 0xa5) as u64).wrapping_mul(0x100_0000_01b3).rotate_left(5);
        }
    }
    Some(format!("{a:016x}{b:016x}"))
}

/// Every file under `dir` (links skipped) with its content's hash; a file that cannot be read has an empty hash.
pub fn entries(dir: &Path) -> Vec<Entry> {
    files(dir)
        .into_iter()
        .map(|(path, size, modified)| {
            let hash = hash_file(&dir.join(&path)).unwrap_or_default();
            Entry { path, size, modified, hash }
        })
        .collect()
}

/// The print of what files hold: names, sizes and contents, not times (a copy has the same). Empty for none.
pub fn print_of(list: &[Entry]) -> String {
    if list.is_empty() {
        return String::new();
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut sorted: Vec<&Entry> = list.iter().collect();
    sorted.sort_by(|x, y| x.path.to_lowercase().cmp(&y.path.to_lowercase()));
    for e in sorted {
        for b in format!("{}\t{}\t{}\n", e.path.to_lowercase(), e.size, e.hash).bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    format!("c{h:016x}")
}

/// An engine's saves as they are now: their print and newest write.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Side {
    pub print: String,
    pub newest: u64,
}

fn saves_of(root: &Path, engine: &str) -> Option<PathBuf> {
    ENGINES.contains(&engine).then(|| inside(root, &session::solo_dir(root, engine)).ok()).flatten()
}

/// What one engine's saves are now (nothing when outside the game's folder or reached through a link). Reads only.
pub fn side(root: &Path, engine: &str) -> Side {
    let Some(s) = saves_of(root, engine).filter(|s| s.is_dir()) else { return Side::default() };
    let list = entries(&s);
    Side { print: print_of(&list), newest: list.iter().map(|e| e.modified).max().unwrap_or(0) }
}

/// Every engine's.
pub fn sides(root: &Path) -> BTreeMap<String, Side> {
    ENGINES.iter().map(|e| (e.to_string(), side(root, e))).collect()
}

/// One game run with an engine, as the launcher saw it.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Session {
    pub engine: String,
    /// Started and ended, ms since 1970 (the PC's clock: not trusted to order games).
    pub start: u64,
    pub end: u64,
    pub seconds: u64,
    /// The prints of its saves before and after.
    pub before: String,
    pub after: String,
    /// Its saves' newest write when it ended.
    #[serde(default)]
    pub newest: u64,
    /// The prints of the other engines' saves when it ended.
    #[serde(default)]
    pub others: BTreeMap<String, String>,
}

impl Session {
    fn changed(&self) -> bool {
        self.before != self.after
    }
}

/// A conflict the player settled by keeping `to`'s saves: not asked again while both are as they were.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Kept {
    pub from: String,
    pub to: String,
    pub a: String,
    pub b: String,
}

/// The record: the games in the order they ended (that order, not their times, says which is last).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Book {
    #[serde(default)]
    pub sessions: Vec<Session>,
    #[serde(default)]
    pub kept: Vec<Kept>,
}

fn book_path(root: &Path) -> PathBuf {
    crate::backend::store_dir(root).join(BOOK)
}

pub fn load(root: &Path) -> Book {
    fs::read_to_string(book_path(root)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Written whole under another name, then put in place.
fn save(root: &Path, book: &Book) {
    let (p, tmp) = (book_path(root), book_path(root).with_extension("json.tmp"));
    if fs::write(&tmp, serde_json::to_string_pretty(book).unwrap_or_default()).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}

/// What the start of engine `to` does with the saves.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Decision {
    /// The shared save is off.
    Off,
    /// Nothing to take: `history` (no game recorded that changed saves), `own` (the last was this
    /// engine's), `empty` (the other engine has no saves now).
    None { why: &'static str },
    /// Both hold the same saves.
    Same { from: String },
    /// `from`'s saves are taken: newer, after `played` seconds of play; `saved` their newest write.
    Take { from: String, played: u64, saved: u64 },
    /// Newer, but less than [`MIN_PLAY`] of play since: nothing taken, nothing asked.
    Short { from: String, played: u64, saved: u64 },
    /// Both hold something the other lacks, or the launcher cannot tell: the player is asked.
    /// `why`: `outside` (`from`'s saves changed outside a game the launcher ran), `played` (`to`'s
    /// changed since that game), `diverged` (`to`'s are not a state `from`'s went through).
    Conflict { from: String, why: &'static str, played: u64, saved: u64, to_saved: u64, to_played: u64 },
    /// A conflict the player settled by keeping `to`'s saves.
    Kept { from: String },
}

/// What the start of engine `to` does with the saves, from the games recorded (in the order they
/// ended) and the saves as they are now. Pure: reads nothing.
///
/// The last game that changed saves names engine A. Nothing is taken when it is `to`'s, when A has
/// no saves, or when both hold the same. A's saves must still be what that game left, and `to`'s
/// what they were when it ended (its print then; for a game recorded without it, no write after its
/// end). Going back through A's games, `to`'s saves must be a state A's went through before another
/// change of `to`'s or a change of A's outside a game; none counts as the oldest state. The play
/// since that state, summed over A's games, decides: [`MIN_PLAY`] or more takes, less tells only.
pub fn decide(on: bool, to: &str, sessions: &[Session], now: &BTreeMap<String, Side>, kept: &[Kept]) -> Decision {
    if !on {
        return Decision::Off;
    }
    let Some(si) = sessions.iter().rposition(Session::changed) else { return Decision::None { why: "history" } };
    let s = &sessions[si];
    let from = s.engine.clone();
    if from == to {
        return Decision::None { why: "own" };
    }
    let (a, b) = (now.get(&from).cloned().unwrap_or_default(), now.get(to).cloned().unwrap_or_default());
    if a.print.is_empty() {
        return Decision::None { why: "empty" };
    }
    if a.print == b.print {
        return Decision::Same { from };
    }
    let to_played = sessions.iter().rev().find(|r| r.engine == to).map_or(0, |r| r.seconds);
    let conflict = |why| {
        if kept.iter().any(|k| k.from == from && k.to == to && k.a == a.print && k.b == b.print) {
            Decision::Kept { from: from.clone() }
        } else {
            Decision::Conflict { from: from.clone(), why, played: s.seconds, saved: a.newest, to_saved: b.newest, to_played }
        }
    };
    if a.print != s.after {
        return conflict("outside");
    }
    let moved = match s.others.get(to) {
        Some(p) => *p != b.print,
        None => b.newest > s.end,
    };
    if moved {
        return conflict("played");
    }
    let empty = b.print.is_empty();
    let (mut played, mut expect, mut found) = (0u64, s.after.clone(), empty);
    for r in sessions[..=si].iter().rev() {
        if r.engine == from {
            if r.after != expect {
                break;
            }
            if r.changed() {
                played += r.seconds;
            }
            expect = r.before.clone();
            if !empty && r.before == b.print {
                found = true;
                break;
            }
        } else if r.engine == to && r.changed() {
            break;
        }
    }
    if !found {
        return conflict("diverged");
    }
    if played >= MIN_PLAY {
        Decision::Take { from, played, saved: a.newest }
    } else {
        Decision::Short { from, played, saved: a.newest }
    }
}

/// The steps of [`take`], each a point where a cut is tested.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// The saves copied beside the target's, under `.cta-saves-new`.
    Copied,
    /// The copy checked against the source.
    Checked,
    /// The target's saves kept as a copy.
    Kept,
    /// The target's saves renamed `.cta-saves-old`.
    OldAside,
    /// The copy renamed `saves`.
    NewIn,
}

/// Copies `from` into `to` (made), links skipped, each file flushed to the disk; the bytes copied.
pub(super) fn copy_flushed(from: &Path, to: &Path) -> std::io::Result<u64> {
    fs::create_dir_all(to)?;
    let mut bytes = 0;
    for e in fs::read_dir(from)? {
        let e = e?;
        let md = e.metadata()?;
        if link(&md) {
            continue;
        }
        let dest = to.join(e.file_name());
        if md.is_dir() {
            bytes += copy_flushed(&e.path(), &dest)?;
        } else {
            bytes += fs::copy(e.path(), &dest)?;
            fs::OpenOptions::new().write(true).open(&dest)?.sync_all()?;
        }
    }
    Ok(bytes)
}

/// What [`take`] did: the copy of the saves replaced, if they were any.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    pub backup: Option<String>,
}

/// Puts engine `from`'s saves in place of engine `to`'s, whole or not at all. [`take_cut`] without cuts.
pub fn take(root: &Path, from: &str, to: &str, keep: usize) -> Result<Taken, String> {
    take_cut(root, from, to, keep, &mut |_| false)
}

/// [`take`], stopping dead (no cleaning up, as a power cut would) after the step for which `cut` says true.
pub fn take_cut(root: &Path, from: &str, to: &str, keep: usize, cut: &mut dyn FnMut(Step) -> bool) -> Result<Taken, String> {
    if from == to || ![from, to].iter().all(|e| ENGINES.contains(e)) {
        return Err("Moteur inconnu".into());
    }
    let failed = |e: String| format!("Sauvegarde commune non faite : {e}");
    let cutted = || Err("cut".to_string());
    recover(root)?;
    if !held(root, from) {
        return Err(failed(format!("aucune sauvegarde de {}", engine_name(from))));
    }
    let source = inside(root, &title_dir_of(root, from).join("saves"))?;
    let t = inside(root, &title_dir_of(root, to))?;
    let saves = inside(root, &t.join("saves"))?;
    fs::create_dir_all(&t).map_err(|e| failed(e.to_string()))?;
    let (new, old) = (t.join(".cta-saves-new"), t.join(".cta-saves-old"));
    let wanted = entries(&source);
    if let Err(e) = copy_flushed(&source, &new) {
        let _ = fs::remove_dir_all(&new);
        return Err(failed(e.to_string()));
    }
    if cut(Step::Copied) {
        return cutted();
    }
    // The same files, sizes and contents as the source's, and none unreadable.
    let got = entries(&new);
    let same = |x: &[Entry], y: &[Entry]| x.len() == y.len() && x.iter().zip(y).all(|(a, b)| a.path == b.path && a.size == b.size && a.hash == b.hash && !a.hash.is_empty());
    if wanted.is_empty() || !same(&wanted, &got) {
        let _ = fs::remove_dir_all(&new);
        return Err(failed("la copie ne correspond pas à l'original".into()));
    }
    if cut(Step::Checked) {
        return cutted();
    }
    let had = saves.exists();
    let backup = if had && !measure(&saves).2.is_empty() {
        match store_as(root, &saves, "share", engine_name(from), to) {
            Ok(id) => Some(id),
            Err(e) => {
                let _ = fs::remove_dir_all(&new);
                return Err(e);
            }
        }
    } else {
        None
    };
    if cut(Step::Kept) {
        return cutted();
    }
    if had {
        if let Err(e) = fs::rename(&saves, &old) {
            let _ = fs::remove_dir_all(&new);
            return Err(failed(e.to_string()));
        }
    }
    if cut(Step::OldAside) {
        return cutted();
    }
    if let Err(e) = fs::rename(&new, &saves) {
        if had {
            let _ = fs::rename(&old, &saves);
        }
        let _ = fs::remove_dir_all(&new);
        return Err(failed(e.to_string()));
    }
    if cut(Step::NewIn) {
        return cutted();
    }
    if had {
        let _ = fs::remove_dir_all(&old);
    }
    rotate_each(root, "share", to, keep);
    Ok(Taken { backup })
}

/// The copies of `kind` of `engine`'s saves past the newest `keep` removed.
pub fn rotate_each(root: &Path, kind: &str, engine: &str, keep: usize) {
    for b in backups(root).iter().filter(|b| b.meta.kind == kind && b.meta.engine == engine).skip(keep.max(1)) {
        if let Ok(p) = inside(root, &backups_dir(root).join(&b.id)) {
            let _ = fs::remove_dir_all(p);
        }
    }
}

/// What the start does before the game, the launcher's flag held.
#[derive(Debug, Clone, PartialEq)]
pub enum Before {
    /// Start; with a message for the page when something was done or failed.
    Go(Option<Value>),
    /// Do not start: the player is asked first (the message for the page).
    Ask(Value),
}

/// Before a start with engine `to`, the shared save `on`: what [`decide`] says done. A conflict is
/// asked unless `choice` answers it: `take` (the other's saves, `to`'s kept as a copy), `keep`
/// (`to`'s, not asked again while both stay as they are), `later` (start as is, asked next time).
pub fn before_start(root: &Path, to: &str, on: bool, choice: &str) -> Before {
    if !on || !ENGINES.contains(&to) {
        return Before::Go(None);
    }
    if let Err(e) = recover(root) {
        return Before::Go(Some(json!({"type": "share_done", "to": to, "error": e})));
    }
    let mut book = load(root);
    let now = sides(root);
    let taken = |from: &str, played: u64| match take(root, from, to, KEEP_EACH) {
        Ok(t) => Before::Go(Some(json!({"type": "share_done", "from": from, "to": to, "played": played, "backup": t.backup}))),
        Err(e) => Before::Go(Some(json!({"type": "share_done", "from": from, "to": to, "error": e}))),
    };
    match decide(true, to, &book.sessions, &now, &book.kept) {
        Decision::Take { from, played, .. } => taken(&from, played),
        Decision::Conflict { from, why, played, saved, to_saved, to_played } => match choice {
            "take" => taken(&from, played),
            "keep" => {
                let (a, b) = (now[&from].print.clone(), now[to].print.clone());
                book.kept.retain(|k| !(k.from == from && k.to == to));
                book.kept.push(Kept { from, to: to.to_string(), a, b });
                save(root, &book);
                Before::Go(None)
            }
            "later" => Before::Go(None),
            _ => Before::Ask(json!({"type": "share_ask", "from": from, "to": to, "why": why,
                "a": {"saved": saved, "played": played}, "b": {"saved": to_saved, "played": to_played}})),
        },
        _ => Before::Go(None),
    }
}

/// A game under way: whose, since when, its saves before.
#[derive(Debug, Clone)]
pub struct Began {
    pub engine: String,
    pub start: u64,
    pub before: String,
    at: std::time::Instant,
}

/// Noted as a game starts with `engine` (after anything [`before_start`] did).
pub fn begin(root: &Path, engine: &str) -> Began {
    Began { engine: engine.to_string(), start: ms(SystemTime::now()), before: side(root, engine).print, at: std::time::Instant::now() }
}

/// The game noted by [`begin`] has ended: recorded, and with `safety` a safety copy of its engine's
/// saves when it lasted [`MIN_PLAY`] or more and they changed. That copy's id, or why none was made.
pub fn end(root: &Path, b: Began, safety: bool) -> Option<Result<String, String>> {
    let seconds = b.at.elapsed().as_secs();
    end_after(root, b, seconds, safety)
}

/// [`end`] for a game of `seconds`.
pub fn end_after(root: &Path, b: Began, seconds: u64, safety: bool) -> Option<Result<String, String>> {
    let now = sides(root);
    let mine = now.get(&b.engine).cloned().unwrap_or_default();
    let others = now.iter().filter(|(e, _)| **e != b.engine).map(|(e, s)| (e.clone(), s.print.clone())).collect();
    let s = Session { engine: b.engine.clone(), start: b.start, end: ms(SystemTime::now()), seconds, before: b.before, after: mine.print.clone(), newest: mine.newest, others };
    let changed = s.changed();
    let mut book = load(root);
    book.sessions.push(s);
    let n = book.sessions.len();
    if n > KEEP_SESSIONS {
        book.sessions.drain(..n - KEEP_SESSIONS);
    }
    save(root, &book);
    if !(safety && changed && seconds >= MIN_PLAY && !mine.print.is_empty()) {
        return None;
    }
    Some(safety_copy(root, &b.engine))
}

/// A safety copy of an engine's saves now (kind `safety`), the ones past [`KEEP_EACH`] of that engine removed.
pub fn safety_copy(root: &Path, engine: &str) -> Result<String, String> {
    recover(root)?;
    let saves = saves_of(root, engine).ok_or_else(|| "Moteur inconnu".to_string())?;
    if measure(&saves).2.is_empty() {
        return Err("Aucune sauvegarde à copier.".into());
    }
    let id = store_as(root, &saves, "safety", engine_name(engine), engine)?;
    rotate_each(root, "safety", engine, KEEP_EACH);
    Ok(id)
}

/// The shared save as the Saves page shows it: on or not, the last game that changed saves, and
/// what a start of each engine would do now. Reads only.
pub fn state(root: &Path, on: bool, safety: bool) -> Value {
    let book = load(root);
    let now = sides(root);
    let last = book.sessions.iter().rev().find(|s| s.changed()).map(|s| json!({"engine": s.engine, "seconds": s.seconds, "end": s.end}));
    let each: BTreeMap<&str, Decision> = ENGINES.iter().map(|e| (*e, decide(on, e, &book.sessions, &now, &book.kept))).collect();
    json!({"on": on, "safety": safety, "min": MIN_PLAY, "keep": KEEP_EACH, "last": last, "engines": each})
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCID: &str = "0009000000000001\\00000000-0000-0000-0000-00007952987a";

    fn root(name: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("cta-share-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        fs::create_dir_all(&r).unwrap();
        r
    }

    /// An engine's saves as the game lays them out (as every engine's real folder has them), with
    /// its own files beside them; `extra` adds Mandy's `hash` file in each version.
    fn put(root: &Path, engine: &str, slot: &str, extra: bool) {
        let t = root.join(engine).join("data").join(TITLE);
        let mut files = vec![
            (format!("saves\\{SCID}\\Player~333dc56ddffd8ea0\\v407\\0"), "player".to_string()),
            (format!("saves\\{SCID}\\Player~333dc56ddffd8ea0\\v407\\manifest"), "m".into()),
            (format!("saves\\{SCID}\\SARC0015~f3ad35e1a05a7da0\\v217\\0"), slot.into()),
            (format!("saves\\{SCID}\\SARC0015~f3ad35e1a05a7da0\\v217\\manifest"), "m".into()),
            (format!("saves\\{SCID}\\SettingsProfileSettings~0b4e25fca06268d0\\v15\\0"), "profile".into()),
            (format!("saves\\{SCID}\\SettingsProfileSettings~0b4e25fca06268d0\\v15\\manifest"), "m".into()),
            ("settings.ini".into(), format!("own settings of {engine}")),
            ("controls.ini".into(), format!("own keys of {engine}")),
            ("storage\\settings\\settings.xml".into(), "<s/>".into()),
        ];
        if extra {
            files.push((format!("saves\\{SCID}\\SARC0015~f3ad35e1a05a7da0\\v217\\hash"), "12345678".into()));
        }
        for (rel, text) in files {
            let p = t.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
    }

    fn slot(root: &Path, engine: &str) -> String {
        fs::read_to_string(root.join(engine).join("data").join(TITLE).join("saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0")).unwrap_or_default()
    }

    fn sess(engine: &str, seconds: u64, before: &str, after: &str, others: &[(&str, &str)]) -> Session {
        Session { engine: engine.into(), start: 1000, end: 2000, seconds, before: before.into(), after: after.into(), newest: 1500,
            others: others.iter().map(|(e, p)| (e.to_string(), p.to_string())).collect() }
    }

    fn now(list: &[(&str, &str, u64)]) -> BTreeMap<String, Side> {
        list.iter().map(|(e, p, t)| (e.to_string(), Side { print: p.to_string(), newest: *t })).collect()
    }

    #[test]
    fn what_a_start_does_in_each_case() {
        let take = |from: &str, played| Decision::Take { from: from.into(), played, saved: 1500 };
        let short = |from: &str, played| Decision::Short { from: from.into(), played, saved: 1500 };
        // Larp played 12 min from the saves Vodka has, Vodka untouched since: Vodka takes them.
        let s = [sess("larp", 720, "P0", "P1", &[("vodka", "P0")])];
        let n = now(&[("larp", "P1", 1500), ("vodka", "P0", 900)]);
        assert_eq!(decide(true, "vodka", &s, &n, &[]), take("larp", 720));
        // The option off: nothing, whatever there is.
        assert_eq!(decide(false, "vodka", &s, &n, &[]), Decision::Off);
        // The same engine again.
        assert_eq!(decide(true, "larp", &s, &n, &[]), Decision::None { why: "own" });
        // Less than 10 minutes: told, not taken; exactly 10 taken.
        assert_eq!(decide(true, "vodka", &[sess("larp", 599, "P0", "P1", &[("vodka", "P0")])], &n, &[]), short("larp", 599));
        assert_eq!(decide(true, "vodka", &[sess("larp", 600, "P0", "P1", &[("vodka", "P0")])], &n, &[]), take("larp", 600));
        // Two short games in a row count together.
        let two = [sess("larp", 400, "P0", "Pm", &[("vodka", "P0")]), sess("larp", 300, "Pm", "P1", &[("vodka", "P0")])];
        assert_eq!(decide(true, "vodka", &two, &n, &[]), take("larp", 700));
        // Vodka has no saves: taken (enough play).
        let n0 = now(&[("larp", "P1", 1500), ("vodka", "", 0)]);
        assert_eq!(decide(true, "vodka", &[sess("larp", 720, "P0", "P1", &[("vodka", "")])], &n0, &[]), take("larp", 720));
        // Larp has none now: nothing to take.
        assert_eq!(decide(true, "vodka", &s, &now(&[("larp", "", 0), ("vodka", "P0", 900)]), &[]), Decision::None { why: "empty" });
        // First run: no game recorded, or none that changed saves.
        assert_eq!(decide(true, "vodka", &[], &n, &[]), Decision::None { why: "history" });
        assert_eq!(decide(true, "vodka", &[sess("larp", 900, "P1", "P1", &[])], &n, &[]), Decision::None { why: "history" });
        // The same content on both sides.
        assert_eq!(decide(true, "vodka", &s, &now(&[("larp", "P1", 1500), ("vodka", "P1", 99)]), &[]), Decision::Same { from: "larp".into() });
    }

    #[test]
    fn conflicts_are_never_settled_alone() {
        let conflict = |why, to_played| Decision::Conflict { from: "larp".into(), why, played: 720, saved: 1500, to_saved: 900, to_played };
        let n = now(&[("larp", "P1", 1500), ("vodka", "V1", 900)]);
        // Vodka's saves changed after Larp's game ended (a restore by hand, another program).
        let s = [sess("larp", 720, "P0", "P1", &[("vodka", "V0")])];
        assert_eq!(decide(true, "vodka", &s, &n, &[]), conflict("played", 0));
        // Vodka played on its own before: its saves are not a state Larp's went through.
        let s = [sess("vodka", 1800, "P0", "V1", &[]), sess("larp", 720, "P0", "P1", &[("vodka", "V1")])];
        assert_eq!(decide(true, "vodka", &s, &n, &[]), conflict("diverged", 1800));
        // Larp's saves changed since its game (restored by hand): what it holds is not what was played.
        let s = [sess("larp", 720, "P0", "P1", &[("vodka", "V1")])];
        assert_eq!(decide(true, "vodka", &s, &now(&[("larp", "P2", 1500), ("vodka", "V1", 900)]), &[]),
            Decision::Conflict { from: "larp".into(), why: "outside", played: 720, saved: 1500, to_saved: 900, to_played: 0 });
        // A short game that changed saves Vodka does not have, from other saves than Vodka's: asked too.
        let s = [sess("larp", 120, "P0", "P1", &[("vodka", "V1")])];
        assert!(matches!(decide(true, "vodka", &s, &n, &[]), Decision::Conflict { why: "diverged", .. }));
        // Kept by the player: not asked again while both are as they were, asked once either changes.
        let k = [Kept { from: "larp".into(), to: "vodka".into(), a: "P1".into(), b: "V1".into() }];
        assert_eq!(decide(true, "vodka", &s, &n, &k), Decision::Kept { from: "larp".into() });
        assert!(matches!(decide(true, "vodka", &s, &now(&[("larp", "P1", 1500), ("vodka", "V2", 900)]), &k), Decision::Conflict { .. }));
        // Larp's own saves changed outside a game between two of its games: the line back is cut there.
        let s = [sess("larp", 400, "P0", "Pm", &[("vodka", "P0")]), sess("larp", 720, "Px", "P1", &[("vodka", "P0")])];
        assert!(matches!(decide(true, "vodka", &s, &now(&[("larp", "P1", 1500), ("vodka", "P0", 900)]), &[]), Decision::Conflict { why: "diverged", .. }));
    }

    #[test]
    fn the_clock_does_not_order_the_games() {
        // The PC's clock went back during Larp's game: its end is "before" Vodka's last write. The
        // prints say Vodka did not change since, so Larp's are newer all the same.
        let mut s = sess("larp", 720, "P0", "P1", &[("vodka", "P0")]);
        s.end = 10;
        let n = now(&[("larp", "P1", 5), ("vodka", "P0", 999_999)]);
        assert!(matches!(decide(true, "vodka", &[s.clone()], &n, &[]), Decision::Take { .. }));
        // A game recorded without the others' prints: a write after its end is a conflict, not a guess.
        s.others.clear();
        assert!(matches!(decide(true, "vodka", &[s.clone()], &n, &[]), Decision::Conflict { why: "played", .. }));
        s.end = 1_000_000;
        assert!(matches!(decide(true, "vodka", &[s], &n, &[]), Decision::Take { .. }));
        // The last game is the last recorded, whatever its times say.
        let mut a = sess("vodka", 900, "P0", "V1", &[("larp", "P0")]);
        a.end = 9_000_000;
        let b = sess("larp", 900, "V1", "P1", &[("vodka", "V1")]);
        assert!(matches!(decide(true, "vodka", &[a, b], &now(&[("larp", "P1", 1), ("vodka", "V1", 2)]), &[]), Decision::Take { .. }));
    }

    #[test]
    fn print_is_content_not_times() {
        let r = root("print");
        put(&r, "larp", "slot-1", false);
        let s1 = side(&r, "larp");
        assert!(s1.print.starts_with('c') && s1.newest > 0);
        let f = r.join("larp\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0");
        // Rewritten with the same bytes later: the same print. Other bytes of the same size: another.
        std::thread::sleep(std::time::Duration::from_millis(30));
        fs::write(&f, "slot-1").unwrap();
        assert_eq!(side(&r, "larp").print, s1.print);
        fs::write(&f, "slot-2").unwrap();
        assert_ne!(side(&r, "larp").print, s1.print);
        // Only `saves` counts: the engine's own files change nothing.
        let p = side(&r, "larp").print;
        fs::write(r.join("larp\\data\\7952987A\\settings.ini"), "changed").unwrap();
        assert_eq!(side(&r, "larp").print, p);
        assert_eq!(side(&r, "other"), Side::default());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn the_four_engines_folders_on_fake_trees() {
        let r = root("four");
        for (e, extra) in [("larp", false), ("vodka", false), ("bogdy", false), ("mandy", true)] {
            put(&r, e, &format!("slot of {e}"), extra);
            assert!(held(&r, e), "{e} laid out as the game writes");
            assert!(!side(&r, e).print.is_empty());
        }
        // Mandy's `hash` files travel with its saves, and nothing of its own beside them.
        take(&r, "mandy", "larp", KEEP_EACH).unwrap();
        assert_eq!(slot(&r, "larp"), "slot of mandy");
        assert!(r.join("larp\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\hash").is_file());
        assert_eq!(fs::read_to_string(r.join("larp\\data\\7952987A\\controls.ini")).unwrap(), "own keys of larp");
        assert_eq!(side(&r, "larp").print, side(&r, "mandy").print);
        for (from, to) in [("larp", "vodka"), ("vodka", "bogdy"), ("bogdy", "mandy")] {
            take(&r, from, to, KEEP_EACH).unwrap();
            assert_eq!(side(&r, to).print, side(&r, from).print, "{from} -> {to}");
            assert_eq!(fs::read_to_string(r.join(to).join("data").join(TITLE).join("settings.ini")).unwrap(), format!("own settings of {to}"));
        }
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_take_keeps_what_it_replaces_and_rotates_per_engine() {
        let r = root("take");
        put(&r, "larp", "slot larp", false);
        put(&r, "vodka", "slot vodka", false);
        let vodka_before = side(&r, "vodka").print;
        assert!(take(&r, "larp", "larp", 10).is_err() && take(&r, "larp", "other", 10).is_err() && take(&r, "bogdy", "larp", 10).is_err());
        let t = take(&r, "larp", "vodka", 10).unwrap();
        assert_eq!(slot(&r, "vodka"), "slot larp");
        let id = t.backup.expect("Vodka's saves kept");
        let b = backups(&r).into_iter().find(|b| b.id == id).unwrap();
        assert_eq!((b.meta.kind.as_str(), b.meta.engine.as_str(), b.meta.label.as_str()), ("share", "vodka", "Larp"));
        assert!(id.ends_with("_vodka_share"), "{id}");
        // Put back from the Saves page: into Vodka, its saves as they were.
        restore(&r, &id, 5).unwrap();
        assert_eq!(side(&r, "vodka").print, vodka_before);
        assert_eq!(slot(&r, "larp"), "slot larp", "Larp untouched by a restore of Vodka's copy");
        // Rotation: the last 3 of this kind for this engine; Larp's and other kinds untouched.
        let hand = backup(&r, "mine").unwrap();
        let larp_safety = safety_copy(&r, "larp").unwrap();
        for i in 0..5 {
            fs::write(r.join("vodka\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), format!("v{i}")).unwrap();
            take(&r, "larp", "vodka", 3).unwrap();
        }
        let left: Vec<_> = backups(&r);
        assert_eq!(left.iter().filter(|b| b.meta.kind == "share" && b.meta.engine == "vodka").count(), 3);
        assert!(left.iter().any(|b| b.id == hand) && left.iter().any(|b| b.id == larp_safety));
        let _ = fs::remove_dir_all(&r);
    }

    /// Larp's and Vodka's saves, and the set of files Vodka's hold, as a test reads them.
    fn set(r: &Path, engine: &str) -> Vec<(String, u64, String)> {
        saves_of(r, engine).map(|s| entries(&s).into_iter().map(|e| (e.path, e.size, e.hash)).collect()).unwrap_or_default()
    }

    #[test]
    fn a_cut_at_any_step_leaves_one_whole_set() {
        for step in [Step::Copied, Step::Checked, Step::Kept, Step::OldAside, Step::NewIn] {
            let r = root(&format!("cut-{step:?}"));
            put(&r, "larp", "slot larp, longer", false);
            put(&r, "vodka", "slot vodka", false);
            let (old, new) = (set(&r, "vodka"), set(&r, "larp"));
            let res = take_cut(&r, "larp", "vodka", 10, &mut |s| s == step);
            assert_eq!(res, Err("cut".into()));
            // As the cut left it: the saves folder is whole (old or new) or absent with the old aside.
            let t = r.join("vodka\\data\\7952987A");
            let now = set(&r, "vodka");
            assert!(now == old || now == new || (now.is_empty() && t.join(".cta-saves-old").is_dir()), "{step:?}: {now:?}");
            // The next start puts it right, before anything else.
            recover(&r).unwrap();
            let after = set(&r, "vodka");
            let want = if step == Step::NewIn { &new } else { &old };
            assert_eq!(&after, want, "{step:?}");
            assert!(!t.join(".cta-saves-old").exists() && !t.join(".cta-saves-new").exists(), "{step:?}");
            // Nothing replaced is ever lost: after the swap, the old saves are in a copy.
            if step == Step::NewIn || step == Step::Kept {
                assert!(backups(&r).iter().any(|b| b.meta.engine == "vodka"), "{step:?}");
            }
            assert_eq!(set(&r, "larp"), new, "the source untouched");
            // And the take goes through afterwards.
            take(&r, "larp", "vodka", 10).unwrap();
            assert_eq!(set(&r, "vodka"), new);
            let _ = fs::remove_dir_all(&r);
        }
    }

    #[test]
    fn a_copy_that_differs_is_not_put_in() {
        let r = root("check");
        put(&r, "larp", "slot larp", false);
        put(&r, "vodka", "slot vodka", false);
        let old = set(&r, "vodka");
        // The copy changed between the copy and its check (a disk that lies, another program).
        let mut spoil = |s: Step| {
            if s == Step::Copied {
                fs::write(r.join("vodka\\data\\7952987A\\.cta-saves-new").join(SCID).join("Player~333dc56ddffd8ea0\\v407\\0"), "rotten").unwrap();
            }
            false
        };
        assert!(take_cut(&r, "larp", "vodka", 10, &mut spoil).unwrap_err().contains("ne correspond pas"));
        assert_eq!(set(&r, "vodka"), old);
        assert!(!r.join("vodka\\data\\7952987A\\.cta-saves-new").exists() && backups(&r).is_empty());
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn games_recorded_then_a_start_takes_asks_or_does_nothing() {
        let r = root("flow");
        put(&r, "larp", "slot 1", false);
        put(&r, "vodka", "slot 1", false);
        // Off: nothing at all.
        assert_eq!(before_start(&r, "vodka", false, ""), Before::Go(None));
        // A game of 12 minutes with Larp that saved.
        let b = begin(&r, "larp");
        fs::write(r.join("larp\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 2").unwrap();
        assert_eq!(end_after(&r, b, 720, false), None);
        assert!(matches!(state(&r, true, false)["engines"]["vodka"]["state"].as_str(), Some("take")));
        let Before::Go(Some(m)) = before_start(&r, "vodka", true, "") else { panic!("taken") };
        assert_eq!((m["type"].as_str(), m["from"].as_str(), m["played"].as_u64()), (Some("share_done"), Some("larp"), Some(720)));
        assert!(m["backup"].is_string() && m.get("error").is_none());
        assert_eq!(slot(&r, "vodka"), "slot 2");
        assert_eq!(before_start(&r, "vodka", true, ""), Before::Go(None), "the same now: nothing more");
        // Vodka plays on (10 min, a safety copy asked), Larp is started: Vodka's come back to Larp.
        let b = begin(&r, "vodka");
        fs::write(r.join("vodka\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 3").unwrap();
        let safe = end_after(&r, b, 600, true).expect("a safety copy").unwrap();
        assert_eq!(backups(&r).into_iter().find(|x| x.id == safe).unwrap().meta.kind, "safety");
        assert!(matches!(before_start(&r, "larp", true, ""), Before::Go(Some(_))));
        assert_eq!(slot(&r, "larp"), "slot 3");
        // Both go their own way: Larp saves in a short game, Vodka is changed outside: asked.
        let b = begin(&r, "larp");
        fs::write(r.join("larp\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 4 larp").unwrap();
        end_after(&r, b, 900, false);
        fs::write(r.join("vodka\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 4 vodka").unwrap();
        let Before::Ask(q) = before_start(&r, "vodka", true, "") else { panic!("asked") };
        assert_eq!((q["type"].as_str(), q["from"].as_str(), q["to"].as_str(), q["a"]["played"].as_u64()), (Some("share_ask"), Some("larp"), Some("vodka"), Some(900)));
        assert!(q["a"]["saved"].as_u64().unwrap() > 0 && q["b"]["saved"].as_u64().unwrap() > 0);
        // Later: starts as is, asked again. Keep: starts as is, not asked again. Take: Larp's, Vodka's kept.
        assert_eq!(before_start(&r, "vodka", true, "later"), Before::Go(None));
        assert!(matches!(before_start(&r, "vodka", true, ""), Before::Ask(_)));
        assert_eq!(before_start(&r, "vodka", true, "keep"), Before::Go(None));
        assert_eq!(before_start(&r, "vodka", true, ""), Before::Go(None));
        assert_eq!(slot(&r, "vodka"), "slot 4 vodka");
        assert_eq!(state(&r, true, false)["engines"]["vodka"]["state"], "kept");
        fs::write(r.join("vodka\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 5 vodka").unwrap();
        let Before::Go(Some(m)) = before_start(&r, "vodka", true, "take") else { panic!("taken") };
        assert!(m["backup"].is_string());
        assert_eq!(slot(&r, "vodka"), "slot 4 larp");
        let kept = backups(&r).into_iter().find(|b| b.meta.kind == "share" && b.meta.engine == "vodka" && Some(b.id.as_str()) == m["backup"].as_str()).unwrap();
        assert_eq!(fs::read_to_string(backups_dir(&r).join(&kept.id).join("saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0")).unwrap(), "slot 5 vodka");
        // The record survives a launcher restart, and a broken one is an empty one.
        assert!(load(&r).sessions.len() == 3);
        fs::write(book_path(&r), "{not json").unwrap();
        assert!(load(&r).sessions.is_empty());
        assert_eq!(before_start(&r, "bogdy", true, ""), Before::Go(None));
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn a_short_game_is_told_not_taken_and_no_safety_copy() {
        let r = root("short");
        put(&r, "larp", "slot 1", false);
        put(&r, "bogdy", "slot 1", false);
        let b = begin(&r, "larp");
        fs::write(r.join("larp\\data\\7952987A\\saves").join(SCID).join("SARC0015~f3ad35e1a05a7da0\\v217\\0"), "slot 2").unwrap();
        assert_eq!(end_after(&r, b, 240, true), None, "under 10 minutes: no safety copy");
        let st = state(&r, true, true);
        assert_eq!(st["engines"]["bogdy"]["state"], "short");
        assert_eq!(st["engines"]["bogdy"]["played"], 240);
        assert_eq!(st["last"]["engine"], "larp");
        assert_eq!(before_start(&r, "bogdy", true, ""), Before::Go(None));
        assert_eq!(slot(&r, "bogdy"), "slot 1");
        assert_eq!(state(&r, false, false)["engines"]["bogdy"]["state"], "off");
        // A long game that changed nothing: no safety copy either.
        let b = begin(&r, "bogdy");
        assert_eq!(end_after(&r, b, 3000, true), None);
        let _ = fs::remove_dir_all(&r);
    }

    /// Each engine's save files on a real install, names and sizes only, read only:
    /// `CTA_SAVES_ROOT=<game folder> cargo test real_share -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn real_share() {
        let Ok(root) = std::env::var("CTA_SAVES_ROOT") else { return };
        let root = Path::new(&root);
        for e in ENGINES {
            let list = saves_of(root, e).filter(|s| s.is_dir()).map(|s| entries(&s)).unwrap_or_default();
            println!("{e}: held {} files {} bytes {} print {}", held(root, e), list.len(), list.iter().map(|x| x.size).sum::<u64>(), print_of(&list));
            for x in list {
                println!("  {} {}", x.path, x.size);
            }
        }
    }
}
