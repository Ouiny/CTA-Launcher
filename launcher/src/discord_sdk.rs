//! The Discord Social SDK behind the Friends panel: the player links his
//! Discord account once, and the panel lists his Discord friends, whether they
//! are online, and what this launcher says on their profile when they have it
//! open (see [`crate::friends`]).
//!
//! The SDK is Discord's `discord_partner_sdk.dll`. It is not shipped with the
//! launcher: it is looked for only at `<root>\discord\discord_partner_sdk.dll`,
//! loaded at run time by that full path, and its plain C interface
//! (`cdiscord.h`) is called through function pointers. Without the file, or
//! with a function missing, nothing is loaded or started and the panel says
//! the account is not linked, exactly as before.
//!
//! Linking is Discord's flow for a public client, with no secret
//! (https://docs.discord.com/developers/discord-social-sdk/development-guides/account-linking-with-discord.md):
//! a PKCE verifier (`Discord_Client_CreateAuthorizationCodeVerifier`), the
//! authorization opened in the Discord app or the browser with the default
//! presence scopes (`Discord_Client_Authorize`), the code exchanged for tokens
//! with the verifier (`Discord_Client_GetToken`), the access token given to the
//! client (`Discord_Client_UpdateToken`), then `Discord_Client_Connect`. The
//! access token lasts 7 days and is renewed with `Discord_Client_RefreshToken`
//! a day before it ends, at start-up as well.
//!
//! Privacy and secrets: nothing is asked of Discord unless `display.discord`
//! is "1" and the player linked his account (or is linking it now). The tokens
//! are kept only in `<root>\discord\token.dat`, encrypted with Windows DPAPI
//! for the current Windows user; they are never written in the settings, never
//! logged, never sent to the page. Unlinking deletes that file and
//! disconnects. Only the player's Discord friends are read: their name, avatar
//! address, online status and this application's activity; nothing else.
//!
//! Threads: every SDK object lives on one thread of its own, which also runs
//! the SDK's callbacks (`Discord_RunCallbacks`) every 100 ms while there is
//! anything to do, and sleeps until told otherwise when there is not. The rest
//! of the launcher talks to it through a channel and reads a snapshot (the
//! panel's state and the friends) behind a mutex. All foreign calls of this
//! module are in its `ffi` part.

use crate::friends::{self, Activity, Friend, Source, State};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

// --- Texts ------------------------------------------------------------------

/// The French texts the page may show as an error of the linking; the page
/// has their English and Spanish (`ERRS`).
pub const E_MISSING: &str = "Le fichier de Discord pour le panneau Amis (discord_partner_sdk.dll) manque et n'a pas pu être récupéré. L'activité Discord marche sans lui.";
pub const E_BROKEN: &str = "Composant Discord illisible : liaison impossible.";
pub const E_OFF: &str = "Active d'abord l'activité Discord.";
pub const E_REFUSED: &str = "Liaison Discord refusée ou annulée.";
pub const E_TOKEN: &str = "Discord n'a pas donné de jeton : liaison non faite.";
pub const E_SAVE: &str = "Jeton Discord non enregistré : liaison non faite.";

// --- Timing -----------------------------------------------------------------

/// How often the SDK's callbacks are run while there is anything to do.
const PUMP: Duration = Duration::from_millis(100);
/// The shortest wait between two friends messages to the page.
pub const FRIENDS_GAP_MS: u64 = 2000;
/// The access token is renewed when it ends within this many seconds.
pub const REFRESH_AHEAD_S: u64 = 24 * 3600;
/// After a failed renewal or connection, the wait before trying again.
pub const RETRY_MS: u64 = 60_000;

/// Where the SDK is looked for, under the launcher's root.
pub const DIR: &str = "discord";
pub const DLL: &str = "discord_partner_sdk.dll";
const TOKEN_FILE: &str = "token.dat";

pub fn dll_path(root: &Path) -> PathBuf {
    root.join(DIR).join(DLL)
}

// --- What the SDK gives -----------------------------------------------------

/// The tokens Discord gave, with when the access token ends (Unix seconds).
/// Its `Debug` never shows the tokens themselves.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub expires_at: u64,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tokens {{ expires_at: {} }}", self.expires_at)
    }
}

/// The tokens a token exchange or renewal answered, with their lifetime in
/// seconds (`expiresIn`, "when the access token expires in seconds" in
/// `discordpp.h`).
#[derive(Clone, PartialEq)]
pub struct Granted {
    pub access: String,
    pub refresh: String,
    pub expires_in: i32,
}

/// The client's connection, from `Discord_Client_Status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conn {
    /// `Ready`: "The Client is only safe to use once the status changes to Status::Ready."
    Ready,
    /// `Disconnected`.
    Down,
    /// Connecting, reconnecting and the rest: nothing to do.
    Busy,
}

/// What the SDK's callbacks said, in order.
#[derive(Clone, PartialEq)]
pub enum Event {
    /// `Discord_Client_Authorize` ended: the code and redirect URI, or none.
    Authorized(Option<(String, String)>),
    /// `GetToken` or `RefreshToken` ended.
    Granted(Option<Granted>),
    /// `UpdateToken` ended, successfully or not.
    TokenSet(bool),
    Status(Conn),
    /// A relationship or a known user changed (online, offline, activity).
    Changed,
    /// The access token is about to end.
    Expiring,
}

/// One relationship as read from the SDK, before it becomes a [`Friend`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawUser {
    /// `Discord_RelationshipHandle_DiscordRelationshipType`.
    pub kind: i32,
    pub id: u64,
    pub name: String,
    pub avatar: String,
    /// `Discord_StatusType`.
    pub status: i32,
    pub activity: Option<RawActivity>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawActivity {
    pub details: Option<String>,
    pub state: Option<String>,
    /// `Discord_ActivityTimestamps_Start`: milliseconds since the Unix epoch
    /// ("The time the activity started, in milliseconds since Unix epoch"), 0 for none.
    pub start: u64,
}

const RELATIONSHIP_FRIEND: i32 = 1;
const STATUS_ONLINE: i32 = 0;
const STATUS_IDLE: i32 = 3;
const STATUS_DND: i32 = 4;
const STATUS_STREAMING: i32 = 6;

/// A start time in Unix seconds from what the SDK says: milliseconds, though a
/// value small enough to be seconds already (an activity set in seconds) is
/// taken as it is. None for zero.
pub fn seconds(t: u64) -> Option<u64> {
    match t {
        0 => None,
        t if t >= 100_000_000_000 => Some(t / 1000),
        t => Some(t),
    }
}

/// The friends among the relationships: Discord friends only, online when
/// online, idle, busy or streaming, with this application's activity.
pub fn map_users(raw: Vec<RawUser>) -> Vec<Friend> {
    raw.into_iter()
        .filter(|u| u.kind == RELATIONSHIP_FRIEND)
        .map(|u| Friend {
            id: u.id.to_string(),
            name: u.name,
            avatar: Some(u.avatar).filter(|a| !a.is_empty()),
            online: matches!(u.status, STATUS_ONLINE | STATUS_IDLE | STATUS_DND | STATUS_STREAMING),
            activity: u.activity.map(|a| Activity { details: a.details, state: a.state, start: seconds(a.start) }),
            // Discord does not say when someone was last online.
            last_seen: None,
        })
        .collect()
}

// --- The SDK as the linking sees it ---------------------------------------

/// The few SDK calls the linking makes, so that the tests drive it with a
/// fake. Every call returns at once; what it leads to comes back from [`Sdk::pump`].
pub trait Sdk {
    /// The PKCE challenge object, handed to [`Sdk::authorize`].
    type Challenge;
    /// A new PKCE pair: the challenge and the verifier's text.
    fn pkce(&mut self) -> Option<(Self::Challenge, String)>;
    fn authorize(&mut self, app: u64, challenge: Self::Challenge);
    fn abort_authorize(&mut self);
    fn get_token(&mut self, app: u64, code: &str, verifier: &str, redirect: &str);
    fn refresh(&mut self, app: u64, refresh: &str);
    fn update_token(&mut self, access: &str);
    fn connect(&mut self);
    fn disconnect(&mut self);
    fn friends(&mut self) -> Vec<Friend>;
    /// Runs the SDK's pending callbacks and returns what they said.
    fn pump(&mut self) -> Vec<Event>;
}

/// Where the tokens are kept between runs.
pub trait Store {
    fn load(&self) -> Option<Tokens>;
    fn save(&self, t: &Tokens) -> Result<(), String>;
    fn delete(&self);
    fn exists(&self) -> bool;
}

/// The tokens in `<root>\discord\token.dat`, encrypted with DPAPI for the
/// current Windows user.
pub struct FileStore {
    pub path: PathBuf,
}

impl FileStore {
    pub fn new(root: &Path) -> Self {
        FileStore { path: root.join(DIR).join(TOKEN_FILE) }
    }
}

impl Store for FileStore {
    fn load(&self) -> Option<Tokens> {
        let sealed = std::fs::read(&self.path).ok()?;
        let plain = ffi::unprotect(&sealed)?;
        serde_json::from_slice(&plain).ok()
    }

    fn save(&self, t: &Tokens) -> Result<(), String> {
        let plain = serde_json::to_vec(t).map_err(|e| e.to_string())?;
        let sealed = ffi::protect(&plain).ok_or("DPAPI")?;
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Written beside, then put in place: a cut never leaves half a file.
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &sealed).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    }

    fn delete(&self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(self.path.with_extension("tmp"));
    }

    fn exists(&self) -> bool {
        self.path.is_file()
    }
}

/// The time as the linking reads it: a steady clock in milliseconds for the
/// waits, and the Unix time in seconds for the token's end.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub ms: u64,
    pub unix: u64,
}

// --- The linking ------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    /// No tokens.
    Unlinked,
    /// Waiting for the player in Discord or the browser, with the verifier.
    Authorizing(String),
    /// The code given for tokens.
    Exchanging,
    /// The refresh token given for new tokens.
    Refreshing,
    /// The access token given to the client.
    Setting,
    /// Connect asked; the status says whether it is ready.
    Online,
    /// Something failed: tried again at this time.
    Waiting(u64),
}

/// The account linking and the friends, driven by the SDK thread: commands
/// ([`Linker::link`], [`Linker::unlink`]), the SDK's events, and a tick.
/// What the page is to be told piles up in [`Linker::out`].
pub struct Linker<S: Sdk, T: Store> {
    make: Box<dyn FnMut() -> Option<S>>,
    sdk: Option<S>,
    store: T,
    app: u64,
    tokens: Option<Tokens>,
    phase: Phase,
    /// The linking was asked by the player: its steps are told.
    linking: bool,
    ready: bool,
    friends: Vec<Friend>,
    /// The friends are to be read again before the next message.
    stale: bool,
    /// A friends message is due.
    dirty: bool,
    last_sent: Option<u64>,
    /// When a renewal may be tried again.
    refresh_next: u64,
    pub out: Vec<Value>,
}

/// The page's message for a step of the linking.
pub fn step(step: &str, error: Option<&str>) -> Value {
    json!({ "type": "friends_link", "step": step, "error": error })
}

impl<S: Sdk, T: Store> Linker<S, T> {
    pub fn new(make: Box<dyn FnMut() -> Option<S>>, store: T, app: u64) -> Self {
        Linker { make, sdk: None, store, app, tokens: None, phase: Phase::Unlinked, linking: false, ready: false, friends: Vec::new(), stale: false, dirty: false, last_sent: None, refresh_next: 0, out: Vec::new() }
    }

    /// The SDK, made the first time it is needed; none when it cannot be.
    fn sdk(&mut self) -> Option<&mut S> {
        if self.sdk.is_none() {
            self.sdk = (self.make)();
        }
        self.sdk.as_mut()
    }

    /// Whether anything is going on: otherwise the thread sleeps until told.
    pub fn active(&self) -> bool {
        self.phase != Phase::Unlinked
    }

    pub fn state(&self) -> State {
        match (&self.tokens, self.ready) {
            (None, _) => State::Unlinked,
            (Some(_), true) => State::Ok,
            (Some(_), false) => State::Unavailable,
        }
    }

    pub fn friends(&self) -> Vec<Friend> {
        if self.ready {
            self.friends.clone()
        } else {
            Vec::new()
        }
    }

    /// At the thread's start: the stored tokens, renewed or given to the client.
    pub fn start(&mut self, now: Now) {
        self.tokens = self.store.load();
        if self.tokens.is_some() {
            self.resume(now);
        }
    }

    /// With tokens: renewed when they end within a day, else given to the client.
    fn resume(&mut self, now: Now) {
        let Some(t) = self.tokens.clone() else { return };
        let app = self.app;
        if self.sdk().is_none() {
            self.phase = Phase::Waiting(now.ms + RETRY_MS);
            return;
        }
        let Some(sdk) = self.sdk.as_mut() else { return };
        if t.expires_at <= now.unix + REFRESH_AHEAD_S && now.ms >= self.refresh_next {
            sdk.refresh(app, &t.refresh);
            self.phase = Phase::Refreshing;
            self.refresh_next = now.ms + RETRY_MS;
        } else {
            sdk.update_token(&t.access);
            self.phase = Phase::Setting;
        }
    }

    /// The player's "link my Discord".
    pub fn link(&mut self) {
        match self.phase {
            Phase::Authorizing(_) | Phase::Exchanging => return self.out.push(step("waiting", None)),
            _ => {}
        }
        if self.tokens.is_some() {
            // Already linked: nothing to open.
            self.dirty = true;
            return self.out.push(step("done", None));
        }
        let app = self.app;
        let pkce = self.sdk().and_then(|s| s.pkce());
        let (Some((challenge, verifier)), Some(sdk)) = (pkce, self.sdk.as_mut()) else { return self.out.push(step("error", Some(E_BROKEN))) };
        self.out.push(step("opening", None));
        sdk.authorize(app, challenge);
        self.out.push(step("waiting", None));
        self.phase = Phase::Authorizing(verifier);
        self.linking = true;
    }

    /// The player's "unlink": disconnected, the client let go, the tokens deleted.
    pub fn unlink(&mut self) {
        if let Some(mut sdk) = self.sdk.take() {
            if matches!(self.phase, Phase::Authorizing(_)) {
                sdk.abort_authorize();
            }
            sdk.disconnect();
        }
        self.store.delete();
        self.tokens = None;
        self.phase = Phase::Unlinked;
        self.linking = false;
        self.ready = false;
        self.friends.clear();
        self.stale = false;
        self.dirty = false;
    }

    /// The launcher is closing, or the activity was turned off: disconnected,
    /// the tokens kept.
    pub fn stop(&mut self) {
        if let Some(mut sdk) = self.sdk.take() {
            if matches!(self.phase, Phase::Authorizing(_)) {
                sdk.abort_authorize();
            }
            sdk.disconnect();
        }
        self.ready = false;
    }

    fn fail(&mut self, error: &str) {
        self.out.push(step("error", Some(error)));
        self.linking = false;
        self.tokens = None;
        self.phase = Phase::Unlinked;
        self.dirty = true;
    }

    /// One thing the SDK said.
    pub fn handle(&mut self, ev: Event, now: Now) {
        match ev {
            Event::Authorized(got) => {
                let Phase::Authorizing(verifier) = self.phase.clone() else { return };
                match got {
                    Some((code, redirect)) => {
                        let app = self.app;
                        if let Some(sdk) = self.sdk.as_mut() {
                            sdk.get_token(app, &code, &verifier, &redirect);
                        }
                        self.phase = Phase::Exchanging;
                    }
                    None => self.fail(E_REFUSED),
                }
            }
            Event::Granted(got) => match (self.phase.clone(), got) {
                (Phase::Exchanging | Phase::Refreshing, Some(g)) => {
                    let t = Tokens { access: g.access, refresh: g.refresh, expires_at: now.unix + g.expires_in.max(0) as u64 };
                    if self.store.save(&t).is_err() && self.phase == Phase::Exchanging {
                        return self.fail(E_SAVE);
                    }
                    // A renewal not saved is still used: the old refresh token is no longer valid.
                    if let Some(sdk) = self.sdk.as_mut() {
                        sdk.update_token(&t.access);
                    }
                    self.tokens = Some(t);
                    self.phase = Phase::Setting;
                }
                (Phase::Exchanging, None) => self.fail(E_TOKEN),
                (Phase::Refreshing, None) => {
                    let valid = self.tokens.as_ref().is_some_and(|t| t.expires_at > now.unix);
                    if self.ready {
                        self.phase = Phase::Online;
                    } else if valid {
                        let access = self.tokens.as_ref().map(|t| t.access.clone()).unwrap_or_default();
                        if let Some(sdk) = self.sdk.as_mut() {
                            sdk.update_token(&access);
                        }
                        self.phase = Phase::Setting;
                    } else {
                        self.phase = Phase::Waiting(now.ms + RETRY_MS);
                        self.dirty = true;
                    }
                }
                _ => {}
            },
            Event::TokenSet(ok) => {
                if self.phase != Phase::Setting {
                    return;
                }
                if ok {
                    if !self.ready {
                        if let Some(sdk) = self.sdk.as_mut() {
                            sdk.connect();
                        }
                    }
                    self.phase = Phase::Online;
                    if self.linking {
                        self.linking = false;
                        self.out.push(step("done", None));
                    }
                } else if self.linking {
                    self.store.delete();
                    self.fail(E_TOKEN);
                } else {
                    self.phase = Phase::Waiting(now.ms + RETRY_MS);
                }
                self.dirty = true;
            }
            Event::Status(c) => match c {
                Conn::Ready if self.tokens.is_some() => {
                    self.ready = true;
                    self.stale = true;
                    self.dirty = true;
                    if matches!(self.phase, Phase::Waiting(_)) {
                        self.phase = Phase::Online;
                    }
                }
                Conn::Down if self.ready || self.phase == Phase::Online => {
                    self.ready = false;
                    self.dirty = true;
                    if self.phase == Phase::Online {
                        self.phase = Phase::Waiting(now.ms + RETRY_MS);
                    }
                }
                _ => {}
            },
            Event::Changed => {
                if self.ready {
                    self.stale = true;
                    self.dirty = true;
                }
            }
            Event::Expiring => {
                if self.tokens.is_some() && !matches!(self.phase, Phase::Refreshing | Phase::Exchanging) {
                    self.refresh_next = 0;
                    let t = self.tokens.clone();
                    let app = self.app;
                    if let (Some(t), Some(sdk)) = (t, self.sdk.as_mut()) {
                        sdk.refresh(app, &t.refresh);
                        self.phase = Phase::Refreshing;
                        self.refresh_next = now.ms + RETRY_MS;
                    }
                }
            }
        }
    }

    /// The SDK's callbacks run and handled.
    pub fn pump(&mut self, now: Now) {
        let events = self.sdk.as_mut().map(|s| s.pump()).unwrap_or_default();
        for ev in events {
            self.handle(ev, now);
        }
    }

    /// The waits: a new try when it is time, a renewal before the token
    /// ends, and the friends message when one is due and two seconds passed.
    pub fn tick(&mut self, now: Now) {
        if let Phase::Waiting(at) = self.phase {
            if now.ms >= at {
                self.resume(now);
            }
        }
        let ending = self.tokens.as_ref().is_some_and(|t| t.expires_at <= now.unix + REFRESH_AHEAD_S);
        if self.phase == Phase::Online && ending && now.ms >= self.refresh_next {
            let t = self.tokens.clone();
            let app = self.app;
            if let (Some(t), Some(sdk)) = (t, self.sdk.as_mut()) {
                sdk.refresh(app, &t.refresh);
                self.phase = Phase::Refreshing;
                self.refresh_next = now.ms + RETRY_MS;
            }
        }
        let due = self.last_sent.map_or(true, |t| now.ms.saturating_sub(t) >= FRIENDS_GAP_MS);
        if self.dirty && due {
            if self.stale && self.ready {
                if let Some(sdk) = self.sdk.as_mut() {
                    self.friends = sdk.friends();
                }
                self.stale = false;
            }
            self.out.push(friends::message(true, &Snap { state: self.state(), friends: self.friends() }));
            self.last_sent = Some(now.ms);
            self.dirty = false;
        }
    }
}

// --- The snapshot and the panel's source -------------------------------------

/// What the panel shows, as the SDK thread last left it.
#[derive(Clone, Debug)]
pub struct Snap {
    pub state: State,
    pub friends: Vec<Friend>,
}

impl Default for Snap {
    fn default() -> Self {
        Snap { state: State::Unlinked, friends: Vec::new() }
    }
}

impl Source for Snap {
    fn state(&self) -> State {
        self.state
    }

    fn list(&self) -> Vec<Friend> {
        self.friends.clone()
    }
}

/// The panel's source in the launcher: the snapshot of the SDK thread, or
/// "not linked" when it does not run.
pub struct SdkSource;

impl Source for SdkSource {
    fn state(&self) -> State {
        let h = hub().lock().unwrap_or_else(|e| e.into_inner());
        if h.tx.is_some() {
            h.snap.lock().unwrap_or_else(|e| e.into_inner()).state
        } else {
            State::Unlinked
        }
    }

    fn list(&self) -> Vec<Friend> {
        let h = hub().lock().unwrap_or_else(|e| e.into_inner());
        let s = h.snap.lock().unwrap_or_else(|e| e.into_inner());
        if h.tx.is_some() {
            s.friends.clone()
        } else {
            Vec::new()
        }
    }
}

// --- The launcher's side ----------------------------------------------------

pub enum Cmd {
    Link,
    Unlink,
    Quit(Sender<()>),
}

type Notify = Arc<dyn Fn(Value) + Send + Sync>;

/// What the launcher knows of the SDK thread.
pub struct Hub {
    root: Option<PathBuf>,
    notify: Option<Notify>,
    pub tx: Option<Sender<Cmd>>,
    /// The application the running thread links with.
    app: u64,
    pub snap: Arc<Mutex<Snap>>,
}

impl Hub {
    fn new() -> Self {
        Hub { root: None, notify: None, tx: None, app: 0, snap: Arc::new(Mutex::new(Snap::default())) }
    }

    /// The thread wanted or not: started only with the activity on and the
    /// SDK's file there, stopped when the activity is turned off or the
    /// application changes. `spawn` starts it and is the only way it starts.
    pub fn apply(&mut self, on: bool, present: bool, app: u64, spawn: &mut dyn FnMut(Arc<Mutex<Snap>>) -> Option<Sender<Cmd>>) {
        let want = on && present && app != 0;
        if self.tx.is_some() && (!want || app != self.app) {
            self.quit();
        }
        if want && self.tx.is_none() {
            self.snap = Arc::new(Mutex::new(Snap::default()));
            self.tx = spawn(self.snap.clone());
            self.app = app;
        }
    }

    fn quit(&mut self) {
        if let Some(tx) = self.tx.take() {
            let (done, wait) = mpsc::channel();
            if tx.send(Cmd::Quit(done)).is_ok() {
                let _ = wait.recv_timeout(Duration::from_millis(800));
            }
        }
    }
}

fn hub() -> &'static Mutex<Hub> {
    static HUB: OnceLock<Mutex<Hub>> = OnceLock::new();
    HUB.get_or_init(|| Mutex::new(Hub::new()))
}

fn app_of(display: &BTreeMap<String, String>) -> u64 {
    crate::discord::config(display).app.parse().unwrap_or(0)
}

pub fn on(display: &BTreeMap<String, String>) -> bool {
    display.get("discord").map(|v| v.trim()) == Some("1")
}

fn spawn_worker(root: PathBuf, app: u64, notify: Option<Notify>, snap: Arc<Mutex<Snap>>) -> Option<Sender<Cmd>> {
    let (tx, rx) = mpsc::channel();
    // The panel says "unavailable" rather than "unlinked" until the thread knows better.
    if FileStore::new(&root).exists() {
        snap.lock().unwrap_or_else(|e| e.into_inner()).state = State::Unavailable;
    }
    std::thread::Builder::new().name("discord-sdk".into()).spawn(move || worker(rx, root, app, notify, snap)).ok().map(|_| tx)
}

/// At the launcher's start: where it is, and how to tell the page.
pub fn init(root: &Path, display: &BTreeMap<String, String>, notify: impl Fn(Value) + Send + Sync + 'static) {
    {
        let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
        h.root = Some(std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf()));
        h.notify = Some(Arc::new(notify));
    }
    configure(display);
}

/// The settings changed: the thread started or stopped with the activity.
pub fn configure(display: &BTreeMap<String, String>) {
    let mut h = hub().lock().unwrap_or_else(|e| e.into_inner());
    let Some(root) = h.root.clone() else { return };
    let present = dll_path(&root).is_file();
    let notify = h.notify.clone();
    h.apply(on(display), present, app_of(display), &mut |snap| spawn_worker(root.clone(), app_of(display), notify.clone(), snap));
}

/// The player's "link my Discord": a message to send at once when it cannot
/// start, otherwise the thread tells each step.
pub fn link(display: &BTreeMap<String, String>) -> Option<Value> {
    if !on(display) {
        return Some(step("error", Some(E_OFF)));
    }
    let present = hub().lock().unwrap_or_else(|e| e.into_inner()).root.as_deref().is_some_and(|r| dll_path(r).is_file());
    if !present {
        return Some(step("error", Some(E_MISSING)));
    }
    configure(display);
    let h = hub().lock().unwrap_or_else(|e| e.into_inner());
    match &h.tx {
        Some(tx) if tx.send(Cmd::Link).is_ok() => None,
        _ => Some(step("error", Some(E_BROKEN))),
    }
}

/// The player's "unlink": the thread disconnects and deletes the tokens; with
/// no thread running, the token file is deleted here.
pub fn unlink() {
    let h = hub().lock().unwrap_or_else(|e| e.into_inner());
    let sent = h.tx.as_ref().is_some_and(|tx| tx.send(Cmd::Unlink).is_ok());
    if !sent {
        if let Some(root) = &h.root {
            FileStore::new(root).delete();
        }
    }
    // The page reads the snapshot right after: unlinked at once.
    let mut s = h.snap.lock().unwrap_or_else(|e| e.into_inner());
    *s = Snap::default();
}

/// Whether the SDK's file is there, and its version when it is.
pub fn sdk_status() -> Value {
    let root = hub().lock().unwrap_or_else(|e| e.into_inner()).root.clone();
    let present = root.as_deref().is_some_and(|r| dll_path(r).is_file());
    let version = root.filter(|_| present).and_then(|r| ffi::library(&dll_path(&r)).ok()).map(|l| l.version());
    json!({ "type": "friends_sdk", "present": present, "version": version })
}

/// The launcher is closing.
pub fn shutdown() {
    hub().lock().unwrap_or_else(|e| e.into_inner()).quit();
}

/// The SDK thread: commands, the SDK's callbacks every 100 ms while
/// anything goes on, the snapshot and the page's messages after each turn.
fn worker(rx: Receiver<Cmd>, root: PathBuf, app: u64, notify: Option<Notify>, snap: Arc<Mutex<Snap>>) {
    let began = Instant::now();
    let now = || Now { ms: began.elapsed().as_millis() as u64, unix: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) };
    let dll = dll_path(&root);
    let mut l = Linker::new(Box::new(move || ffi::library(&dll).ok().and_then(ffi::RealSdk::new)), FileStore::new(&root), app);
    l.start(now());
    loop {
        let got = if l.active() {
            match rx.recv_timeout(PUMP) {
                Ok(c) => Some(c),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return l.stop(),
            }
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => return l.stop(),
            }
        };
        for c in got.into_iter().chain(rx.try_iter()) {
            match c {
                Cmd::Link => l.link(),
                Cmd::Unlink => l.unlink(),
                Cmd::Quit(done) => {
                    l.stop();
                    let _ = done.send(());
                    return;
                }
            }
        }
        l.pump(now());
        l.tick(now());
        {
            let mut s = snap.lock().unwrap_or_else(|e| e.into_inner());
            s.state = l.state();
            s.friends = l.friends();
        }
        for m in l.out.drain(..) {
            if let Some(n) = &notify {
                n(m);
            }
        }
    }
}

// --- The foreign calls --------------------------------------------------------

pub(crate) mod ffi {
    //! The SDK's C interface (`cdiscord.h`, SDK 1.11) loaded at run time, and
    //! DPAPI. Every `unsafe` of the module is here.
    //!
    //! Conventions taken from `discordpp.h`, the C++ wrapper over this
    //! interface: every object is a struct holding one opaque pointer, made by
    //! the SDK and released with its `_Drop`; a string handed to the SDK is
    //! only borrowed for the call; a string the SDK returns, and a string a
    //! callback receives, is the receiver's and is freed with `Discord_Free`;
    //! a `Discord_ClientResult*` a callback receives is taken as owned and
    //! dropped; an array of handles (a span) owns each handle and its memory
    //! is freed with `Discord_Free`; each callback comes with a user data
    //! pointer and the function the SDK calls to free it.

    use super::{map_users, Conn, Event, Granted, RawActivity, RawUser, Sdk};
    use crate::friends::Friend;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Mutex, OnceLock};

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct DString {
        ptr: *mut u8,
        size: usize,
    }

    /// Every SDK object: `struct Discord_X { void* opaque; }`.
    #[repr(C)]
    pub struct Opaque {
        opaque: *mut c_void,
    }

    impl Opaque {
        fn empty() -> Self {
            Opaque { opaque: std::ptr::null_mut() }
        }
    }

    #[repr(C)]
    pub struct Span {
        ptr: *mut Opaque,
        size: usize,
    }

    type FreeFn = unsafe extern "C" fn(*mut c_void);
    type AuthCb = unsafe extern "C" fn(*mut Opaque, DString, DString, *mut c_void);
    type TokenCb = unsafe extern "C" fn(*mut Opaque, DString, DString, i32, i32, DString, *mut c_void);
    type ResultCb = unsafe extern "C" fn(*mut Opaque, *mut c_void);
    type StatusCb = unsafe extern "C" fn(i32, i32, i32, *mut c_void);
    type RelCb = unsafe extern "C" fn(u64, bool, *mut c_void);
    type UserCb = unsafe extern "C" fn(u64, *mut c_void);
    type VoidCb = unsafe extern "C" fn(*mut c_void);

    const TOKEN_BEARER: i32 = 1;
    const AVATAR_PNG: i32 = 2;
    const CLIENT_DISCONNECTED: i32 = 0;
    const CLIENT_READY: i32 = 3;

    macro_rules! api {
        ($($field:ident = $name:literal : fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
            /// The SDK's functions this module calls, by their exported names.
            pub struct Api { $($field: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }
            /// Every exported name the launcher needs, for the test against the real DLL.
            #[cfg(test)]
            pub const SYMBOLS: &[&str] = &[$($name,)*];
            impl Api {
                /// Each function found in the loaded library, or the first name missing.
                ///
                /// # Safety
                /// `module` must be a module handle `LoadLibraryExW` returned and
                /// that is never freed while the `Api` is used.
                unsafe fn load(module: *mut c_void) -> Result<Api, &'static str> {
                    Ok(Api { $($field: {
                        let p = resolve(module, $name);
                        if p.is_null() {
                            return Err($name);
                        }
                        // Sound: the address is the export of that name, whose C signature in
                        // cdiscord.h is the one written in this table (enums are C `int`,
                        // `bool` is C `bool`, and on x64 Windows there is one calling convention).
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(p)
                    },)* })
                }
            }
        };
    }

    api! {
        free = "Discord_Free": fn(*mut c_void);
        run_callbacks = "Discord_RunCallbacks": fn();
        version_major = "Discord_Client_GetVersionMajor": fn() -> i32;
        version_minor = "Discord_Client_GetVersionMinor": fn() -> i32;
        version_patch = "Discord_Client_GetVersionPatch": fn() -> i32;
        client_init = "Discord_Client_Init": fn(*mut Opaque);
        client_drop = "Discord_Client_Drop": fn(*mut Opaque);
        presence_scopes = "Discord_Client_GetDefaultPresenceScopes": fn(*mut DString);
        create_verifier = "Discord_Client_CreateAuthorizationCodeVerifier": fn(*mut Opaque, *mut Opaque);
        verifier_challenge = "Discord_AuthorizationCodeVerifier_Challenge": fn(*mut Opaque, *mut Opaque);
        verifier_text = "Discord_AuthorizationCodeVerifier_Verifier": fn(*mut Opaque, *mut DString);
        verifier_drop = "Discord_AuthorizationCodeVerifier_Drop": fn(*mut Opaque);
        challenge_drop = "Discord_AuthorizationCodeChallenge_Drop": fn(*mut Opaque);
        args_init = "Discord_AuthorizationArgs_Init": fn(*mut Opaque);
        args_drop = "Discord_AuthorizationArgs_Drop": fn(*mut Opaque);
        args_client_id = "Discord_AuthorizationArgs_SetClientId": fn(*mut Opaque, u64);
        args_scopes = "Discord_AuthorizationArgs_SetScopes": fn(*mut Opaque, DString);
        args_challenge = "Discord_AuthorizationArgs_SetCodeChallenge": fn(*mut Opaque, *mut Opaque);
        authorize = "Discord_Client_Authorize": fn(*mut Opaque, *mut Opaque, Option<AuthCb>, Option<FreeFn>, *mut c_void);
        abort_authorize = "Discord_Client_AbortAuthorize": fn(*mut Opaque);
        get_token = "Discord_Client_GetToken": fn(*mut Opaque, u64, DString, DString, DString, Option<TokenCb>, Option<FreeFn>, *mut c_void);
        refresh_token = "Discord_Client_RefreshToken": fn(*mut Opaque, u64, DString, Option<TokenCb>, Option<FreeFn>, *mut c_void);
        update_token = "Discord_Client_UpdateToken": fn(*mut Opaque, i32, DString, Option<ResultCb>, Option<FreeFn>, *mut c_void);
        on_expiring = "Discord_Client_SetTokenExpirationCallback": fn(*mut Opaque, Option<VoidCb>, Option<FreeFn>, *mut c_void);
        connect = "Discord_Client_Connect": fn(*mut Opaque);
        disconnect = "Discord_Client_Disconnect": fn(*mut Opaque);
        on_status = "Discord_Client_SetStatusChangedCallback": fn(*mut Opaque, Option<StatusCb>, Option<FreeFn>, *mut c_void);
        on_rel_created = "Discord_Client_SetRelationshipCreatedCallback": fn(*mut Opaque, Option<RelCb>, Option<FreeFn>, *mut c_void);
        on_rel_deleted = "Discord_Client_SetRelationshipDeletedCallback": fn(*mut Opaque, Option<RelCb>, Option<FreeFn>, *mut c_void);
        on_user_updated = "Discord_Client_SetUserUpdatedCallback": fn(*mut Opaque, Option<UserCb>, Option<FreeFn>, *mut c_void);
        relationships = "Discord_Client_GetRelationships": fn(*mut Opaque, *mut Span);
        rel_drop = "Discord_RelationshipHandle_Drop": fn(*mut Opaque);
        rel_kind = "Discord_RelationshipHandle_DiscordRelationshipType": fn(*mut Opaque) -> i32;
        rel_user = "Discord_RelationshipHandle_User": fn(*mut Opaque, *mut Opaque) -> bool;
        user_drop = "Discord_UserHandle_Drop": fn(*mut Opaque);
        user_id = "Discord_UserHandle_Id": fn(*mut Opaque) -> u64;
        user_name = "Discord_UserHandle_DisplayName": fn(*mut Opaque, *mut DString);
        user_avatar = "Discord_UserHandle_AvatarUrl": fn(*mut Opaque, i32, i32, *mut DString);
        user_status = "Discord_UserHandle_Status": fn(*mut Opaque) -> i32;
        user_activity = "Discord_UserHandle_GameActivity": fn(*mut Opaque, *mut Opaque) -> bool;
        activity_drop = "Discord_Activity_Drop": fn(*mut Opaque);
        activity_details = "Discord_Activity_Details": fn(*mut Opaque, *mut DString) -> bool;
        activity_state = "Discord_Activity_State": fn(*mut Opaque, *mut DString) -> bool;
        activity_times = "Discord_Activity_Timestamps": fn(*mut Opaque, *mut Opaque) -> bool;
        times_drop = "Discord_ActivityTimestamps_Drop": fn(*mut Opaque);
        times_start = "Discord_ActivityTimestamps_Start": fn(*mut Opaque) -> u64;
        result_drop = "Discord_ClientResult_Drop": fn(*mut Opaque);
        result_ok = "Discord_ClientResult_Successful": fn(*mut Opaque) -> bool;
        result_type = "Discord_ClientResult_Type": fn(*mut Opaque) -> i32;
        result_code = "Discord_ClientResult_ErrorCode": fn(*mut Opaque) -> i32;
        result_status = "Discord_ClientResult_Status": fn(*mut Opaque) -> i32;
        result_error = "Discord_ClientResult_Error": fn(*mut Opaque, *mut DString);
    }

    #[link(name = "kernel32", kind = "raw-dylib")]
    extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
        fn LocalFree(mem: *mut c_void) -> *mut c_void;
    }

    #[repr(C)]
    struct Blob {
        size: u32,
        data: *mut u8,
    }

    #[link(name = "crypt32", kind = "raw-dylib")]
    extern "system" {
        fn CryptProtectData(input: *const Blob, description: *const u16, entropy: *const Blob, reserved: *mut c_void, prompt: *mut c_void, flags: u32, output: *mut Blob) -> i32;
        fn CryptUnprotectData(input: *const Blob, description: *mut *mut u16, entropy: *const Blob, reserved: *mut c_void, prompt: *mut c_void, flags: u32, output: *mut Blob) -> i32;
    }

    /// The SDK's dependencies are looked for beside it and in System32 only,
    /// never in the current directory.
    const LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR: u32 = 0x100;
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;
    /// Ties the encrypted tokens to this use: another program's DPAPI blob does not open with it.
    const ENTROPY: &[u8] = b"Claude Theft Auto launcher: Discord tokens v1";

    /// How many times a library load was tried (the tests check that none is
    /// tried when the file is not there).
    pub static LOADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// The address of an export, or null.
    ///
    /// # Safety
    /// `module` must be a live module handle.
    unsafe fn resolve(module: *mut c_void, name: &str) -> *mut c_void {
        let mut z = name.as_bytes().to_vec();
        z.push(0);
        GetProcAddress(module, z.as_ptr())
    }

    /// Loads a library by its full path; null when it is not an absolute
    /// path to a file, or when Windows refuses it.
    pub fn open(path: &Path) -> *mut c_void {
        if !path.is_absolute() || !path.is_file() {
            return std::ptr::null_mut();
        }
        LOADS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // Sound: the name is a NUL-terminated UTF-16 path that outlives the call, the
        // file handle must be null, and the flags restrict where dependencies are found.
        unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32) }
    }

    /// The names among [`SYMBOLS`] the library at `path` does not export, or
    /// an error when it does not load. Nothing in it is called.
    #[cfg(test)]
    pub fn missing(path: &Path) -> Result<Vec<&'static str>, String> {
        let m = open(path);
        if m.is_null() {
            return Err(format!("not loaded: {}", std::io::Error::last_os_error()));
        }
        // Sound: `m` is the handle just returned and freed only after the lookups.
        let out = SYMBOLS.iter().copied().filter(|n| unsafe { resolve(m, n) }.is_null()).collect();
        // Sound: the handle is ours and nothing taken from it is used after this.
        unsafe { FreeLibrary(m) };
        Ok(out)
    }

    /// The SDK, loaded once for the whole run and never freed, so that the
    /// function pointers stay valid for as long as the process lives.
    pub struct Library {
        pub api: Api,
    }

    impl Library {
        /// "major.minor.patch", as the SDK says it.
        pub fn version(&self) -> String {
            // Sound: these take no argument and return a number; the library is never freed.
            unsafe { format!("{}.{}.{}", (self.api.version_major)(), (self.api.version_minor)(), (self.api.version_patch)()) }
        }
    }

    static LOADED: OnceLock<&'static Library> = OnceLock::new();

    /// The SDK at `path`, loaded the first time; an error naming what failed.
    /// A file absent is not loaded at all, and is looked for again next time.
    pub fn library(path: &Path) -> Result<&'static Library, String> {
        static LOCK: Mutex<()> = Mutex::new(());
        let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(l) = LOADED.get() {
            return Ok(l);
        }
        let m = open(path);
        if m.is_null() {
            return Err("not loaded".into());
        }
        // Sound: `m` is a live handle that is kept for the rest of the process when this works.
        match unsafe { Api::load(m) } {
            Ok(api) => {
                let l: &'static Library = Box::leak(Box::new(Library { api }));
                let _ = LOADED.set(l);
                if let Some(dir) = path.parent() {
                    let _ = NOTES.set(dir.join("liaison.log"));
                }
                Ok(l)
            }
            Err(name) => {
                // Sound: nothing was taken from the library that is kept.
                unsafe { FreeLibrary(m) };
                Err(format!("missing {name}"))
            }
        }
    }

    fn api() -> Option<&'static Api> {
        LOADED.get().map(|l| &l.api)
    }

    /// A string borrowed by the SDK for one call.
    fn lend(s: &str) -> DString {
        DString { ptr: s.as_ptr() as *mut u8, size: s.len() }
    }

    /// Copies a string the SDK gave and frees its memory with `Discord_Free`.
    ///
    /// # Safety
    /// `s` must be a string the SDK handed over to the caller, not yet freed.
    unsafe fn take(api: &Api, s: DString) -> String {
        if s.ptr.is_null() {
            return String::new();
        }
        let out = String::from_utf8_lossy(std::slice::from_raw_parts(s.ptr, s.size)).into_owned();
        (api.free)(s.ptr.cast());
        out
    }

    /// Whether a callback's result says success; the result is dropped.
    ///
    /// # Safety
    /// `r` must be the result pointer a callback received, used only here.
    unsafe fn outcome(api: &Api, what: &str, r: *mut Opaque) -> bool {
        if r.is_null() {
            note(&format!("{what}: no result"));
            return false;
        }
        let ok = (api.result_ok)(r);
        if !ok {
            // The reason the SDK gives (its kind, its code, the HTTP status and a short
            // text): never the response body, which could hold a token.
            let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
            (api.result_error)(r, &mut s);
            let text = take(api, s);
            note(&format!("{what}: type={} code={} status={} error={text}", (api.result_type)(r), (api.result_code)(r), (api.result_status)(r)));
        }
        (api.result_drop)(r);
        ok
    }

    /// Where the reasons of failed steps are written: beside the SDK.
    static NOTES: OnceLock<std::path::PathBuf> = OnceLock::new();

    /// Appends one line to the linking journal; the file is kept small.
    fn note(line: &str) {
        use std::io::Write;
        let Some(p) = NOTES.get() else { return };
        if std::fs::metadata(p).is_ok_and(|m| m.len() > 64 * 1024) {
            let _ = std::fs::remove_file(p);
        }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            let _ = writeln!(f, "{t} {line}");
        }
    }

    /// A callback's user data: a sender of events to the SDK thread, boxed.
    fn user_data(tx: &Sender<Event>) -> *mut c_void {
        Box::into_raw(Box::new(tx.clone())).cast()
    }

    unsafe extern "C" fn free_user_data(p: *mut c_void) {
        if !p.is_null() {
            // Sound: every user data given to the SDK is a `Box<Sender<Event>>` from
            // `user_data`, and the SDK calls this once for it, after its last callback.
            drop(Box::from_raw(p.cast::<Sender<Event>>()));
        }
    }

    /// Sends an event from a callback.
    ///
    /// # Safety
    /// `ud` must be a user data made by `user_data` and not freed yet.
    unsafe fn tell(ud: *mut c_void, ev: Event) {
        if let Some(tx) = ud.cast::<Sender<Event>>().as_ref() {
            let _ = tx.send(ev);
        }
    }

    unsafe extern "C" fn on_authorized(result: *mut Opaque, code: DString, redirect: DString, ud: *mut c_void) {
        let Some(api) = api() else { return };
        // Sound: the result and both strings are this callback's to drop and free
        // (as `Client::Authorize` in discordpp.h does), and each is used once.
        let ok = outcome(api, "authorize", result);
        let (code, redirect) = (take(api, code), take(api, redirect));
        tell(ud, Event::Authorized((ok && !code.is_empty()).then_some((code, redirect))));
    }

    unsafe extern "C" fn on_granted(result: *mut Opaque, access: DString, refresh: DString, _kind: i32, expires_in: i32, scopes: DString, ud: *mut c_void) {
        let Some(api) = api() else { return };
        // Sound: as in `Client::GetToken` of discordpp.h, the result is dropped and the three
        // strings are freed by the callback; the token texts go only into the event.
        let ok = outcome(api, "token", result);
        let (access, refresh) = (take(api, access), take(api, refresh));
        let _ = take(api, scopes);
        tell(ud, Event::Granted((ok && !access.is_empty()).then_some(Granted { access, refresh, expires_in })));
    }

    unsafe extern "C" fn on_token_set(result: *mut Opaque, ud: *mut c_void) {
        let Some(api) = api() else { return };
        // Sound: the result is this callback's to drop (`Client::UpdateToken` in discordpp.h).
        let ok = outcome(api, "update_token", result);
        tell(ud, Event::TokenSet(ok));
    }

    unsafe extern "C" fn on_status(status: i32, _error: i32, _detail: i32, ud: *mut c_void) {
        if _error != 0 || status == CLIENT_DISCONNECTED {
            note(&format!("status: status={status} error={_error} detail={_detail}"));
        }
        let c = match status {
            CLIENT_READY => Conn::Ready,
            CLIENT_DISCONNECTED => Conn::Down,
            _ => Conn::Busy,
        };
        // Sound: plain numbers, and the user data registered with this callback.
        tell(ud, Event::Status(c));
    }

    unsafe extern "C" fn on_relationship(_user: u64, _discord: bool, ud: *mut c_void) {
        // Sound: plain numbers, and the user data registered with this callback.
        tell(ud, Event::Changed);
    }

    unsafe extern "C" fn on_user(_user: u64, ud: *mut c_void) {
        // Sound: a plain number, and the user data registered with this callback.
        tell(ud, Event::Changed);
    }

    unsafe extern "C" fn on_expiring(ud: *mut c_void) {
        // Sound: only the user data registered with this callback.
        tell(ud, Event::Expiring);
    }

    /// A PKCE challenge object, dropped when no longer needed.
    pub struct Challenge {
        api: &'static Api,
        inner: Opaque,
    }

    impl Drop for Challenge {
        fn drop(&mut self) {
            // Sound: the challenge was returned owned by `_Verifier_Challenge` and is dropped once.
            unsafe { (self.api.challenge_drop)(&mut self.inner) };
        }
    }

    /// The SDK's client, on the SDK thread only (it is neither `Send` nor
    /// `Sync`: its raw pointers keep it there).
    pub struct RealSdk {
        api: &'static Api,
        client: Box<Opaque>,
        tx: Sender<Event>,
        rx: Receiver<Event>,
    }

    impl RealSdk {
        /// A client with its callbacks set. `Discord_Client_Init` is the
        /// `Client()` constructor of discordpp.h.
        pub fn new(lib: &'static Library) -> Option<RealSdk> {
            let api = &lib.api;
            let (tx, rx) = mpsc::channel();
            let mut client = Box::new(Opaque::empty());
            // Sound: the client struct is ours, initialised by the SDK, dropped in `Drop`;
            // each callback gets its own boxed sender and the SDK's free function for it.
            unsafe {
                (api.client_init)(&mut *client);
                if client.opaque.is_null() {
                    return None;
                }
                (api.on_status)(&mut *client, Some(on_status), Some(free_user_data), user_data(&tx));
                (api.on_rel_created)(&mut *client, Some(on_relationship), Some(free_user_data), user_data(&tx));
                (api.on_rel_deleted)(&mut *client, Some(on_relationship), Some(free_user_data), user_data(&tx));
                (api.on_user_updated)(&mut *client, Some(on_user), Some(free_user_data), user_data(&tx));
                (api.on_expiring)(&mut *client, Some(on_expiring), Some(free_user_data), user_data(&tx));
            }
            Some(RealSdk { api, client, tx, rx })
        }

        fn c(&mut self) -> *mut Opaque {
            &mut *self.client
        }

        /// One relationship read into plain values; the handle is dropped.
        ///
        /// # Safety
        /// `h` must be an owned relationship handle from `GetRelationships`.
        unsafe fn read(&self, h: *mut Opaque) -> Option<RawUser> {
            let a = self.api;
            let kind = (a.rel_kind)(h);
            let mut user = Opaque::empty();
            let got = kind == 1 && (a.rel_user)(h, &mut user);
            (a.rel_drop)(h);
            if !got {
                return None;
            }
            let u = &mut user as *mut Opaque;
            let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
            (a.user_name)(u, &mut s);
            let name = take(a, s);
            let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
            (a.user_avatar)(u, AVATAR_PNG, AVATAR_PNG, &mut s);
            let avatar = take(a, s);
            let mut act = Opaque::empty();
            let activity = if (a.user_activity)(u, &mut act) {
                let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
                let details = (a.activity_details)(&mut act, &mut s).then(|| take(a, s));
                let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
                let state = (a.activity_state)(&mut act, &mut s).then(|| take(a, s));
                let mut times = Opaque::empty();
                let start = if (a.activity_times)(&mut act, &mut times) {
                    let t = (a.times_start)(&mut times);
                    (a.times_drop)(&mut times);
                    t
                } else {
                    0
                };
                (a.activity_drop)(&mut act);
                Some(RawActivity { details, state, start })
            } else {
                None
            };
            let raw = RawUser { kind, id: (a.user_id)(u), name, avatar, status: (a.user_status)(u), activity };
            (a.user_drop)(u);
            Some(raw)
        }
    }

    impl Drop for RealSdk {
        fn drop(&mut self) {
            // Sound: the client is dropped once, on the thread that made it; the SDK frees
            // the callbacks' user data with the functions it was given.
            unsafe { (self.api.client_drop)(&mut *self.client) };
        }
    }

    impl Sdk for RealSdk {
        type Challenge = Challenge;

        fn pkce(&mut self) -> Option<(Challenge, String)> {
            let a = self.api;
            let mut v = Opaque::empty();
            let mut ch = Opaque::empty();
            let mut s = DString { ptr: std::ptr::null_mut(), size: 0 };
            // Sound: the verifier is returned owned and dropped here after its challenge
            // (an owned copy) and its text (freed by `take`) were taken from it.
            let verifier = unsafe {
                (a.create_verifier)(self.c(), &mut v);
                if v.opaque.is_null() {
                    return None;
                }
                (a.verifier_challenge)(&mut v, &mut ch);
                (a.verifier_text)(&mut v, &mut s);
                let text = take(a, s);
                (a.verifier_drop)(&mut v);
                text
            };
            let challenge = Challenge { api: a, inner: ch };
            (!challenge.inner.opaque.is_null() && !verifier.is_empty()).then_some((challenge, verifier))
        }

        fn authorize(&mut self, app: u64, mut challenge: Challenge) {
            let a = self.api;
            let mut args = Opaque::empty();
            let mut scopes = DString { ptr: std::ptr::null_mut(), size: 0 };
            // Sound: the arguments object is made and dropped here; the scopes string the SDK
            // returned is kept until after `SetScopes` copied it, then freed; the challenge is
            // only read by `SetCodeChallenge` (discordpp.h passes a temporary's pointer) and
            // dropped with `challenge`; the callback's user data is freed by the SDK.
            unsafe {
                (a.args_init)(&mut args);
                (a.args_client_id)(&mut args, app);
                (a.presence_scopes)(&mut scopes);
                (a.args_scopes)(&mut args, scopes);
                if !scopes.ptr.is_null() {
                    (a.free)(scopes.ptr.cast());
                }
                (a.args_challenge)(&mut args, &mut challenge.inner);
                (a.authorize)(self.c(), &mut args, Some(on_authorized), Some(free_user_data), user_data(&self.tx));
                (a.args_drop)(&mut args);
            }
        }

        fn abort_authorize(&mut self) {
            // Sound: a call on the live client, on its thread.
            unsafe { (self.api.abort_authorize)(self.c()) };
        }

        fn get_token(&mut self, app: u64, code: &str, verifier: &str, redirect: &str) {
            // Sound: the three strings are borrowed for the call only (discordpp.h passes
            // pointers into its own std::string arguments); the user data is freed by the SDK.
            unsafe { (self.api.get_token)(self.c(), app, lend(code), lend(verifier), lend(redirect), Some(on_granted), Some(free_user_data), user_data(&self.tx)) };
        }

        fn refresh(&mut self, app: u64, refresh: &str) {
            // Sound: the token is borrowed for the call only; the user data is freed by the SDK.
            unsafe { (self.api.refresh_token)(self.c(), app, lend(refresh), Some(on_granted), Some(free_user_data), user_data(&self.tx)) };
        }

        fn update_token(&mut self, access: &str) {
            // Sound: the token is borrowed for the call only; the user data is freed by the SDK.
            unsafe { (self.api.update_token)(self.c(), TOKEN_BEARER, lend(access), Some(on_token_set), Some(free_user_data), user_data(&self.tx)) };
        }

        fn connect(&mut self) {
            // Sound: a call on the live client, on its thread.
            unsafe { (self.api.connect)(self.c()) };
        }

        fn disconnect(&mut self) {
            // Sound: a call on the live client, on its thread.
            unsafe { (self.api.disconnect)(self.c()) };
        }

        fn friends(&mut self) -> Vec<Friend> {
            let mut span = Span { ptr: std::ptr::null_mut(), size: 0 };
            // Sound: the span owns each handle, each read (and dropped) once by `read`; the
            // span's own memory is then freed with `Discord_Free`, as discordpp.h does.
            let raw = unsafe {
                (self.api.relationships)(self.c(), &mut span);
                let raw: Vec<RawUser> = (0..span.size).filter_map(|i| self.read(span.ptr.add(i))).collect();
                if !span.ptr.is_null() {
                    (self.api.free)(span.ptr.cast());
                }
                raw
            };
            map_users(raw)
        }

        fn pump(&mut self) -> Vec<Event> {
            // Sound: runs the callbacks queued for this process on this thread; each only
            // sends an event on a channel.
            unsafe { (self.api.run_callbacks)() };
            self.rx.try_iter().collect()
        }
    }

    // --- DPAPI ---

    fn entropy(of: &'static [u8]) -> Blob {
        Blob { size: of.len() as u32, data: of.as_ptr() as *mut u8 }
    }

    /// Takes a DPAPI output blob into a vector and frees it with `LocalFree`.
    ///
    /// # Safety
    /// `out` must be a blob DPAPI filled, not yet freed.
    unsafe fn take_blob(out: Blob) -> Vec<u8> {
        if out.data.is_null() {
            return Vec::new();
        }
        let v = std::slice::from_raw_parts(out.data, out.size as usize).to_vec();
        LocalFree(out.data.cast());
        v
    }

    /// The bytes encrypted for the current Windows user.
    pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        protect_as(plain, ENTROPY)
    }

    /// [`protect`] for another use, named by its own entropy.
    pub fn protect_as(plain: &[u8], of: &'static [u8]) -> Option<Vec<u8>> {
        let input = Blob { size: u32::try_from(plain.len()).ok()?, data: plain.as_ptr() as *mut u8 };
        let mut out = Blob { size: 0, data: std::ptr::null_mut() };
        // Sound: the input and entropy are only read during the call; the output is
        // allocated by DPAPI and freed by `take_blob` with LocalFree, as documented.
        unsafe {
            let ent = entropy(of);
            if CryptProtectData(&input, std::ptr::null(), &ent, std::ptr::null_mut(), std::ptr::null_mut(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) == 0 {
                return None;
            }
            Some(take_blob(out))
        }
    }

    /// The bytes [`protect`] encrypted, for the same Windows user only.
    pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
        unprotect_as(sealed, ENTROPY)
    }

    /// [`unprotect`] for what [`protect_as`] encrypted with the same entropy.
    pub fn unprotect_as(sealed: &[u8], of: &'static [u8]) -> Option<Vec<u8>> {
        let input = Blob { size: u32::try_from(sealed.len()).ok()?, data: sealed.as_ptr() as *mut u8 };
        let mut out = Blob { size: 0, data: std::ptr::null_mut() };
        // Sound: as in `protect`; the description is not asked for (null).
        unsafe {
            let ent = entropy(of);
            if CryptUnprotectData(&input, std::ptr::null_mut(), &ent, std::ptr::null_mut(), std::ptr::null_mut(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) == 0 {
                return None;
            }
            Some(take_blob(out))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// What the fake SDK was asked, in order, and what it will answer.
    #[derive(Default)]
    struct Log {
        calls: Vec<String>,
        events: Vec<Event>,
        friends: Vec<Friend>,
        friends_read: usize,
        made: usize,
    }

    type Shared = Rc<RefCell<Log>>;

    struct Fake(Shared);

    impl Sdk for Fake {
        type Challenge = String;
        fn pkce(&mut self) -> Option<(String, String)> {
            self.0.borrow_mut().calls.push("pkce".into());
            Some(("challenge-7".into(), "verifier-7".into()))
        }
        fn authorize(&mut self, app: u64, challenge: String) {
            self.0.borrow_mut().calls.push(format!("authorize {app} {challenge}"));
        }
        fn abort_authorize(&mut self) {
            self.0.borrow_mut().calls.push("abort".into());
        }
        fn get_token(&mut self, app: u64, code: &str, verifier: &str, redirect: &str) {
            self.0.borrow_mut().calls.push(format!("get_token {app} {code} {verifier} {redirect}"));
        }
        fn refresh(&mut self, app: u64, refresh: &str) {
            self.0.borrow_mut().calls.push(format!("refresh {app} {refresh}"));
        }
        fn update_token(&mut self, access: &str) {
            self.0.borrow_mut().calls.push(format!("update_token {access}"));
        }
        fn connect(&mut self) {
            self.0.borrow_mut().calls.push("connect".into());
        }
        fn disconnect(&mut self) {
            self.0.borrow_mut().calls.push("disconnect".into());
        }
        fn friends(&mut self) -> Vec<Friend> {
            let mut l = self.0.borrow_mut();
            l.friends_read += 1;
            l.friends.clone()
        }
        fn pump(&mut self) -> Vec<Event> {
            std::mem::take(&mut self.0.borrow_mut().events)
        }
    }

    /// Tokens kept in memory.
    #[derive(Clone, Default)]
    struct Mem(Rc<RefCell<Option<Tokens>>>, Rc<RefCell<bool>>);

    impl Store for Mem {
        fn load(&self) -> Option<Tokens> {
            self.0.borrow().clone()
        }
        fn save(&self, t: &Tokens) -> Result<(), String> {
            if *self.1.borrow() {
                return Err("disk full".into());
            }
            *self.0.borrow_mut() = Some(t.clone());
            Ok(())
        }
        fn delete(&self) {
            *self.0.borrow_mut() = None;
        }
        fn exists(&self) -> bool {
            self.0.borrow().is_some()
        }
    }

    const APP: u64 = 1_582_444_804_359_327_757;
    const DAY: u64 = 86_400;

    fn linker() -> (Shared, Mem, Linker<Fake, Mem>) {
        let log: Shared = Rc::default();
        let mem = Mem::default();
        let made = log.clone();
        let l = Linker::new(
            Box::new(move || {
                made.borrow_mut().made += 1;
                Some(Fake(made.clone()))
            }),
            mem.clone(),
            APP,
        );
        (log, mem, l)
    }

    fn at(ms: u64) -> Now {
        Now { ms, unix: 1_765_000_000 + ms / 1000 }
    }

    fn feed(l: &mut Linker<Fake, Mem>, log: &Shared, ev: Event, now: Now) {
        log.borrow_mut().events.push(ev);
        l.pump(now);
    }

    fn steps(l: &mut Linker<Fake, Mem>) -> Vec<String> {
        l.out.drain(..).filter(|m| m["type"] == "friends_link").map(|m| format!("{}{}", m["step"].as_str().unwrap(), m["error"].as_str().map(|e| format!(": {e}")).unwrap_or_default())).collect()
    }

    fn granted(access: &str, refresh: &str) -> Event {
        Event::Granted(Some(Granted { access: access.into(), refresh: refresh.into(), expires_in: 604_800 }))
    }

    fn link_fully(log: &Shared, l: &mut Linker<Fake, Mem>) {
        l.link();
        feed(l, log, Event::Authorized(Some(("code-1".into(), "http://127.0.0.1/callback".into()))), at(10));
        feed(l, log, granted("access-1", "refresh-1"), at(20));
        feed(l, log, Event::TokenSet(true), at(30));
    }

    #[test]
    fn linking_goes_through_its_steps_in_order_with_the_pkce_values_passed_through() {
        let (log, mem, mut l) = linker();
        l.link();
        assert_eq!(steps(&mut l), ["opening", "waiting"]);
        feed(&mut l, &log, Event::Authorized(Some(("code-1".into(), "http://127.0.0.1/callback".into()))), at(10));
        feed(&mut l, &log, granted("access-1", "refresh-1"), at(20));
        assert_eq!(mem.load(), Some(Tokens { access: "access-1".into(), refresh: "refresh-1".into(), expires_at: 1_765_000_000 + 604_800 }));
        assert_eq!(l.state(), State::Unavailable);
        feed(&mut l, &log, Event::TokenSet(true), at(30));
        assert_eq!(steps(&mut l), ["done"]);
        assert_eq!(
            log.borrow().calls,
            [
                "pkce".to_string(),
                format!("authorize {APP} challenge-7"),
                format!("get_token {APP} code-1 verifier-7 http://127.0.0.1/callback"),
                "update_token access-1".into(),
                "connect".into()
            ]
        );
        // Ready: the friends are read and the page told.
        log.borrow_mut().friends = vec![Friend { id: "9".into(), name: "Mathis".into(), online: true, ..Friend::default() }];
        feed(&mut l, &log, Event::Status(Conn::Ready), at(40));
        l.tick(at(40));
        let m = l.out.pop().unwrap();
        assert_eq!((m["type"].as_str(), m["state"].as_str(), m["items"][0]["name"].as_str()), (Some("friends"), Some("ok"), Some("Mathis")));
    }

    #[test]
    fn the_sdk_is_not_made_before_a_link_or_stored_tokens() {
        let (log, _mem, mut l) = linker();
        l.start(at(0));
        l.tick(at(0));
        l.pump(at(0));
        assert_eq!((log.borrow().made, log.borrow().calls.len(), l.active(), l.state()), (0, 0, false, State::Unlinked));
    }

    #[test]
    fn a_refused_authorization_or_a_failed_exchange_is_an_error_and_nothing_is_stored() {
        let (log, mem, mut l) = linker();
        l.link();
        feed(&mut l, &log, Event::Authorized(None), at(10));
        assert_eq!(steps(&mut l), ["opening", "waiting", &format!("error: {E_REFUSED}")]);
        assert_eq!((l.state(), l.active(), mem.exists()), (State::Unlinked, false, false));
        l.link();
        feed(&mut l, &log, Event::Authorized(Some(("c".into(), "r".into()))), at(30));
        feed(&mut l, &log, Event::Granted(None), at(40));
        assert_eq!(steps(&mut l), ["opening", "waiting", &format!("error: {E_TOKEN}")]);
        assert!(!mem.exists());
    }

    #[test]
    fn tokens_that_cannot_be_stored_end_the_linking() {
        let (log, mem, mut l) = linker();
        *mem.1.borrow_mut() = true;
        l.link();
        feed(&mut l, &log, Event::Authorized(Some(("c".into(), "r".into()))), at(10));
        feed(&mut l, &log, granted("a", "r"), at(20));
        assert_eq!(steps(&mut l).last().unwrap(), &format!("error: {E_SAVE}"));
        assert_eq!(l.state(), State::Unlinked);
        assert!(!log.borrow().calls.iter().any(|c| c.starts_with("update_token")));
    }

    #[test]
    fn a_second_link_while_waiting_only_says_waiting_and_once_linked_says_done() {
        let (log, _mem, mut l) = linker();
        l.link();
        l.link();
        assert_eq!(steps(&mut l), ["opening", "waiting", "waiting"]);
        assert_eq!(log.borrow().calls.iter().filter(|c| c.starts_with("authorize")).count(), 1);
        feed(&mut l, &log, Event::Authorized(Some(("c".into(), "r".into()))), at(10));
        feed(&mut l, &log, granted("a", "r"), at(20));
        feed(&mut l, &log, Event::TokenSet(true), at(30));
        steps(&mut l);
        l.link();
        assert_eq!(steps(&mut l), ["done"]);
    }

    #[test]
    fn stored_tokens_are_given_back_at_start_or_renewed_when_they_end_within_a_day() {
        // Far from their end: given to the client, then connect.
        let (log, mem, mut l) = linker();
        mem.save(&Tokens { access: "old-a".into(), refresh: "old-r".into(), expires_at: at(0).unix + 3 * DAY }).unwrap();
        l.start(at(0));
        feed(&mut l, &log, Event::TokenSet(true), at(10));
        assert_eq!(log.borrow().calls, ["update_token old-a", "connect"]);
        assert!(steps(&mut l).is_empty(), "no linking step told at start-up");
        // Near their end: renewed first, the new ones stored and used.
        let (log, mem, mut l) = linker();
        mem.save(&Tokens { access: "old-a".into(), refresh: "old-r".into(), expires_at: at(0).unix + 3600 }).unwrap();
        l.start(at(0));
        feed(&mut l, &log, granted("new-a", "new-r"), at(10));
        feed(&mut l, &log, Event::TokenSet(true), at(20));
        assert_eq!(log.borrow().calls, [format!("refresh {APP} old-r"), "update_token new-a".into(), "connect".into()]);
        assert_eq!(mem.load().unwrap().refresh, "new-r");
    }

    #[test]
    fn while_connected_the_token_is_renewed_a_day_before_its_end_and_when_the_sdk_says_so() {
        let (log, mem, mut l) = linker();
        link_fully(&log, &mut l);
        feed(&mut l, &log, Event::Status(Conn::Ready), at(40));
        let end = mem.load().unwrap().expires_at;
        let before = Now { ms: 1000, unix: end - REFRESH_AHEAD_S - 1 };
        l.tick(before);
        assert!(!log.borrow().calls.iter().any(|c| c.starts_with("refresh")));
        l.tick(Now { ms: 2000, unix: end - REFRESH_AHEAD_S });
        assert_eq!(log.borrow().calls.last().unwrap(), &format!("refresh {APP} refresh-1"));
        feed(&mut l, &log, granted("access-2", "refresh-2"), Now { ms: 2100, unix: end - REFRESH_AHEAD_S });
        feed(&mut l, &log, Event::TokenSet(true), Now { ms: 2200, unix: end - REFRESH_AHEAD_S });
        // Already connected: the new token only, no second connect.
        assert_eq!(log.borrow().calls.iter().filter(|c| *c == "connect").count(), 1);
        assert_eq!(mem.load().unwrap().access, "access-2");
        // The SDK's "about to expire" asks for a renewal at once.
        feed(&mut l, &log, Event::Expiring, Now { ms: 3000, unix: end });
        assert_eq!(log.borrow().calls.last().unwrap(), &format!("refresh {APP} refresh-2"));
    }

    #[test]
    fn a_failed_renewal_keeps_a_valid_token_and_otherwise_waits_and_tries_again() {
        let (log, mem, mut l) = linker();
        mem.save(&Tokens { access: "a".into(), refresh: "r".into(), expires_at: at(0).unix + 10 }).unwrap();
        l.start(at(0));
        feed(&mut l, &log, Event::Granted(None), at(100));
        assert_eq!(log.borrow().calls.last().unwrap(), "update_token a");
        // Expired: no token to use, so a wait.
        let (log, mem, mut l) = linker();
        mem.save(&Tokens { access: "a".into(), refresh: "r".into(), expires_at: at(0).unix - 10 }).unwrap();
        l.start(at(0));
        feed(&mut l, &log, Event::Granted(None), at(100));
        assert_eq!(l.state(), State::Unavailable);
        l.tick(at(100 + RETRY_MS - 1));
        assert_eq!(log.borrow().calls.iter().filter(|c| c.starts_with("refresh")).count(), 1);
        l.tick(at(100 + RETRY_MS));
        assert_eq!(log.borrow().calls.iter().filter(|c| c.starts_with("refresh")).count(), 2);
    }

    #[test]
    fn unlinking_disconnects_and_deletes_the_tokens() {
        let (log, mem, mut l) = linker();
        link_fully(&log, &mut l);
        assert!(mem.exists());
        l.unlink();
        assert_eq!(log.borrow().calls.last().unwrap(), "disconnect");
        assert_eq!((mem.exists(), l.state(), l.active()), (false, State::Unlinked, false));
        // Unlinking while the player is still in Discord's page stops that too.
        let (log, _mem, mut l) = linker();
        l.link();
        l.unlink();
        assert_eq!(&log.borrow().calls[2..], ["abort", "disconnect"]);
    }

    #[test]
    fn friends_messages_are_coalesced_to_one_every_two_seconds() {
        let (log, _mem, mut l) = linker();
        link_fully(&log, &mut l);
        feed(&mut l, &log, Event::Status(Conn::Ready), at(100));
        l.out.clear();
        let mut sent = Vec::new();
        for t in (100..7000).step_by(100) {
            feed(&mut l, &log, Event::Changed, at(t));
            l.tick(at(t));
            if l.out.drain(..).any(|m| m["type"] == "friends") {
                sent.push(t);
            }
        }
        assert_eq!(sent, [100, 2100, 4100, 6100]);
        // The friends are read only when a message goes, not at every change.
        assert_eq!(log.borrow().friends_read, 4);
        // The changes after the last message are sent once the two seconds passed; then nothing.
        l.tick(at(8099));
        assert!(l.out.is_empty());
        l.tick(at(8100));
        assert_eq!(l.out.drain(..).count(), 1);
        l.tick(at(20_000));
        assert!(l.out.is_empty());
    }

    #[test]
    fn a_lost_connection_says_unavailable_and_connects_again_later() {
        let (log, _mem, mut l) = linker();
        link_fully(&log, &mut l);
        feed(&mut l, &log, Event::Status(Conn::Ready), at(100));
        assert_eq!(l.state(), State::Ok);
        feed(&mut l, &log, Event::Status(Conn::Down), at(200));
        assert_eq!((l.state(), l.friends().len()), (State::Unavailable, 0));
        l.tick(at(200 + RETRY_MS));
        assert_eq!(log.borrow().calls.last().unwrap(), "update_token access-1");
    }

    #[test]
    fn the_snapshot_maps_friends_only_their_status_and_our_activity_in_seconds() {
        let user = |kind, id, status, activity| RawUser { kind, id, name: format!("u{id}"), avatar: format!("https://cdn.discordapp.com/avatars/{id}/a.png"), status, activity };
        let act = |start| Some(RawActivity { details: Some("En jeu · Larp · Series X".into()), state: Some("12/55 succès".into()), start });
        let raw = vec![
            user(1, 1, 0, act(1_765_800_000_123)),
            user(1, 2, 3, None),
            user(1, 3, 4, act(1_765_800_000)),
            user(1, 4, 6, act(0)),
            user(1, 5, 1, act(1_765_800_000_000)),
            user(1, 6, 5, None),
            user(1, 7, 7, None),
            // Blocked, pending, implicit and suggested people are not friends.
            user(2, 8, 0, None),
            user(3, 9, 0, None),
            user(4, 10, 0, None),
            user(5, 11, 0, None),
            user(6, 12, 0, None),
        ];
        let f = map_users(raw);
        assert_eq!(f.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["1", "2", "3", "4", "5", "6", "7"]);
        assert_eq!(f.iter().map(|f| f.online).collect::<Vec<_>>(), [true, true, true, true, false, false, false]);
        assert_eq!(f[0].activity.as_ref().unwrap().start, Some(1_765_800_000));
        assert_eq!(f[2].activity.as_ref().unwrap().start, Some(1_765_800_000), "seconds kept as they are");
        assert_eq!(f[3].activity.as_ref().unwrap().start, None);
        assert_eq!((f[1].activity.as_ref(), f[0].last_seen), (None, None));
        assert_eq!(f[0].avatar.as_deref(), Some("https://cdn.discordapp.com/avatars/1/a.png"));
        // Read by the panel as it reads any friend.
        let i = friends::item(&f[0]);
        assert_eq!((i.playing, i.since, i.achievements, i.achievements_total), (true, Some(1_765_800_000), Some(12), Some(55)));
        assert!(!friends::item(&f[4]).playing, "offline, an activity is not believed");
        assert_eq!(map_users(vec![RawUser { avatar: String::new(), ..user(1, 1, 0, None) }])[0].avatar, None);
    }

    #[test]
    fn the_tokens_go_through_dpapi_and_come_back_and_unlinking_deletes_the_file() {
        let root = std::env::temp_dir().join(format!("cta-dpapi-{}", std::process::id()));
        let store = FileStore::new(&root);
        let t = Tokens { access: "a-secret-access".into(), refresh: "a-secret-refresh".into(), expires_at: 42 };
        store.save(&t).unwrap();
        let on_disk = std::fs::read(&store.path).unwrap();
        assert!(!on_disk.windows(8).any(|w| w == b"a-secret"), "the file holds no token in the clear");
        assert_eq!(store.load(), Some(t.clone()));
        assert!(!format!("{t:?}").contains("secret"), "Debug never shows a token");
        // Another blob, or a damaged one, does not open.
        let mut bad = on_disk.clone();
        let n = bad.len() - 1;
        bad[n] ^= 0xff;
        std::fs::write(&store.path, &bad).unwrap();
        assert_eq!(store.load(), None);
        store.delete();
        assert!(!store.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn without_the_dll_nothing_is_loaded_and_linking_says_it_is_not_installed() {
        let root = std::env::temp_dir().join(format!("cta-nodll-{}", std::process::id()));
        let before = ffi::LOADS.load(std::sync::atomic::Ordering::SeqCst);
        assert!(ffi::library(&dll_path(&root)).is_err());
        assert!(ffi::open(Path::new("discord_partner_sdk.dll")).is_null(), "a bare name is never loaded");
        assert_eq!(ffi::LOADS.load(std::sync::atomic::Ordering::SeqCst), before);
        // With the activity on and no SDK the thread does not start; the panel says unlinked.
        let mut h = Hub::new();
        let mut spawned = 0;
        h.apply(true, false, APP, &mut |_| {
            spawned += 1;
            None
        });
        assert_eq!((spawned, h.tx.is_none()), (0, true));
        assert_eq!(friends::message(true, &*h.snap.lock().unwrap())["state"], "unlinked");
        assert_eq!(step("error", Some(E_MISSING)), json!({"type": "friends_link", "step": "error", "error": "Le fichier de Discord pour le panneau Amis (discord_partner_sdk.dll) manque et n'a pas pu être récupéré. L'activité Discord marche sans lui."}));
    }

    #[test]
    fn with_the_activity_off_the_sdk_thread_is_not_even_started_and_turning_it_off_stops_it() {
        let mut h = Hub::new();
        let mut spawned = 0;
        let (tx, rx) = mpsc::channel();
        let mut spawn = |_: Arc<Mutex<Snap>>| {
            spawned += 1;
            Some(tx.clone())
        };
        h.apply(false, true, APP, &mut spawn);
        assert!(h.tx.is_none());
        h.apply(true, true, APP, &mut spawn);
        h.apply(true, true, APP, &mut spawn);
        assert!(h.tx.is_some());
        // Answer the stop at once, as the thread does.
        let quit = std::thread::spawn(move || matches!(rx.recv(), Ok(Cmd::Quit(done)) if done.send(()).is_ok()));
        h.apply(false, true, APP, &mut spawn);
        assert!(quit.join().unwrap());
        assert!(h.tx.is_none());
        assert_eq!(spawned, 1);
    }

    #[test]
    fn start_times_are_read_in_milliseconds_or_seconds() {
        assert_eq!(seconds(0), None);
        assert_eq!(seconds(1_765_800_000_999), Some(1_765_800_000));
        assert_eq!(seconds(1_765_800_000), Some(1_765_800_000));
    }

    /// Loads the real SDK only to check that every function this module uses
    /// is exported; nothing in it is called. Run with
    /// `CTA_TEST_DISCORD_SDK=<path to discord_partner_sdk.dll> cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn every_function_used_is_exported_by_the_real_sdk() {
        let path = std::env::var_os("CTA_TEST_DISCORD_SDK").map(PathBuf::from).expect("CTA_TEST_DISCORD_SDK names the DLL");
        let missing = ffi::missing(&path).expect("the DLL loads");
        assert!(missing.is_empty(), "missing: {missing:?}");
        println!("{} functions resolved", ffi::SYMBOLS.len());
    }
}
