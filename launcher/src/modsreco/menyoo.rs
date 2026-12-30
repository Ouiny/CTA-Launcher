//! Menyoo Online (joeplenty's Menyoo DX12, MIT), put on Larp, Vodka or VIctory Bogdy for the Multijoueur tab. Not in
//! the recommended list: asked by `reco_install` with its id, told by the same messages.
//!
//! The author's archive first, then ours (his 4.3.2 with the launcher's bridge), both named here with their size and
//! SHA-256 and both checked before anything is written. Then, at once or not at all: our DLL in the engine's mods folder
//! as `MenyooDX12.dll`, the author's beside as `MenyooDX12.dll.official`, which no engine loads.
//!
//! The author's `Menyoo-Online-…` archive holds the DLL as `bins/online/dxgi.dll` and no `menyooStuff` (his
//! `scripts/package-release.ps1`); his INSTALL.md has it copied to `mods\` as `MenyooDX12.dll`, where it hooks the game by
//! itself and makes `menyooStuff` at its first start. Both names are taken, wherever they are, and the folder when there is one.

use super::*;

pub const ID: &str = "menyoo-online";
const DLL: &str = "MenyooDX12.dll";
const OFFICIAL: &str = ".official";
/// The player's own file our build took the place of, when it is not the author's 4.3.2.
const BEFORE: &str = ".before";
const VERSION: &str = "v4.3.2 + launcher";

pub const RECO: Reco = Reco {
    id: ID, kind: "menu", author: "joeplenty", repo: "https://github.com/joeplenty/menyoo-dx12", licence: "MIT", images: &[], flags: &[],
    source: Source::GitHub("joeplenty/menyoo-dx12"), assets: &[], size: 7_873_180 + 3_737_439,
    engines: &[("larp", Yes), ("vodka", Seen), ("bogdy", Yes)], vise: &[], rules: &[], skip: &[],
};

/// The two archives and the DLL ours must hold: never "the latest", the bridge is made for one version.
pub struct Pins {
    pub official: Dl,
    pub ours: Dl,
    pub dll: String,
}

pub fn pins() -> Pins {
    let dl = |name: &str, url: &str, size, sha256: &str| Dl { name: name.into(), url: url.into(), size, sha256: sha256.into(), blob: String::new() };
    Pins {
        official: dl("Menyoo-Online-v4.3.2-Windows-x64.zip", "https://github.com/joeplenty/menyoo-dx12/releases/download/v4.3.2/Menyoo-Online-v4.3.2-Windows-x64.zip",
            7_873_180, "16e2ada06290cc8cfe79933ff6b593111cd0f6a697d111cc5cdeac103cb06cbc"),
        ours: dl("Menyoo-Online-CTA-beta.zip", "https://github.com/Ouiny/CTA-Launcher/releases/download/v1.0.5-beta/Menyoo-Online-CTA-beta.zip",
            3_737_439, "8e3df5d0b93abbc72a0ccf5d84b33d75371b45bc3d7c6c5ba98ecdacca34f222"),
        dll: "9ebba38b455fb0c61f6768a271908f6f6f28dd7d05d668643aa07e46e76e1a20".into(),
    }
}

// --- Which build is there ---

fn holds(b: &[u8], mark: &[u8]) -> bool {
    b.windows(mark.len()).any(|w| w[0] == mark[0] && w == mark)
}

/// Whose build a DLL is, by what it holds: `ours` reads the launcher's request (`cta_host.json`), the author's (any
/// version of his) only has his folder's name, `other` neither.
fn build_of(b: &[u8]) -> &'static str {
    if holds(b, b"cta_host.json") {
        "ours"
    } else if holds(b, b"menyooStuff") {
        "official"
    } else {
        "other"
    }
}

type Read = (PathBuf, u64, Option<std::time::SystemTime>, &'static str);
/// Files already read, by path, size and time: ten megabytes are not read at each question of the page.
static READ: Mutex<Vec<Read>> = Mutex::new(Vec::new());

fn build_at(p: &Path) -> &'static str {
    let Ok(m) = fs::metadata(p) else { return "other" };
    let (size, when) = (m.len(), m.modified().ok());
    let mut known = READ.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = known.iter().find(|k| k.0 == p && k.1 == size && k.2 == when) {
        return k.3;
    }
    let Ok(b) = fs::read(p) else { return "other" };
    let build = build_of(&b);
    known.retain(|k| k.0 != p);
    known.push((p.to_path_buf(), size, when, build));
    build
}

/// The mod's file on an engine, on or turned off, each with its place's name: the ones that load first.
fn copies(root: &Path, engine: &str) -> Vec<(PathBuf, PathBuf)> {
    let mut l: Vec<(PathBuf, PathBuf)> = crate::online::mods_dirs(root, engine).into_iter().filter_map(|d| modsx::current(&d.join(DLL), None).map(|at| (d.join(DLL), at))).collect();
    l.sort_by_key(|(place, at)| place != at);
    l
}

/// For the page: the engines that take it, and on each that has it which build, whether it is on, whether the launcher put it.
pub fn info(root: &Path) -> Value {
    let here: Vec<&str> = crate::online::ENGINES.iter().copied().filter(|e| modsx::has_engine(root, e)).collect();
    let builds: serde_json::Map<String, Value> = here.iter().filter_map(|e| {
        let (place, at) = copies(root, e).into_iter().next()?;
        Some((e.to_string(), json!({"build": build_at(&at), "on": place == at, "own": recorded(root, ID, e).is_some()})))
    }).collect();
    json!({"here": here, "builds": builds, "sizes": [pins().official.size, pins().ours.size]})
}

// --- Installing ---

/// The author's DLL and his folder's files from his archive, by name wherever they are.
fn official(z: &[u8]) -> Result<(Vec<u8>, Vec<(String, Vec<u8>)>), String> {
    let all = entries(z)?;
    let low = |e: &Entry| format!("/{}", e.name.to_ascii_lowercase());
    let dll = ["/online/menyoodx12.dll", "/menyoodx12.dll", "/online/dxgi.dll", "/dxgi.dll"].iter().find_map(|end| all.iter().find(|e| low(e).ends_with(end))).ok_or(NOT_AS_EXPECTED)?;
    let mut stuff = Vec::new();
    for e in &all {
        if let Some(i) = low(e).find("/menyoostuff/") {
            stuff.push((e.name[i + "menyoostuff/".len()..].to_string(), unpack(z, e)?));
        }
    }
    Ok((unpack(z, dll)?, stuff))
}

/// Our DLL from our archive, exactly the one named here.
fn ours(z: &[u8], want: &str) -> Result<Vec<u8>, String> {
    let all = entries(z)?;
    let e = all.iter().find(|e| e.name.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case(DLL))).ok_or(NOT_AS_EXPECTED)?;
    let b = unpack(z, e)?;
    if sha(&b) == want { Ok(b) } else { Err(DIFFERENT.into()) }
}

/// The author's other ways to install it (his proxy beside the program, his other name in `mods`): with one of them there
/// the game would load the mod twice.
fn elsewhere(root: &Path, engine: &str) -> Option<String> {
    let mut l = vec![modsx::bin(root, engine).join("dxgi.dll")];
    l.extend(crate::online::mods_dirs(root, engine).iter().flat_map(|d| [d.join("menyoo.dll"), d.join("dxgi.dll")]));
    l.iter().find(|p| p.is_file() && build_at(p) != "other").map(|p| p.strip_prefix(root).unwrap_or(p).display().to_string())
}

pub fn install(root: &Path, a: &Ask, running: bool, net: &dyn Net, stop: &AtomicBool, told: Told, pins: &Pins) -> Result<Report, String> {
    if running {
        return Err(RUNNING.into());
    }
    let mut report = Report { version: Some(VERSION.into()), ..Default::default() };
    let mut go: Vec<&str> = Vec::new();
    for e in ENGINES.iter().filter(|e| a.engines.iter().any(|x| x == **e)) {
        let there = copies(root, e);
        let first = there.first().map(|(_, at)| at);
        let no = if RECO.support(e).is_none() || !modsx::has_engine(root, e) {
            Some(Did::no("not_offered", "Ce moteur ne prend pas ce mod.".into()))
        } else if let Some(p) = elsewhere(root, e) {
            Some(Did::no("twice", format!("Menyoo est déjà là sous un autre nom, retire-le d'abord : {p}")))
        } else if there.len() > 1 {
            Some(Did::no("twice", format!("Menyoo est là deux fois sur ce moteur, retire d'abord : {}", there[1].1.strip_prefix(root).unwrap_or(&there[1].1).display())))
        } else if first.is_some_and(|p| crate::virage::file_sha256(p).as_deref() == Some(&pins.dll)) {
            // Ours already: nothing to fetch, only turned on.
            let r = modsx::set_on(root, ID, true, e)?;
            Some(match r.failed.first() {
                Some(f) => Did::no("failed", f["error"].as_str().unwrap_or("Mod non changé : ").to_string()),
                None => Did { ok: true, ..Default::default() },
            })
        } else if first.is_some_and(|p| build_at(p) == "other") && !a.adopt {
            Some(Did::no("there", format!("{THERE}{}", first.and_then(|p| p.strip_prefix(root).ok()).unwrap_or(Path::new(DLL)).display())))
        } else {
            None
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
    let rel = Release { version: VERSION.into(), files: vec![pins.official.clone(), pins.ours.clone()] };
    let files = fetch(&RECO, &rel, &tmp.0, net, stop, ID, told)?;
    let read = |i: usize| fs::read(&files[i].1).map_err(|_| "Fichier téléchargé illisible : rien n'a été installé.".to_string());
    let (theirs, stuff) = official(&read(0)?)?;
    let mine = ours(&read(1)?, &pins.dll)?;
    for (i, e) in go.iter().enumerate() {
        if stop.load(Ordering::SeqCst) {
            report.engines.insert(e.to_string(), Did::no("cancelled", CANCELLED.into()));
            continue;
        }
        told(json!({"type": "reco_step", "id": ID, "step": "copy", "what": modsx::name_of(ID), "done": i, "total": go.len(), "engine": e}));
        report.engines.insert(e.to_string(), put_on(root, e, &theirs, &stuff, &mine).unwrap_or_else(|x| Did::no("failed", x)));
    }
    Ok(report)
}

fn put_on(root: &Path, engine: &str, theirs: &[u8], stuff: &[(String, Vec<u8>)], mine: &[u8]) -> Result<Did, String> {
    let mut did = Did { ok: true, ..Default::default() };
    // Where it already is (Vodka reads two folders), else the folder its own loader reads.
    let there = copies(root, engine).into_iter().next();
    let place = there.as_ref().map(|(p, _)| p.clone()).unwrap_or_else(|| root.join(RECO.at(engine, "{mods}/MenyooDX12.dll")));
    let rel = |p: &Path| p.strip_prefix(root).unwrap_or(p).display().to_string();
    let mut swap = Swap::default();
    if let Some((_, at)) = &there {
        let was = fs::read(at).map_err(|_| format!("Fichier illisible : {}", rel(at)))?;
        if build_of(&was) != "ours" && was != theirs {
            swap.stage(&beside(&place, BEFORE), &was)?;
            did.kept.push(json!({"path": rel(&beside(&place, BEFORE)), "why": "before"}));
        }
    }
    let mut files = Vec::new();
    let mut put = |swap: &mut Swap, to: &Path, b: &[u8]| {
        files.push(RecFile { path: rel(to), sha256: sha(b) });
        swap.stage(to, b)
    };
    put(&mut swap, &beside(&place, OFFICIAL), theirs)?;
    put(&mut swap, &place, mine)?;
    // The mod's own folder: only what is not there yet, the player's settings stay.
    let dir = place.with_file_name("menyooStuff");
    for (n, b) in stuff.iter().filter(|(n, _)| !dir.join(n).exists()) {
        put(&mut swap, &dir.join(n.replace('/', "\\")), b)?;
    }
    // Those a former install put there stay the launcher's.
    for f in recorded(root, ID, engine).unwrap_or_default() {
        if !files.iter().any(|n| n.path.eq_ignore_ascii_case(&f.path)) && root.join(&f.path).is_file() {
            files.push(f);
        }
    }
    swap.commit()?;
    modsx::record(root, ID, Some(VERSION), engine, files)?;
    swap.finish();
    // One turned off is on again: its new file is in place, the old one would only come back.
    if let Some((p, at)) = there.filter(|(p, at)| p != at) {
        let _ = fs::remove_file(&at).map_err(|_| did.kept.push(json!({"path": rel(&p), "why": "still_off"})));
    }
    Ok(did)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{put, scratch, text, tree, zip, Fake};
    use super::*;

    const THEIRS: &str = "the author's: menyooStuff";
    const MINE: &str = "ours: menyooStuff cta_host.json";
    const TOP: &str = "Menyoo-Online-v4.3.2-Windows-x64";

    /// Both archives as their packages are made, and the pins that go with them.
    fn made(official: &[(&str, &str)], mine: &str) -> (Fake, Pins) {
        let named: Vec<(String, &str)> = official.iter().map(|(n, b)| (format!("{TOP}/{n}"), *b)).collect();
        let a = zip(&named.iter().map(|(n, b)| (n.as_str(), *b)).collect::<Vec<_>>());
        let b = zip(&[("MenyooDX12.dll", mine), ("README.txt", "r"), ("changes-from-v4.3.2.patch", "p")]);
        let mut p = pins();
        (p.official.size, p.official.sha256, p.ours.size, p.ours.sha256, p.dll) = (a.len() as u64, sha(&a), b.len() as u64, sha(&b), sha(MINE.as_bytes()));
        let mut f = Fake::default();
        f.files.insert(p.official.url.clone(), a);
        f.files.insert(p.ours.url.clone(), b);
        (f, p)
    }

    fn real() -> (Fake, Pins) {
        made(&[("menyoo-online-launcher.exe", "never"), ("menyoo-server.exe", "never"), ("bins/online/dxgi.dll", THEIRS), ("LICENSE", "MIT"), ("README.txt", "r")], MINE)
    }

    fn go(root: &Path, (net, p): &(Fake, Pins), engines: &[&str], adopt: bool) -> Result<Report, String> {
        let a = Ask { id: ID, engines: engines.iter().map(|e| e.to_string()).collect(), turn_off: false, adopt };
        install(root, &a, false, net, &AtomicBool::new(false), &mut |_| {}, p)
    }

    fn asked(n: &(Fake, Pins)) -> usize {
        n.0.asked.lock().unwrap().len()
    }

    #[test]
    fn the_pins_are_the_two_releases() {
        let p = pins();
        assert_eq!(p.official.size + p.ours.size, RECO.size);
        for d in [&p.official, &p.ours] {
            assert!(hex64(&d.sha256).is_some() && d.url.starts_with("https://github.com/") && d.url.ends_with(&d.name) && d.blob.is_empty());
        }
        assert!(hex64(&p.dll).is_some() && modsx::name_of(ID) == "Menyoo Online" && LIST.iter().all(|r| r.id != ID));
    }

    #[test]
    fn put_on_each_engine_and_taken_off_whole() {
        let root = scratch("menyoo-fresh");
        let (before, net) = (tree(&root), real());
        let mut steps = Vec::new();
        let a = Ask { id: ID, engines: ["larp", "vodka", "bogdy", "mandy"].map(String::from).into(), turn_off: false, adopt: false };
        let r = install(&root, &a, false, &net.0, &AtomicBool::new(false), &mut |m| steps.push(format!("{} {}", m["id"].as_str().unwrap(), m["step"].as_str().unwrap())), &net.1).unwrap();
        assert!(["larp", "vodka", "bogdy"].iter().all(|e| r.engines[*e].ok) && r.engines["mandy"].code == Some("not_offered"), "{r:?}");
        assert!(["download", "verify", "copy"].iter().all(|s| steps.contains(&format!("{ID} {s}"))), "{steps:?}");
        for d in ["larp\\mods", "vodka\\mods", "bogdy\\bin\\mods"] {
            assert_eq!((text(&root, &format!("{d}\\MenyooDX12.dll")), text(&root, &format!("{d}\\MenyooDX12.dll.official"))), (MINE.into(), THEIRS.into()), "{d}");
        }
        assert!(tree(&root).iter().all(|(n, b)| b != b"never" && !n.contains(".cta-") && !n.contains("dxgi")) && !root.join("logs\\launcher\\mods_tmp").exists());
        // One mod, once, on: the author's file beside is none. A menu: the achievements do not count.
        let m: Vec<_> = modsx::scan(&root).into_iter().filter(|m| m.id == ID || m.id.contains("menyoo")).collect();
        assert!(m.len() == 1 && m[0].id == ID && m[0].state == "on", "{m:?}");
        assert!(!modsx::engine_verdict(&root, "larp", false, false).on);
        assert_eq!(crate::online::shared(&modsx::loaded(&root, "larp", false, false)), 0, "the mod of the sessions itself");
        let i = info(&root);
        assert_eq!((&i["here"], &i["builds"]["vodka"]), (&json!(["larp", "vodka", "bogdy"]), &json!({"build": "ours", "on": true, "own": true})));
        // Turned off from Mods, then taken off, the player's settings kept.
        put(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini", b"mine");
        modsx::set_on(&root, ID, false, "vodka").unwrap();
        assert_eq!(info(&root)["builds"]["vodka"]["on"], false);
        let r = remove(&root, ID, &[], false, false).unwrap();
        assert!(r.engines.len() == 3 && r.engines.values().all(|d| d.ok), "{r:?}");
        assert_eq!(text(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini"), "mine");
        for d in ["larp\\mods", "vodka\\mods", "bogdy\\bin\\mods"] {
            fs::remove_dir_all(root.join(d)).unwrap();
        }
        assert!(tree(&root) == before && modsx::read(&root).mods.is_empty() && ours_on(&root, ID).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn over_the_authors_over_ours_and_over_another() {
        let (root, net) = (scratch("menyoo-over"), real());
        // The author's own 4.3.2: ours over it, his beside; his settings stay.
        put(&root, "larp\\mods\\MenyooDX12.dll", THEIRS.as_bytes());
        put(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini", b"mine");
        assert_eq!(info(&root)["builds"]["larp"], json!({"build": "official", "on": true, "own": false}));
        assert!(go(&root, &net, &["larp"], false).unwrap().engines["larp"].kept.is_empty());
        assert_eq!((text(&root, "larp\\mods\\MenyooDX12.dll").as_str(), text(&root, "larp\\mods\\MenyooDX12.dll.official").as_str(), text(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini").as_str()), (MINE, THEIRS, "mine"));
        assert!(!root.join("larp\\mods\\MenyooDX12.dll.before").exists());
        // Over ours: nothing asked of anyone, turned on again when it was off.
        let (n, was) = (asked(&net), tree(&root));
        modsx::set_on(&root, ID, false, "larp").unwrap();
        assert!(go(&root, &net, &["larp"], false).unwrap().engines["larp"].ok && asked(&net) == n && tree(&root) == was);
        // Another version of his, turned off, in Vodka's second folder: replaced where it is, kept beside.
        put(&root, "vodka\\bin\\mods\\MenyooDX12.dll.off", b"older menyooStuff");
        assert!(go(&root, &net, &["vodka"], false).unwrap().engines["vodka"].ok);
        assert_eq!((text(&root, "vodka\\bin\\mods\\MenyooDX12.dll").as_str(), text(&root, "vodka\\bin\\mods\\MenyooDX12.dll.before").as_str()), (MINE, "older menyooStuff"));
        assert!(!root.join("vodka\\bin\\mods\\MenyooDX12.dll.off").exists() && !root.join("vodka\\mods").exists());
        assert_eq!(modsx::scan(&root).iter().filter(|m| m.id.contains("menyoo")).count(), 1);
        // An older build of ours: replaced, nothing of it kept.
        put(&root, "vodka\\bin\\mods\\MenyooDX12.dll", b"older menyooStuff cta_host.json");
        assert!(go(&root, &net, &["vodka"], false).unwrap().engines["vodka"].kept.is_empty() && text(&root, "vodka\\bin\\mods\\MenyooDX12.dll") == MINE);
        // A file nobody knows: only once the player said so, and kept.
        put(&root, "bogdy\\bin\\mods\\MenyooDX12.dll", b"?");
        assert_eq!(info(&root)["builds"]["bogdy"]["build"], "other");
        assert!(go(&root, &net, &["bogdy"], false).unwrap().engines["bogdy"].code == Some("there") && text(&root, "bogdy\\bin\\mods\\MenyooDX12.dll") == "?");
        assert!(go(&root, &net, &["bogdy"], true).unwrap().engines["bogdy"].ok && text(&root, "bogdy\\bin\\mods\\MenyooDX12.dll.before") == "?");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_half_installed() {
        let root = scratch("menyoo-refused");
        put(&root, "larp\\mods\\MenyooDX12.dll", THEIRS.as_bytes());
        let before = tree(&root);
        let same = |what: &str| assert!(tree(&root) == before && modsx::read(&root).mods.is_empty() && !root.join("logs\\launcher\\mods_tmp").exists(), "{what}");
        // Each archive not the one named, then ours whose DLL is another, then his without any DLL.
        for (what, at) in [("official", 0), ("ours", 1)] {
            let mut net = real();
            let url = if at == 0 { net.1.official.url.clone() } else { net.1.ours.url.clone() };
            *net.0.files.get_mut(&url).unwrap().last_mut().unwrap() ^= 1;
            assert_eq!(go(&root, &net, &["larp", "vodka"], false).unwrap_err(), DIFFERENT);
            same(what);
        }
        let dll = [("bins/online/dxgi.dll", THEIRS)];
        assert_eq!(go(&root, &made(&dll, "ours too: cta_host.json"), &["larp"], false).unwrap_err(), DIFFERENT);
        same("the DLL");
        assert_eq!(go(&root, &made(&[("README.txt", "r")], MINE), &["larp"], false).unwrap_err(), NOT_AS_EXPECTED);
        same("no DLL");
        // Ours cannot be reached: his is not left alone in its place.
        let mut net = real();
        net.0.files.remove(&net.1.ours.url);
        assert!(go(&root, &net, &["larp"], false).is_err());
        same("no answer");
        // Given up during the download; the game running.
        let mut net = real();
        net.0.stop_at = "CTA-beta";
        assert_eq!(go(&root, &net, &["larp"], false).unwrap_err(), CANCELLED);
        same("cancelled");
        let net = real();
        let a = Ask { id: ID, engines: vec!["larp".into()], turn_off: false, adopt: true };
        assert_eq!(install(&root, &a, true, &net.0, &AtomicBool::new(false), &mut |_| {}, &net.1).unwrap_err(), RUNNING);
        assert_eq!(asked(&net), 0);
        same("running");
        // The record cannot be written: the author's file is back in its place.
        fs::create_dir_all(modsx::record_file(&root)).unwrap();
        assert_eq!(go(&root, &net, &["larp"], false).unwrap().engines["larp"].code, Some("failed"));
        assert!(tree(&root) == before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_archive_read_by_name_and_never_loaded_twice() {
        let root = scratch("menyoo-names");
        // Were his archive made as his other one: its DLL by its own name, his folder with it.
        let net = made(&[("dxgi.dll", "both"), ("bins/trainer/MenyooDX12.dll", "trainer"), ("bins/online/MenyooDX12.dll", THEIRS), ("menyooStuff/Cards/a.png", "card"), ("menyooStuff/menyooConfig.ini", "his")], MINE);
        put(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini", b"mine");
        go(&root, &net, &["larp"], false).unwrap();
        assert_eq!((text(&root, "larp\\mods\\MenyooDX12.dll.official").as_str(), text(&root, "larp\\mods\\menyooStuff\\Cards\\a.png").as_str(), text(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini").as_str()), (THEIRS, "card", "mine"));
        remove(&root, ID, &["larp".into()], false, false).unwrap();
        assert!(!root.join("larp\\mods\\menyooStuff\\Cards").exists() && text(&root, "larp\\mods\\menyooStuff\\menyooConfig.ini") == "mine");
        // His proxy beside the program, his other name: refused; another mod's `dxgi.dll` is none of ours.
        put(&root, "vodka\\bin\\dxgi.dll", b"his proxy, menyooStuff");
        put(&root, "larp\\mods\\menyoo.dll", b"menyooStuff");
        put(&root, "bogdy\\bin\\dxgi.dll", b"a shader tool");
        let r = go(&root, &net, &["larp", "vodka", "bogdy"], true).unwrap();
        assert!(r.engines["vodka"].code == Some("twice") && r.engines["larp"].code == Some("twice") && r.engines["bogdy"].ok, "{r:?}");
        // Twice in Vodka's two folders.
        fs::remove_file(root.join("vodka\\bin\\dxgi.dll")).unwrap();
        put(&root, "vodka\\mods\\MenyooDX12.dll", THEIRS.as_bytes());
        put(&root, "vodka\\bin\\mods\\MenyooDX12.dll", THEIRS.as_bytes());
        assert_eq!(go(&root, &net, &["vodka"], true).unwrap().engines["vodka"].code, Some("twice"));
        let _ = fs::remove_dir_all(&root);
    }

    /// Our real archive (`CTA_TEST_MENYOO_ZIP` names it): the one pinned, its DLL the one pinned, known for ours.
    #[test]
    #[ignore]
    fn our_real_archive() {
        let (z, p) = (fs::read(std::env::var_os("CTA_TEST_MENYOO_ZIP").expect("CTA_TEST_MENYOO_ZIP")).unwrap(), pins());
        assert_eq!((z.len() as u64, sha(&z)), (p.ours.size, p.ours.sha256));
        assert_eq!(build_of(&ours(&z, &p.dll).unwrap()), "ours");
    }
}
