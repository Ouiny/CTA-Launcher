//! Discord Rich Presence: the launcher tells the Discord app running on the
//! player's PC what the player is doing, and Discord shows it on the player's
//! profile ("Playing Claude Theft Auto · In game · Larp · Series X · 12:34
//! elapsed"). No server, no account linking, no SDK: only Discord's local RPC
//! over its named pipe (`\\.\pipe\discord-ipc-0` to `-9`).
//!
//! The protocol, as Discord documents it
//! (https://docs.discord.com/developers/topics/rpc): every message is a frame,
//! a 4-byte opcode and a 4-byte length (both little-endian), then that many
//! bytes of JSON. The first frame is a HANDSHAKE (`{"v":1,"client_id":…}`),
//! answered by a READY dispatch that names the Discord user; after it every
//! request is a FRAME such as `SET_ACTIVITY` with the launcher's process id
//! and the activity, and a nonce the answer repeats.
//!
//! Privacy comes first. Nothing happens until the player turns it on
//! (`display.discord` = "1"); then the only things sent are the handshake
//! (the application id) and the activity built by [`activity`]: a fixed
//! sentence, the engine and console names, the time the game started, the
//! achievement count, an art key the player named and, while an online session
//! runs, its party: how many are in it and the join secret ([`Party`]), which is
//! the session's room code or [`GROUP_SERVER`], never an address. No path, no Windows
//! user name, no PC name. The Discord user name READY gives is kept in memory
//! for the page only, never written anywhere. Turning it off clears the
//! activity at once and lets go of the pipe.
//!
//! All of it runs on its own thread, which never blocks the launcher: reads
//! only take what has already arrived (`PeekNamedPipe`), the handshake waits a
//! few seconds at most, a Discord that is closed is tried again later with a
//! growing wait, and updates are coalesced so at most one is sent every four
//! seconds (Discord allows five per twenty), the last one winning.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The Discord application whose name and art the profile shows: the
/// launcher's own, made in Discord's developer portal (an application id is
/// public, every program that shows a presence carries its own). The settings
/// can name another (`display.discord_app`).
pub const CLIENT_ID: &str = "1582444804359327757";

/// How many achievements the game has, the same list as the page's `ACHLIST`.
pub const ACHIEVEMENTS_TOTAL: u32 = 55;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// The shortest wait between two activities sent: Discord takes five updates
/// per twenty seconds, so one every four seconds never goes over.
pub const SEND_GAP_MS: u64 = 4000;
/// The first wait before trying Discord again, doubled at each failure up to the most.
pub const RETRY_FIRST_MS: u64 = 5000;
pub const RETRY_MOST_MS: u64 = 60_000;
/// How long the handshake waits for Discord's READY.
const READY_WAIT: Duration = Duration::from_secs(3);
/// A frame longer than this is not Discord's: the connection is dropped.
const FRAME_MOST: usize = 64 * 1024;
/// Discord's limits on `details` and `state`: 2 to 128 characters.
const TEXT_LEAST: usize = 2;
const TEXT_MOST: usize = 128;

// --- Frames ---------------------------------------------------------------

/// One frame: the opcode and the body's length, little-endian, then the body.
pub fn encode(op: u32, body: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body.as_bytes());
    out
}

/// Takes every whole frame off the front of `buf`, leaving a partial one for
/// later. An error for a frame too long or whose body is not JSON.
pub fn decode(buf: &mut Vec<u8>) -> io::Result<Vec<(u32, Value)>> {
    let mut out = Vec::new();
    while buf.len() >= 8 {
        let op = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let len = u32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]) as usize;
        if len > FRAME_MOST {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "frame too long"));
        }
        if buf.len() < 8 + len {
            break;
        }
        let body = serde_json::from_slice(&buf[8..8 + len]).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        buf.drain(..8 + len);
        out.push((op, body));
    }
    Ok(out)
}

/// The handshake's body, written in the order Discord's documentation shows it.
pub fn handshake_json(client_id: &str) -> String {
    format!(r#"{{"v":1,"client_id":{}}}"#, Value::String(client_id.to_string()))
}

/// A `SET_ACTIVITY` request; without an activity it clears the one shown.
pub fn set_activity_json(pid: u32, activity: Option<&Activity>, nonce: &str) -> Value {
    let mut args = json!({ "pid": pid });
    if let Some(a) = activity {
        args["activity"] = a.to_json();
    }
    json!({ "cmd": "SET_ACTIVITY", "args": args, "nonce": nonce })
}

// --- The activity -----------------------------------------------------------

/// The group's permanent server as a join secret says it: a word, never its address. Who
/// receives it joins the server his own launcher keeps.
pub const GROUP_SERVER: &str = "CTA-GROUP-SERVER";
/// The players a session takes when it does not say (a permanent server).
const PARTY_MOST: u32 = 8;

/// The online session the game is in, as a friend may join it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// The room code, or [`GROUP_SERVER`].
    pub join: String,
    pub size: u32,
    pub most: u32,
}

/// The session of the page's `online` message ([`crate::online::session`]), with `server` when
/// the start asked for the group's server. None when nothing in it can be joined.
pub fn session_of(v: &Value) -> Option<Session> {
    if v["active"] != true {
        return None;
    }
    let join = v["code"].as_str().and_then(crate::online::code).or_else(|| (v["server"] == true).then(|| GROUP_SERVER.to_string()))?;
    let size = v["players"].as_u64().unwrap_or(1).clamp(1, 64) as u32;
    let most = match v["max"].as_u64().unwrap_or(0).min(64) as u32 {
        0 => PARTY_MOST,
        n => n,
    };
    Some(Session { join, size, most: most.max(size) })
}

/// A join secret Discord handed over, as the page reads it; none for anything that is not ours.
pub fn read_join(secret: &str) -> Option<Value> {
    if secret == GROUP_SERVER {
        return Some(json!({ "type": "discord_join", "kind": "server", "code": null }));
    }
    crate::online::code(secret).map(|c| json!({ "type": "discord_join", "kind": "code", "code": c }))
}

/// The session as Discord takes it. The id is drawn at random for each session: Discord shows
/// it to others, so it says nothing of the code.
#[derive(Clone, Debug, PartialEq)]
pub struct Party {
    pub id: String,
    pub size: u32,
    pub most: u32,
    pub join: String,
}

fn fresh_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let n = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("cta-{:016x}{:016x}", n(), n())
}

/// What Discord shows. Only these fields are ever sent: no buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    pub details: String,
    pub state: Option<String>,
    /// When the game started, in Unix seconds, so Discord shows the time elapsed.
    pub start: Option<u64>,
    /// An art key uploaded to the application, named by `display.discord_art`.
    pub large_image: Option<String>,
    /// The online session, while one runs that can be joined.
    pub party: Option<Party>,
}

impl Activity {
    pub fn to_json(&self) -> Value {
        let mut a = json!({ "details": self.details });
        if let Some(s) = &self.state {
            a["state"] = json!(s);
        }
        if let Some(t) = self.start {
            a["timestamps"] = json!({ "start": t });
        }
        if let Some(k) = &self.large_image {
            a["assets"] = json!({ "large_image": k });
        }
        if let Some(p) = &self.party {
            a["party"] = json!({ "id": p.id, "size": [p.size, p.most] });
            a["secrets"] = json!({ "join": p.join });
        }
        a
    }
}

/// The game the launcher is running.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    /// "Larp", "Vodka", or empty for the old way of starting it.
    pub engine: String,
    /// The console the game sees, as the settings say it (`series-s`, `series-x`).
    pub console: String,
    /// When it started, in Unix seconds.
    pub started: u64,
    /// Achievements unlocked, when this run keeps them; none otherwise.
    pub unlocked: Option<u32>,
    /// How far the story is, in tenths of a percent, when the game has said it; none otherwise.
    pub story: Option<u32>,
}

/// What the launcher is doing, everything the activity is made from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// "fr", "en" or "es".
    pub lang: String,
    pub game: Option<Game>,
    /// Shaders being prepared outside the game.
    pub warming: bool,
    pub art: Option<String>,
    pub party: Option<Party>,
}

/// The sentences Discord shows, in the player's language. These are the
/// module's only user-facing texts; French is the launcher's first language.
struct Words {
    launcher: &'static str,
    playing: &'static str,
    warming: &'static str,
    achievements: &'static str,
    story: &'static str,
}

fn words(lang: &str) -> Words {
    match lang {
        "en" => Words { launcher: "In the launcher", playing: "Playing", warming: "Preparing the shaders", achievements: "{0}/{1} achievements", story: "Story {0}%" },
        "es" => Words { launcher: "En el launcher", playing: "Jugando", warming: "Preparando los shaders", achievements: "{0}/{1} logros", story: "Historia {0} %" },
        _ => Words { launcher: "Dans le launcher", playing: "En jeu", warming: "Préparation des shaders", achievements: "{0}/{1} succès", story: "Histoire {0} %" },
    }
}

/// The console's name as players know it; nothing for a value the launcher does not know.
fn console_name(console: &str) -> &'static str {
    match console {
        "series-x" => "Series X",
        "series-s" => "Series S",
        _ => "",
    }
}

/// A text as Discord takes it: trimmed, cut to 128 characters on a character
/// boundary, and none when shorter than 2.
pub fn clamp(text: &str) -> Option<String> {
    let cut: String = text.trim().chars().take(TEXT_MOST).collect();
    let cut = cut.trim_end().to_string();
    (cut.chars().count() >= TEXT_LEAST).then_some(cut)
}

/// An art key the player named: letters, digits, `_` and `-` only, at most
/// 128 characters, none otherwise (a key is a name, never a path or address).
pub fn art_key(named: &str) -> Option<String> {
    let k = named.trim();
    (!k.is_empty() && k.len() <= TEXT_MOST && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then(|| k.to_ascii_lowercase())
}

/// The activity for what the launcher is doing. The game running comes
/// first, then a warm-up, then the launcher itself.
pub fn activity(v: &View) -> Activity {
    let w = words(&v.lang);
    let large_image = v.art.clone();
    if let Some(g) = &v.game {
        let parts: Vec<&str> = [w.playing, g.engine.as_str(), console_name(&g.console)].into_iter().filter(|p| !p.is_empty()).collect();
        let comma = if v.lang == "en" { "." } else { "," };
        let story = g.story.map(|t| t.min(1000)).map(|t| w.story.replace("{0}", &format!("{}{comma}{}", t / 10, t % 10)));
        let count = g.unlocked.map(|n| w.achievements.replace("{0}", &n.min(ACHIEVEMENTS_TOTAL).to_string()).replace("{1}", &ACHIEVEMENTS_TOTAL.to_string()));
        let said: Vec<String> = [story, count].into_iter().flatten().collect();
        let state = clamp(&said.join(" · "));
        return Activity { details: clamp(&parts.join(" · ")).unwrap_or_else(|| w.playing.into()), state, start: Some(g.started), large_image, party: v.party.clone() };
    }
    let details = if v.warming { w.warming } else { w.launcher };
    Activity { details: details.into(), state: None, start: None, large_image, party: None }
}

// --- Settings ---------------------------------------------------------------

/// What the settings say about presence.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `display.discord` = "1"; off otherwise.
    pub on: bool,
    /// `display.discord_app` when it is an id (digits only), else [`CLIENT_ID`].
    pub app: String,
    /// `display.lang`, else Windows' language.
    pub lang: String,
    /// `display.discord_art` when it is a well-formed key.
    pub art: Option<String>,
}

pub fn config(display: &BTreeMap<String, String>) -> Config {
    let get = |k: &str| display.get(k).map(|v| v.trim()).unwrap_or("");
    let named = get("discord_app");
    let app = if (5..=32).contains(&named.len()) && named.bytes().all(|b| b.is_ascii_digit()) { named } else { CLIENT_ID };
    let lang = match get("lang") {
        l @ ("fr" | "en" | "es") => l.to_string(),
        _ => system_lang().to_string(),
    };
    Config { on: get("discord") == "1", app: app.to_string(), lang, art: art_key(get("discord_art")) }
}

#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
    fn PeekNamedPipe(pipe: *mut std::ffi::c_void, buf: *mut std::ffi::c_void, size: u32, read: *mut u32, avail: *mut u32, left: *mut u32) -> i32;
}

/// Windows' display language among the launcher's three, as the page picks
/// one from the browser's when the player chose none.
fn system_lang() -> &'static str {
    // The primary language is the low ten bits of the language id.
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x0c => "fr",
        0x0a => "es",
        _ => "en",
    }
}

// --- Status -----------------------------------------------------------------

/// What the page shows beside the switch.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Off,
    /// On, but no application id: nothing can be shown.
    NoApp,
    /// On, but Discord is not running, or refused, or closed the pipe.
    Closed,
    /// Connected, with the Discord user's name READY gave when it gave one.
    On(Option<String>),
}

impl Status {
    pub fn to_json(&self) -> Value {
        let (status, user) = match self {
            Status::Off => ("off", None),
            Status::NoApp => ("noapp", None),
            Status::Closed => ("closed", None),
            Status::On(u) => ("on", u.clone()),
        };
        json!({ "type": "discord", "status": status, "user": user })
    }
}

// --- The pipe ---------------------------------------------------------------

/// A connection to Discord, real or, in the tests, in memory.
pub trait Pipe: Send {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// What has arrived so far, without waiting; an error once the other end is gone.
    fn take(&mut self) -> io::Result<Vec<u8>>;
}

/// Finds Discord: a pipe, or none when it is not running.
pub trait Connector: Send {
    fn connect(&mut self) -> Option<Box<dyn Pipe>>;
}

/// The Discord app on this PC, through its named pipe.
pub struct LocalDiscord;

struct NamedPipe(std::fs::File);

impl Pipe for NamedPipe {
    fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.write_all(bytes)?;
        self.0.flush()
    }

    fn take(&mut self) -> io::Result<Vec<u8>> {
        use std::os::windows::io::AsRawHandle;
        let mut avail = 0u32;
        // How many bytes wait in the pipe, without taking them: a read then never blocks.
        let ok = unsafe { PeekNamedPipe(self.0.as_raw_handle(), std::ptr::null_mut(), 0, std::ptr::null_mut(), &mut avail, std::ptr::null_mut()) };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut buf = vec![0; (avail as usize).min(FRAME_MOST + 8)];
        if !buf.is_empty() {
            self.0.read_exact(&mut buf)?;
        }
        Ok(buf)
    }
}

impl Connector for LocalDiscord {
    fn connect(&mut self) -> Option<Box<dyn Pipe>> {
        // Discord takes the first of the ten names that is free; a missing pipe fails at once.
        (0..10)
            .find_map(|n| std::fs::OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")).ok())
            .map(|f| Box::new(NamedPipe(f)) as Box<dyn Pipe>)
    }
}

// --- The client -------------------------------------------------------------

struct Conn {
    pipe: Box<dyn Pipe>,
    buf: Vec<u8>,
    /// The application id this connection's handshake named.
    app: String,
    /// Discord was asked to say when the player joins from it.
    listening: bool,
}

impl Conn {
    fn frame(&mut self, op: u32, body: &str) -> io::Result<()> {
        self.pipe.send(&encode(op, body))
    }

    /// The frames that have arrived; pings answered here. An error when Discord closed.
    fn pump(&mut self) -> io::Result<Vec<(u32, Value)>> {
        let got = self.pipe.take()?;
        self.buf.extend_from_slice(&got);
        let frames = decode(&mut self.buf)?;
        for (op, body) in &frames {
            match *op {
                OP_PING => self.frame(OP_PONG, &body.to_string())?,
                OP_CLOSE => return Err(io::Error::new(io::ErrorKind::ConnectionAborted, "closed by Discord")),
                _ => {}
            }
        }
        Ok(frames)
    }
}

/// The presence client: what is wanted, the connection, and what was sent.
/// Driven by [`Presence::step`] with the time in milliseconds, so the tests
/// give it their own clock.
pub struct Presence<C: Connector> {
    connector: C,
    /// How long the handshake waits for READY.
    pub ready_wait: Duration,
    on: bool,
    app: String,
    want: Option<Activity>,
    conn: Option<Conn>,
    /// What this connection shows now, once sent.
    sent: Option<Activity>,
    last_send: Option<u64>,
    next_try: u64,
    retry: u64,
    user: Option<String>,
    nonce: u64,
    /// The join secrets Discord handed over (the player accepted an invitation there), not told yet.
    pub joins: Vec<String>,
}

impl<C: Connector> Presence<C> {
    pub fn new(connector: C) -> Self {
        Presence { connector, ready_wait: READY_WAIT, on: false, app: String::new(), want: None, conn: None, sent: None, last_send: None, next_try: 0, retry: RETRY_FIRST_MS, user: None, nonce: 0, joins: Vec::new() }
    }

    /// What should be shown: on or off, with which application, and the activity.
    pub fn set(&mut self, on: bool, app: &str, activity: Activity) {
        if !self.on && on {
            // Turned on again: Discord is tried at once.
            self.next_try = 0;
            self.retry = RETRY_FIRST_MS;
        }
        self.on = on;
        self.app = app.to_string();
        self.want = Some(activity);
    }

    /// Whether anything is to be done: otherwise its thread may sleep until told.
    pub fn wants(&self) -> bool {
        self.on && !self.app.is_empty()
    }

    pub fn status(&self) -> Status {
        if !self.on {
            Status::Off
        } else if self.app.is_empty() {
            Status::NoApp
        } else if self.conn.is_some() {
            Status::On(self.user.clone())
        } else {
            Status::Closed
        }
    }

    /// One turn: connect when it is time, read what came, send what changed.
    pub fn step(&mut self, now: u64) {
        if !self.wants() {
            return self.stop();
        }
        if self.conn.as_ref().is_some_and(|c| c.app != self.app) {
            // Another application named: the old one is let go and the new one tried at once.
            self.stop();
            self.next_try = now;
        }
        if self.conn.is_none() {
            if now < self.next_try {
                return;
            }
            match self.open() {
                Some(c) => {
                    self.conn = Some(c);
                    self.retry = RETRY_FIRST_MS;
                    self.sent = None;
                    self.last_send = None;
                }
                None => {
                    self.next_try = now + self.retry;
                    self.retry = (self.retry * 2).min(RETRY_MOST_MS);
                    return;
                }
            }
        }
        match self.conn.as_mut().map(Conn::pump) {
            Some(Ok(frames)) => self.joins.extend(frames.iter().filter(|(op, b)| *op == OP_FRAME && b["cmd"] == "DISPATCH" && b["evt"] == "ACTIVITY_JOIN").filter_map(|(_, b)| b["data"]["secret"].as_str().map(str::to_string))),
            Some(Err(_)) => return self.lost(now),
            None => {}
        }
        let due = self.last_send.map_or(true, |t| now.saturating_sub(t) >= SEND_GAP_MS);
        if let (Some(want), true) = (self.want.clone(), due) {
            if self.sent.as_ref() != Some(&want) {
                let body = set_activity_json(std::process::id(), Some(&want), &self.next_nonce()).to_string();
                match self.conn.as_mut().map(|c| c.frame(OP_FRAME, &body)) {
                    Some(Ok(())) => {
                        self.sent = Some(want);
                        self.last_send = Some(now);
                    }
                    _ => return self.lost(now),
                }
            }
        }
        // Asked once per connection: "sent when the user clicks a Rich Presence join invite in chat to join a game".
        if self.conn.as_ref().is_some_and(|c| !c.listening) {
            let body = json!({ "cmd": "SUBSCRIBE", "evt": "ACTIVITY_JOIN", "nonce": "cta-join" }).to_string();
            match self.conn.as_mut().map(|c| c.frame(OP_FRAME, &body)) {
                Some(Ok(())) => self.conn.as_mut().into_iter().for_each(|c| c.listening = true),
                _ => self.lost(now),
            }
        }
    }

    /// Clears the activity and lets go of the pipe, at once and whatever the
    /// rate: Discord also clears it when the pipe closes.
    pub fn stop(&mut self) {
        if let Some(mut c) = self.conn.take() {
            let body = set_activity_json(std::process::id(), None, &self.next_nonce()).to_string();
            let _ = c.frame(OP_FRAME, &body);
        }
        self.sent = None;
        self.last_send = None;
        self.user = None;
    }

    fn next_nonce(&mut self) -> String {
        self.nonce += 1;
        format!("cta-{}", self.nonce)
    }

    /// Discord went away: tried again after the first wait.
    fn lost(&mut self, now: u64) {
        self.conn = None;
        self.sent = None;
        self.last_send = None;
        self.user = None;
        self.next_try = now + RETRY_FIRST_MS;
        self.retry = RETRY_FIRST_MS * 2;
    }

    /// The pipe, the handshake and Discord's READY; none when any of it fails.
    fn open(&mut self) -> Option<Conn> {
        let mut c = Conn { pipe: self.connector.connect()?, buf: Vec::new(), app: self.app.clone(), listening: false };
        c.frame(OP_HANDSHAKE, &handshake_json(&self.app)).ok()?;
        let deadline = Instant::now() + self.ready_wait;
        loop {
            for (op, body) in c.pump().ok()? {
                if op == OP_FRAME && body["evt"] == "READY" {
                    let user = &body["data"]["user"];
                    // The name the player shows on Discord, kept in memory only.
                    self.user = [&user["global_name"], &user["username"]].into_iter().find_map(|n| n.as_str().filter(|n| !n.is_empty())).map(str::to_string);
                    return Some(c);
                }
                if body["evt"] == "ERROR" {
                    return None;
                }
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

// --- The launcher's side ----------------------------------------------------

enum Msg {
    Want { on: bool, app: String, activity: Activity },
    Quit(Sender<()>),
}

type Notify = Arc<dyn Fn(Value) + Send + Sync>;

#[derive(Default)]
struct Hub {
    cfg: Option<Config>,
    game: Option<Game>,
    warming: bool,
    /// The online session the game is in, under the id drawn for it.
    party: Option<Party>,
    /// What the client thread last said: closed or on.
    link: Option<Status>,
    tx: Option<Sender<Msg>>,
    notify: Option<Notify>,
}

impl Hub {
    fn status(&self) -> Status {
        match &self.cfg {
            None => Status::Off,
            Some(c) if !c.on => Status::Off,
            Some(c) if c.app.is_empty() => Status::NoApp,
            _ => self.link.clone().unwrap_or(Status::Closed),
        }
    }

    fn view(&self) -> View {
        let c = self.cfg.as_ref();
        View { lang: c.map_or("fr".into(), |c| c.lang.clone()), game: self.game.clone(), warming: self.warming, art: c.and_then(|c| c.art.clone()), party: self.party.clone() }
    }

    /// The session changed: the same one keeps its id.
    fn join(&mut self, s: Option<Session>) {
        self.party = s.map(|s| {
            let id = self.party.as_ref().filter(|p| p.join == s.join).map_or_else(fresh_id, |p| p.id.clone());
            Party { id, size: s.size, most: s.most, join: s.join }
        });
    }
}

fn hub() -> &'static Mutex<Hub> {
    static HUB: OnceLock<Mutex<Hub>> = OnceLock::new();
    HUB.get_or_init(|| Mutex::new(Hub::default()))
}

/// Changes what the launcher is doing, then tells the client thread (started
/// the first time presence is on) and the page when the status changed.
fn change(f: impl FnOnce(&mut Hub)) {
    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
    let before = h.status();
    f(&mut h);
    let cfg = h.cfg.clone().unwrap_or_else(|| config(&BTreeMap::new()));
    let wanted = cfg.on && !cfg.app.is_empty();
    if h.tx.is_none() && wanted {
        let (tx, rx) = mpsc::channel();
        if std::thread::Builder::new().name("discord".into()).spawn(move || worker(rx)).is_ok() {
            h.tx = Some(tx);
        }
    }
    let a = activity(&h.view());
    // The Social SDK invites to the activity it shows itself: it shows the same one while a session runs.
    crate::discord_sdk::show(Some(&a).filter(|a| wanted && a.party.is_some()));
    if let Some(tx) = &h.tx {
        let _ = tx.send(Msg::Want { on: cfg.on, app: cfg.app.clone(), activity: a });
    }
    let after = h.status();
    let notify = h.notify.clone();
    drop(h);
    if before != after {
        if let Some(n) = notify {
            n(after.to_json());
        }
    }
}

/// The client thread: told what to show, it steps the client twice a second
/// while presence is on, and sleeps until told otherwise when it is off.
fn worker(rx: Receiver<Msg>) {
    let began = Instant::now();
    let mut p = Presence::new(LocalDiscord);
    let mut said = None;
    loop {
        let first = if p.wants() {
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return p.stop(),
            }
        } else {
            match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => return p.stop(),
            }
        };
        for m in first.into_iter().chain(rx.try_iter()) {
            match m {
                Msg::Want { on, app, activity } => p.set(on, &app, activity),
                Msg::Quit(done) => {
                    p.stop();
                    let _ = done.send(());
                    return;
                }
            }
        }
        p.step(began.elapsed().as_millis() as u64);
        for m in p.joins.drain(..).filter_map(|s| read_join(&s)) {
            let notify = hub().lock().unwrap_or_else(|e| e.into_inner()).notify.clone();
            if let Some(n) = notify {
                n(m);
            }
        }
        let now = p.status();
        if said.as_ref() != Some(&now) {
            said = Some(now.clone());
            change(|h| h.link = matches!(now, Status::Closed | Status::On(_)).then_some(now));
        }
    }
}

/// At the launcher's start: the settings, and how to tell the page of a new status.
pub fn init(display: &BTreeMap<String, String>, notify: impl Fn(Value) + Send + Sync + 'static) {
    let cfg = config(display);
    change(|h| {
        h.notify = Some(Arc::new(notify));
        h.cfg = Some(cfg);
    });
}

/// The settings changed (language, switch, application id, art).
pub fn configure(display: &BTreeMap<String, String>) {
    let cfg = config(display);
    change(|h| h.cfg = Some(cfg));
}

/// The game started with this engine ("Larp", "Vodka", or empty) and console;
/// `unlocked` when this run keeps achievements.
pub fn playing(engine: &str, console: &str, unlocked: Option<u32>) {
    let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let game = Game { engine: engine.into(), console: console.into(), started, unlocked, story: None };
    change(|h| h.game = Some(game));
}

/// A new count of achievements unlocked, kept only when the running game counts them.
pub fn unlocked(n: u32) {
    change(|h| {
        if let Some(g) = h.game.as_mut().filter(|g| g.unlocked.is_some()) {
            g.unlocked = Some(n);
        }
    });
}

/// How far the story is, in tenths of a percent, as the running game last said it.
pub fn story(tenths: u32) {
    change(|h| {
        if let Some(g) = h.game.as_mut() {
            g.story = Some(tenths);
        }
    });
}

/// The online session the game is in, from the page's `online` message; null without one.
pub fn session(v: &Value) {
    let s = session_of(v);
    change(|h| h.join(s));
}

/// The game ended: back to the launcher.
pub fn game_over() {
    change(|h| {
        h.game = None;
        h.party = None;
    });
}

/// Shaders are being prepared outside the game, or no longer.
pub fn warming(on: bool) {
    change(|h| h.warming = on);
}

/// The status as the page shows it.
pub fn status() -> Value {
    hub().lock().unwrap_or_else(|e| e.into_inner()).status().to_json()
}

/// The launcher is closing: the activity cleared, waiting a moment at most.
pub fn shutdown() {
    let tx = hub().lock().unwrap_or_else(|e| e.into_inner()).tx.take();
    if let Some(tx) = tx {
        let (done, wait) = mpsc::channel();
        if tx.send(Msg::Quit(done)).is_ok() {
            let _ = wait.recv_timeout(Duration::from_millis(800));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Discord as the tests play it: what the launcher wrote, decoded, and what it will read.
    #[derive(Default)]
    struct Wire {
        written: Vec<(u32, Value)>,
        inbox: Vec<u8>,
        /// Discord is running: a pipe can be opened.
        up: bool,
        /// The open pipe was closed by Discord.
        closed: bool,
        /// Discord answers the handshake with an error.
        refuse: bool,
        connects: usize,
    }

    type Shared = Arc<Mutex<Wire>>;

    struct FakePipe(Shared);

    impl Pipe for FakePipe {
        fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
            let mut w = self.0.lock().unwrap();
            if w.closed {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            let mut buf = bytes.to_vec();
            for (op, body) in decode(&mut buf).unwrap() {
                let reply = match op {
                    OP_HANDSHAKE if w.refuse => Some((OP_CLOSE, json!({"code": 4000, "message": "Invalid Client ID"}))),
                    OP_HANDSHAKE => Some((OP_FRAME, json!({"cmd": "DISPATCH", "evt": "READY", "data": {"v": 1, "user": {"id": "1", "username": "tommy", "global_name": "Tommy"}}}))),
                    _ => Some((OP_FRAME, json!({"cmd": body["cmd"], "evt": null, "nonce": body["nonce"], "data": {}}))),
                };
                if let Some((op, r)) = reply {
                    let frame = encode(op, &r.to_string());
                    w.inbox.extend_from_slice(&frame);
                }
                w.written.push((op, body));
            }
            Ok(())
        }

        fn take(&mut self) -> io::Result<Vec<u8>> {
            let mut w = self.0.lock().unwrap();
            if w.closed {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            Ok(std::mem::take(&mut w.inbox))
        }
    }

    struct FakeConnector(Shared);

    impl Connector for FakeConnector {
        fn connect(&mut self) -> Option<Box<dyn Pipe>> {
            let mut w = self.0.lock().unwrap();
            if !w.up {
                return None;
            }
            w.connects += 1;
            w.closed = false;
            w.inbox.clear();
            Some(Box::new(FakePipe(self.0.clone())))
        }
    }

    fn discord(up: bool) -> (Shared, Presence<FakeConnector>) {
        let wire: Shared = Arc::new(Mutex::new(Wire { up, ..Wire::default() }));
        let mut p = Presence::new(FakeConnector(wire.clone()));
        p.ready_wait = Duration::ZERO;
        (wire, p)
    }

    fn shown(details: &str) -> Activity {
        Activity { details: details.into(), state: None, start: None, large_image: None, party: None }
    }

    /// The activities the launcher sent, in order; `None` for a clear.
    fn activities(wire: &Shared) -> Vec<Option<String>> {
        wire.lock().unwrap().written.iter().filter(|(op, b)| *op == OP_FRAME && b["cmd"] == "SET_ACTIVITY").map(|(_, b)| b["args"]["activity"]["details"].as_str().map(str::to_string)).collect()
    }

    fn view(lang: &str) -> View {
        View { lang: lang.into(), ..View::default() }
    }

    fn larp(unlocked: Option<u32>) -> Option<Game> {
        Some(Game { engine: "Larp".into(), console: "series-x".into(), started: 1_765_800_000, unlocked, story: None })
    }

    #[test]
    fn a_frame_is_the_opcode_and_the_length_little_endian_then_the_json() {
        let f = encode(1, r#"{"a":1}"#);
        assert_eq!(&f[..8], &[1, 0, 0, 0, 7, 0, 0, 0]);
        assert_eq!(&f[8..], br#"{"a":1}"#);
        let mut buf = [encode(0, r#"{"v":1}"#), encode(3, "{}")].concat();
        // Half of a third frame waits for the rest.
        buf.extend_from_slice(&encode(1, r#"{"b":2}"#)[..10]);
        assert_eq!(decode(&mut buf).unwrap(), vec![(0, json!({"v": 1})), (3, json!({}))]);
        assert_eq!(buf.len(), 10);
    }

    #[test]
    fn a_frame_too_long_or_not_json_is_refused() {
        let mut long = [3u32.to_le_bytes(), (FRAME_MOST as u32 + 1).to_le_bytes()].concat();
        assert!(decode(&mut long).is_err());
        let mut bad = encode(1, "not json");
        assert!(decode(&mut bad).is_err());
    }

    #[test]
    fn the_handshake_is_version_one_with_the_application_id_as_documented() {
        assert_eq!(handshake_json("123456789012345678"), r#"{"v":1,"client_id":"123456789012345678"}"#);
    }

    #[test]
    fn set_activity_carries_the_pid_the_activity_and_a_nonce_and_a_clear_carries_no_activity() {
        let a = Activity { details: "En jeu · Larp".into(), state: Some("3/55 succès".into()), start: Some(1_765_800_000), large_image: Some("logo".into()), party: None };
        assert_eq!(
            set_activity_json(42, Some(&a), "cta-1"),
            json!({"cmd": "SET_ACTIVITY", "args": {"pid": 42, "activity": {"details": "En jeu · Larp", "state": "3/55 succès", "timestamps": {"start": 1_765_800_000u64}, "assets": {"large_image": "logo"}}}, "nonce": "cta-1"})
        );
        assert_eq!(set_activity_json(42, None, "cta-2"), json!({"cmd": "SET_ACTIVITY", "args": {"pid": 42}, "nonce": "cta-2"}));
        // Nothing beyond what is listed: no buttons, and no party nor secret without a session.
        assert_eq!(shown("ab").to_json(), json!({"details": "ab"}));
    }

    #[test]
    fn a_session_is_its_party_and_a_join_secret_that_is_the_code_or_the_groups_word_never_an_address() {
        let on = |v: Value| session_of(&v);
        assert_eq!(on(json!({"active": true, "code": "UDR-4ZK", "players": 2, "max": 4})), Some(Session { join: "UDR-4ZK".into(), size: 2, most: 4 }));
        // The group's server has no code: a word stands for it, whatever else the message holds.
        let s = on(json!({"active": true, "code": null, "server": true, "players": 3, "max": 0, "address": "203.0.113.10:27025"})).unwrap();
        assert_eq!(s, Session { join: GROUP_SERVER.into(), size: 3, most: 8 });
        // More players than it says, none counted yet.
        assert_eq!(on(json!({"active": true, "code": "UDR-4ZK", "players": 5, "max": 4})).map(|s| (s.size, s.most)), Some((5, 5)));
        assert_eq!(on(json!({"active": true, "code": "UDR-4ZK", "players": 0, "max": 2})).map(|s| (s.size, s.most)), Some((1, 2)));
        // Nothing to join: over, connecting, a session with neither, or something that is no code.
        for v in [Value::Null, json!({"active": false, "code": "UDR-4ZK"}), json!({"active": true, "players": 2}), json!({"active": true, "code": "203.0.113.10:27025"})] {
            assert_eq!(on(v.clone()), None, "{v}");
        }
        let mut h = Hub { game: larp(None), ..Hub::default() };
        h.join(Some(s));
        let a = activity(&h.view()).to_json();
        assert_eq!((&a["party"]["size"], &a["secrets"]), (&json!([3, 8]), &json!({"join": GROUP_SERVER})));
        assert!(!a.to_string().contains("203.0"), "{a}");
    }

    #[test]
    fn a_session_keeps_its_id_while_it_lasts_and_the_id_does_not_tell_the_code() {
        let s = |join: &str, size| Some(Session { join: join.into(), size, most: 4 });
        let mut h = Hub { game: larp(None), ..Hub::default() };
        h.join(s("UDR-4ZK", 1));
        let one = h.party.clone().unwrap();
        h.join(s("UDR-4ZK", 2));
        assert_eq!(h.party.clone().unwrap(), Party { size: 2, ..one.clone() });
        assert!(!one.id.to_uppercase().contains("UDR") && one.id != one.join && (2..=128).contains(&one.id.len()));
        h.join(s("ABC-DEF", 1));
        assert_ne!(h.party.as_ref().unwrap().id, one.id);
        h.join(None);
        h.join(s("UDR-4ZK", 1));
        assert_ne!(h.party.as_ref().unwrap().id, one.id, "the same code later is another session");
        // Out of the game nothing of it is sent.
        h.game = None;
        assert_eq!(activity(&h.view()).to_json(), json!({"details": "Dans le launcher"}));
    }

    #[test]
    fn a_secret_received_is_a_code_or_the_groups_server_and_nothing_else() {
        assert_eq!(read_join("UDR-4ZK"), Some(json!({"type": "discord_join", "kind": "code", "code": "UDR-4ZK"})));
        assert_eq!(read_join(GROUP_SERVER), Some(json!({"type": "discord_join", "kind": "server", "code": null})));
        for bad in ["", "203.0.113.10:27025", "UDR-4Z", "cta-group-server", "<b>x</b>"] {
            assert_eq!(read_join(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_join_accepted_in_discord_is_asked_for_once_per_connection_and_its_secret_kept() {
        let (wire, mut p) = discord(true);
        p.set(true, "123456", shown("one"));
        p.step(0);
        p.step(500);
        let asked = |w: &Shared| w.lock().unwrap().written.iter().filter(|(_, b)| b["cmd"] == "SUBSCRIBE" && b["evt"] == "ACTIVITY_JOIN").count();
        assert_eq!((asked(&wire), p.joins.len()), (1, 0));
        let say = |w: &Shared, evt: &str| w.lock().unwrap().inbox.extend(encode(OP_FRAME, &json!({"cmd": "DISPATCH", "evt": evt, "data": {"secret": "UDR-4ZK"}}).to_string()));
        say(&wire, "ACTIVITY_JOIN");
        say(&wire, "ACTIVITY_SPECTATE");
        p.step(1000);
        assert_eq!(p.joins, ["UDR-4ZK"]);
        // Discord started again: asked again.
        wire.lock().unwrap().closed = true;
        p.step(1500);
        p.step(1500 + RETRY_FIRST_MS);
        assert_eq!(asked(&wire), 2);
    }

    #[test]
    fn the_story_comes_before_the_achievements_once_the_game_has_said_it() {
        let game = |story, unlocked| Some(Game { engine: "Vodka".into(), console: "series-x".into(), started: 5, unlocked, story });
        let state = |lang: &str, story, unlocked| activity(&View { game: game(story, unlocked), ..view(lang) }).state;
        assert_eq!(state("fr", Some(139), Some(8)), Some("Histoire 13,9 % · 8/55 succès".into()));
        assert_eq!((state("en", Some(139), None), state("es", Some(1000), None), state("fr", Some(5000), None)), (Some("Story 13.9%".into()), Some("Historia 100,0 %".into()), Some("Histoire 100,0 % ".trim().into())));
        assert_eq!(state("fr", None, None), None);
    }

    #[test]
    fn in_the_launcher_the_details_say_so_in_each_language_without_a_timer() {
        for (lang, said) in [("fr", "Dans le launcher"), ("en", "In the launcher"), ("es", "En el launcher")] {
            assert_eq!(activity(&view(lang)), shown(said));
        }
    }

    #[test]
    fn in_game_the_details_name_the_engine_and_console_the_timer_starts_at_the_start_and_the_state_counts_achievements() {
        for (lang, details, state) in [("fr", "En jeu · Larp · Series X", "12/55 succès"), ("en", "Playing · Larp · Series X", "12/55 achievements"), ("es", "Jugando · Larp · Series X", "12/55 logros")] {
            let a = activity(&View { game: larp(Some(12)), ..view(lang) });
            assert_eq!(a, Activity { details: details.into(), state: Some(state.into()), start: Some(1_765_800_000), large_image: None, party: None });
        }
    }

    #[test]
    fn without_achievements_counted_or_with_an_unknown_engine_there_is_less_to_say() {
        let a = activity(&View { game: larp(None), ..view("fr") });
        assert_eq!((a.details.as_str(), a.state), ("En jeu · Larp · Series X", None));
        let old = Some(Game { engine: String::new(), console: "other".into(), started: 5, unlocked: None, story: None });
        assert_eq!(activity(&View { game: old, ..view("en") }).details, "Playing");
        let vodka = Some(Game { engine: "Vodka".into(), console: "series-s".into(), started: 5, unlocked: None, story: None });
        assert_eq!(activity(&View { game: vodka, ..view("es") }).details, "Jugando · Vodka · Series S");
    }

    #[test]
    fn the_shader_preparation_is_told_and_the_game_goes_before_it() {
        for (lang, said) in [("fr", "Préparation des shaders"), ("en", "Preparing the shaders"), ("es", "Preparando los shaders")] {
            assert_eq!(activity(&View { warming: true, ..view(lang) }), shown(said));
        }
        assert_eq!(activity(&View { warming: true, game: larp(None), ..view("en") }).details, "Playing · Larp · Series X");
    }

    #[test]
    fn texts_are_cut_to_128_characters_on_character_boundaries_and_dropped_under_2() {
        let long = "é".repeat(200);
        let cut = clamp(&long).unwrap();
        assert_eq!((cut.chars().count(), cut.len()), (128, 256));
        assert_eq!(clamp("  ok  ").as_deref(), Some("ok"));
        assert_eq!(clamp("x"), None);
        assert_eq!(clamp("   "), None);
    }

    #[test]
    fn art_is_sent_only_when_the_settings_name_a_well_formed_key() {
        assert_eq!(art_key("CTA_logo-1").as_deref(), Some("cta_logo-1"));
        for bad in ["", "C:\\Users\\x.png", "https://example.com/a.png", "a b"] {
            assert_eq!(art_key(bad), None, "{bad}");
        }
        assert_eq!(activity(&View { art: Some("logo".into()), ..view("fr") }).large_image.as_deref(), Some("logo"));
        assert_eq!(activity(&view("fr")).large_image, None);
    }

    #[test]
    fn the_settings_turn_it_on_name_the_application_and_the_language() {
        let d = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let c = config(&d(&[]));
        assert_eq!((c.on, c.app.as_str(), c.art), (false, CLIENT_ID, None));
        let c = config(&d(&[("discord", "1"), ("discord_app", " 123456789012345678 "), ("lang", "es"), ("discord_art", "logo")]));
        assert_eq!((c.on, c.app.as_str(), c.lang.as_str(), c.art.as_deref()), (true, "123456789012345678", "es", Some("logo")));
        // An id that is not one is not sent.
        assert_eq!(config(&d(&[("discord_app", "12ab45678")])).app, CLIENT_ID);
        assert!(["fr", "en", "es"].contains(&config(&d(&[("lang", "de")])).lang.as_str()));
    }

    #[test]
    fn the_status_message_has_the_shape_the_page_reads() {
        assert_eq!(Status::Off.to_json(), json!({"type": "discord", "status": "off", "user": null}));
        assert_eq!(Status::NoApp.to_json(), json!({"type": "discord", "status": "noapp", "user": null}));
        assert_eq!(Status::Closed.to_json(), json!({"type": "discord", "status": "closed", "user": null}));
        assert_eq!(Status::On(Some("Tommy".into())).to_json(), json!({"type": "discord", "status": "on", "user": "Tommy"}));
    }

    #[test]
    fn turned_off_nothing_is_written_at_all() {
        let (wire, mut p) = discord(true);
        p.set(false, "123456", shown("Dans le launcher"));
        for t in 0..10 {
            p.step(t * 1000);
        }
        let w = wire.lock().unwrap();
        assert_eq!((w.connects, w.written.len()), (0, 0));
        assert_eq!(p.status(), Status::Off);
    }

    #[test]
    fn without_an_application_id_nothing_is_written_and_the_status_says_so() {
        let (wire, mut p) = discord(true);
        p.set(true, "", shown("Dans le launcher"));
        for t in 0..10 {
            p.step(t * 1000);
        }
        assert_eq!(wire.lock().unwrap().connects, 0);
        assert_eq!(p.status(), Status::NoApp);
        assert!(!p.wants());
    }

    #[test]
    fn connected_it_shakes_hands_reads_ready_and_shows_the_activity() {
        let (wire, mut p) = discord(true);
        p.set(true, "123456", shown("Dans le launcher"));
        p.step(0);
        assert_eq!(p.status(), Status::On(Some("Tommy".into())));
        let w = wire.lock().unwrap();
        assert_eq!(w.written[0], (OP_HANDSHAKE, json!({"v": 1, "client_id": "123456"})));
        assert_eq!(w.written[1].1["args"]["pid"], json!(std::process::id()));
        assert_eq!(w.written[1].1["args"]["activity"], json!({"details": "Dans le launcher"}));
        assert_eq!(w.written[1].1["nonce"], "cta-1");
    }

    #[test]
    fn updates_are_sent_at_most_once_every_four_seconds_and_the_last_one_wins() {
        let (wire, mut p) = discord(true);
        p.set(true, "123456", shown("one"));
        p.step(0);
        p.set(true, "123456", shown("two"));
        p.step(1000);
        p.set(true, "123456", shown("three"));
        p.step(2000);
        p.step(3999);
        assert_eq!(activities(&wire), vec![Some("one".into())]);
        p.step(4000);
        assert_eq!(activities(&wire), vec![Some("one".into()), Some("three".into())]);
        // The same activity again is not sent again.
        p.step(9000);
        assert_eq!(activities(&wire).len(), 2);
    }

    #[test]
    fn when_discord_closes_it_reconnects_later_and_shows_the_activity_again() {
        let (wire, mut p) = discord(true);
        p.set(true, "123456", shown("one"));
        p.step(0);
        wire.lock().unwrap().closed = true;
        p.step(1000);
        assert_eq!(p.status(), Status::Closed);
        p.step(1000 + RETRY_FIRST_MS - 1);
        assert_eq!(wire.lock().unwrap().connects, 1);
        p.step(1000 + RETRY_FIRST_MS);
        assert_eq!(wire.lock().unwrap().connects, 2);
        assert_eq!(p.status(), Status::On(Some("Tommy".into())));
        assert_eq!(activities(&wire), vec![Some("one".into()), Some("one".into())]);
    }

    #[test]
    fn when_discord_is_not_running_it_is_tried_again_with_a_growing_wait() {
        let (wire, mut p) = discord(false);
        p.set(true, "123456", shown("one"));
        let mut tries = Vec::new();
        let mut was = 0;
        for t in (0..200_000).step_by(500) {
            // The connector counts only successes; failures are seen as the next try moving.
            p.step(t);
            if p.next_try != was {
                tries.push(t);
                was = p.next_try;
            }
        }
        assert_eq!(&tries[..5], &[0, 5000, 15000, 35000, 75000]);
        assert_eq!(tries[5] - tries[4], RETRY_MOST_MS);
        assert_eq!(wire.lock().unwrap().written.len(), 0);
        // Discord opened: found at the next try.
        wire.lock().unwrap().up = true;
        p.step(p.next_try);
        assert_eq!(p.status(), Status::On(Some("Tommy".into())));
    }

    #[test]
    fn turning_it_off_clears_the_activity_at_once() {
        let (wire, mut p) = discord(true);
        p.set(true, "123456", shown("one"));
        p.step(0);
        p.set(false, "123456", shown("one"));
        p.step(1);
        assert_eq!(activities(&wire), vec![Some("one".into()), None]);
        assert_eq!(p.status(), Status::Off);
        assert!(!p.wants());
    }

    #[test]
    fn a_handshake_discord_refuses_counts_as_not_connected() {
        let (wire, mut p) = discord(true);
        wire.lock().unwrap().refuse = true;
        p.set(true, "123456", shown("one"));
        p.step(0);
        assert_eq!(p.status(), Status::Closed);
        assert_eq!(activities(&wire).len(), 0);
    }

    #[test]
    fn another_application_id_lets_go_of_the_old_one_and_shakes_hands_again() {
        let (wire, mut p) = discord(true);
        p.set(true, "111111", shown("one"));
        p.step(0);
        p.set(true, "222222", shown("one"));
        p.step(10);
        let w = wire.lock().unwrap();
        let hands: Vec<&Value> = w.written.iter().filter(|(op, _)| *op == OP_HANDSHAKE).map(|(_, b)| &b["client_id"]).collect();
        assert_eq!(hands, vec!["111111", "222222"]);
    }
}
