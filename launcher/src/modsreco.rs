//! The recommended mods (Mods › Recommandés): the owner's own list, each mod taken from its author's own
//! release and put by the launcher where its author says, on the engines that take it. Nothing is kept
//! on another server, no installer of an author's is ever run, nothing is copied before the file is
//! checked, and only what the launcher copied is ever removed.
//!
//! One install: the author's latest release asked → the file downloaded beside the logs → its size and
//! SHA-256 checked (the git blob SHA-1 for the two mods with no release) → the recipe's files read from
//! the archive in memory → for each engine: every file written beside its place, then all put in place
//! at once, or none → recorded (`logs\launcher\mods_installed.json`).
//!
//! Messages (JSON), page → launcher:
//! - `{"cmd":"reco"}` → `reco_list` · `{"cmd":"reco_check","force":bool}` → `reco_latest` per mod, then `reco_list`
//! - `{"cmd":"reco_install","id","engines":["larp"],"turn_off":bool,"adopt":bool}` → `reco_step`…, `reco_done`
//! - `{"cmd":"reco_update","id"}`: the same, on every engine the launcher put it on
//! - `{"cmd":"reco_remove","id","engines":[…],"steps":bool}` → `reco_done` · `{"cmd":"reco_stop"}` · `{"cmd":"reco_page","id"}`
//!
//! Launcher → page:
//! ```text
//! {"type":"reco_list","running":bool,"mods":[{"id","name","kind","author","repo","licence","images":[],
//!   "flags":["love","always_on","self_update","licence","warp","saves","win11"],
//!   "latest":{"version","size"}|null,"error":"…"|null,"size":<bytes of the version we read>,"selfupdate":bool,
//!   "engines":{"larp":{"support":"yes|seen|unknown","here":bool,"vise":bool,"state":"none|ours|yours",
//!     "on":bool,"version","update":bool,"files":[path],"block":{"code","who":["Kerosene"]}|null}}}],
//!  "vise":{"larp":"none|ours|yours"},"vise_size":<bytes>}
//! {"type":"reco_latest","id","version","size","error"}
//! {"type":"reco_step","id","step":"ask|download|verify|copy","what":"<name>","done","total","engine"}
//! {"type":"reco_done","id","op":"install|update|remove","error":"…"|null,
//!  "report":{"version","engines":{"larp":{"ok":bool,"code","error","vise":"added|updated|kept|removed|null","cut":[],"kept":[{"path","why"}]}}}}
//! ```
//! `block.code`: `loaders` (the other loader is in use: `turn_off` cuts it), `love` (the other of the two is
//! there: it goes first, by its own steps), `taken` (another file already has the loader's name).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::modsx::{self, RecFile, ENGINES};

pub mod menyoo;

/// Set to give up the install under way.
pub static STOP: AtomicBool = AtomicBool::new(false);
/// Set while the launcher itself puts or removes a mod.
pub static BUSY: AtomicBool = AtomicBool::new(false);

const RUNNING: &str = "Ferme le jeu avant de changer les mods.";
const NO_ANSWER: &str = "Aucune version publiée à cette adresse (ou pas de connexion).";
const CANCELLED: &str = "Téléchargement annulé : rien n'a été installé.";
const DIFFERENT: &str = "Fichier téléchargé différent de celui publié (empreinte SHA-256) : rien n'a été installé.";
const NO_SUM: &str = "Cette version n'a pas de somme de contrôle : rien n'est installé.";
const NOT_AS_EXPECTED: &str = "Le paquet de l'auteur a changé de forme : rien n'a été installé.";
const THERE: &str = "Déjà là, et pas mis par le launcher : ";
const UNSAFE: &str = "Archive refusée (chemin ou taille suspects) : rien n'a été installé.";

// --- The catalogue ---

/// What tells that a mod goes on an engine: its author's own words, seen loaded there by us (the owner's
/// PC, 2026-12-21), or nobody's yet. A mod seen nowhere is said "not tested by us yet" on its card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Support {
    Yes,
    Seen,
    Unknown,
}

impl Support {
    fn word(self) -> &'static str {
        match self {
            Support::Yes => "yes",
            Support::Seen => "seen",
            Support::Unknown => "unknown",
        }
    }
}

enum Source {
    /// GitHub's releases of `owner/name`.
    GitHub(&'static str),
    /// A Gitea server's releases: its address, `owner/name`.
    Gitea(&'static str, &'static str),
    /// No release: the one file of the repository, named by its content (git's own SHA-1 of it), so it can
    /// only ever be that file: `owner/name`, SHA-1, size, the day it was put there.
    Blob(&'static str, &'static str, u64, &'static str),
}

/// A release's file by its name: how it starts, how it ends, what it must not hold.
type Asset = (&'static str, &'static str, &'static str);

/// What to do with a file at its place when one is there that the launcher did not put.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum As {
    /// The mod's own: refused rather than written over (unless the player hands his copy over).
    Own,
    /// A loader other mods share: the one there is kept.
    Shared,
    /// The player's settings: written once, never again.
    Keep,
    /// VISE's bridge for ViceHook's mods: only on an engine that has no ViceHook at all.
    Bridge,
}

/// `from` in the archive (`*/` its one top folder, a `/` at the end a whole folder) → `to` under the
/// engine: `{bin}`, `{mods}` the folder its own loader reads, `{vh}` the one ViceHook reads.
struct Rule {
    from: &'static str,
    to: &'static str,
    how: As,
    /// Only on these engines (none named: all).
    only: &'static [&'static str],
}

const fn r(from: &'static str, to: &'static str, how: As) -> Rule {
    Rule { from, to, how, only: &[] }
}

pub struct Reco {
    pub id: &'static str,
    kind: &'static str,
    author: &'static str,
    repo: &'static str,
    licence: &'static str,
    images: &'static [&'static str],
    flags: &'static [&'static str],
    source: Source,
    assets: &'static [Asset],
    /// The size of the version read for this list, shown until the author's server answers.
    size: u64,
    pub engines: &'static [(&'static str, Support)],
    /// The engines where it loads through VISE.
    vise: &'static [&'static str],
    rules: &'static [Rule],
    /// Paths of the archive never taken though a folder of the recipe holds them.
    skip: &'static [&'static str],
}

use As::{Bridge, Keep, Own, Shared};
use Support::{Seen, Unknown, Yes};

const ALL: &[&str] = &["larp", "vodka", "bogdy", "mandy"];
const LOVE_RULES: &[Rule] = &[
    Rule { from: "love", to: "{bin}/winmm.dll", how: Own, only: &["larp"] },
    Rule { from: "love", to: "{bin}/plugins/{id}.asi", how: Own, only: &["vodka", "bogdy", "mandy"] },
];

pub const LIST: &[Reco] = &[
    Reco {
        id: "kerosene", kind: "menu", author: "ACDevkit", repo: "https://github.com/ACDevkit/Kerosene", licence: "MIT",
        images: &["https://raw.githubusercontent.com/ACDevkit/Kerosene/main/art/kerosene-menu-showcase.png", "https://raw.githubusercontent.com/ACDevkit/Kerosene/main/art/kerosene-vehicles-weapons.png"],
        flags: &[], source: Source::GitHub("ACDevkit/Kerosene"), assets: &[("Kerosene-", "-larp.zip", "darner")], size: 11_870_655,
        // VIctory's family has another package of its author's, and Bogdy its own ViceHook: not offered there.
        engines: &[("larp", Seen), ("vodka", Seen), ("mandy", Unknown)], vise: &[],
        rules: &[
            // Mandy's own loader takes ViceHook.dll by itself: no second way in.
            Rule { from: "bin/xinput1_4.dll", to: "{bin}/xinput1_4.dll", how: Shared, only: &["larp", "vodka"] },
            r("mods/ViceHook.dll", "{vh}/ViceHook.dll", Shared),
            r("mods/Kerosene.asi", "{vh}/Kerosene.asi", Own),
            r("mods/Kerosene/", "{vh}/Kerosene/", Own),
        ],
        // Its own updater: the launcher does that, from the same releases.
        skip: &["mods/Kerosene/update.bat", "mods/Kerosene/update.sh", "mods/Kerosene/updater/"],
    },
    Reco {
        id: "palmline", kind: "menu", author: "Raxu14", repo: "https://github.com/Raxu14/palmline", licence: "GPL-3.0-or-later",
        images: &["https://raw.githubusercontent.com/Raxu14/palmline/main/images/hero.png", "https://raw.githubusercontent.com/Raxu14/palmline/main/images/menu-world-slider.png"],
        flags: &[], source: Source::GitHub("Raxu14/palmline"), assets: &[("palmline.dll", "", ""), ("palmline_core.dll", "", "")], size: 3_103_232,
        engines: &[("larp", Unknown), ("vodka", Seen), ("bogdy", Unknown), ("mandy", Seen)], vise: &[],
        rules: &[r("palmline.dll", "{mods}/palmline.dll", Own), r("palmline_core.dll", "{mods}/palmline/palmline_core.dll", Own)], skip: &[],
    },
    Reco {
        id: "homestead", kind: "experience", author: "seven", repo: "https://git.gtahub.st/seven/homestead", licence: "LICENSE.md",
        images: &["https://git.gtahub.st/seven/homestead/raw/branch/main/assets/homes.jpg", "https://git.gtahub.st/seven/homestead/raw/branch/main/assets/homestead-dark.png"],
        flags: &["licence", "warp", "saves"], source: Source::Gitea("https://git.gtahub.st", "seven/homestead"), assets: &[("Homestead-", ".zip", "pengvin")], size: 80_355_809,
        // Its author played it on LarpCity 1.3.1, "not yet on 1.4".
        engines: &[("larp", Unknown), ("vodka", Yes), ("bogdy", Yes), ("mandy", Seen)], vise: &[],
        rules: &[r("homestead.dll", "{mods}/homestead.dll", Own), r("Homestead/", "{mods}/Homestead/", Own)], skip: &[],
    },
    Reco {
        id: "spotify-radio", kind: "experience", author: "c4k3ss", repo: "https://github.com/c4k3ss/GTA-VI-Spotify-Radio", licence: "MIT",
        images: &["https://raw.githubusercontent.com/c4k3ss/GTA-VI-Spotify-Radio/main/docs/images/banner.png", "https://raw.githubusercontent.com/c4k3ss/GTA-VI-Spotify-Radio/main/docs/images/screenshot-1.png"],
        flags: &["self_update", "win11"], source: Source::GitHub("c4k3ss/GTA-VI-Spotify-Radio"), assets: &[("vi_radio.asi", "", "")], size: 1_144_320,
        engines: &[("larp", Yes), ("vodka", Yes), ("bogdy", Unknown), ("mandy", Yes)], vise: &[],
        rules: &[r("vi_radio.asi", "{mods}/vi_radio.asi", Own)], skip: &[],
    },
    Reco {
        id: "modmee", kind: "experience", author: "Modmee", repo: "https://github.com/Modmee/modmee-character-editor", licence: "GPL-3.0",
        images: &["https://raw.githubusercontent.com/Modmee/modmee-character-editor/main/assets/editor.jpg", "https://raw.githubusercontent.com/Modmee/modmee-character-editor/main/assets/banner.png"],
        flags: &["saves"], source: Source::GitHub("Modmee/modmee-character-editor"), assets: &[("ModmeeCharacterEditor-", "-Universal.zip", "")], size: 19_082_675,
        engines: &[("larp", Unknown), ("vodka", Yes), ("bogdy", Unknown), ("mandy", Seen)], vise: ALL,
        rules: &[r("payload/editor/plugins/modmee.asi", "{bin}/plugins/modmee.asi", Own), r("payload/editor/plugins/", "{bin}/plugins/", Own)], skip: &[],
    },
    Reco {
        id: "no-honor", kind: "experience", author: "noburuboer", repo: "https://github.com/noburuboer/gta6-no-honor", licence: "MIT",
        images: &["https://raw.githubusercontent.com/noburuboer/gta6-no-honor/main/assets/banner-16x9.png", "https://raw.githubusercontent.com/noburuboer/gta6-no-honor/main/assets/banner.png"],
        flags: &["always_on"], source: Source::GitHub("noburuboer/gta6-no-honor"), assets: &[("NoHonor-", ".zip", "EasySetup")], size: 10_050,
        engines: &[("larp", Yes), ("vodka", Yes), ("bogdy", Yes), ("mandy", Seen)], vise: ALL,
        rules: &[r("scripts/no_honor.luau", "{bin}/scripts/no_honor.luau", Own)], skip: &[],
    },
    Reco {
        id: "vicky-love", kind: "experience", author: "Cosatal", repo: "https://github.com/Cosatal/Vicky-Love", licence: "GPL-3.0-or-later",
        images: &["https://raw.githubusercontent.com/Cosatal/Vicky-Love/main/docs/vicky-prison.webp", "https://raw.githubusercontent.com/Cosatal/Vicky-Love/main/docs/vicky-cutscene.webp"],
        flags: &["love", "saves"], source: Source::Blob("Cosatal/Vicky-Love", "5583f778865e522696513a244e693865cfa81a78", 418_816, "2026-12-10"), assets: &[], size: 418_816,
        engines: &[("larp", Yes), ("vodka", Unknown), ("bogdy", Unknown), ("mandy", Unknown)], vise: &["vodka", "bogdy", "mandy"], rules: LOVE_RULES, skip: &[],
    },
    Reco {
        id: "mandy-love", kind: "experience", author: "Cosatal", repo: "https://github.com/Cosatal/Mandy-love", licence: "GPL-3.0-or-later",
        images: &[], flags: &["love", "saves"], source: Source::Blob("Cosatal/Mandy-love", "14701381ec7029b91a2b393afe35e3303cf6d8dd", 418_304, "2026-12-08"), assets: &[], size: 418_304,
        engines: &[("larp", Yes), ("vodka", Unknown), ("bogdy", Unknown), ("mandy", Unknown)], vise: &["vodka", "bogdy", "mandy"], rules: LOVE_RULES, skip: &[],
    },
    Reco {
        id: "drivehud", kind: "experience", author: "evaildev", repo: "https://github.com/evaildev/DriveHUD", licence: "GPL-3.0-or-later",
        images: &["https://raw.githubusercontent.com/evaildev/DriveHUD/main/images/banner-speedometer.jpg", "https://raw.githubusercontent.com/evaildev/DriveHUD/main/images/gallery-6-route.jpg"],
        flags: &[], source: Source::GitHub("evaildev/DriveHUD"), assets: &[("evail-drivehud-", ".zip", "")], size: 814_217,
        engines: &[("larp", Yes), ("vodka", Yes), ("bogdy", Yes), ("mandy", Yes)], vise: &[],
        rules: &[r("*/files/drivehud.dll", "{mods}/drivehud.dll", Own)], skip: &[],
    },
];

/// VISE, brought in for the mods that need it and never offered by itself: without its menu
/// (`vise-menu.asi`), without the Kerosene its bundle offers, without its example scripts.
pub const VISE: Reco = Reco {
    id: "vise", kind: "loader", author: "letilav0", repo: "https://github.com/letilav0/VISE", licence: "MIT", images: &[], flags: &[],
    source: Source::GitHub("letilav0/VISE"), assets: &[("VISE-Runner-Bundle-", "-windows-x64.zip", "")], size: 16_076_139,
    engines: &[("larp", Yes), ("vodka", Yes), ("bogdy", Yes), ("mandy", Seen)], vise: &[],
    rules: &[
        r("*/xinput1_4.dll", "{bin}/xinput1_4.dll", Own),
        r("*/vise_core.dll", "{bin}/vise_core.dll", Own),
        r("*/vise-bundle.json", "{bin}/vise-bundle.json", Own),
        r("*/profiles/", "{bin}/profiles/", Own),
        r("*/plugins/vise-luau.asi", "{bin}/plugins/vise-luau.asi", Own),
        r("*/plugins/vise-mnk.asi", "{bin}/plugins/vise-mnk.asi", Own),
        r("*/plugins/vise-textures.asi", "{bin}/plugins/vise-textures.asi", Own),
        r("*/plugins/vise-vfs.asi", "{bin}/plugins/vise-vfs.asi", Own),
        r("*/scripts/lib/", "{bin}/scripts/lib/", Own),
        r("*/ViceHook.dll", "{bin}/ViceHook.dll", Bridge),
        r("*/vise.ini", "{bin}/vise.ini", Keep),
    ],
    skip: &[],
};

fn reco(id: &str) -> Option<&'static Reco> {
    LIST.iter().find(|r| r.id == id)
}

/// The page of a mod's author.
pub fn page(id: &str) -> Option<&'static str> {
    any(id).filter(|r| r.id != VISE.id).map(|r| r.repo)
}

fn any(id: &str) -> Option<&'static Reco> {
    [&VISE, &menyoo::RECO].into_iter().find(|r| r.id == id).or_else(|| reco(id))
}

impl Reco {
    fn support(&self, engine: &str) -> Option<Support> {
        self.engines.iter().find(|(e, _)| *e == engine).map(|(_, s)| *s)
    }

    fn needs_vise(&self, engine: &str) -> bool {
        self.vise.contains(&engine)
    }

    /// Where a file of the recipe goes, under the game folder.
    fn at(&self, engine: &str, to: &str) -> String {
        let bin = format!("{engine}\\bin");
        // Vodka's own loader reads the folder our launcher names to it; ViceHook the one beside its proxy.
        let (mods, vh) = match engine {
            "larp" => ("larp\\mods".to_string(), "larp\\mods".to_string()),
            "vodka" => ("vodka\\mods".into(), "vodka\\bin\\mods".into()),
            _ => (format!("{bin}\\mods"), format!("{bin}\\mods")),
        };
        to.replace("{bin}", &bin).replace("{mods}", &mods).replace("{vh}", &vh).replace("{id}", self.id).replace('/', "\\")
    }

    fn rules_on(&self, engine: &str) -> Vec<&'static Rule> {
        self.rules.iter().filter(|r| r.only.is_empty() || r.only.contains(&engine)).collect()
    }
}

// --- What the author publishes ---

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Dl {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    /// git's SHA-1 of the file, for a file with no release.
    #[serde(default)]
    pub blob: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub files: Vec<Dl>,
}

impl Release {
    fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// What talks to the network; a test gives its own.
pub trait Net: Sync {
    fn text(&self, url: &str) -> Result<String, String>;
    fn file(&self, f: &Dl, to: &Path, got: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(), String>;
}

/// Windows' own curl, over https only, never past the size announced.
pub struct Curl;

impl Net for Curl {
    fn text(&self, url: &str) -> Result<String, String> {
        crate::backend::text_within(url, 6 << 20)
    }

    fn file(&self, f: &Dl, to: &Path, got: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(), String> {
        let most = f.size.to_string();
        let mut more = vec!["--globoff", "--proto", "=https", "--proto-redir", "=https", "--max-filesize", &most];
        if !f.blob.is_empty() {
            more.extend(["-H", "Accept: application/vnd.github.raw+json"]);
        }
        crate::backend::fetch_with(&f.url, to, "", &more, got, Some(stop))
    }
}

fn asset_fits(a: &Asset, name: &str) -> bool {
    let (start, end, not) = *a;
    if end.is_empty() {
        return name == start;
    }
    name.starts_with(start) && name.ends_with(end) && name.len() >= start.len() + end.len() && (not.is_empty() || !name.contains(not))
}

fn hex64(s: &str) -> Option<String> {
    (s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())).then(|| s.to_ascii_lowercase())
}

/// The latest version an author published that holds the files this mod is made of, with their checksums.
fn ask(rec: &Reco, net: &dyn Net) -> Result<Release, String> {
    let (list, from) = match rec.source {
        Source::Blob(repo, sha, size, day) => {
            let url = format!("https://api.github.com/repos/{repo}/git/blobs/{sha}");
            return Ok(Release { version: day.into(), files: vec![Dl { name: "love".into(), url, size, sha256: String::new(), blob: sha.into() }] });
        }
        Source::GitHub(repo) => (format!("https://api.github.com/repos/{repo}/releases?per_page=10"), format!("https://github.com/{repo}/releases/download/")),
        Source::Gitea(host, repo) => (format!("{host}/api/v1/repos/{repo}/releases?limit=10"), format!("{host}/{repo}/releases/download/")),
    };
    let all: Vec<Value> = serde_json::from_str(&net.text(&list)?).map_err(|_| NO_ANSWER.to_string())?;
    let assets = |r: &Value| r["assets"].as_array().cloned().unwrap_or_default();
    let named = |r: &Value, fit: &dyn Fn(&str) -> bool| assets(r).into_iter().find(|a| fit(a["name"].as_str().unwrap_or("")));
    let whole = |r: &&Value| r["draft"] != true && rec.assets.iter().all(|a| named(r, &|n| asset_fits(a, n)).is_some());
    let rel = all.iter().filter(whole).find(|r| r["prerelease"] != true).ok_or(NO_ANSWER)?;
    let url_of = |a: &Value| -> Result<String, String> {
        let u = a["browser_download_url"].as_str().unwrap_or("");
        // Only the author's own release: never another address, whatever the list says.
        let clean = u.starts_with(&from) && !u.contains("..") && u.bytes().all(|c| c.is_ascii_graphic() && c != b'"' && c != b'\\');
        clean.then(|| u.to_string()).ok_or_else(|| NOT_AS_EXPECTED.to_string())
    };
    let mut sums: Option<String> = None;
    let mut files = Vec::new();
    for a in rec.assets {
        let v = named(rel, &|n| asset_fits(a, n)).ok_or(NO_ANSWER)?;
        let name = v["name"].as_str().unwrap_or("").to_string();
        let size = v["size"].as_u64().filter(|s| (1..=MOST_ZIP).contains(s)).ok_or(UNSAFE)?;
        let sha256 = match v["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).and_then(hex64) {
            Some(s) => s,
            None => {
                if sums.is_none() {
                    let s = named(rel, &|n| n.ends_with("SHA256SUMS.txt")).ok_or(NO_SUM)?;
                    sums = Some(net.text(&url_of(&s)?)?);
                }
                crate::backend::sum_of(sums.as_deref().unwrap_or(""), &name).ok_or(NO_SUM)?
            }
        };
        files.push(Dl { url: url_of(&v)?, name, size, sha256, blob: String::new() });
    }
    Ok(Release { version: rel["tag_name"].as_str().unwrap_or("").chars().take(60).collect(), files })
}

/// The last answers (when, what), kept for half an hour and from one start to the next: GitHub answers
/// sixty questions an hour, no more.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Answer {
    at: i64,
    release: Option<Release>,
    error: Option<String>,
}

/// Held while the answers' file is changed.
static ANSWERS: Mutex<()> = Mutex::new(());
const FRESH: i64 = 30 * 60;

fn answers_file(root: &Path) -> PathBuf {
    root.join("logs").join("launcher").join("mods_latest.json")
}

fn answers(root: &Path) -> BTreeMap<String, Answer> {
    fs::read(answers_file(root)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn answer(root: &Path, id: &str, got: &Result<Release, String>) {
    let _one = ANSWERS.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = answers(root);
    // An unanswered question leaves the version known before.
    let before = all.get(id).and_then(|a| a.release.clone());
    all.insert(id.into(), Answer { at: chrono::Utc::now().timestamp(), release: got.clone().ok().or(before), error: got.clone().err() });
    if let Ok(b) = serde_json::to_vec(&all) {
        let _ = fs::create_dir_all(answers_file(root).parent().unwrap_or(root));
        let _ = fs::write(answers_file(root), b);
    }
}

/// Every author asked for his latest version, together; `told` gets each answer as it comes.
pub fn check(root: &Path, net: &dyn Net, force: bool, told: &(dyn Fn(Value) + Sync)) {
    let known = answers(root);
    let now = chrono::Utc::now().timestamp();
    std::thread::scope(|s| {
        for rec in LIST.iter().chain([&VISE]) {
            if !force && known.get(rec.id).is_some_and(|a| a.error.is_none() && (0..FRESH).contains(&(now - a.at))) {
                continue;
            }
            s.spawn(move || {
                let got = ask(rec, net);
                answer(root, rec.id, &got);
                let (v, z) = got.as_ref().map(|r| (json!(r.version), json!(r.size()))).unwrap_or_default();
                told(json!({"type": "reco_latest", "id": rec.id, "version": v, "size": z, "error": got.err()}));
            });
        }
    });
}

// --- What is there ---

/// The files the launcher put for mod `id` on `engine`, as recorded.
fn recorded(root: &Path, id: &str, engine: &str) -> Option<Vec<RecFile>> {
    modsx::read(root).mods.get(id).and_then(|r| r.engines.get(engine).cloned())
}

fn version_on(root: &Path, id: &str, engine: &str) -> Option<String> {
    let all = modsx::read(root);
    let r = all.mods.get(id)?;
    r.versions.get(engine).cloned().or_else(|| r.version.clone())
}

/// `none`, `ours` (the launcher put it) or `yours` (it was there, or came by another way).
fn state(root: &Path, id: &str, engine: &str) -> &'static str {
    let here = if id == "vise" { modsx::current(&modsx::bin(root, engine).join("xinput1_4.dll"), Some("vise")).is_some() } else { modsx::state_on(root, engine, id).is_some() };
    match (here, recorded(root, id, engine).is_some()) {
        (true, true) => "ours",
        (true, false) => "yours",
        _ => "none",
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
struct Block {
    code: &'static str,
    who: Vec<String>,
}

/// What keeps a mod from being put on an engine as it is now.
fn block(root: &Path, rec: &Reco, engine: &str) -> Option<Block> {
    let (kerosene, vise) = modsx::loaders_on(root, engine);
    if rec.needs_vise(engine) && kerosene {
        return Some(Block { code: "loaders", who: vec!["Kerosene".into()] });
    }
    if rec.id == "kerosene" && vise {
        let users: Vec<String> = modsx::vise_users(root, engine, false).iter().map(|i| modsx::name_of(i)).collect();
        return Some(Block { code: "loaders", who: if users.is_empty() { vec!["VISE".into()] } else { users } });
    }
    let others: &[&str] = match rec.id {
        "vicky-love" => &["mandy-love", "love-swap"],
        "mandy-love" => &["vicky-love", "love-swap"],
        _ => &[],
    };
    if let Some(o) = others.iter().find(|o| modsx::state_on(root, engine, o).is_some()) {
        return Some(Block { code: "love", who: vec![modsx::name_of(o)] });
    }
    // A file of the loader's name that is no loader we know: never written over.
    let mut proxies: Vec<&str> = rec.rules_on(engine).iter().filter_map(|r| r.to.strip_prefix("{bin}/")).filter(|n| modsx::PROXIES.contains(n)).collect();
    if rec.needs_vise(engine) {
        proxies.push("xinput1_4.dll");
    }
    proxies.into_iter().find(|n| fs::read(modsx::bin(root, engine).join(n)).is_ok_and(|b| modsx::loader_of(&b).is_none())).map(|n| Block { code: "taken", who: vec![n.into()] })
}

/// The `reco_list` message.
pub fn list_json(root: &Path, running: bool) -> Value {
    let known = answers(root);
    let latest = |id: &str| known.get(id).and_then(|a| a.release.as_ref());
    let own_updates = |r: &Reco| r.flags.contains(&"self_update");
    let mods: Vec<Value> = LIST.iter().map(|rec| {
        let last = latest(rec.id);
        let engines: serde_json::Map<String, Value> = rec.engines.iter().map(|(e, s)| {
            let here = modsx::has_engine(root, e);
            let st = if here { state(root, rec.id, e) } else { "none" };
            let version = version_on(root, rec.id, e).filter(|_| st == "ours");
            let files: Vec<String> = recorded(root, rec.id, e).unwrap_or_default().into_iter().map(|f| f.path).take(3).collect();
            // The VISE the launcher brought for it is behind its newest release: the mod's update brings it too.
            let vise_update = here && st == "ours" && !own_updates(rec) && rec.needs_vise(e) && state(root, "vise", e) == "ours"
                && latest("vise").is_some_and(|l| version_on(root, "vise", e).as_deref() != Some(l.version.as_str()));
            (e.to_string(), json!({"support": s.word(), "here": here, "vise": rec.needs_vise(e), "state": st, "on": here && modsx::state_on(root, e, rec.id) == Some(true),
                "update": vise_update || (st == "ours" && !own_updates(rec) && last.is_some_and(|l| version.as_deref() != Some(l.version.as_str()))), "vise_update": vise_update, "version": version, "files": files,
                "block": if here && st != "ours" { block(root, rec, e) } else { None }}))
        }).collect();
        json!({"id": rec.id, "name": modsx::name_of(rec.id), "kind": rec.kind, "author": rec.author, "repo": rec.repo, "licence": rec.licence, "images": rec.images,
            "flags": rec.flags, "selfupdate": own_updates(rec), "size": rec.size, "latest": last.map(|l| json!({"version": l.version, "size": l.size()})),
            "error": known.get(rec.id).and_then(|a| a.error.clone()), "engines": engines})
    }).collect();
    let vise: serde_json::Map<String, Value> = ENGINES.iter().filter(|e| modsx::has_engine(root, e)).map(|e| (e.to_string(), json!(state(root, "vise", e)))).collect();
    json!({"type": "reco_list", "running": running, "mods": mods, "vise": vise, "vise_size": latest("vise").map_or(VISE.size, Release::size), "vise_latest": latest("vise").map(|l| l.version.clone())})
}

// --- The archive ---

const MOST_ZIP: u64 = 300 << 20;
const MOST_FILE: u64 = 200 << 20;
const MOST_ALL: u64 = 600 << 20;
const MOST_ENTRIES: usize = 20_000;

/// One file of an archive, not yet unpacked.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) name: String,
    method: u16,
    crc: u32,
    packed: usize,
    size: usize,
    at: usize,
}

fn le16(b: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn le32(b: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// A path of an archive that stays inside the folder it is unpacked in, on Windows too.
fn safe(name: &str) -> bool {
    let n = name.strip_suffix('/').unwrap_or(name);
    !n.is_empty() && n.len() < 200 && !n.contains(['\\', ':', '*', '?', '"', '<', '>', '|']) && !n.chars().any(char::is_control)
        && n.split('/').all(|s| !s.is_empty() && s != "." && s != ".." && !s.ends_with(['.', ' ']) && !device(s))
}

/// A name Windows keeps for a device, with any extension.
fn device(s: &str) -> bool {
    let b = s.split('.').next().unwrap_or("").to_ascii_lowercase();
    ["con", "prn", "aux", "nul"].contains(&b.as_str()) || (b.len() == 4 && (b.starts_with("com") || b.starts_with("lpt")) && b.as_bytes()[3].is_ascii_digit())
}

/// The files of a zip archive from its central directory. The whole archive is refused for one path that
/// goes elsewhere, one link, one encrypted or unknown entry, or sizes past the limits.
/// A zip's entries and one of them unpacked, for the other lists of mods.
pub(crate) fn zip_entries(z: &[u8]) -> Result<Vec<Entry>, String> {
    entries(z)
}

pub(crate) fn zip_unpack(z: &[u8], e: &Entry) -> Result<Vec<u8>, String> {
    unpack(z, e)
}

fn entries(z: &[u8]) -> Result<Vec<Entry>, String> {
    let bad = || UNSAFE.to_string();
    let from = z.len().saturating_sub(22 + 65_535);
    let end = (from..=z.len().checked_sub(22).ok_or_else(bad)?).rev().find(|&i| z[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?;
    let (n, mut at) = (le16(z, end + 10).ok_or_else(bad)?, le32(z, end + 16).ok_or_else(bad)?);
    if n > MOST_ENTRIES {
        return Err(bad());
    }
    let (mut out, mut total): (Vec<Entry>, u64) = (Vec::new(), 0);
    let mut names = std::collections::BTreeSet::new();
    for _ in 0..n {
        let h = z.get(at..at + 46).filter(|h| h.starts_with(b"PK\x01\x02")).ok_or_else(bad)?;
        let g = |i| le16(h, i).unwrap_or(0);
        let (flags, method, crc) = (g(8), g(10) as u16, le32(h, 16).unwrap_or(0) as u32);
        let (packed, size) = (le32(h, 20).unwrap_or(0), le32(h, 24).unwrap_or(0));
        let (nl, xl, cl, attr, local) = (g(28), g(30), g(32), le32(h, 38).unwrap_or(0), le32(h, 42).unwrap_or(0));
        let name = std::str::from_utf8(z.get(at + 46..at + 46 + nl).ok_or_else(bad)?).map_err(|_| bad())?.to_string();
        at += 46 + nl + xl + cl;
        // A link (Unix mode in the high half): never followed, never made.
        let link = (attr >> 16) & 0xF000 == 0xA000;
        total += size as u64;
        if !safe(&name) || link || flags & 1 != 0 || (method != 0 && method != 8) || size as u64 > MOST_FILE || total > MOST_ALL {
            return Err(bad());
        }
        if name.ends_with('/') {
            continue;
        }
        let l = z.get(local..local + 30).filter(|l| l.starts_with(b"PK\x03\x04")).ok_or_else(bad)?;
        let data = local + 30 + le16(l, 26).unwrap_or(0) + le16(l, 28).unwrap_or(0);
        if data.checked_add(packed).is_none_or(|e| e > z.len()) || !names.insert(name.to_ascii_lowercase()) {
            return Err(bad());
        }
        out.push(Entry { name, method, crc, packed, size, at: data });
    }
    Ok(out)
}

fn unpack(z: &[u8], e: &Entry) -> Result<Vec<u8>, String> {
    let raw = &z[e.at..e.at + e.packed];
    let out = if e.method == 0 { raw.to_vec() } else { inflate(raw, e.size).ok_or(UNSAFE)? };
    if out.len() != e.size || crc32(&out) != e.crc {
        return Err("Le paquet de l'auteur est abîmé : rien n'a été installé.".into());
    }
    Ok(out)
}

fn crc32(b: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })));
    !b.iter().fold(!0u32, |c, x| t[((c ^ *x as u32) & 255) as usize] ^ (c >> 8))
}

/// The bits of a DEFLATE stream (RFC 1951), lowest first.
struct Bits<'a> {
    b: &'a [u8],
    at: usize,
    hold: u64,
    n: u32,
}

impl Bits<'_> {
    fn fill(&mut self) {
        while self.n <= 48 {
            // Zeros past the end: `take` and `sym` refuse to use them.
            let Some(x) = self.b.get(self.at) else { return };
            self.hold |= (*x as u64) << self.n;
            self.at += 1;
            self.n += 8;
        }
    }

    fn take(&mut self, k: u32) -> Option<u32> {
        self.fill();
        if self.n < k {
            return None;
        }
        let v = (self.hold & ((1u64 << k) - 1)) as u32;
        self.hold >>= k;
        self.n -= k;
        Some(v)
    }
}

/// A canonical Huffman code: how many codes of each length, and the symbols in order.
struct Code {
    count: [u16; 16],
    symbols: Vec<u16>,
}

impl Code {
    fn new(lengths: &[u8]) -> Option<Code> {
        let mut count = [0u16; 16];
        lengths.iter().for_each(|l| count[*l as usize] += 1);
        count[0] = 0;
        let mut left = 1i32;
        for c in &count[1..] {
            left = (left << 1) - *c as i32;
            if left < 0 {
                return None;
            }
        }
        let mut at = [0u16; 16];
        for i in 1..15 {
            at[i + 1] = at[i] + count[i];
        }
        let mut symbols = vec![0u16; lengths.iter().filter(|l| **l != 0).count()];
        for (s, l) in lengths.iter().enumerate().filter(|(_, l)| **l != 0) {
            symbols[at[*l as usize] as usize] = s as u16;
            at[*l as usize] += 1;
        }
        Some(Code { count, symbols })
    }

    fn sym(&self, b: &mut Bits) -> Option<usize> {
        b.fill();
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16u32 {
            if b.n < len {
                return None;
            }
            code |= ((b.hold >> (len - 1)) & 1) as i32;
            let c = self.count[len as usize] as i32;
            if code - c < first {
                b.hold >>= len;
                b.n -= len;
                return self.symbols.get((index + code - first) as usize).map(|s| *s as usize);
            }
            index += c;
            first = (first + c) << 1;
            code <<= 1;
        }
        None
    }
}

/// DEFLATE unpacked, never past `size` bytes. `None` for anything that is not whole and right.
fn inflate(raw: &[u8], size: usize) -> Option<Vec<u8>> {
    const LEN: [(u16, u32); 29] = [(3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0)];
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let mut b = Bits { b: raw, at: 0, hold: 0, n: 0 };
    let mut out: Vec<u8> = Vec::with_capacity(size.min(raw.len().saturating_mul(4).max(1 << 16)));
    loop {
        let last = b.take(1)? == 1;
        let (lit, dist) = match b.take(2)? {
            0 => {
                b.take(b.n % 8)?;
                let (len, not) = (b.take(16)?, b.take(16)?);
                if len != !not & 0xFFFF || out.len() + len as usize > size {
                    return None;
                }
                for _ in 0..len {
                    out.push(b.take(8)? as u8);
                }
                if last {
                    return Some(out);
                }
                continue;
            }
            1 => {
                let mut l = [8u8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                (Code::new(&l)?, Code::new(&[5; 30])?)
            }
            2 => {
                let (nl, nd, nc) = (b.take(5)? as usize + 257, b.take(5)? as usize + 1, b.take(4)? as usize + 4);
                let mut cl = [0u8; 19];
                for i in &ORDER[..nc] {
                    cl[*i] = b.take(3)? as u8;
                }
                let code = Code::new(&cl)?;
                let mut l: Vec<u8> = Vec::with_capacity(nl + nd);
                while l.len() < nl + nd {
                    let (v, times) = match code.sym(&mut b)? {
                        16 => (*l.last()?, 3 + b.take(2)?),
                        17 => (0, 3 + b.take(3)?),
                        18 => (0, 11 + b.take(7)?),
                        s => (s as u8, 1),
                    };
                    l.extend(std::iter::repeat_n(v, times as usize));
                }
                if l.len() != nl + nd || nl > 286 || nd > 30 {
                    return None;
                }
                (Code::new(&l[..nl])?, Code::new(&l[nl..])?)
            }
            _ => return None,
        };
        loop {
            match lit.sym(&mut b)? {
                s @ 0..=255 => out.push(s as u8),
                256 => break,
                s => {
                    let (base, extra) = *LEN.get(s - 257)?;
                    let len = base as usize + b.take(extra)? as usize;
                    let d = dist.sym(&mut b)?;
                    let far = if d < 4 { d + 1 } else { ((2 + (d & 1)) << (d / 2 - 1)) + 1 + b.take(d as u32 / 2 - 1)? as usize };
                    let start = out.len().checked_sub(far)?;
                    if out.len() + len > size {
                        return None;
                    }
                    for i in 0..len {
                        out.push(out[start + i]);
                    }
                }
            }
            if out.len() > size {
                return None;
            }
        }
        if last {
            return Some(out);
        }
    }
}

// --- The recipe ---

/// The files a release brings, by their name in it.
type Pack = BTreeMap<String, Vec<u8>>;

/// The part of an archive's path a rule takes: `None` when it does not, else what follows a folder.
fn takes(rule: &Rule, path: &str) -> Option<String> {
    let (from, path) = match rule.from.strip_prefix("*/") {
        Some(f) => (f, path.split_once('/')?.1),
        None => (rule.from, path),
    };
    if from.ends_with('/') { path.strip_prefix(from).filter(|r| !r.is_empty()).map(str::to_string) } else { (path == from).then(String::new) }
}

/// The downloaded files opened: the recipe's files only, from the archive or as they are.
fn open(rec: &Reco, files: &[(Dl, PathBuf)]) -> Result<Pack, String> {
    let mut pack = Pack::new();
    for (dl, at) in files {
        let b = fs::read(at).map_err(|_| "Fichier téléchargé illisible : rien n'a été installé.".to_string())?;
        if !dl.name.to_ascii_lowercase().ends_with(".zip") {
            pack.insert(dl.name.clone(), b);
            continue;
        }
        for e in entries(&b)? {
            if rec.skip.iter().any(|s| e.name == *s || (s.ends_with('/') && e.name.starts_with(s))) || !rec.rules.iter().any(|r| takes(r, &e.name).is_some()) {
                continue;
            }
            pack.insert(e.name.clone(), unpack(&b, &e)?);
        }
    }
    // Every line of the recipe finds its file, or the author changed his package: nothing is guessed.
    if rec.rules.iter().any(|r| !pack.keys().any(|p| takes(r, p).is_some())) {
        return Err(NOT_AS_EXPECTED.into());
    }
    Ok(pack)
}

/// The loader a proxy must be for this mod.
fn owner_of(rec: &Reco, to: &str) -> Option<&'static str> {
    let n = to.rsplit('\\').next().unwrap_or("");
    modsx::PROXIES.contains(&n).then_some(match rec.id {
        "kerosene" => "vicehook",
        id => id,
    })
}

/// One file to write: under the game folder, its bytes.
struct Put<'a> {
    to: String,
    bytes: &'a [u8],
    how: As,
}

/// Where each file goes on an engine.
fn plan<'a>(rec: &Reco, pack: &'a Pack, engine: &str) -> Vec<Put<'a>> {
    let rules = rec.rules_on(engine);
    pack.iter().filter_map(|(p, bytes)| {
        let (rule, rest) = rules.iter().find_map(|r| takes(r, p).map(|x| (r, x)))?;
        Some(Put { to: rec.at(engine, rule.to) + &rest.replace('/', "\\"), bytes, how: rule.how })
    }).collect()
}

fn sha(b: &[u8]) -> String {
    crate::virage::sha256_hex(b)
}

/// One change of an engine's files, undone whole unless it is finished.
#[derive(Default)]
struct Swap {
    /// (written beside, its place, whether an older file was there and is kept aside)
    staged: Vec<(PathBuf, PathBuf)>,
    done: Vec<(PathBuf, bool)>,
    dirs: Vec<PathBuf>,
    kept: Vec<Value>,
}

fn beside(p: &Path, more: &str) -> PathBuf {
    let mut n = p.file_name().unwrap_or_default().to_os_string();
    n.push(more);
    p.with_file_name(n)
}

impl Swap {
    /// Writes one file beside its place.
    fn stage(&mut self, to: &Path, b: &[u8]) -> Result<(), String> {
        let err = |e: std::io::Error| format!("Copie du mod impossible : {e}");
        let dir = to.parent().unwrap_or(to);
        let mut made: Vec<PathBuf> = dir.ancestors().take_while(|d| !d.exists()).map(Path::to_path_buf).collect();
        fs::create_dir_all(dir).map_err(err)?;
        self.dirs.append(&mut made);
        let new = beside(to, ".cta-new");
        self.staged.push((new.clone(), to.to_path_buf()));
        fs::write(&new, b).map_err(err)
    }

    /// Every file put in its place, the older ones kept aside until all are.
    fn commit(&mut self) -> Result<(), String> {
        for (new, to) in std::mem::take(&mut self.staged) {
            let old = to.is_file();
            let res = if old { fs::rename(&to, beside(&to, ".cta-old")) } else { Ok(()) }.and_then(|()| {
                self.done.push((to.clone(), old));
                fs::rename(&new, &to)
            });
            if let Err(e) = res {
                let _ = fs::remove_file(&new);
                self.undo();
                return Err(format!("Copie du mod impossible : {e}"));
            }
        }
        Ok(())
    }

    fn undo(&mut self) {
        for (new, _) in self.staged.drain(..) {
            let _ = fs::remove_file(new);
        }
        for (to, old) in self.done.drain(..).rev() {
            if old {
                let _ = fs::rename(beside(&to, ".cta-old"), &to);
            } else {
                let _ = fs::remove_file(&to);
            }
        }
        self.dirs.sort_by_key(|d| std::cmp::Reverse(d.as_os_str().len()));
        for d in self.dirs.drain(..) {
            let _ = fs::remove_dir(d);
        }
    }

    fn finish(&mut self) {
        for (to, old) in self.done.drain(..) {
            if old {
                let _ = fs::remove_file(beside(&to, ".cta-old"));
            }
        }
        self.dirs.clear();
    }
}

impl Drop for Swap {
    fn drop(&mut self) {
        self.undo();
    }
}

fn is_program(p: &str) -> bool {
    let l = p.to_ascii_lowercase();
    [".dll", ".asi", ".exe"].iter().any(|e| l.ends_with(e))
}

/// Prepares a mod's files on an engine; what will be the launcher's, as the record takes it.
fn stage(root: &Path, rec: &Reco, pack: &Pack, engine: &str, adopt: bool, swap: &mut Swap) -> Result<Vec<RecFile>, String> {
    let before = recorded(root, rec.id, engine).unwrap_or_default();
    let ours = |to: &str| before.iter().find(|f| f.path.eq_ignore_ascii_case(to));
    let hold = |to: &str| root.join(to);
    let vicehook = [format!("{engine}\\mods"), format!("{engine}\\bin\\mods"), format!("{engine}\\bin")].iter().any(|d| modsx::current(&hold(d).join("ViceHook.dll"), None).is_some());
    let mut out: Vec<RecFile> = Vec::new();
    for p in plan(rec, pack, engine) {
        let (owner, new_sha) = (owner_of(rec, &p.to), sha(p.bytes));
        if owner.is_some() && modsx::loader_of(p.bytes) != owner {
            return Err(NOT_AS_EXPECTED.into());
        }
        let place = hold(&p.to);
        let there = modsx::current(&place, owner);
        let mine = ours(&p.to);
        let take = RecFile { path: p.to.clone(), sha256: new_sha.clone() };
        let Some(at) = there else {
            if p.how == As::Bridge && vicehook {
                continue;
            }
            // Nothing there under this name for this loader; a file of the name that is another's is not ours to move.
            if owner.is_some() && place.exists() {
                return Err(format!("Un autre fichier porte déjà ce nom : {}", p.to));
            }
            swap.stage(&place, p.bytes)?;
            out.push(take);
            continue;
        };
        let now = crate::virage::file_sha256(&at).ok_or_else(|| format!("Fichier illisible : {}", p.to))?;
        match (mine, p.how) {
            // The player's settings: the ones there stay, and stay ours only while he has not changed them.
            (Some(m), As::Keep) => out.push(m.clone()),
            (None, As::Keep | As::Shared | As::Bridge) if now != new_sha => {
                if p.how != As::Keep {
                    swap.kept.push(json!({"path": p.to, "why": "shared"}));
                }
            }
            (None, As::Keep | As::Shared | As::Bridge) => {}
            // Changed by hand since the launcher put it: kept and said (a program is replaced: it goes with the others).
            (Some(m), _) if now != m.sha256 && now != new_sha && !is_program(&p.to) => {
                swap.kept.push(json!({"path": p.to, "why": "changed"}));
                out.push(m.clone());
            }
            (None, As::Own) if now != new_sha && !adopt => return Err(format!("{THERE}{}", p.to)),
            _ => {
                if now != new_sha {
                    swap.stage(&at, p.bytes)?;
                }
                out.push(take);
            }
        }
    }
    Ok(out)
}

/// The recorded files a new version no longer has, removed when nobody changed them.
fn sweep(root: &Path, before: &[RecFile], now: &[RecFile]) {
    for f in before.iter().filter(|f| !now.iter().any(|n| n.path.eq_ignore_ascii_case(&f.path))) {
        let p = root.join(&f.path);
        if crate::virage::file_sha256(&p).as_deref() == Some(&f.sha256) {
            let _ = fs::remove_file(p);
        }
    }
}

// --- Installing ---

/// What was asked: on which engines, whether what is in the way is turned off, whether the player's own
/// copy becomes the launcher's.
pub struct Ask<'a> {
    pub id: &'a str,
    pub engines: Vec<String>,
    pub turn_off: bool,
    pub adopt: bool,
}

#[derive(Serialize, Default, Clone, Debug)]
pub struct Did {
    pub ok: bool,
    pub code: Option<&'static str>,
    pub error: Option<String>,
    pub vise: Option<&'static str>,
    pub cut: Vec<String>,
    pub kept: Vec<Value>,
}

impl Did {
    fn no(code: &'static str, error: String) -> Did {
        Did { code: Some(code), error: Some(error), ..Default::default() }
    }
}

#[derive(Serialize, Default, Clone, Debug)]
pub struct Report {
    pub version: Option<String>,
    pub engines: BTreeMap<String, Did>,
}

/// The folder of the downloads under way, emptied before and after.
struct Tmp(PathBuf);

impl Tmp {
    fn new(root: &Path) -> Result<Tmp, String> {
        let d = root.join("logs").join("launcher").join("mods_tmp");
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).map_err(|e| format!("Copie du mod impossible : {e}"))?;
        Ok(Tmp(d))
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

type Told<'a> = &'a mut dyn FnMut(Value);

/// A mod's latest files downloaded, checked and opened.
fn bring(root: &Path, rec: &Reco, tmp: &Path, net: &dyn Net, stop: &AtomicBool, id: &str, told: Told) -> Result<(Release, Pack), String> {
    told(json!({"type": "reco_step", "id": id, "step": "ask", "what": modsx::name_of(rec.id), "done": 0, "total": 0, "engine": Value::Null}));
    let rel = ask(rec, net);
    answer(root, rec.id, &rel);
    let rel = rel?;
    let files = fetch(rec, &rel, tmp, net, stop, id, told)?;
    let pack = open(rec, &files)?;
    if stop.load(Ordering::SeqCst) {
        return Err(CANCELLED.into());
    }
    Ok((rel, pack))
}

/// A release's files downloaded, each one checked.
fn fetch(rec: &Reco, rel: &Release, tmp: &Path, net: &dyn Net, stop: &AtomicBool, id: &str, told: Told) -> Result<Vec<(Dl, PathBuf)>, String> {
    let what = modsx::name_of(rec.id);
    let mut step = |s: &str, done: u64, total: u64| told(json!({"type": "reco_step", "id": id, "step": s, "what": what, "done": done, "total": total, "engine": Value::Null}));
    let stopped = || if stop.load(Ordering::SeqCst) { Err(CANCELLED.to_string()) } else { Ok(()) };
    stopped()?;
    let (total, mut before, mut files) = (rel.size(), 0, Vec::new());
    for (i, f) in rel.files.iter().enumerate() {
        let to = tmp.join(format!("{}-{i}", rec.id));
        step("download", before, total);
        net.file(f, &to, &mut |n| step("download", before + n, total), stop)?;
        stopped()?;
        before += f.size;
        step("verify", before, total);
        let size = fs::metadata(&to).map(|m| m.len()).unwrap_or(0);
        let good = size == f.size && if f.blob.is_empty() { crate::virage::file_sha256(&to).as_deref() == Some(&f.sha256) } else { fs::read(&to).is_ok_and(|b| modsx::git_blob_sha1(&b) == f.blob) };
        if !good {
            return Err(DIFFERENT.into());
        }
        files.push((f.clone(), to));
    }
    Ok(files)
}

/// Puts mod `ask.id` on the engines asked for. An error of the whole (no answer, a file that differs) is
/// `Err` and changed nothing; what an engine refused is said for that engine, the others done.
pub fn install(root: &Path, a: &Ask, running: bool, net: &dyn Net, stop: &AtomicBool, told: Told) -> Result<Report, String> {
    if running {
        return Err(RUNNING.into());
    }
    if a.id == menyoo::ID {
        return menyoo::install(root, a, running, net, stop, told, &menyoo::pins());
    }
    let rec = reco(a.id).ok_or("Mod inconnu")?;
    let mut report = Report::default();
    let mut go: Vec<&str> = Vec::new();
    for e in ENGINES.iter().filter(|e| a.engines.iter().any(|x| x == **e)) {
        let no = if rec.support(e).is_none() || !modsx::has_engine(root, e) {
            Some(Did::no("not_offered", "Ce moteur ne prend pas ce mod.".into()))
        } else {
            match (state(root, rec.id, e), block(root, rec, e)) {
                ("yours", _) if !a.adopt => Some(Did::no("yours", "Déjà installé par toi : le launcher n'y touche pas.".into())),
                // One already the launcher's, turned off: brought up to date, still off.
                ("ours", _) => None,
                (_, Some(b)) if b.code == "loaders" && a.turn_off => None,
                (_, Some(b)) => Some(refused(&b)),
                _ => None,
            }
        };
        match no {
            Some(d) => drop(report.engines.insert(e.to_string(), d)),
            None => go.push(e),
        }
    }
    if go.is_empty() {
        return Ok(report);
    }
    let tmp = Tmp::new(root)?;
    // VISE is brought where a mod needs it and the player has none of his own.
    let wants_vise = |e: &str| rec.needs_vise(e) && state(root, "vise", e) != "yours";
    let last = answers(root).get("vise").and_then(|a| a.release.as_ref().map(|r| r.version.clone()));
    let behind = |e: &str| state(root, "vise", e) == "none" || (last.is_some() && version_on(root, "vise", e) != last);
    let vise = if go.iter().any(|e| wants_vise(e) && behind(e)) { Some(bring(root, &VISE, &tmp.0, net, stop, rec.id, told)?) } else { None };
    let (rel, pack) = bring(root, rec, &tmp.0, net, stop, rec.id, told)?;
    report.version = Some(rel.version.clone());
    for (i, e) in go.iter().enumerate() {
        if stop.load(Ordering::SeqCst) {
            report.engines.insert(e.to_string(), Did::no("cancelled", CANCELLED.into()));
            continue;
        }
        told(json!({"type": "reco_step", "id": rec.id, "step": "copy", "what": modsx::name_of(rec.id), "done": i, "total": go.len(), "engine": e}));
        let v = vise.as_ref().filter(|_| wants_vise(e));
        let d = put_on(root, rec, &rel, &pack, v, e, a.adopt, stop).unwrap_or_else(|x| Did::no(if x == CANCELLED { "cancelled" } else if x.starts_with(THERE) { "there" } else { "failed" }, x));
        report.engines.insert(e.to_string(), d);
    }
    Ok(report)
}

fn refused(b: &Block) -> Did {
    let who = b.who.join(", ");
    match b.code {
        "loaders" => Did::no("loaders", modsx::ONE_LOADER.into()),
        "love" => Did::no("love", format!("Un seul des deux par moteur, retire d'abord : {who}")),
        _ => Did::no("taken", format!("Un autre fichier porte déjà ce nom : {who}")),
    }
}

#[allow(clippy::too_many_arguments)]
fn put_on(root: &Path, rec: &Reco, rel: &Release, pack: &Pack, vise: Option<&(Release, Pack)>, engine: &str, adopt: bool, stop: &AtomicBool) -> Result<Did, String> {
    let mut did = Did::default();
    let ours = state(root, rec.id, engine) == "ours";
    let was_off = ours && modsx::state_on(root, engine, rec.id) == Some(false);
    // What is in the way turned off, and back on if this install does not end well.
    // Declared before `swap`: dropped after it, once the files are as they were.
    let mut cut = Cut { root, engine, ids: Vec::new(), loader: None };
    let mut swap = Swap::default();
    if !was_off {
        match block(root, rec, engine) {
            Some(b) if b.code == "loaders" => cut.make(rec.id == "kerosene", &mut did)?,
            _ => {}
        }
    }
    let had_vise = state(root, "vise", engine);
    let vise_was = version_on(root, "vise", engine);
    let vise_files = match vise {
        Some((_, p)) => Some(stage(root, &VISE, p, engine, adopt, &mut swap)?),
        None => None,
    };
    let files = stage(root, rec, pack, engine, adopt, &mut swap)?;
    if stop.load(Ordering::SeqCst) {
        return Err(CANCELLED.into());
    }
    let before = [recorded(root, "vise", engine).unwrap_or_default(), recorded(root, rec.id, engine).unwrap_or_default()];
    swap.commit()?;
    // The record last: files without it are put back by `swap` as they were.
    if let (Some(f), Some((r, _))) = (&vise_files, vise) {
        modsx::record(root, "vise", Some(&r.version), engine, f.clone())?;
    }
    if let Err(e) = modsx::record(root, rec.id, Some(&rel.version), engine, files.clone()) {
        if vise.is_some() && had_vise == "none" {
            let _ = modsx::forget(root, "vise", Some(engine));
        }
        return Err(e);
    }
    if let Some(f) = &vise_files {
        sweep(root, &before[0], f);
    }
    sweep(root, &before[1], &files);
    did.kept.append(&mut swap.kept);
    swap.finish();
    cut.ids.clear();
    cut.loader = None;
    if rec.needs_vise(engine) && !was_off {
        // The one there may have been turned off with the last mod that used it.
        for f in modsx::loader_set(root, engine, "vise", true).failed {
            did.kept.push(json!({"path": f["path"], "why": "still_off"}));
        }
        did.vise = Some(match vise {
            _ if had_vise == "none" => "added",
            Some((r, _)) if vise_was.as_deref() != Some(r.version.as_str()) => "updated",
            _ => "kept",
        });
    }
    did.ok = true;
    Ok(did)
}

/// The mods turned off to make room, turned on again when dropped before the install is done.
struct Cut<'a> {
    root: &'a Path,
    engine: &'a str,
    ids: Vec<String>,
    loader: Option<&'static str>,
}

impl Cut<'_> {
    fn make(&mut self, vise: bool, did: &mut Did) -> Result<(), String> {
        let ids = if vise { modsx::vise_users(self.root, self.engine, false) } else { vec!["kerosene".to_string()] };
        for id in ids {
            if modsx::state_on(self.root, self.engine, &id) == Some(true) {
                let r = modsx::set_on(self.root, &id, false, self.engine)?;
                self.ids.push(id.clone());
                did.cut.push(modsx::name_of(&id));
                if let Some(f) = r.failed.first() {
                    return Err(f["error"].as_str().unwrap_or("Mod non changé : ").to_string());
                }
            }
        }
        // Its loader may stay for a file the launcher does not know: turned off by itself.
        let (kerosene, vise_on) = modsx::loaders_on(self.root, self.engine);
        if (vise && vise_on) || (!vise && kerosene) {
            let l = if vise { "vise" } else { "vicehook" };
            modsx::loader_set(self.root, self.engine, l, false);
            self.loader = Some(l);
            if did.cut.is_empty() {
                did.cut.push(modsx::name_of(l));
            }
        }
        Ok(())
    }
}

impl Drop for Cut<'_> {
    fn drop(&mut self) {
        if let Some(l) = self.loader {
            modsx::loader_set(self.root, self.engine, l, true);
        }
        for id in &self.ids {
            let _ = modsx::set_on(self.root, id, true, self.engine);
        }
    }
}

// --- Removing ---

/// Takes mod `id` off these engines (none named: every one the launcher put it on): the files it put,
/// where they still are what it put; VISE with the last mod that needs it, when the launcher brought it.
pub fn remove(root: &Path, id: &str, engines: &[String], steps: bool, running: bool) -> Result<Report, String> {
    if running {
        return Err(RUNNING.into());
    }
    // VISE goes with the last mod that needs it, never by itself.
    let rec = any(id).filter(|r| r.id != VISE.id).ok_or("Mod inconnu")?;
    // These two leave the story's save on another body: the steps in the game first, said by the page.
    if rec.flags.contains(&"love") && !steps {
        return Err("Ce mod se retire d'abord dans le jeu : suis ses étapes.".into());
    }
    let mut report = Report::default();
    for e in ENGINES.iter().filter(|e| engines.is_empty() || engines.iter().any(|x| x == **e)) {
        let Some(files) = recorded(root, id, e) else {
            if !engines.is_empty() {
                report.engines.insert(e.to_string(), Did::no("yours", "Déjà installé par toi : le launcher n'y touche pas.".into()));
            }
            continue;
        };
        let mut did = take_off(root, rec, e, files)?;
        if did.ok && rec.needs_vise(e) {
            if let Some(v) = recorded(root, "vise", e) {
                if modsx::vise_users(root, e, true).is_empty() {
                    let d = take_off(root, &VISE, e, v)?;
                    did.vise = Some("removed");
                    did.kept.extend(d.kept);
                } else {
                    did.vise = Some("kept");
                }
            }
        }
        report.engines.insert(e.to_string(), did);
    }
    Ok(report)
}

fn take_off(root: &Path, rec: &Reco, engine: &str, files: Vec<RecFile>) -> Result<Did, String> {
    let mut did = Did { ok: true, ..Default::default() };
    let mut left = Vec::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for f in files {
        let place = root.join(&f.path);
        let Some(at) = modsx::current(&place, owner_of(rec, &f.path)) else { continue };
        // ViceHook stays for the other mods that load through it.
        if f.path.to_ascii_lowercase().ends_with("vicehook.dll") || owner_of(rec, &f.path) == Some("vicehook") {
            let users = modsx::vicehook_users(root, engine, rec.id);
            if !users.is_empty() {
                did.kept.push(json!({"path": f.path, "why": users.iter().map(|u| modsx::name_of(u)).collect::<Vec<_>>().join(", ")}));
                continue;
            }
        }
        // A mod that updates itself changes its own file: still the one the launcher put.
        let own = rec.flags.contains(&"self_update") || crate::virage::file_sha256(&at).as_deref() == Some(&f.sha256);
        if !own {
            did.kept.push(json!({"path": f.path, "why": "changed"}));
            continue;
        }
        if let Err(e) = fs::remove_file(&at) {
            did.ok = false;
            did.code = Some("failed");
            did.error = Some(format!("Mod non retiré : {e}"));
            left.push(f);
            continue;
        }
        dirs.extend(place.ancestors().skip(1).take_while(|d| *d != root.join(engine) && *d != modsx::bin(root, engine)).map(Path::to_path_buf));
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.as_os_str().len()));
    dirs.dedup();
    // The folders it leaves empty; the engines' own `mods` stay.
    for d in dirs.iter().filter(|d| !d.ends_with("mods")) {
        let _ = fs::remove_dir(d);
    }
    if left.is_empty() {
        modsx::forget(root, rec.id, Some(engine))?;
    } else {
        let v = version_on(root, rec.id, engine);
        modsx::record(root, rec.id, v.as_deref(), engine, left)?;
    }
    Ok(did)
}

/// The engines the launcher put mod `id` on.
pub fn ours_on(root: &Path, id: &str) -> Vec<String> {
    any(id).map(|r| r.engines.iter().filter(|(e, _)| state(root, id, e) == "ours").map(|(e, _)| e.to_string()).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-reco-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for exe in ["larp\\bin\\larp.exe", "vodka\\bin\\vodka.exe", "bogdy\\bin\\victory-amd.exe", "mandy\\bin\\leonida.exe"] {
            put(&d, exe, b"x");
        }
        d
    }

    pub(super) fn put(root: &Path, rel: &str, b: &[u8]) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }

    pub(super) fn text(root: &Path, rel: &str) -> String {
        fs::read(root.join(rel)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_else(|_| "-".into())
    }

    /// Every file under the engines' folders, sorted, to compare a before and an after.
    pub(super) fn tree(root: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(d: &Path, root: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for e in fs::read_dir(d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    out.push((format!("{}\\", p.strip_prefix(root).unwrap().display()), Vec::new()));
                    walk(&p, root, out);
                } else {
                    out.push((p.strip_prefix(root).unwrap().display().to_string(), fs::read(&p).unwrap()));
                }
            }
        }
        let mut out = Vec::new();
        ENGINES.iter().for_each(|e| walk(&root.join(e), root, &mut out));
        out.sort();
        out
    }

    /// A zip with its files stored; `mode` the Unix mode kept in the high half of the attributes.
    fn zip_of(files: &[(&str, &[u8], u32)]) -> Vec<u8> {
        let (mut z, mut dir) = (Vec::new(), Vec::new());
        for (name, b, mode) in files {
            let at = z.len() as u32;
            let mut common = Vec::new();
            for v in [20u16, 0, 0, 0, 0] {
                common.extend(v.to_le_bytes());
            }
            for v in [crc32(b), b.len() as u32, b.len() as u32] {
                common.extend(v.to_le_bytes());
            }
            common.extend((name.len() as u16).to_le_bytes());
            common.extend(0u16.to_le_bytes());
            z.extend(b"PK\x03\x04");
            z.extend(&common);
            z.extend(name.as_bytes());
            z.extend(*b);
            dir.extend(b"PK\x01\x02\x14\x03");
            dir.extend(&common);
            dir.extend([0u8; 6]);
            dir.extend((mode << 16).to_le_bytes());
            dir.extend(at.to_le_bytes());
            dir.extend(name.as_bytes());
        }
        let (n, at, len) = (files.len() as u16, z.len() as u32, dir.len() as u32);
        z.extend(dir);
        z.extend(b"PK\x05\x06\0\0\0\0");
        z.extend(n.to_le_bytes());
        z.extend(n.to_le_bytes());
        z.extend(len.to_le_bytes());
        z.extend(at.to_le_bytes());
        z.extend([0, 0]);
        z
    }

    pub(super) fn zip(files: &[(&str, &str)]) -> Vec<u8> {
        zip_of(&files.iter().map(|(n, b)| (*n, b.as_bytes(), 0o100644)).collect::<Vec<_>>())
    }

    fn kerosene(v: &str) -> Vec<u8> {
        zip(&[("install.bat", "never"), ("bin/xinput1_4.dll", "loads ViceHook.dll"), ("mods/ViceHook.dll", "hook"), ("mods/Kerosene.asi", v), ("mods/Kerosene/data/a.json", v), ("mods/Kerosene/update.bat", "never"),
            ("mods/Kerosene/updater/u.exe", "never")])
    }

    fn vise() -> Vec<u8> {
        let t = "VISE-Runner-Bundle-0.9.7-windows-x64/";
        let f: Vec<(String, &str)> = [("Install-VISE.cmd", "never"), ("xinput1_4.dll", "loads vise_core.dll"), ("vise_core.dll", "core"), ("vise-bundle.json", "{}"), ("vise.ini", "[vise]"), ("ViceHook.dll", "bridge"), ("profiles/a.json", "{}"),
            ("plugins/vise-luau.asi", "luau"), ("plugins/vise-mnk.asi", "mnk"), ("plugins/vise-textures.asi", "tex"), ("plugins/vise-vfs.asi", "vfs"), ("plugins/vise-menu.asi", "MENU"), ("plugins/locales/fr.json", "never"),
            ("scripts/lib/menu_bridge.luau", "lib"), ("scripts/examples/super_powers.luau", "never"), ("optional/Kerosene/mods/Kerosene.asi", "never")].iter().map(|(n, b)| (format!("{t}{n}"), *b)).collect();
        zip(&f.iter().map(|(n, b)| (n.as_str(), *b)).collect::<Vec<_>>())
    }

    /// Authors' servers in memory: address → answer, files by address.
    #[derive(Default)]
    pub(super) struct Fake {
        texts: BTreeMap<String, String>,
        pub(super) files: BTreeMap<String, Vec<u8>>,
        /// Sets the stop flag while this file comes.
        pub(super) stop_at: &'static str,
        pub(super) asked: Mutex<Vec<String>>,
    }

    impl Net for Fake {
        fn text(&self, url: &str) -> Result<String, String> {
            self.asked.lock().unwrap().push(url.into());
            self.texts.get(url).cloned().ok_or_else(|| NO_ANSWER.to_string())
        }

        fn file(&self, f: &Dl, to: &Path, got: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(), String> {
            self.asked.lock().unwrap().push(f.url.clone());
            let b = self.files.get(&f.url).ok_or("Téléchargement interrompu (connexion coupée ou trop lente).")?;
            got(b.len() as u64 / 2);
            fs::write(to, b).unwrap();
            if !self.stop_at.is_empty() && f.name.contains(self.stop_at) {
                stop.store(true, Ordering::SeqCst);
            }
            Ok(())
        }
    }

    impl Fake {
        /// Mod `id` published as `version` with these files; the checksum as GitHub gives it.
        fn publish(&mut self, id: &str, version: &str, files: &[(&str, Vec<u8>)]) {
            let rec = any(id).unwrap();
            let (list, base) = match rec.source {
                Source::GitHub(r) => (format!("https://api.github.com/repos/{r}/releases?per_page=10"), format!("https://github.com/{r}/releases/download/{version}")),
                Source::Gitea(h, r) => (format!("{h}/api/v1/repos/{r}/releases?limit=10"), format!("{h}/{r}/releases/download/{version}")),
                Source::Blob(..) => unreachable!(),
            };
            let gitea = matches!(rec.source, Source::Gitea(..));
            let sums: String = files.iter().map(|(n, b)| format!("{}  {n}\n", sha(b))).collect();
            let mut assets: Vec<Value> = files.iter().map(|(n, b)| {
                let mut a = json!({"name": n, "size": b.len(), "browser_download_url": format!("{base}/{n}")});
                if !gitea {
                    a["digest"] = json!(format!("sha256:{}", sha(b)));
                }
                self.files.insert(format!("{base}/{n}"), b.clone());
                a
            }).collect();
            assets.push(json!({"name": "SHA256SUMS.txt", "size": sums.len(), "browser_download_url": format!("{base}/SHA256SUMS.txt")}));
            self.texts.insert(format!("{base}/SHA256SUMS.txt"), sums);
            self.texts.insert(list, json!([{"tag_name": "v99-rc", "prerelease": true, "assets": assets}, {"tag_name": version, "draft": false, "prerelease": false, "assets": assets}]).to_string());
        }

        fn all() -> Fake {
            let mut f = Fake::default();
            f.publish("kerosene", "v0.14.5", &[("Kerosene-0.14.5-victory-darner.zip", b"other".to_vec()), ("Kerosene-0.14.5-larp.zip", kerosene("one"))]);
            f.publish("vise", "v0.9.7", &[("VISE-Runner-Bundle-0.9.7-windows-x64.zip", vise())]);
            f.publish("no-honor", "v1.1.0", &[("NoHonor-1.1.0-EasySetup.zip", b"other".to_vec()), ("NoHonor-1.1.0.zip", zip(&[("README.md", "x"), ("scripts/no_honor.luau", "always")]))]);
            f.publish("modmee", "v0.42.0", &[("ModmeeCharacterEditor-0.42.0-Universal.zip", zip(&[("Install Modmee.exe", "never"), ("payload/runtime/plugins/vise-menu.asi", "never"), ("payload/editor/plugins/modmee.asi", "m"), ("payload/editor/plugins/modmee_core/c.bin", "c")]))]);
            f.publish("homestead", "v0.2.0", &[("Homestead-0.2.0-pengvin.zip", b"other".to_vec()), ("Homestead-0.2.0.zip", zip(&[("homestead.dll", "h"), ("Homestead/a/b.txt", "b")]))]);
            f.publish("palmline", "v0.2.1", &[("palmline.dll", b"p".to_vec()), ("palmline_core.dll", b"core".to_vec()), ("palmline-0.2.1.zip", b"other".to_vec())]);
            f.publish("spotify-radio", "v0.3.3", &[("vi_radio.asi", b"radio".to_vec()), ("vi_radio.dll", b"radio".to_vec())]);
            f
        }
    }

    fn go(root: &Path, net: &Fake, id: &str, engines: &[&str], turn_off: bool, adopt: bool) -> Result<Report, String> {
        let a = Ask { id, engines: engines.iter().map(|e| e.to_string()).collect(), turn_off, adopt };
        install(root, &a, false, net, &AtomicBool::new(false), &mut |_| {})
    }

    fn off(root: &Path, id: &str, engines: &[&str]) -> Report {
        remove(root, id, &engines.iter().map(|e| e.to_string()).collect::<Vec<_>>(), true, false).unwrap()
    }

    #[test]
    fn the_catalogue_is_well_formed() {
        assert_eq!(LIST.iter().filter(|r| r.kind == "menu").map(|r| r.id).collect::<Vec<_>>(), ["kerosene", "palmline"]);
        assert_eq!(LIST.len(), 9);
        for r in LIST.iter().chain([&VISE]) {
            assert!(modsx::name_of(r.id) != r.id && !r.engines.is_empty() && r.size > 0 && !r.author.is_empty() && !r.licence.is_empty(), "{}", r.id);
            assert!(r.images.iter().all(|i| i.starts_with("https://raw.githubusercontent.com/") || i.starts_with("https://git.gtahub.st/seven/homestead/raw/")), "{}: its author's own pictures", r.id);
            assert_eq!(r.repo.ends_with(match r.source { Source::GitHub(x) | Source::Gitea(_, x) | Source::Blob(x, ..) => x }), true, "{}", r.id);
            for (e, _) in r.engines {
                assert!(ENGINES.contains(e) && !r.rules_on(e).is_empty());
                for x in r.rules_on(e) {
                    let to = r.at(e, x.to);
                    assert!(to.starts_with(&format!("{e}\\")) && !to.contains(['{', '/']), "{to}");
                    assert_eq!(x.from.ends_with('/'), x.to.ends_with('/'), "{}", x.from);
                }
            }
            for u in r.vise {
                assert!(r.support(u).is_some() && VISE.support(u).is_some());
            }
            // The kind agrees with the achievements' table; VISE's menu and its Kerosene are no part of it.
            assert!(r.rules.iter().all(|x| !x.from.contains("menu") && !x.from.contains("optional") && !x.from.contains("examples") && !x.from.contains("install")));
        }
        assert!(page("kerosene") == Some("https://github.com/ACDevkit/Kerosene") && page("vise").is_none() && page("https://x").is_none());
        assert!(reco("kerosene").unwrap().support("bogdy").is_none(), "its author has another package for VIctory");
        assert!(modsx::BOGDY_MENU_KEEPS && modsx::MANDY_PALMLINE_KEEPS, "the owner's two exceptions stay");
        for (id, on) in [("kerosene", false), ("palmline", false), ("homestead", true), ("no-honor", true), ("modmee", true), ("spotify-radio", true)] {
            let root = scratch(&format!("ach-{id}"));
            go(&root, &Fake::all(), id, &["vodka"], false, false).unwrap();
            assert_eq!(modsx::engine_verdict(&root, "vodka", false, false).on, on, "{id}: {:?}", modsx::engine_verdict(&root, "vodka", false, false));
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn deflate_and_checks_of_an_archive() {
        let src: String = (0..60).map(|i| format!("{i} squared is {};", i * i)).collect();
        let raw = |h: &str| (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect::<Vec<u8>>();
        let dynamic = raw(DYNAMIC);
        assert_eq!(inflate(&dynamic, src.len()).unwrap(), src.as_bytes());
        assert_eq!(inflate(&raw("cbcd4f2956c8452100"), 19).unwrap(), b"mods mods mods mods");
        assert_eq!(inflate(&[1, 3, 0, 252, 255, b'a', b'b', b'c'], 3).unwrap(), b"abc");
        assert!(inflate(&dynamic, src.len() - 1).is_none(), "never past the size announced");
        assert!((0..dynamic.len()).all(|n| inflate(&dynamic[..n], src.len()).is_none()), "cut short: refused");
        for i in 0..dynamic.len() {
            let mut b = dynamic.clone();
            b[i] ^= 0x55;
            let _ = inflate(&b, src.len());
        }
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        let good = zip(&[("a/b.txt", "x")]);
        let e = entries(&good).unwrap();
        assert_eq!((e[0].name.as_str(), unpack(&good, &e[0]).unwrap()), ("a/b.txt", b"x".to_vec()));
        let mut broken = good.clone();
        let at = e[0].at;
        broken[at] = b'y';
        assert!(unpack(&broken, &entries(&broken).unwrap()[0]).is_err());
        for bad in ["../x.dll", "a/../../x.dll", "/x.dll", "C:/x.dll", "a\\..\\x.dll", "a//x", "a/./x", "nul.dll", "a/COM1", "x.dll ", "x.", "a:b", ""] {
            assert!(entries(&zip(&[("ok", "x"), (bad, "x")])).is_err(), "{bad:?}");
        }
        assert!(entries(&zip_of(&[("link", b"../../x", 0o120777)])).is_err(), "a link");
        assert!(entries(&zip(&[("a.dll", "x"), ("A.dll", "y")])).is_err(), "one file twice");
        assert!(entries(b"").is_err() && entries(b"PK\x05\x06").is_err() && entries(&good[..good.len() - 3]).is_err());
        let mut huge = zip(&[("a", "x")]);
        let d = huge.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        huge[d + 24..d + 28].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(entries(&huge).is_err(), "past the sizes allowed");
    }

    const DYNAMIC: &str = "5dd33b6ec4300c45d1adcc12c48f280b5c4d80a448990cb2ff3c77ba2e6908e411f53c5eef9fbf8fdfafcfd7f7fb35daced2dacf323bce7277e270f53c6b9f5d671dd50bdd765f675dd9fbac2f6b1b1830c4a3cf750644cb6c0bb2761ba1bbda4895d58a789d01d72ff501385cb336afa88dc19c323bcc993ac3b55ed90ef3f4dd0ef35cd50e73c9ec30d77d06e675f78179ddb3b8667902e62d73c0bc75afe09e872e1f5cf4d086829b36ad31269f4cee287ed28304e0167ab5b81e2fab89a0dbd4fb273352c22743524a5252bf14b6a4fe521ef3911345361994217d3229a6e027a3e243bda0f7189a08bde7b09e83a9937e42ef759f82de977acd6038357142effbfe21a18f5b3ff9536ad33dd723d6eac5a487f63519f5d456ff01";

    #[test]
    fn the_authors_release_and_nothing_else() {
        let f = Fake::all();
        let rel = ask(reco("kerosene").unwrap(), &f).unwrap();
        assert_eq!((rel.version.as_str(), rel.files.len(), rel.files[0].name.as_str()), ("v0.14.5", 1, "Kerosene-0.14.5-larp.zip"), "the final one, not the other engines' package");
        assert_eq!(ask(reco("homestead").unwrap(), &f).unwrap().files[0].name, "Homestead-0.2.0.zip", "its checksum from the release's list");
        assert_eq!(ask(reco("no-honor").unwrap(), &f).unwrap().files[0].name, "NoHonor-1.1.0.zip", "never the author's installer");
        assert_eq!(ask(reco("palmline").unwrap(), &f).unwrap().files.len(), 2);
        assert_eq!(ask(reco("drivehud").unwrap(), &f).unwrap_err(), NO_ANSWER);
        let one = |a: Value| {
            let mut f = Fake::default();
            f.texts.insert("https://api.github.com/repos/evaildev/DriveHUD/releases?per_page=10".into(), json!([{"tag_name": "v1", "assets": [a]}]).to_string());
            ask(reco("drivehud").unwrap(), &f)
        };
        let good = "https://github.com/evaildev/DriveHUD/releases/download/v1/evail-drivehud-1.zip";
        let d = format!("sha256:{}", "a".repeat(64));
        assert!(one(json!({"name": "evail-drivehud-1.zip", "size": 5, "digest": d, "browser_download_url": good})).is_ok());
        assert_eq!(one(json!({"name": "evail-drivehud-1.zip", "size": 5, "digest": null, "browser_download_url": good})).unwrap_err(), NO_SUM);
        assert_eq!(one(json!({"name": "evail-drivehud-1.zip", "size": 5, "digest": d, "browser_download_url": "https://elsewhere.example/evail-drivehud-1.zip"})).unwrap_err(), NOT_AS_EXPECTED);
        assert_eq!(one(json!({"name": "evail-drivehud-1.zip", "size": MOST_ZIP + 1, "digest": d, "browser_download_url": good})).unwrap_err(), UNSAFE);
    }

    #[test]
    fn kerosene_goes_in_whole_and_comes_out_whole() {
        let root = scratch("kerosene");
        let before = tree(&root);
        let mut steps = Vec::new();
        let a = Ask { id: "kerosene", engines: vec!["larp".into(), "vodka".into(), "bogdy".into(), "mandy".into()], turn_off: false, adopt: false };
        let r = install(&root, &a, false, &Fake::all(), &AtomicBool::new(false), &mut |m| steps.push(m["step"].as_str().unwrap().to_string())).unwrap();
        assert!(r.engines["larp"].ok && r.engines["vodka"].ok && r.engines["mandy"].ok && r.engines["bogdy"].code == Some("not_offered"), "{r:?}");
        assert!(["ask", "download", "verify", "copy"].iter().all(|s| steps.iter().any(|x| x == s)));
        assert_eq!((text(&root, "larp\\bin\\xinput1_4.dll").as_str(), text(&root, "larp\\mods\\Kerosene.asi").as_str(), text(&root, "vodka\\bin\\mods\\Kerosene\\data\\a.json").as_str()), ("loads ViceHook.dll", "one", "one"));
        assert_eq!(text(&root, "mandy\\bin\\xinput1_4.dll"), "-", "Mandy's loader takes ViceHook itself");
        assert!(tree(&root).iter().all(|(n, b)| !n.contains("update") && !n.contains("install") && !n.contains(".cta-") && b != b"never"));
        let rec = modsx::read(&root);
        assert_eq!(rec.mods["kerosene"].engines["larp"].iter().map(|f| f.path.as_str()).collect::<Vec<_>>(), ["larp\\bin\\xinput1_4.dll", "larp\\mods\\Kerosene.asi", "larp\\mods\\Kerosene\\data\\a.json", "larp\\mods\\ViceHook.dll"]);
        assert!(rec.mods["kerosene"].engines["larp"].iter().all(|f| crate::virage::file_sha256(&root.join(&f.path)).as_deref() == Some(&f.sha256)));
        assert!(!root.join("logs\\launcher\\mods_tmp").exists());
        // The player's own files stay, a file he changed too; the rest goes, turned off or not.
        put(&root, "larp\\mods\\Kerosene\\settings.ini", b"mine");
        put(&root, "vodka\\bin\\mods\\Kerosene\\data\\a.json", b"changed");
        modsx::set_on(&root, "kerosene", false, "vodka").unwrap();
        assert!(root.join("vodka\\bin\\xinput1_4.dll.off").is_file());
        let r = off(&root, "kerosene", &[]);
        assert_eq!(r.engines["vodka"].kept, [json!({"path": "vodka\\bin\\mods\\Kerosene\\data\\a.json", "why": "changed"})]);
        fs::remove_dir_all(root.join("larp\\mods")).unwrap();
        fs::remove_dir_all(root.join("vodka\\bin\\mods")).unwrap();
        let left: Vec<_> = tree(&root).into_iter().filter(|(n, _)| n != "mandy\\bin\\mods\\").collect();
        assert_eq!(left, before);
        assert!(modsx::read(&root).mods.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_file_that_differs_copies_nothing() {
        for (what, spoil) in [("same size", "Xne"), ("other size", "longer")] {
            let root = scratch("differs");
            let before = tree(&root);
            let mut f = Fake::all();
            let u = "https://github.com/ACDevkit/Kerosene/releases/download/v0.14.5/Kerosene-0.14.5-larp.zip";
            f.files.insert(u.into(), kerosene(spoil));
            assert_eq!(go(&root, &f, "kerosene", &["larp"], false, false).unwrap_err(), DIFFERENT, "{what}");
            assert!(tree(&root) == before && modsx::read(&root).mods.is_empty() && !root.join("logs\\launcher\\mods_tmp").exists());
            // A package whose paths go elsewhere, checksum right: nothing either.
            f.publish("kerosene", "v1", &[("Kerosene-1-larp.zip", zip(&[("mods/Kerosene.asi", "k"), ("../../evil.dll", "x")]))]);
            assert_eq!(go(&root, &f, "kerosene", &["larp"], false, false).unwrap_err(), UNSAFE);
            // A package that lost a file the recipe names: not guessed.
            f.publish("kerosene", "v2", &[("Kerosene-2-larp.zip", zip(&[("mods/Kerosene.asi", "k")]))]);
            assert_eq!(go(&root, &f, "kerosene", &["larp"], false, false).unwrap_err(), NOT_AS_EXPECTED);
            assert!(tree(&root) == before);
            let _ = fs::remove_dir_all(&root);
        }
    }

    /// Modmee's real package (`CTA_TEST_MODMEE_ZIP` names its release's ZIP) installed over an older
    /// version's files: what the plugins folder holds after, what the older one left.
    #[test]
    #[ignore]
    fn modmee_real_package_over_an_older_one() {
        let new = fs::read(std::env::var_os("CTA_TEST_MODMEE_ZIP").expect("CTA_TEST_MODMEE_ZIP")).unwrap();
        let root = scratch("modmee-real");
        let mut f = Fake::all();
        let old = [("Install Modmee.exe", "never"), ("payload/editor/plugins/modmee.asi", "old asi"), ("payload/editor/plugins/modmee_core/character.bin", "old character"),
            ("payload/editor/plugins/modmee_core/modmee_core.dll", "old core"), ("payload/editor/plugins/modmee_core/modmee_garment.exe", "old garment"), ("payload/runtime/vise_core.dll", "never")];
        f.publish("modmee", "v0.42.0", &[("ModmeeCharacterEditor-0.42.0-Universal.zip", zip(&old))]);
        let r = go(&root, &f, "modmee", &["vodka", "mandy"], false, false).unwrap();
        assert!(r.engines.values().all(|d| d.ok), "{r:?}");
        // What the mod itself writes beside its files while the game runs.
        put(&root, "vodka\\bin\\plugins\\modmee_core\\live_30790187.dll", b"its own copy");
        f.publish("modmee", "v0.43.4", &[("ModmeeCharacterEditor-0.43.4-Universal.zip", new)]);
        let r = go(&root, &f, "modmee", &["vodka", "mandy"], false, false).unwrap();
        println!("{r:#?}");
        for (n, b) in tree(&root) {
            if n.contains("plugins") || n.contains("Modmee") {
                println!("{:>9}  {n}{}", b.len(), if b.starts_with(b"old ") { "   <- OLD VERSION'S" } else { "" });
            }
        }
        let m = modsx::scan(&root).into_iter().find(|m| m.id == "modmee").unwrap();
        println!("state={} version={:?} missing={:?}", m.state, m.version, m.engines.iter().map(|(e, x)| (e.clone(), x.missing.clone())).collect::<Vec<_>>());
        let _ = fs::remove_dir_all(&root);
    }

    /// VISE's real bundle (`CTA_TEST_VISE_ZIP` names its release's ZIP, `CTA_TEST_VISE_TAG` its version)
    /// brought in for a mod on every engine: what each engine's folder holds after it.
    #[test]
    #[ignore]
    fn vise_real_bundle_on_every_engine() {
        let bundle = fs::read(std::env::var_os("CTA_TEST_VISE_ZIP").expect("CTA_TEST_VISE_ZIP")).unwrap();
        let tag = std::env::var("CTA_TEST_VISE_TAG").expect("CTA_TEST_VISE_TAG");
        let root = scratch("vise-real");
        put(&root, "bogdy\\bin\\mods\\ViceHook.dll", b"bogdy's own");
        let before: Vec<String> = tree(&root).into_iter().map(|(n, _)| n).collect();
        let mut f = Fake::all();
        // On Vodka an older VISE first, with the player's own settings: the real one comes over it.
        go(&root, &f, "no-honor", &["vodka"], false, false).unwrap();
        put(&root, "vodka\\bin\\vise.ini", b"[vise] mine");
        f.publish("vise", &format!("v{tag}"), &[(&format!("VISE-Runner-Bundle-{tag}-windows-x64.zip"), bundle)]);
        check(&root, &f, true, &|_| {});
        let r = go(&root, &f, "no-honor", &["larp", "vodka", "bogdy", "mandy"], false, false).unwrap();
        println!("{r:?}");
        assert!(r.engines["vodka"].vise == Some("updated") && text(&root, "vodka\\bin\\vise.ini") == "[vise] mine" && !root.join("vodka\\bin\\scripts\\lib\\menu_bridge.luau").metadata().is_ok_and(|m| m.len() < 100));
        let after = tree(&root);
        let (mut n, mut lib) = (0, 0);
        for (name, b) in &after {
            if before.contains(name) || name.ends_with('\\') {
                continue;
            }
            n += 1;
            if name.contains("scripts\\lib\\") {
                lib += 1;
            } else {
                println!("{:>9}  {name}", b.len());
            }
        }
        println!("{n} files added, {lib} of them under scripts\\lib");
        assert!(after.iter().all(|(name, _)| !name.contains("vise-menu.asi") && !name.contains("kerosene") && !name.contains(".disabled") && !name.contains("Install-VISE")));
        let v = modsx::scan(&root).into_iter().find(|m| m.id == "vise");
        println!("vise: {:?}", v.map(|m| (m.state, m.version, m.engines.iter().map(|(e, x)| (e.clone(), x.missing.len())).collect::<Vec<_>>())));
        off(&root, "no-honor", &["larp", "vodka", "bogdy", "mandy"]);
        let left: Vec<String> = tree(&root).into_iter().map(|(n, _)| n).filter(|n| !before.contains(n)).collect();
        println!("left after removal: {left:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_newer_vise_comes_with_the_update_of_a_mod_that_uses_it() {
        let root = scratch("vise-update");
        let mut f = Fake::all();
        assert_eq!(go(&root, &f, "no-honor", &["vodka"], false, false).unwrap().engines["vodka"].vise, Some("added"));
        let of = |l: &Value, k: &str| l["mods"].as_array().unwrap().iter().find(|m| m["id"] == "no-honor").unwrap()["engines"]["vodka"][k].clone();
        let l = list_json(&root, false);
        assert_eq!((of(&l, "update"), of(&l, "vise_update"), l["vise_latest"].clone()), (json!(false), json!(false), json!("v0.9.7")));
        // The player's own settings of VISE, and a newer VISE published: the mod itself has no newer version.
        put(&root, "vodka\\bin\\vise.ini", b"[vise] mine");
        let t = "VISE-Runner-Bundle-1.1.0-windows-x64/";
        let files: Vec<(String, &str)> = [("xinput1_4.dll", "loads vise_core.dll"), ("vise_core.dll", "core 1.1"), ("vise-bundle.json", "{}"), ("vise.ini", "[vise]"), ("ViceHook.dll", "bridge"), ("plugins/vise-luau.asi", "luau 1.1"),
            ("plugins/vise-menu.asi", "MENU"), ("plugins/vise-mnk.asi", "mnk"), ("plugins/vise-textures.asi", "tex"), ("plugins/vise-vfs.asi", "vfs"), ("profiles/1.0.2.1.json", "{}"), ("scripts/lib/new_in_1_1.luau", "new")]
            .iter().map(|(n, b)| (format!("{t}{n}"), *b)).collect();
        f.publish("vise", "v1.1.0", &[("VISE-Runner-Bundle-1.1.0-windows-x64.zip", zip(&files.iter().map(|(n, b)| (n.as_str(), *b)).collect::<Vec<_>>()))]);
        check(&root, &f, true, &|_| {});
        let l = list_json(&root, false);
        assert_eq!((of(&l, "update"), of(&l, "vise_update"), l["vise_latest"].clone()), (json!(true), json!(true), json!("v1.1.0")));
        // The mod's update brings it: the new files in, the older one's gone, the player's settings kept.
        let r = go(&root, &f, "no-honor", &["vodka"], false, false).unwrap();
        assert!(r.engines["vodka"].ok && r.engines["vodka"].vise == Some("updated"), "{r:?}");
        assert_eq!((text(&root, "vodka\\bin\\vise_core.dll"), text(&root, "vodka\\bin\\plugins\\vise-luau.asi"), text(&root, "vodka\\bin\\vise.ini")), ("core 1.1".to_string(), "luau 1.1".to_string(), "[vise] mine".to_string()));
        assert!(root.join("vodka\\bin\\scripts\\lib\\new_in_1_1.luau").is_file() && !root.join("vodka\\bin\\scripts\\lib\\menu_bridge.luau").exists() && !root.join("vodka\\bin\\plugins\\vise-menu.asi").exists());
        let l = list_json(&root, false);
        assert_eq!((of(&l, "update"), of(&l, "vise_update")), (json!(false), json!(false)));
        // Up to date: nothing fetched again.
        f.asked.lock().unwrap().clear();
        assert_eq!(go(&root, &f, "no-honor", &["vodka"], false, false).unwrap().engines["vodka"].vise, Some("kept"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn vise_comes_without_its_menu_and_goes_with_the_last_mod() {
        let root = scratch("vise");
        put(&root, "bogdy\\bin\\mods\\ViceHook.dll", b"bogdy's own");
        let before = tree(&root);
        let f = Fake::all();
        let r = go(&root, &f, "no-honor", &["vodka", "bogdy"], false, false).unwrap();
        assert!(r.engines.values().all(|d| d.ok && d.vise == Some("added")), "{r:?}");
        assert!(root.join("vodka\\bin\\plugins\\vise-luau.asi").is_file() && !root.join("vodka\\bin\\plugins\\vise-menu.asi").exists() && root.join("vodka\\bin\\scripts\\lib\\menu_bridge.luau").is_file());
        assert!(tree(&root).iter().all(|(n, b)| b != b"never" && b != b"MENU" && !n.contains("examples") && !n.contains("locales")));
        // The bridge only where there is no ViceHook.
        assert!(text(&root, "vodka\\bin\\ViceHook.dll") == "bridge" && text(&root, "bogdy\\bin\\ViceHook.dll") == "-" && text(&root, "bogdy\\bin\\mods\\ViceHook.dll") == "bogdy's own");
        let nh = modsx::scan(&root).into_iter().find(|m| m.id == "no-honor").unwrap();
        assert!(nh.state == "on" && nh.engines.values().all(|e| e.missing.is_empty()) && nh.version.as_deref() == Some("v1.1.0"));
        // A second mod: VISE there already, not fetched again.
        f.asked.lock().unwrap().clear();
        let r = go(&root, &f, "modmee", &["vodka"], false, false).unwrap();
        assert!(r.engines["vodka"].vise == Some("kept") && f.asked.lock().unwrap().iter().all(|u| !u.contains("letilav0")));
        assert!(root.join("vodka\\bin\\plugins\\modmee_core\\c.bin").is_file() && !root.join("vodka\\bin\\plugins\\vise-menu.asi").exists());
        // The player's own settings of VISE are never written again.
        put(&root, "vodka\\bin\\vise.ini", b"[vise] mine");
        assert_eq!(off(&root, "no-honor", &["vodka"]).engines["vodka"].vise, Some("kept"));
        assert!(root.join("vodka\\bin\\vise_core.dll").is_file());
        let r = off(&root, "modmee", &["vodka"]);
        assert_eq!((r.engines["vodka"].vise, r.engines["vodka"].kept.clone()), (Some("removed"), vec![json!({"path": "vodka\\bin\\vise.ini", "why": "changed"})]));
        fs::remove_file(root.join("vodka\\bin\\vise.ini")).unwrap();
        off(&root, "no-honor", &["bogdy"]);
        assert_eq!(tree(&root), before);
        assert!(modsx::read(&root).mods.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_vise_of_the_players_own_is_used_and_never_changed() {
        let root = scratch("own-vise");
        put(&root, "vodka\\bin\\xinput1_4.dll", b"his vise_core.dll");
        put(&root, "vodka\\bin\\plugins\\vise-luau.asi", b"his");
        put(&root, "vodka\\bin\\plugins\\vise-menu.asi", b"his menu");
        let before = tree(&root);
        let f = Fake::all();
        let r = go(&root, &f, "no-honor", &["vodka"], false, false).unwrap();
        assert!(r.engines["vodka"].ok && r.engines["vodka"].vise == Some("kept") && f.asked.lock().unwrap().iter().all(|u| !u.contains("letilav0")));
        assert!(!modsx::read(&root).mods.contains_key("vise") && list_json(&root, false)["vise"]["vodka"] == "yours");
        assert_eq!(off(&root, "no-honor", &[]).engines["vodka"].vise, None);
        assert_eq!(tree(&root).into_iter().filter(|(n, _)| !n.ends_with("scripts\\")).collect::<Vec<_>>(), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn kerosene_and_vise_never_together_both_ways() {
        let root = scratch("both");
        let f = Fake::all();
        go(&root, &f, "kerosene", &["vodka", "larp"], false, false).unwrap();
        let had = tree(&root);
        let r = go(&root, &f, "no-honor", &["vodka"], false, false).unwrap();
        assert_eq!((r.engines["vodka"].ok, r.engines["vodka"].code, r.engines["vodka"].error.as_deref()), (false, Some("loaders"), Some(modsx::ONE_LOADER)));
        assert_eq!(tree(&root), had, "refused: nothing changed");
        let b = |id: &str| list_json(&root, false)["mods"].as_array().unwrap().iter().find(|m| m["id"] == id).unwrap()["engines"]["vodka"]["block"].clone();
        assert_eq!(b("no-honor"), json!({"code": "loaders", "who": ["Kerosene"]}));
        // Turned off at the player's word, on that engine only.
        let r = go(&root, &f, "no-honor", &["vodka"], true, false).unwrap();
        assert!(r.engines["vodka"].ok && r.engines["vodka"].cut == ["Kerosene"], "{r:?}");
        assert!(modsx::state_on(&root, "vodka", "kerosene") == Some(false) && modsx::state_on(&root, "larp", "kerosene") == Some(true));
        assert_eq!((text(&root, "vodka\\bin\\xinput1_4.dll").as_str(), text(&root, "vodka\\bin\\xinput1_4.dll.off").as_str()), ("loads vise_core.dll", "loads ViceHook.dll"));
        // The switch of Installés keeps the same rule, both ways.
        let r = modsx::set(&root, "kerosene", true, false).unwrap();
        assert!(!r.failed.is_empty() && r.failed.iter().all(|x| x["error"] == modsx::ONE_LOADER) && modsx::loaders_on(&root, "vodka") == (false, true));
        modsx::set(&root, "no-honor", false, false).unwrap();
        assert!(root.join("vodka\\bin\\xinput1_4.dll.vise.off").is_file(), "two loaders turned off side by side");
        assert!(modsx::set(&root, "kerosene", true, false).unwrap().failed.is_empty());
        assert_eq!(modsx::loaders_on(&root, "vodka"), (true, false));
        assert!(!modsx::set(&root, "no-honor", true, false).unwrap().failed.is_empty());
        modsx::set(&root, "kerosene", false, false).unwrap();
        assert!(modsx::set(&root, "no-honor", true, false).unwrap().failed.is_empty() && modsx::loaders_on(&root, "vodka") == (false, true));
        // The other way: Kerosene asked where VISE is in use.
        off(&root, "kerosene", &["vodka"]);
        assert_eq!(go(&root, &f, "kerosene", &["vodka"], false, false).unwrap().engines["vodka"].code, Some("loaders"));
        let r = go(&root, &f, "kerosene", &["vodka"], true, false).unwrap();
        assert!(r.engines["vodka"].ok && r.engines["vodka"].cut == ["No Honor"] && modsx::loaders_on(&root, "vodka") == (true, false), "{r:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn what_was_turned_off_comes_back_when_the_install_fails() {
        let root = scratch("cut-back");
        let f = Fake::all();
        go(&root, &f, "kerosene", &["vodka"], false, false).unwrap();
        // A folder where a file must go: that engine's copy fails half way.
        put(&root, "vodka\\bin\\scripts\\no_honor.luau\\x", b"x");
        let had = tree(&root);
        let r = go(&root, &f, "no-honor", &["vodka"], true, false).unwrap();
        assert!(!r.engines["vodka"].ok && r.engines["vodka"].error.is_some(), "{r:?}");
        assert_eq!(tree(&root), had);
        assert!(!modsx::read(&root).mods.contains_key("vise"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_players_own_copy_is_said_then_taken_over_only_at_his_word() {
        let root = scratch("own");
        for (p, b) in [("larp\\mods\\Kerosene.asi", "old"), ("larp\\mods\\ViceHook.dll", "his hook"), ("larp\\mods\\Kerosene\\settings.ini", "mine"), ("larp\\mods\\Kerosene\\data\\a.json", "old")] {
            put(&root, p, b.as_bytes());
        }
        let had = tree(&root);
        let f = Fake::all();
        let r = go(&root, &f, "kerosene", &["larp"], false, false).unwrap();
        assert!(r.engines["larp"].code == Some("yours") && tree(&root) == had && f.asked.lock().unwrap().is_empty(), "nothing even asked");
        assert_eq!(off(&root, "kerosene", &["larp"]).engines["larp"].code, Some("yours"));
        assert_eq!(tree(&root), had);
        let r = go(&root, &f, "kerosene", &["larp"], false, true).unwrap();
        assert!(r.engines["larp"].ok, "{r:?}");
        assert_eq!((text(&root, "larp\\mods\\Kerosene.asi").as_str(), text(&root, "larp\\mods\\Kerosene\\settings.ini").as_str(), text(&root, "larp\\mods\\ViceHook.dll").as_str()), ("one", "mine", "his hook"), "a shared loader already there stays his");
        off(&root, "kerosene", &[]);
        assert_eq!((text(&root, "larp\\mods\\Kerosene.asi").as_str(), text(&root, "larp\\mods\\Kerosene\\settings.ini").as_str(), text(&root, "larp\\mods\\ViceHook.dll").as_str()), ("-", "mine", "his hook"));
        // A file of the loader's name that is no loader we know: never moved, never written over.
        put(&root, "vodka\\bin\\xinput1_4.dll", b"a pad driver");
        assert_eq!(go(&root, &f, "no-honor", &["vodka"], true, true).unwrap().engines["vodka"].code, Some("taken"));
        assert_eq!(text(&root, "vodka\\bin\\xinput1_4.dll"), "a pad driver");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_update_keeps_what_the_player_changed_and_the_mod_turned_off() {
        let root = scratch("update");
        let mut f = Fake::all();
        go(&root, &f, "kerosene", &["larp", "vodka"], false, false).unwrap();
        modsx::set_on(&root, "kerosene", false, "larp").unwrap();
        put(&root, "vodka\\bin\\mods\\Kerosene\\data\\a.json", b"mine");
        let up = |root: &Path, e: &str| list_json(root, false)["mods"][0]["engines"][e]["update"].clone();
        assert_eq!(up(&root, "larp"), false);
        f.publish("kerosene", "v0.15", &[("Kerosene-0.15-larp.zip", kerosene("two"))]);
        let told = Mutex::new(Vec::new());
        check(&root, &f, true, &|m| told.lock().unwrap().push(m));
        assert_eq!(told.lock().unwrap().len(), LIST.len() + 1);
        assert!(told.lock().unwrap().iter().any(|m| m["id"] == "drivehud" && m["error"] == NO_ANSWER), "one that does not answer is its own error");
        assert_eq!((up(&root, "larp"), up(&root, "vodka")), (json!(true), json!(true)));
        assert_eq!(ours_on(&root, "kerosene"), ["larp", "vodka"]);
        let r = go(&root, &f, "kerosene", &["larp", "vodka"], false, false).unwrap();
        assert!(r.engines.values().all(|d| d.ok), "{r:?}");
        assert_eq!((text(&root, "larp\\mods\\Kerosene.asi").as_str(), text(&root, "larp\\mods\\Kerosene.asi.off").as_str()), ("-", "two"), "still off");
        assert_eq!((text(&root, "vodka\\bin\\mods\\Kerosene.asi").as_str(), text(&root, "vodka\\bin\\mods\\Kerosene\\data\\a.json").as_str()), ("two", "mine"));
        assert_eq!(r.engines["vodka"].kept, [json!({"path": "vodka\\bin\\mods\\Kerosene\\data\\a.json", "why": "changed"})]);
        assert_eq!(up(&root, "larp"), false);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn spotify_radio_updates_itself_and_is_still_removed() {
        let root = scratch("spotify");
        go(&root, &Fake::all(), "spotify-radio", &["larp"], false, false).unwrap();
        put(&root, "larp\\mods\\vi_radio.asi", b"newer, by itself");
        assert!(!root.join("larp\\mods\\vi_radio.toml").exists(), "its own updates are left on");
        let l = list_json(&root, false);
        let m = l["mods"].as_array().unwrap().iter().find(|m| m["id"] == "spotify-radio").unwrap().clone();
        assert!(m["selfupdate"] == true && m["engines"]["larp"]["update"] == false && m["engines"]["larp"]["state"] == "ours");
        assert!(off(&root, "spotify-radio", &["larp"]).engines["larp"].kept.is_empty() && text(&root, "larp\\mods\\vi_radio.asi") == "-");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_love_mods_by_their_exact_file_one_per_engine_removed_after_their_steps() {
        let root = scratch("love");
        let rec = reco("vicky-love").unwrap();
        let rel = ask(rec, &Fake::default()).unwrap();
        assert_eq!((rel.files[0].blob.as_str(), rel.files[0].size, rel.files[0].url.ends_with("/git/blobs/5583f778865e522696513a244e693865cfa81a78")), ("5583f778865e522696513a244e693865cfa81a78", 418_816, true));
        let mut f = Fake::default();
        f.files.insert(rel.files[0].url.clone(), vec![b'x'; 418_816]);
        let before = tree(&root);
        assert_eq!(go(&root, &f, "vicky-love", &["larp"], false, false).unwrap_err(), DIFFERENT, "the right size, another content");
        assert_eq!(tree(&root), before);
        // Where it goes: beside Larp's program, in VISE's folder elsewhere.
        assert_eq!((rec.at("larp", rec.rules_on("larp")[0].to), rec.at("vodka", rec.rules_on("vodka")[0].to)), ("larp\\bin\\winmm.dll".into(), "vodka\\bin\\plugins\\vicky-love.asi".into()));
        assert!(!rec.needs_vise("larp") && rec.needs_vise("mandy"));
        // The other one there: refused, not turned off.
        put(&root, "larp\\bin\\winmm.dll", b"protagonist-swap.ini");
        assert!(modsx::engine_verdict(&root, "larp", false, false).on, "an experience mod: achievements count");
        assert_eq!(go(&root, &f, "vicky-love", &["larp"], true, false).unwrap().engines["larp"].code, Some("love"));
        put(&root, "larp\\bin\\winmm.dll", b"an ordinary one");
        assert_eq!(go(&root, &f, "mandy-love", &["larp"], true, false).unwrap().engines["larp"].code, Some("taken"));
        assert!(remove(&root, "vicky-love", &[], false, false).unwrap_err().contains("étapes"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stopped_or_with_the_game_running_nothing_is_left_half_done() {
        let root = scratch("stop");
        let before = tree(&root);
        let mut f = Fake::all();
        let a = Ask { id: "no-honor", engines: vec!["vodka".into(), "larp".into()], turn_off: false, adopt: false };
        assert_eq!(install(&root, &a, true, &f, &AtomicBool::new(false), &mut |_| {}).unwrap_err(), RUNNING);
        assert_eq!(remove(&root, "no-honor", &[], true, true).unwrap_err(), RUNNING);
        assert!(f.asked.lock().unwrap().is_empty());
        for at in ["VISE", "NoHonor"] {
            f.stop_at = at;
            assert_eq!(install(&root, &a, false, &f, &AtomicBool::new(false), &mut |_| {}).unwrap_err(), CANCELLED);
            assert!(tree(&root) == before && modsx::read(&root).mods.is_empty() && !root.join("logs\\launcher\\mods_tmp").exists());
        }
        // Stopped between two engines: the first is whole, the second untouched.
        f.stop_at = "";
        let stop = AtomicBool::new(false);
        let r = install(&root, &a, false, &f, &stop, &mut |m| if m["step"] == "copy" && m["done"] == 1 { stop.store(true, Ordering::SeqCst) }).unwrap();
        assert!(r.engines["larp"].ok && r.engines["vodka"].code == Some("cancelled"), "{r:?}");
        assert!(tree(&root).iter().filter(|(n, _)| n.starts_with("vodka")).eq(before.iter().filter(|(n, _)| n.starts_with("vodka"))));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_list_tells_each_engine_as_it_is() {
        let root = scratch("list");
        fs::remove_file(root.join("mandy\\bin\\leonida.exe")).unwrap();
        put(&root, "larp\\mods\\palmline.dll.off", b"his");
        go(&root, &Fake::all(), "palmline", &["vodka"], false, false).unwrap();
        let l = list_json(&root, true);
        assert!(l["running"] == true && l["vise_size"] == VISE.size);
        let m = &l["mods"][1];
        assert_eq!((m["id"].as_str(), m["kind"].as_str(), m["latest"]["version"].as_str()), (Some("palmline"), Some("menu"), Some("v0.2.1")));
        assert_eq!((m["engines"]["larp"]["state"].as_str(), m["engines"]["larp"]["on"].as_bool(), m["engines"]["larp"]["support"].as_str()), (Some("yours"), Some(false), Some("unknown")));
        assert_eq!((m["engines"]["vodka"]["state"].as_str(), m["engines"]["vodka"]["version"].as_str()), (Some("ours"), Some("v0.2.1")));
        assert_eq!(m["engines"]["mandy"]["here"], false);
        assert!(text(&root, "vodka\\mods\\palmline\\palmline_core.dll") == "core");
        let _ = fs::remove_dir_all(&root);
    }
}
