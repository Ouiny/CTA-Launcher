//! Playing together with Menyoo Online (https://github.com/joeplenty/menyoo-dx12, MIT) on Larp,
//! Vodka and VIctory Bogdy, asked from the launcher. Three files in the mod's `menyooStuff` folder:
//!
//! - `auto_join.json` (upstream's own, schema 1): the room to join once the player is in the world.
//! - `cta_host.json` (ours, read by our build of the mod only): the session to host the same way.
//! - `cta_session.json` (ours, written by our build): whether a session runs, its room code, who
//!   is in it. Without it (upstream's mod) the launcher knows nothing of the session.
//!
//! Mandy's own online is inside the engine and takes no request from outside: nothing here is for it.
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// The engines the mod runs on.
pub const ENGINES: [&str; 4] = ["larp", "vodka", "bogdy", "enginehook"];
const MOD: &str = "MenyooDX12.dll";
/// What a room code is made of: no 0, 1, I or O (upstream's `ROOM_CODE_ALPHABET`).
const LETTERS: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// A state older than this is of a game that no longer writes it.
const FRESH: i64 = 15;

pub(crate) fn mods_dirs(root: &Path, engine: &str) -> Vec<PathBuf> {
    match engine {
        "larp" => vec![root.join("larp").join("mods")],
        "vodka" => vec![root.join("vodka").join("mods"), root.join("vodka").join("bin").join("mods")],
        "bogdy" => vec![root.join("bogdy").join("bin").join("mods")],
        // EngineHook loads the programs loose beside it (never tried with the mod when written, 2027-01-01).
        "enginehook" => vec![crate::enginehook::programs_dir(root)],
        _ => Vec::new(),
    }
}

/// The mod's own folder on an engine, when the mod is there and on.
pub fn stuff(root: &Path, engine: &str) -> Option<PathBuf> {
    mods_dirs(root, engine).into_iter().find(|d| d.join(MOD).is_file()).map(|d| d.join("menyooStuff"))
}

/// A room code as typed or pasted ("udr 4zk", "UDR-4ZK"), as the mod shows it: `UDR-4ZK`.
pub fn code(typed: &str) -> Option<String> {
    let c: String = typed.chars().filter(|c| !matches!(c, '-' | ' ' | '\t' | '\r' | '\n')).map(|c| c.to_ascii_uppercase()).collect();
    (c.len() == 6 && c.chars().all(|x| LETTERS.contains(x))).then(|| format!("{}-{}", &c[..3], &c[3..]))
}

/// A dedicated server's address as typed or pasted: a name or an IP, with or without its port
/// (the mod takes 27025 without one). Nothing but what an address is made of.
pub fn server(typed: &str) -> Option<String> {
    let a = typed.trim();
    let ok = (3..=80).contains(&a.len()) && a.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        && a.chars().any(|c| c.is_ascii_alphanumeric()) && (a.contains('.') || a.contains(':'));
    ok.then(|| a.to_ascii_lowercase())
}

/// What a copied text is for a session: `("code", …)`, `("server", …)`, or nothing.
pub fn copied(text: &str) -> Option<(&'static str, String)> {
    // The mod copies an invitation as a sentence ending with the code, or the code alone.
    let last = text.split_whitespace().last().unwrap_or("");
    code(text).or_else(|| code(last)).map(|c| ("code", c)).or_else(|| server(text).map(|a| ("server", a)))
}

/// A player's name as a session takes it: printable, 24 characters at most, never empty.
pub fn name(typed: &str) -> String {
    let n: String = typed.chars().filter(|c| !c.is_control()).take(24).collect();
    let n = n.trim();
    if n.is_empty() { "Player".into() } else { n.into() }
}

/// What a start is asked to do online.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// Host: the story for 2 or 4, or free roam.
    Host { story: bool, most: u8 },
    /// Join the room of this code.
    Join(String),
    /// Join a dedicated server (`menyoo-server`) at this address.
    Server(String),
}

/// The page's `online` of a `launch` message: `{"do":"host","story":true,"max":2}` or
/// `{"do":"join","code":"UDR-4ZK"}`. `Err` says what is wrong with it.
pub fn asked(v: &Value) -> Result<Option<Ask>, String> {
    match v["do"].as_str() {
        None => Ok(None),
        Some("host") => Ok(Some(Ask::Host { story: v["story"].as_bool().unwrap_or(true), most: if v["max"].as_u64() == Some(4) { 4 } else { 2 } })),
        Some("join") => code(v["code"].as_str().unwrap_or("")).map(|c| Some(Ask::Join(c))).ok_or_else(|| "Code de session invalide : 6 lettres ou chiffres, comme UDR-4ZK.".to_string()),
        Some("server") => server(v["address"].as_str().unwrap_or("")).map(|a| Some(Ask::Server(a))).ok_or_else(|| "Adresse de serveur invalide : un nom ou une IP, comme 203.0.113.10:27025.".to_string()),
        Some(_) => Err("Demande en ligne inconnue.".into()),
    }
}

/// The longest password a session or a server takes, in bytes (the mod's `MAX_ROOM_PASSWORD_BYTES`): it cuts a longer one.
const PASS_MOST: usize = 24;
/// Ties the encrypted password to this use.
const PASS_FOR: &[u8] = b"Claude Theft Auto launcher: group password v1";
const PASS_LOST: &str = "Mot de passe du groupe illisible : tape-le à nouveau dans l'onglet Multijoueur.";

/// The group's password, encrypted for the Windows user as the Discord tokens are: never in `settings.json`.
fn pass_file(root: &Path) -> PathBuf {
    root.join("online").join("group.dat")
}

/// A password as the mod reads it: no control character, no space around, 24 bytes at most (refused, never cut).
fn password(typed: &str) -> Result<String, String> {
    let p: String = typed.chars().filter(|c| !c.is_control()).collect();
    let p = p.trim();
    match p.len() {
        0 => Err("Mot de passe du groupe vide.".into()),
        n if n > PASS_MOST => Err("Mot de passe du groupe trop long : 24 caractères au plus.".into()),
        _ => Ok(p.into()),
    }
}

/// Keeps the group's password for the sessions and the server from now on.
pub fn keep(root: &Path, typed: &str) -> Result<(), String> {
    let sealed = crate::discord_sdk::ffi::protect_as(password(typed)?.as_bytes(), PASS_FOR).ok_or("Mot de passe du groupe non gardé : Windows a refusé de le chiffrer.")?;
    let err = |e: std::io::Error| format!("Mot de passe du groupe non gardé : {e}");
    let at = pass_file(root);
    fs::create_dir_all(at.parent().unwrap_or(root)).map_err(err)?;
    let new = at.with_extension("new");
    fs::write(&new, sealed).and_then(|()| fs::rename(&new, &at)).map_err(err)
}

pub fn forget(root: &Path) -> Result<(), String> {
    match fs::remove_file(pass_file(root)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("Mot de passe du groupe non enlevé : {e}")),
        _ => Ok(()),
    }
}

/// The password kept, if any. One that cannot be read is an error: nothing goes without it unsaid.
fn kept(root: &Path) -> Result<Option<String>, String> {
    let sealed = match fs::read(pass_file(root)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        r => r.map_err(|_| PASS_LOST)?,
    };
    let plain = crate::discord_sdk::ffi::unprotect_as(&sealed, PASS_FOR).and_then(|b| String::from_utf8(b).ok()).ok_or(PASS_LOST)?;
    password(&plain).map(Some).map_err(|_| PASS_LOST.into())
}

/// For the page: whether a password is kept, never which. `did`: how the change it asked went.
pub fn group(root: &Path, did: Option<Result<(), String>>) -> Value {
    let (done, now) = (did.is_some(), kept(root));
    let set = matches!(now, Ok(Some(_)));
    json!({"type": "online_pw", "set": set, "done": done, "error": did.and_then(Result::err).or(now.err())})
}

fn put(at: &Path, v: &Value) -> Result<(), String> {
    let err = |e: std::io::Error| format!("Demande en ligne non écrite : {e}");
    fs::create_dir_all(at.parent().unwrap_or(at)).map_err(err)?;
    let new = at.with_extension("json.new");
    fs::write(&new, serde_json::to_vec(v).unwrap_or_default()).and_then(|()| fs::rename(&new, at)).map_err(|e| {
        // It may hold the group's password: never left behind.
        let _ = fs::remove_file(&new);
        err(e)
    })
}

/// Leaves the request where the mod reads it, before the game starts. Any older request of either
/// kind is taken away first, so that a start never does what an earlier one asked. The group's password goes with what is
/// the group's: its server, and the sessions on its relay (never to the public relays).
pub fn prepare(root: &Path, engine: &str, ask: &Ask, player: &str, relay: &str, mods: u32) -> Result<(), String> {
    let dir = stuff(root, engine).ok_or("Menyoo Online n'est pas installé (ou pas activé) sur ce moteur.")?;
    clear(root, engine);
    let now = chrono::Utc::now().timestamp().max(0);
    let pass = if relay.is_empty() && !matches!(ask, Ask::Server(_)) { String::new() } else { kept(root)?.unwrap_or_default() };
    match ask {
        Ask::Host { story, most } => put(&dir.join("cta_host.json"), &json!({"schema": 1, "mode": if *story { "story" } else { "free" }, "name": name(player), "max_players": most, "relay": relay, "mods": tag(mods), "password": pass})),
        Ask::Server(a) => put(&dir.join("auto_join.json"), &json!({"schema": 1, "mode": "dedicated", "server_name": "", "address": a, "room_code": "", "password": pass, "display_name": name(player), "player_uid": "", "character_model_hash": "", "relay_addr": "", "created_unix": now})),
        Ask::Join(c) => put(&dir.join("auto_join.json"), &json!({"schema": 1, "mode": "room_code", "server_name": "", "address": "", "room_code": c, "password": pass, "display_name": name(player), "player_uid": "", "character_model_hash": "", "relay_addr": relay, "created_unix": now})),
    }
}

/// No request left for the next start, nor a state of a game that ended.
pub fn clear(root: &Path, engine: &str) {
    for d in mods_dirs(root, engine) {
        for f in ["cta_host.json", "auto_join.json", "cta_session.json", "cta_host.json.new", "auto_join.json.new"] {
            let _ = fs::remove_file(d.join("menyooStuff").join(f));
        }
    }
}

/// The session of the game `pid` as our build of the mod last wrote it: `None` without the file,
/// for another process, or once it is no longer written. Names are cut to what a session allows.
pub fn session(root: &Path, engine: &str, pid: u32, now: i64) -> Option<Value> {
    let v: Value = serde_json::from_slice(&fs::read(stuff(root, engine)?.join("cta_session.json")).ok()?).ok()?;
    if v["schema"] != 1 || v["pid"].as_u64() != Some(pid as u64) || !(0..FRESH).contains(&(now - v["at"].as_i64()?)) {
        return None;
    }
    let active = v["active"] == true;
    let error = v["error"].as_str().map(|e| e.chars().filter(|c| !c.is_control()).take(160).collect::<String>()).filter(|e| !e.is_empty());
    // The relay says "Incorrect lobby password", a dedicated server "Invalid server password".
    let refused = !active && error.as_deref().is_some_and(|e| e.to_ascii_lowercase().contains("password"));
    let names: Vec<String> = v["names"].as_array().into_iter().flatten().filter_map(Value::as_str).take(8).map(name).collect();
    Some(json!({
        "type": "online", "engine": engine, "live": v["live"] == true, "active": active, "connecting": v["connecting"] == true, "host": v["host"] == true,
        "code": if active { code(v["room_code"].as_str().unwrap_or("")) } else { None },
        "players": v["players"].as_u64().unwrap_or(0).min(8), "max": v["max_players"].as_u64().unwrap_or(0).min(8), "story": v["story"] == true,
        // `locked`: whether the session has a password, null from a build of the mod that does not say.
        "names": names, "error": error, "refused": refused, "locked": v["locked"].as_bool(),
    }))
}

/// For the page: on which engines the mod is there, and `menyoo`: the engines that take it, which build each has.
pub fn info(root: &Path) -> Value {
    let engines: Vec<&str> = ENGINES.iter().copied().filter(|e| stuff(root, e).is_some()).collect();
    let mods: serde_json::Map<String, Value> = engines.iter().map(|e| (e.to_string(), json!(shared(&crate::modsx::loaded(root, e, false, false))))).collect();
    let saves: serde_json::Map<String, Value> = engines.iter().map(|e| (e.to_string(), crate::saves::session::state(root, e))).collect();
    json!({"type": "online_info", "engines": engines, "mods": mods, "saves": saves, "shared": SHARED.iter().map(|i| crate::modsx::name_of(i)).collect::<Vec<_>>(),
        "menyoo": crate::modsreco::menyoo::info(root)})
}

/// The mods that change the game for everyone in a session, so that a guest must have those of its creator. Each has
/// its bit, in this order, in the number a session's title carries: the list only grows at its end.
pub const SHARED: [&str; 10] = ["kerosene", "palmline", "vise-menu", "bogdymenu", "homestead", "modmee", "no-honor", "vicky-love", "mandy-love", "love-swap"];
/// The bit of a mod the launcher does not know: a guest is told, nothing can be compared.
pub const OTHERS: u32 = 1 << 15;
/// What never counts: the loaders, what only the player sees or hears (the owner's rule), the mod of the sessions itself.
const OWN: [&str; 5] = ["vicehook", "vise", "drivehud", "spotify-radio", crate::modsreco::menyoo::ID];

/// The number of the mods an engine loads that a session's guests must have too.
pub fn shared(on: &[(String, crate::modsx::Kind)]) -> u32 {
    on.iter().fold(0, |m, (id, _)| match SHARED.iter().position(|s| s == id) {
        Some(i) => m | 1 << i,
        None if OWN.contains(&id.as_str()) => m,
        None => m | OTHERS,
    })
}

/// That number as a session's title carries it: nothing without any.
pub fn tag(mods: u32) -> String {
    if mods == 0 { String::new() } else { format!("{:x}", mods & 0xffff) }
}

/// The sessions a relay's answer lists (`MYRL` v1, `MasterServers`, kind 24): the group's dedicated servers and the rooms
/// their hosts made public. Nothing is trusted: a short or odd answer gives what could be read, never more than 64 lines.
pub fn listed(answer: &[u8], nonce: u32) -> Option<(u8, u8, Vec<Value>)> {
    let u16at = |i: usize| answer.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    if answer.len() < 15 || &answer[..4] != b"MYRL" || answer[4] != 1 || answer[5] != 24 || answer[8..12] != nonce.to_le_bytes() {
        return None;
    }
    let (chunk, chunks, count) = (answer[12], answer[13], answer[14]);
    let text = |b: &[u8]| -> String { String::from_utf8_lossy(b).chars().filter(|c| !c.is_control()).take(96).collect::<String>().trim().to_string() };
    let (mut at, mut out) = (15usize, Vec::new());
    for _ in 0..count.min(64) {
        let Some(head) = answer.get(at..at + 27) else { break };
        let dedicated = head[..8] != [0u8; 8];
        let raw = &head[8..14];
        let (flags, players, most) = (u16at(at + 14)?, u16at(at + 16)?, u16at(at + 18)?);
        let lens: Vec<usize> = head[21..27].iter().map(|&l| l as usize).collect();
        at += 27;
        let mut parts = Vec::new();
        for l in &lens {
            let Some(b) = answer.get(at..at + l) else { return Some((chunk, chunks, out)) };
            parts.push(text(b));
            at += l;
        }
        let room = code(&String::from_utf8_lossy(raw)).unwrap_or_default();
        let address = server(&parts[4]).unwrap_or_default();
        if room.is_empty() && address.is_empty() {
            continue;
        }
        out.push(json!({"dedicated": dedicated, "code": room, "address": address, "name": parts[0], "host": parts[1], "about": parts[2],
            "players": players, "max": most, "password": flags & 0x40 != 0, "version": parts[5]}));
    }
    Some((chunk, chunks, out))
}

/// The sessions open on the group's relay, asked now (a second at most).
pub fn list(relay: &str) -> Result<Vec<Value>, String> {
    use std::net::{ToSocketAddrs, UdpSocket};
    use std::time::{Duration, Instant};
    let relay = server(relay).ok_or("Adresse du relais invalide.")?;
    let to = relay.to_socket_addrs().map_err(|e| format!("Relais introuvable : {e}"))?.find(|a| a.is_ipv4()).ok_or("Relais introuvable.")?;
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let nonce = (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(7) ^ std::process::id()).max(1);
    let mut ask = b"MYRL\x01\x17\x04\x00".to_vec();
    ask.extend_from_slice(&nonce.to_le_bytes());
    sock.send_to(&ask, to).map_err(|e| e.to_string())?;
    let (end, mut buf, mut got, mut seen, mut total) = (Instant::now() + Duration::from_millis(1000), [0u8; 1500], Vec::new(), 0u32, 0u8);
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let _ = sock.set_read_timeout(Some(left));
        let Ok((n, from)) = sock.recv_from(&mut buf) else { break };
        if from != to {
            continue;
        }
        if let Some((chunk, chunks, mut rows)) = listed(&buf[..n], nonce) {
            if chunk < 32 && seen & (1 << chunk) == 0 {
                seen |= 1 << chunk;
                total = chunks;
                got.append(&mut rows);
            }
            if total > 0 && seen.count_ones() >= u32::from(total.min(32)) {
                return Ok(got);
            }
        }
    }
    if seen == 0 { Err("Le relais du groupe ne répond pas.".into()) } else { Ok(got) }
}

/// The text the clipboard holds, when it holds some (2,000 characters at most).
pub fn clipboard() -> Option<String> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(owner: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(format: u32) -> isize;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(mem: isize) -> *const u16;
        fn GlobalUnlock(mem: isize) -> i32;
        fn GlobalSize(mem: isize) -> usize;
    }
    const UNICODE_TEXT: u32 = 13;
    unsafe {
        if OpenClipboard(0) == 0 {
            return None;
        }
        let mem = GetClipboardData(UNICODE_TEXT);
        let mut out = None;
        if mem != 0 {
            let p = GlobalLock(mem);
            if !p.is_null() {
                let most = (GlobalSize(mem) / 2).min(2_000);
                let text = std::slice::from_raw_parts(p, most);
                let len = text.iter().position(|&c| c == 0).unwrap_or(most);
                out = Some(String::from_utf16_lossy(&text[..len]));
                GlobalUnlock(mem);
            }
        }
        CloseClipboard();
        out
    }
}

/// What the page may have copied for a friend: a room code or a server's address, nothing else.
pub fn to_copy(asked: &str) -> Option<String> {
    code(asked).or_else(|| server(asked))
}

/// Puts a text in the clipboard. Whether Windows took it.
pub fn copy(text: &str) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(owner: isize) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(format: u32, mem: isize) -> isize;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
        fn GlobalFree(mem: isize) -> isize;
        fn GlobalLock(mem: isize) -> *const u16;
        fn GlobalUnlock(mem: isize) -> i32;
    }
    const UNICODE_TEXT: u32 = 13;
    const MOVEABLE: u32 = 2;
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let mem = GlobalAlloc(MOVEABLE, wide.len() * 2);
        if mem == 0 {
            return false;
        }
        let p = GlobalLock(mem);
        if p.is_null() {
            GlobalFree(mem);
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), p.cast_mut(), wide.len());
        GlobalUnlock(mem);
        // Another program may hold the clipboard for a moment.
        let open = (0..5).any(|i| {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            OpenClipboard(0) != 0
        });
        // Once taken, the memory is the clipboard's.
        let taken = open && EmptyClipboard() != 0 && SetClipboardData(UNICODE_TEXT, mem) != 0;
        if open {
            CloseClipboard();
        }
        if !taken {
            GlobalFree(mem);
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cta-online-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_code_is_six_of_the_rooms_letters_however_typed() {
        assert_eq!(code("udr 4zk").as_deref(), Some("UDR-4ZK"));
        assert_eq!(code(" UDR-4ZK\r\n").as_deref(), Some("UDR-4ZK"));
        for bad in ["", "UDR-4Z", "UDR-4ZKK", "UDR-4Z0", "UDR-4ZI", "UDR-4Zé", "../../x"] {
            assert_eq!(code(bad), None, "{bad}");
        }
        assert_eq!(server(" Play.Example.org:27025 ").as_deref(), Some("play.example.org:27025"));
        assert_eq!(server("203.0.113.10").as_deref(), Some("203.0.113.10"));
        for bad in ["", "x", "localhost", "a b.c", "http://x.y/z", "x.y;rm", "...."] {
            assert_eq!(server(bad), None, "{bad}");
        }
        assert_eq!(copied("Session Live — Share UDR-4ZK"), Some(("code", "UDR-4ZK".into())));
        assert_eq!(copied("udr4zk"), Some(("code", "UDR-4ZK".into())));
        assert_eq!(copied("203.0.113.10:27025"), Some(("server", "203.0.113.10:27025".into())));
        assert_eq!(copied("bonjour tout le monde"), None);
        assert_eq!(asked(&json!({"do": "server", "address": "203.0.113.10:27025"})), Ok(Some(Ask::Server("203.0.113.10:27025".into()))));
        assert!(asked(&json!({"do": "server", "address": "nope"})).is_err());
        assert_eq!(name("  Ouiny\u{7}\n "), "Ouiny");
        assert_eq!(name(""), "Player");
        assert_eq!(name(&"x".repeat(60)).len(), 24);
    }

    #[test]
    fn only_a_code_or_an_address_is_ever_copied() {
        assert_eq!(to_copy("udr4zk").as_deref(), Some("UDR-4ZK"));
        assert_eq!(to_copy("203.0.113.10:27025").as_deref(), Some("203.0.113.10:27025"));
        for bad in ["", "bonjour", "http://x.y/z", "UDR-4Z0"] {
            assert_eq!(to_copy(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_pages_request_is_read_or_refused() {
        assert_eq!(asked(&json!({})), Ok(None));
        assert_eq!(asked(&json!({"do": "host"})), Ok(Some(Ask::Host { story: true, most: 2 })));
        assert_eq!(asked(&json!({"do": "host", "story": false, "max": 4})), Ok(Some(Ask::Host { story: false, most: 4 })));
        assert_eq!(asked(&json!({"do": "host", "max": 99})), Ok(Some(Ask::Host { story: true, most: 2 })));
        assert_eq!(asked(&json!({"do": "join", "code": "udr4zk"})), Ok(Some(Ask::Join("UDR-4ZK".into()))));
        assert!(asked(&json!({"do": "join", "code": "nope"})).is_err());
        assert!(asked(&json!({"do": "sell"})).is_err());
    }

    #[test]
    fn a_request_is_left_for_the_mod_and_an_older_one_never_stays() {
        let root = scratch("ask");
        assert!(prepare(&root, "vodka", &Ask::Join("UDR-4ZK".into()), "Ouiny", "", 0).is_err(), "no mod, no request");
        assert!(prepare(&root, "mandy", &Ask::Join("UDR-4ZK".into()), "Ouiny", "", 0).is_err(), "Mandy has its own online");
        let mods = root.join("vodka").join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join(MOD), b"x").unwrap();
        assert_eq!(info(&root)["engines"], json!(["vodka"]));
        assert_eq!(info(&root)["saves"], json!({"vodka": {"host": {"there": false, "saved": 0}, "guest": {"there": false, "saved": 0}, "solo": false}}));
        let dir = stuff(&root, "vodka").unwrap();
        prepare(&root, "vodka", &Ask::Host { story: true, most: 4 }, "Ou\"iny", "203.0.113.10:27019", 0x8011).unwrap();
        let h: Value = serde_json::from_slice(&fs::read(dir.join("cta_host.json")).unwrap()).unwrap();
        assert_eq!(h["relay"].as_str(), Some("203.0.113.10:27019")); assert_eq!(h["mods"].as_str(), Some("8011"), "the mods its guests must have");
        assert_eq!((h["schema"].as_u64(), h["mode"].as_str(), h["name"].as_str(), h["max_players"].as_u64()), (Some(1), Some("story"), Some("Ou\"iny"), Some(4)));
        prepare(&root, "vodka", &Ask::Join("UDR-4ZK".into()), "", "203.0.113.10:27019", 0).unwrap();
        assert!(!dir.join("cta_host.json").exists(), "the request to host is gone when one to join is made");
        let j: Value = serde_json::from_slice(&fs::read(dir.join("auto_join.json")).unwrap()).unwrap();
        assert_eq!((j["schema"].as_u64(), j["mode"].as_str(), j["room_code"].as_str(), j["display_name"].as_str()), (Some(1), Some("room_code"), Some("UDR-4ZK"), Some("Player")));
        assert_eq!(j["relay_addr"].as_str(), Some("203.0.113.10:27019"));
        // Every field upstream's reader knows is there, as text.
        for k in ["server_name", "address", "password", "player_uid", "character_model_hash", "relay_addr"] {
            assert!(j[k].is_string(), "{k}");
        }
        prepare(&root, "vodka", &Ask::Server("203.0.113.10:27025".into()), "Ouiny", "", 0).unwrap();
        let j: Value = serde_json::from_slice(&fs::read(dir.join("auto_join.json")).unwrap()).unwrap();
        assert_eq!((j["mode"].as_str(), j["address"].as_str(), j["room_code"].as_str()), (Some("dedicated"), Some("203.0.113.10:27025"), Some("")));
        clear(&root, "vodka");
        assert!(!dir.join("auto_join.json").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_groups_password_is_kept_sealed_and_goes_with_what_is_the_groups() {
        let root = scratch("pass");
        let mods = root.join("vodka").join("mods");
        fs::create_dir_all(&mods).unwrap();
        fs::write(mods.join(MOD), b"x").unwrap();
        let dir = stuff(&root, "vodka").unwrap();
        let read = |f: &str| -> Value { serde_json::from_slice(&fs::read(dir.join(f)).unwrap()).unwrap() };
        let (host, join, server) = (Ask::Host { story: true, most: 2 }, Ask::Join("UDR-4ZK".into()), Ask::Server("203.0.113.10:27025".into()));
        const RELAY: &str = "203.0.113.10:27019";
        assert_eq!(group(&root, None), json!({"type": "online_pw", "set": false, "done": false, "error": null}));
        prepare(&root, "vodka", &host, "Ouiny", RELAY, 0).unwrap();
        assert_eq!(read("cta_host.json")["password"], "", "none without one");
        // Kept as the mod reads it, and nowhere in clear.
        keep(&root, "  Été \"2026\"\\\u{7} ").unwrap();
        assert_eq!(kept(&root), Ok(Some("Été \"2026\"\\".into())));
        let sealed = fs::read(pass_file(&root)).unwrap();
        assert!(!sealed.windows(4).any(|w| w == b"2026"), "encrypted");
        let told = group(&root, Some(Ok(())));
        assert!(told["set"] == true && told["done"] == true && !told.to_string().contains("2026"), "the page is never told which: {told}");
        prepare(&root, "vodka", &host, "Ouiny", RELAY, 0).unwrap();
        assert_eq!(read("cta_host.json")["password"], "Été \"2026\"\\");
        prepare(&root, "vodka", &join, "Ouiny", RELAY, 0).unwrap();
        assert_eq!(read("auto_join.json")["password"], "Été \"2026\"\\");
        prepare(&root, "vodka", &server, "Ouiny", "", 0).unwrap();
        assert_eq!(read("auto_join.json")["password"], "Été \"2026\"\\");
        // Nothing of it to the public relays.
        prepare(&root, "vodka", &join, "Ouiny", "", 0).unwrap();
        assert_eq!(read("auto_join.json")["password"], "");
        prepare(&root, "vodka", &host, "Ouiny", "", 0).unwrap();
        assert_eq!(read("cta_host.json")["password"], "");
        // Too long is refused rather than cut, and the one kept stays.
        assert!(keep(&root, &"é".repeat(13)).is_err() && keep(&root, " \n").is_err());
        assert_eq!(group(&root, Some(keep(&root, "")))["set"], true);
        assert_eq!(password(&"é".repeat(12)).map(|p| p.len()), Ok(24));
        // One that cannot be read: said, and no session is made open in its place.
        fs::write(pass_file(&root), b"junk").unwrap();
        assert!(group(&root, None)["error"].is_string());
        assert!(prepare(&root, "vodka", &host, "Ouiny", RELAY, 0).is_err() && !dir.join("cta_host.json").exists());
        forget(&root).unwrap();
        forget(&root).unwrap();
        assert_eq!(kept(&root), Ok(None));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_mods_a_session_asks_of_its_guests() {
        use crate::modsx::Kind;
        let on = |l: &[&str]| l.iter().map(|i| (i.to_string(), Kind::Unknown)).collect::<Vec<_>>();
        assert_eq!(shared(&on(&["vicehook", "vise", "drivehud", "spotify-radio", "menyoo-online"])), 0, "loaders, what only the player sees or hears, the mod itself");
        assert_eq!(tag(0), "", "nothing in the title without any");
        assert_eq!(shared(&on(&["kerosene", "homestead", "drivehud"])), 0b1_0001);
        assert_eq!(tag(shared(&on(&["kerosene", "homestead", "file:other.asi"]))), "8011", "an unknown mod has its own bit");
        assert_eq!(SHARED[..10], ["kerosene", "palmline", "vise-menu", "bogdymenu", "homestead", "modmee", "no-honor", "vicky-love", "mandy-love", "love-swap"], "the bits never move");
        assert!(format!("CTA story 4 +{}", tag(0xffff)).len() <= 24, "the title fits what a session allows");
    }

    #[test]
    fn a_relays_list() {
        // One dedicated server (no code, an address) and one room (a code, no address), then a cut answer.
        let entry = |id: u64, code: &[u8; 6], flags: u16, players: u16, most: u16, parts: [&str; 6]| {
            let mut e = id.to_le_bytes().to_vec();
            e.extend_from_slice(code);
            for v in [flags, players, most] {
                e.extend_from_slice(&v.to_le_bytes());
            }
            e.push(254);
            e.extend(parts.iter().map(|p| p.len() as u8));
            parts.iter().for_each(|p| e.extend_from_slice(p.as_bytes()));
            e
        };
        let mut a = b"MYRL\x01\x18\x00\x00".to_vec();
        a.extend_from_slice(&7u32.to_le_bytes());
        a.extend_from_slice(&[0, 1, 2]);
        a.extend(entry(9, &[0; 6], 0x81, 0, 8, ["CTA", "Dedicated", "le groupe", "freeroam", "203.0.113.10:27025", "4.3.2"]));
        a.extend(entry(0, b"UDR4ZK", 0x41, 2, 4, ["Soir\u{7}ee", "Ouiny", "", "", "", "4.3.2"]));
        let (chunk, chunks, rows) = listed(&a, 7).unwrap();
        assert_eq!((chunk, chunks, rows.len()), (0, 1, 2));
        assert_eq!((rows[0]["dedicated"].as_bool(), rows[0]["address"].as_str(), rows[0]["code"].as_str(), rows[0]["max"].as_u64()), (Some(true), Some("203.0.113.10:27025"), Some(""), Some(8)));
        assert_eq!((rows[1]["code"].as_str(), rows[1]["host"].as_str(), rows[1]["name"].as_str(), rows[1]["players"].as_u64(), rows[1]["password"].as_bool()), (Some("UDR-4ZK"), Some("Ouiny"), Some("Soiree"), Some(2), Some(true)));
        assert!(listed(&a, 8).is_none(), "another question's answer");
        assert_eq!(listed(&a[..a.len() - 3], 7).unwrap().2.len(), 1, "a cut answer gives what could be read");
        assert!(listed(b"MYRL", 7).is_none());
        assert!(list("nope").is_err());
    }

    #[test]
    fn a_session_is_the_running_games_and_recent_or_nothing() {
        let root = scratch("state");
        let mods = root.join("larp").join("mods");
        fs::create_dir_all(mods.join("menyooStuff")).unwrap();
        fs::write(mods.join(MOD), b"x").unwrap();
        let at = mods.join("menyooStuff").join("cta_session.json");
        assert_eq!(session(&root, "larp", 7, 1000), None);
        fs::write(&at, r#"{"schema":1,"pid":7,"at":1000,"live":true,"active":true,"connecting":false,"host":true,"room_code":"UDR-4ZK","players":2,"max_players":4,"story":true,"names":["Lou\u0007","x"],"status":"Connected","error":""}"#).unwrap();
        let s = session(&root, "larp", 7, 1003).unwrap();
        assert_eq!((s["active"].as_bool(), s["host"].as_bool(), s["code"].as_str(), s["players"].as_u64(), s["names"][0].as_str(), s["error"].is_null()), (Some(true), Some(true), Some("UDR-4ZK"), Some(2), Some("Lou"), true));
        assert_eq!(session(&root, "larp", 8, 1003), None, "another process");
        assert_eq!(session(&root, "larp", 7, 1000 + FRESH), None, "no longer written");
        fs::write(&at, r#"{"schema":1,"pid":7,"at":1000,"active":false,"room_code":"UDR-4ZK","error":"Room not found"}"#).unwrap();
        let s = session(&root, "larp", 7, 1001).unwrap();
        assert!(s["code"].is_null() && s["error"] == "Room not found" && s["refused"] == false && s["locked"].is_null());
        for e in ["Incorrect lobby password — check password in Join by Password", "Invalid server password"] {
            fs::write(&at, json!({"schema": 1, "pid": 7, "at": 1000, "active": false, "error": e}).to_string()).unwrap();
            assert_eq!(session(&root, "larp", 7, 1001).unwrap()["refused"], true, "{e}");
        }
        fs::write(&at, r#"{"schema":1,"pid":7,"at":1000,"active":true,"host":true,"locked":true,"error":""}"#).unwrap();
        assert_eq!(session(&root, "larp", 7, 1001).unwrap()["locked"], true);
        fs::write(&at, b"{").unwrap();
        assert_eq!(session(&root, "larp", 7, 1001), None);
        let _ = fs::remove_dir_all(&root);
    }
}
