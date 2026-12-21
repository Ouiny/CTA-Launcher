//! The Benchmark page's figures: what an engine's play log says of a run (its
//! frame rate in the game, the pictures frame generation showed, the longest
//! gaps between them, the work per frame and the settings in force), kept in a
//! history beside the launcher's other files, and the timed benchmark the page
//! asks for. Every engine writes the same periodic line (about every five
//! seconds) whatever its module's name:
//! `37.5 fps, 26.7 ms/frame (3.1 ms preparing: ...), 8531 draws/frame; ...`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

/// An engine the benchmark reads: its id (the page's), its log under the
/// game's folder, and whether that log is a script's that names the engine's
/// own log on a `Log: <path>` line (VIctory Bogdy's). Another engine is one
/// more line here.
pub struct Engine {
    pub id: &'static str,
    pub log: &'static str,
    pub names_its_log: bool,
}

pub const ENGINES: &[Engine] = &[
    Engine { id: "larp", log: r"larp\logs\play.log", names_its_log: false },
    Engine { id: "vodka", log: r"vodka\logs\play.log", names_its_log: false },
    Engine { id: "bogdy", log: r"bogdy\logs\play.log", names_its_log: true },
    Engine { id: "mandy", log: r"mandy\logs\play.log", names_its_log: false },
];

/// A frame line with fewer draws than this is a menu or a loading screen.
/// The same rule as the run summary's (`session.rs`).
const IN_GAME_DRAWS: u64 = 1500;
/// The runs kept in the history for each engine.
const KEEP: usize = 20;
/// The durations a timed benchmark may last, in minutes.
pub const MINUTES: [u64; 3] = [2, 5, 10];

// --- Reading a log ---

/// One frame line, with what frame generation said since the line before.
#[derive(Clone, Debug, Default)]
struct Sample {
    t: f64,
    fps: f64,
    prep: f64,
    draws: u64,
    shown: Vec<f64>,
    gap: Option<f64>,
    over50: Option<u64>,
    over100: Option<u64>,
    /// The generator a frame generation line named and whether it generated.
    gen: Option<(String, bool)>,
}

/// The settings in force, as far as the log tells them.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Setup {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub console: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upscaler: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// `off`, or the generator (`fsr`, `xess`, `dlss`, `mvfg`, `on` when unnamed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fg_factor: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rt: Option<bool>,
}

/// One start of the game in a log: its lines read, nothing summed yet.
#[derive(Default)]
struct Raw {
    start: Option<(f64, String)>,
    samples: Vec<Sample>,
    pending: Sample,
    setup: Setup,
    /// What the log said of frame generation at the start: the generator (or `off`) and its factor.
    fg_hint: Option<(String, Option<u32>)>,
    console_said: bool,
    mode_said: bool,
    last_fg_t: Option<f64>,
}

struct Patterns {
    fps: regex::Regex,
    shown: regex::Regex,
    longest: regex::Regex,
    xess: regex::Regex,
    mandy: regex::Regex,
    mandy_off: regex::Regex,
    console: regex::Regex,
    xbox: regex::Regex,
    output: regex::Regex,
    upscale: regex::Regex,
    upscaler: regex::Regex,
    fg_start: regex::Regex,
    fg_on: regex::Regex,
    xess_mult: regex::Regex,
    bogdy_out: regex::Regex,
}

fn pat() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let r = |s: &str| regex::Regex::new(s).unwrap();
        Patterns {
            fps: r(r"(\d+(?:\.\d+)?) fps, \d+(?:\.\d+)? ms/frame \((\d+(?:\.\d+)?) ms preparing.*?(\d+) draws/frame"),
            shown: r(r"frame generation shown: (\d+(?:\.\d+)?) pictures/s"),
            longest: r(r"longest (\d+(?:\.\d+)?)"),
            xess: r(r"(\d+(?:\.\d+)?) presents a second, (\d+(?:\.\d+)?) pictures shown; between presents longest (\d+(?:\.\d+)?) ms, (\d+) over 50 ms, (\d+) over 100 ms"),
            mandy: r(r"frame generation (\w+) (\d)x: \d+ title frames, .*?presented (\d+) generated and (\d+) title pictures"),
            mandy_off: r(r"frame generation off: \d+ title frames"),
            console: r(r"--console (series-[sx])\b"),
            xbox: r(r"Xbox Series ([SX])\b"),
            output: r(r"the title's output size this run: (\d+x\d+)"),
            upscale: r(r"max_render=(\d+x\d+) max_upscale=(\d+x\d+)"),
            upscaler: r(r#"context upscaler="(\w+)""#),
            fg_start: r(r"frame generation by (\w+) at the start, \d+ generated to each frame \((\d)x\)"),
            fg_on: r(r"(\w+) frame generation: on, \d+ generated to each frame of the title \((\d)x\)"),
            xess_mult: r(r"XeSS frame generation: its swap chain presents .*?multiplier=(\d)"),
            bogdy_out: r(r"^Output size (\d+x\d+)"),
        }
    })
}

/// A line without the colours some engines write it with, nor the stream a launcher named it by.
fn plain(line: &str) -> std::borrow::Cow<'_, str> {
    let line = line.trim_end_matches('\r');
    let line = line.strip_prefix("[stderr] ").or_else(|| line.strip_prefix("[stdout] ")).unwrap_or(line);
    if !line.contains('\x1b') {
        return std::borrow::Cow::Borrowed(line);
    }
    static ANSI: OnceLock<regex::Regex> = OnceLock::new();
    let re = ANSI.get_or_init(|| regex::Regex::new("\x1b\\[[0-9;]*[A-Za-z]").unwrap());
    std::borrow::Cow::Owned(re.replace_all(line, "").into_owned())
}

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The time a line starts with (`2026-12-20T17:07:17.720793Z`), in seconds since 1970, and the same to the second.
fn stamp(line: &str) -> Option<(f64, String)> {
    let b = line.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let n = |a: usize, z: usize| line.get(a..z)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, s) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let mut frac = 0.0;
    if b.get(19) == Some(&b'.') {
        let end = line[20..].find(|c: char| !c.is_ascii_digit()).map_or(line.len(), |i| i + 20);
        frac = format!("0.{}", &line[20..end]).parse().unwrap_or(0.0);
    }
    let t = (days(y, mo, d) * 86_400 + h * 3600 + mi * 60 + s) as f64 + frac;
    Some((t, format!("{}Z", &line[..19])))
}

/// Where a new start of the game begins: a launcher's own line for an action
/// (`[launcher] Play • ...`), or an engine's build line once the start before
/// it has frame lines.
fn starts(raw: &Raw, line: &str) -> bool {
    if line.starts_with("[launcher] ") {
        return line.contains(" • ");
    }
    let banner = (line.starts_with("larp ") && line.contains(" build ")) || [": vodka build ", ": bogdy build ", ": leonida build "].iter().any(|b| line.contains(b));
    banner && !raw.samples.is_empty()
}

/// The `key=value` pairs of an engine's line telling its settings file (`... options set: a=b, c=d`).
fn options(raw: &mut Raw, list: &str) {
    for pair in list.split(", ") {
        let Some((k, v)) = pair.split_once('=') else { continue };
        let v = v.trim().to_lowercase();
        match k.trim() {
            "upscaler" if v != "default" => raw.setup.upscaler = Some(v),
            "upscaler_mode" if v != "default" => {
                raw.setup.mode = Some(v);
                raw.mode_said = true;
            }
            "frame_generation" if v == "off" => raw.fg_hint = Some(("off".into(), None)),
            "frame_generation" if v != "default" => {
                let factor = v.trim_end_matches('x').parse().ok();
                let gen = raw.fg_hint.as_ref().map(|h| h.0.clone()).filter(|g| g != "off").unwrap_or_else(|| "on".into());
                raw.fg_hint = Some((gen, factor));
            }
            "frame_generator" if v != "default" => {
                let factor = raw.fg_hint.as_ref().and_then(|h| h.1);
                raw.fg_hint = Some((if v == "xefg" { "xess".into() } else { v }, factor));
            }
            "resolution" if v.contains('x') && raw.setup.output.is_none() => raw.setup.output = Some(v),
            _ => {}
        }
    }
}

fn line_into(raw: &mut Raw, line: &str) {
    let p = pat();
    let t = stamp(line);
    if let Some((s, iso)) = &t {
        if raw.start.is_none() {
            raw.start = Some((*s, iso.clone()));
        }
    }
    let now = t.as_ref().map(|x| x.0);
    if line.contains(" fps, ") && line.contains(" draws/frame") {
        if let Some(c) = p.fps.captures(line) {
            let mut s = std::mem::take(&mut raw.pending);
            s.t = now.unwrap_or_else(|| raw.samples.last().map_or(0.0, |l| l.t + 5.0));
            s.fps = c[1].parse().unwrap_or(0.0);
            s.prep = c[2].parse().unwrap_or(0.0);
            s.draws = c[3].parse().unwrap_or(0);
            raw.samples.push(s);
        }
        return;
    }
    if line.contains("frame generation") {
        let pend = &mut raw.pending;
        if let Some(c) = p.shown.captures(line) {
            pend.shown.extend(c[1].parse::<f64>().ok());
            if let Some(l) = line.split("between shown pictures").nth(1).and_then(|r| p.longest.captures(r)) {
                let g: f64 = l[1].parse().unwrap_or(0.0);
                pend.gap = Some(pend.gap.map_or(g, |x| x.max(g)));
            }
            pend.gen = Some((String::new(), true));
            return;
        }
        if let Some(c) = p.xess.captures(line) {
            let (presents, pictures): (f64, f64) = (c[1].parse().unwrap_or(0.0), c[2].parse().unwrap_or(0.0));
            pend.shown.push(pictures);
            let g: f64 = c[3].parse().unwrap_or(0.0);
            pend.gap = Some(pend.gap.map_or(g, |x| x.max(g)));
            pend.over50 = Some(pend.over50.unwrap_or(0) + c[4].parse::<u64>().unwrap_or(0));
            pend.over100 = Some(pend.over100.unwrap_or(0) + c[5].parse::<u64>().unwrap_or(0));
            pend.gen = Some(("xess".into(), pictures > presents * 1.25));
            return;
        }
        if let Some(c) = p.mandy.captures(line) {
            // Counts since its line before: pictures a second over the time between the two.
            let dt = match (now, raw.last_fg_t) {
                (Some(a), Some(b)) if a > b && a - b < 30.0 => a - b,
                _ => 5.0,
            };
            raw.last_fg_t = now;
            let n = c[3].parse::<f64>().unwrap_or(0.0) + c[4].parse::<f64>().unwrap_or(0.0);
            let pend = &mut raw.pending;
            pend.shown.push(n / dt);
            pend.gen = Some((c[1].to_lowercase(), true));
            if raw.fg_hint.as_ref().map_or(true, |h| h.1.is_none() || h.0 == "off") {
                raw.fg_hint = Some((c[1].to_lowercase(), c[2].parse().ok()));
            }
            return;
        }
        if p.mandy_off.is_match(line) {
            raw.last_fg_t = now;
            pend.gen = Some(("off".into(), false));
            return;
        }
        if let Some(c) = p.fg_start.captures(line) {
            raw.fg_hint = Some((c[1].to_lowercase(), c[2].parse().ok()));
        } else if let Some(c) = p.fg_on.captures(line) {
            raw.fg_hint = Some((c[1].to_lowercase(), c[2].parse().ok()));
        } else if let Some(c) = p.xess_mult.captures(line) {
            raw.fg_hint = Some(("xess".into(), c[1].parse().ok()));
        } else if line.contains("frame generation off at the start") || line.contains("XeSS frame generation: not started") {
            // What the engine made of the settings file, which said otherwise.
            raw.fg_hint = Some(("off".into(), None));
        }
        return;
    }
    if let Some(c) = p.console.captures(line) {
        raw.setup.console = Some(c[1].to_string());
        raw.console_said = true;
    } else if !raw.console_said && line.contains("Xbox Series") {
        if let Some(c) = p.xbox.captures(line) {
            raw.setup.console = Some(format!("series-{}", c[1].to_lowercase()));
        }
    }
    if let Some(i) = line.find("options set: ") {
        let list = line[i + 13..].to_string();
        options(raw, &list);
    }
    if let Some(c) = p.output.captures(line) {
        raw.setup.output = Some(c[1].to_string());
    } else if let Some(c) = p.bogdy_out.captures(line) {
        raw.setup.output = Some(c[1].to_string());
    }
    if line.contains("max_render=") {
        if let Some(c) = p.upscale.captures(line) {
            raw.setup.render = Some(c[1].to_string());
            if raw.setup.output.is_none() {
                raw.setup.output = Some(c[2].to_string());
            }
        }
        if let Some(c) = p.upscaler.captures(line) {
            raw.setup.upscaler = Some(c[1].to_lowercase());
        }
    }
    if line.contains("host ray tracing: on") {
        raw.setup.rt = Some(true);
    } else if line.contains("host ray tracing: off") {
        raw.setup.rt = Some(false);
    }
}

/// Every start of the game a log holds, in order.
fn parse(text: &str) -> Vec<Raw> {
    let mut runs = vec![Raw::default()];
    for line in text.lines() {
        let line = plain(line);
        if starts(runs.last().unwrap(), &line) {
            runs.push(Raw::default());
        }
        line_into(runs.last_mut().unwrap(), &line);
    }
    runs
}

// --- A run summed ---

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Fps {
    pub median: f64,
    pub mean: f64,
    pub low10: f64,
    pub worst: f64,
}

/// One run as the page compares it. `kind` is `bench` (the timed benchmark)
/// or `session` (a game played); `seconds` the time in the game measured;
/// `planned` and `complete` a benchmark's asked duration and whether the
/// game lasted it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Run {
    pub id: String,
    pub engine: String,
    pub kind: String,
    pub at: String,
    pub seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complete: Option<bool>,
    pub samples: usize,
    pub fps: Fps,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over50: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over100: Option<u64>,
    pub cpu_ms: f64,
    pub draws: u64,
    #[serde(default)]
    pub setup: Setup,
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// The upscaler's mode by how much smaller the picture is drawn than shown.
fn mode_of(output: &str, render: &str) -> Option<String> {
    let w = |s: &str| s.split('x').next()?.parse::<f64>().ok().filter(|w| *w > 0.0);
    let r = w(output)? / w(render)?;
    Some(
        match r {
            r if r < 1.15 => "native",
            r if r < 1.6 => "quality",
            r if r < 1.85 => "balanced",
            r if r < 2.5 => "performance",
            _ => "ultra_performance",
        }
        .into(),
    )
}

/// A start of the game summed: its frame lines in the game only, from the
/// first of them for `window` seconds when given. None without one in the game.
fn summarize(raw: &Raw, engine: &str, window: Option<u64>) -> Option<Run> {
    let mut game: Vec<(usize, &Sample)> = raw.samples.iter().enumerate().filter(|(_, s)| s.draws >= IN_GAME_DRAWS).collect();
    let t0 = game.first()?.1.t;
    if let Some(w) = window {
        game.retain(|(_, s)| s.t <= t0 + w as f64 + 0.5);
    }
    // The time in the game: each line's interval since the line before (five seconds for the first, ten at most).
    let secs: f64 = game.iter().map(|(i, s)| if *i == 0 { 5.0 } else { (s.t - raw.samples[i - 1].t).clamp(0.0, 10.0) }).sum();
    let mut fps: Vec<f64> = game.iter().map(|(_, s)| s.fps).collect();
    let mean = fps.iter().sum::<f64>() / fps.len() as f64;
    let med = median(&mut fps);
    let tenth = fps.len().div_ceil(10);
    let low10 = fps[..tenth].iter().sum::<f64>() / tenth as f64;
    let shown: Vec<f64> = game.iter().flat_map(|(_, s)| s.shown.iter().copied()).collect();
    let shown_mean = (!shown.is_empty()).then(|| shown.iter().sum::<f64>() / shown.len() as f64);
    let seen = game.iter().filter_map(|(_, s)| s.gen.clone()).last();
    let mut setup = raw.setup.clone();
    let hint = raw.fg_hint.clone();
    // Frame generation as the game showed it, else as the start said it.
    let fg_on = match (shown_mean, &seen) {
        (Some(m), _) => m > med * 1.25,
        (None, Some((_, on))) => *on,
        (None, None) => hint.as_ref().is_some_and(|h| h.0 != "off"),
    };
    if fg_on {
        let named = seen.as_ref().map(|s| s.0.clone()).filter(|g| !g.is_empty() && g != "off");
        let gen = named.or_else(|| hint.as_ref().map(|h| h.0.clone()).filter(|g| g != "off")).unwrap_or_else(|| "on".into());
        let factor = hint.as_ref().and_then(|h| h.1).or_else(|| shown_mean.map(|m| ((m / med).round() as u32).clamp(2, 6)));
        setup.fg = Some(gen);
        setup.fg_factor = factor;
    } else if shown_mean.is_some() || seen.is_some() || hint.is_some() {
        setup.fg = Some("off".into());
    }
    if !raw.mode_said || setup.mode.is_none() {
        if let (Some(o), Some(r)) = (&setup.output, &setup.render) {
            setup.mode = mode_of(o, r);
        }
    }
    let gap = game.iter().filter_map(|(_, s)| s.gap).reduce(f64::max);
    let sum = |f: fn(&Sample) -> Option<u64>| game.iter().filter_map(|(_, s)| f(s)).reduce(|a, b| a + b);
    let mut draws: Vec<f64> = game.iter().map(|(_, s)| s.draws as f64).collect();
    let last = game.last()?.1.t;
    let (start, iso) = raw.start.clone().unwrap_or((t0, String::new()));
    let id = format!("{engine}-{}", iso.chars().filter(char::is_ascii_digit).collect::<String>());
    let _ = start;
    Some(Run {
        id,
        engine: engine.to_string(),
        kind: if window.is_some() { "bench" } else { "session" }.into(),
        at: iso,
        seconds: secs.round() as u64,
        planned: window,
        complete: window.map(|w| last >= t0 + w as f64 - 6.0),
        samples: game.len(),
        fps: Fps { median: round1(med), mean: round1(mean), low10: round1(low10), worst: round1(fps[0]) },
        shown: shown_mean.filter(|_| fg_on).map(round1),
        gap: gap.map(round1),
        over50: sum(|s| s.over50),
        over100: sum(|s| s.over100),
        cpu_ms: round1(game.iter().map(|(_, s)| s.prep).sum::<f64>() / game.len() as f64),
        draws: median(&mut draws).round() as u64,
        setup,
    })
}

/// The last start of the game in `text` that reached the game, summed.
pub fn last_run(text: &str, engine: &str, window: Option<u64>) -> Option<Run> {
    parse(text).iter().rev().find_map(|r| summarize(r, engine, window))
}

/// Every start of the game in `text` that reached the game, summed.
pub fn runs(text: &str, engine: &str) -> Vec<Run> {
    parse(text).iter().filter_map(|r| summarize(r, engine, None)).collect()
}

// --- The engines' logs ---

fn engine(id: &str) -> Option<&'static Engine> {
    ENGINES.iter().find(|e| e.id == id)
}

fn modified(p: &Path) -> Option<SystemTime> {
    p.metadata().ok()?.modified().ok()
}

fn read(p: &Path) -> String {
    fs::read(p).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// What a log tells of a run: itself, and for a script's log the engine's own
/// log it names (beside it) after it.
fn text_of(e: &Engine, log: &Path) -> String {
    let mut text = read(log);
    if e.names_its_log {
        let named = text.lines().find_map(|l| l.trim().strip_prefix("Log: ").map(|p| PathBuf::from(p.trim())));
        // Only a file of the same folder, whatever the script wrote.
        let own = named.and_then(|p| p.file_name().map(|n| log.with_file_name(n))).filter(|p| p.is_file());
        if let Some(own) = own {
            text.push('\n');
            text.push_str(&read(&own));
        }
    }
    text
}

/// An engine's log of the run now (`play.log`) and the ones kept before it (`play.1.log` to `play.4.log`).
fn logs_of(root: &Path, e: &Engine) -> Vec<PathBuf> {
    let now = root.join(e.log);
    let mut all = vec![now.clone()];
    if let (Some(dir), Some(stem)) = (now.parent(), now.file_stem().and_then(|s| s.to_str())) {
        all.extend((1..=4).map(|n| dir.join(format!("{stem}.{n}.log"))));
    }
    all.into_iter().filter(|p| p.is_file()).collect()
}

// --- The history ---

fn history_path(root: &Path) -> PathBuf {
    crate::backend::store_dir(root).join("bench.json")
}

fn read_history(root: &Path) -> Option<Vec<Run>> {
    let v: Value = serde_json::from_slice(&fs::read(history_path(root)).ok()?).ok()?;
    Some(v["runs"].as_array().map(|a| a.iter().filter_map(|r| serde_json::from_value(r.clone()).ok()).collect()).unwrap_or_default())
}

fn write_history(root: &Path, runs: &[Run]) {
    let path = history_path(root);
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, json!({"version": 1, "runs": runs}).to_string()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

/// `add` put into `runs`: one entry per run (a benchmark replaces the same
/// run told as a session), the newest first, `KEEP` of each engine at most.
fn merge(mut runs: Vec<Run>, add: Vec<Run>) -> Vec<Run> {
    for r in add {
        match runs.iter().position(|x| x.id == r.id) {
            Some(i) if runs[i].kind == "bench" && r.kind != "bench" => {}
            Some(i) => runs[i] = r,
            None => runs.push(r),
        }
    }
    runs.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    let mut count = std::collections::HashMap::<String, usize>::new();
    runs.retain(|r| {
        let n = count.entry(r.engine.clone()).or_default();
        *n += 1;
        *n <= KEEP
    });
    runs
}

/// The runs kept. The first time, the runs the engines' logs still hold are read into it.
pub fn history(root: &Path) -> Vec<Run> {
    if let Some(runs) = read_history(root) {
        return runs;
    }
    let found: Vec<Run> = ENGINES.iter().flat_map(|e| logs_of(root, e).into_iter().flat_map(move |p| runs(&text_of(e, &p), e.id))).collect();
    let runs = merge(Vec::new(), found);
    write_history(root, &runs);
    runs
}

fn add(root: &Path, run: Run) -> Vec<Run> {
    let runs = merge(history(root), vec![run]);
    write_history(root, &runs);
    runs
}

// --- The timed benchmark, and every game measured at its end ---

/// The benchmark asked by the page for the next start: the engine and its duration in seconds.
static ARMED: Mutex<Option<(String, u64)>> = Mutex::new(None);
/// The start under way: when it was asked, and the benchmark it runs.
static CURRENT: Mutex<Option<(SystemTime, Option<(String, u64)>)>> = Mutex::new(None);
/// Counts the starts, so a watcher knows its run is over.
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The next start is a benchmark of `engine` for `minutes` (2, 5 or 10). False for anything else.
pub fn arm(id: &str, minutes: u64) -> bool {
    if engine(id).is_none() || !MINUTES.contains(&minutes) {
        return false;
    }
    *lock(&ARMED) = Some((id.to_string(), minutes * 60));
    true
}


/// The log of `e` written by the run started at `since`, if there is one yet.
fn fresh_log(root: &Path, e: &Engine, since: SystemTime) -> Option<PathBuf> {
    let p = root.join(e.log);
    modified(&p).filter(|m| *m + Duration::from_secs(1) >= since).map(|_| p)
}

/// A start of the game was asked. With a benchmark asked before it, its log is
/// watched: `say` is told when the game is reached (`bench_live`, `on`) and
/// when the time asked has passed (`done`, with the figures). The game goes on.
pub fn launching(root: &Path, say: impl Fn(Value) + Send + 'static) {
    let gen = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let since = SystemTime::now();
    let bench = lock(&ARMED).take();
    *lock(&CURRENT) = Some((since, bench.clone()));
    let Some((id, secs)) = bench else { return };
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let Some(e) = engine(&id) else { return };
        let mut on = false;
        // Six hours at most; the run's end stops it sooner.
        for _ in 0..(6 * 3600 / 2) {
            std::thread::sleep(Duration::from_secs(2));
            if GENERATION.load(Ordering::SeqCst) != gen {
                return;
            }
            let Some(log) = fresh_log(&root, e, since) else { continue };
            let Some(raw) = parse(&text_of(e, &log)).pop() else { continue };
            let game: Vec<f64> = raw.samples.iter().filter(|s| s.draws >= IN_GAME_DRAWS).map(|s| s.t).collect();
            let (Some(first), Some(last)) = (game.first(), game.last()) else { continue };
            if !on {
                on = true;
                say(json!({"type": "bench_live", "state": "on", "engine": id, "seconds": secs}));
            }
            if *last >= first + secs as f64 - 0.5 {
                say(json!({"type": "bench_live", "state": "done", "engine": id, "seconds": secs, "run": summarize(&raw, &id, Some(secs))}));
                return;
            }
        }
    });
}

/// The game has ended: its run read from the log of the engine that ran it
/// (the benchmark's, else the one whose log this start wrote last), kept in
/// the history (as a benchmark when it was one), and the history told to the
/// page (`bench`, with the id added). Off the caller's thread.
pub fn ended(root: &Path, say: impl Fn(Value) + Send + 'static) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    let Some((since, bench)) = lock(&CURRENT).take() else { return };
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let found = match &bench {
            Some((id, _)) => engine(id).and_then(|e| fresh_log(&root, e, since).map(|p| (e, p))),
            None => ENGINES
                .iter()
                .filter_map(|e| fresh_log(&root, e, since).map(|p| (e, p)))
                .max_by_key(|(_, p)| modified(p)),
        };
        let run = found.and_then(|(e, p)| last_run(&text_of(e, &p), e.id, bench.as_ref().map(|b| b.1)));
        match run {
            Some(run) => {
                let id = run.id.clone();
                let runs = add(&root, run);
                say(json!({"type": "bench", "runs": runs, "added": id}));
            }
            None if bench.is_some() => say(json!({"type": "bench_live", "state": "empty"})),
            None => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line of the engines' tracing, at `t` seconds after 17:00:00.
    fn at(t: u32, module: &str, rest: &str) -> String {
        format!("2026-12-20T17:{:02}:{:02}.100000Z  INFO {module}: {rest}\n", t / 60, t % 60)
    }
    fn frame(t: u32, module: &str, fps: f64, prep: f64, draws: u64) -> String {
        at(t, module, &format!("{fps} fps, {:.1} ms/frame ({prep} ms preparing: copies 0.1 ms 0.3 MB; 3.0 ms on the GPU; 0.1 ms copying back 0.0 MB), {draws} draws/frame; dropped per frame: 0", 1000.0 / fps))
    }

    /// Larp: colours, a menu first, FSR's frame generation and its gaps, the settings it read.
    fn larp() -> String {
        let mut s = String::from("larp           build v1.4-amd (AMD build), commit 0\n");
        s += "launch         --console series-s --execute 1 arguments for the title; LARP_DISPLAY_MODE=borderless\n";
        s += "settings       C:\\g\\larp\\data\\settings.ini: 5 of 117 options set: resolution=2560x1440, frame_rate=60, upscaler=fsr, upscaler_mode=quality, frame_generation=2x\n";
        s += "resolution     the title's output size this run: 2560x1440 from C:\\g\\larp\\data\\settings.ini\n";
        s += "dlss           frame generation by FSR at the start, 1 generated to each frame (2x); changed in the layer's menu\n";
        s += &at(1, "larp_gpu::fsr", "FSR: the title's upscaler context made flags=0x29 max_render=1712x960 max_upscale=2560x1440 headers=\"4.1.1\"");
        s += &at(1, "larp_gpu::dlss", "upscaler: the title made its FidelityFX context upscaler=\"FSR\" flags=0x29 max_render=1712x960 max_upscale=2560x1440");
        s += &at(2, "larp_gpu::rt", "host ray tracing: on, the triangles' positions are copied into a pool mb=512");
        s += &frame(5, "larp_gpu::host", 60.0, 0.1, 13);
        s += &at(9, "larp_gpu::dlssfg", "frame generation shown: 99.0 pictures/s (1 generated, 1 the title's, 0 late and left out); between shown pictures median 14.0 ms, 95th percentile 16.0, 99th 19.1, longest 900.0");
        s += &frame(10, "larp_gpu::host", 46.8, 1.4, 1499);
        let fps = [36.0, 34.0, 38.0, 40.0, 30.0, 35.0, 37.0, 36.0, 39.0, 33.0, 36.0, 35.0];
        for (i, f) in fps.iter().enumerate() {
            let t = 15 + 5 * i as u32;
            s += &at(t - 1, "larp_gpu::dlssfg", &format!("frame generation shown: {:.1} pictures/s (1 generated, 1 the title's, 0 late and left out); between shown pictures median 14.0 ms, 95th percentile 16.0, 99th 19.1, longest {}", f * 2.0, 20 + i));
            s += &frame(t, "larp_gpu::host", *f, 3.0, 8000 + 100 * i as u64);
        }
        // Colours, as Larp writes them, and a last line cut in the middle.
        s.split_inclusive('\n').map(|l| if l.starts_with("2026") { format!("\x1b[2m{}\x1b[0m \x1b[32m{}", &l[..27], &l[27..]) } else { l.to_string() }).collect::<String>()
            + "2026-12-20T17:01:20.1Z  INFO larp_gpu::host: 41.0 fps, 24.4 ms/frame (3.0 ms prep"
    }

    #[test]
    fn larp_menus_out_colours_and_a_cut_line() {
        let r = last_run(&larp(), "larp", None).unwrap();
        assert_eq!(r.samples, 12, "the menu (13 draws) and the loading (1499) left out");
        assert_eq!((r.fps.median, r.fps.mean, r.fps.low10, r.fps.worst), (36.0, 35.8, 31.5, 30.0));
        assert_eq!(r.shown, Some(71.5));
        assert_eq!(r.gap, Some(31.0), "the loading's 900 ms is not the game's");
        assert_eq!((r.over50, r.over100), (None, None));
        assert_eq!((r.cpu_ms, r.draws), (3.0, 8550));
        assert_eq!(r.seconds, 60);
        assert_eq!((r.id.as_str(), r.at.as_str(), r.kind.as_str()), ("larp-20261220170001", "2026-12-20T17:00:01Z", "session"));
        let s = r.setup;
        assert_eq!((s.console.as_deref(), s.output.as_deref(), s.render.as_deref()), (Some("series-s"), Some("2560x1440"), Some("1712x960")));
        assert_eq!((s.upscaler.as_deref(), s.mode.as_deref(), s.fg.as_deref(), s.fg_factor, s.rt), (Some("fsr"), Some("quality"), Some("fsr"), Some(2), Some(true)));
    }

    #[test]
    fn a_timed_benchmark_counts_from_the_first_line_in_the_game() {
        let r = last_run(&larp(), "larp", Some(20)).unwrap();
        assert_eq!((r.kind.as_str(), r.samples, r.planned, r.complete), ("bench", 5, Some(20), Some(true)));
        assert_eq!(r.fps.worst, 30.0);
        let long = last_run(&larp(), "larp", Some(600)).unwrap();
        assert_eq!((long.samples, long.complete), (12, Some(false)), "the game ended before the time asked");
    }

    /// Vodka: XeSS frame generation's lines, generating in the game only, with its gaps over 50 and 100 ms.
    fn vodka(generating: bool) -> String {
        let mut s = at(0, "vodka", "vodka build version=\"0.8.1\"");
        s += "console        Xbox Series S\n";
        s += "build          Series X 1.0.2.1 (b99f)\n";
        s += "settings       C:\\g\\vodka\\data\\settings.ini: 6 of 128 options set: display_mode=borderless, upscaler=fsr, upscaler_mode=balanced, frame_generation=2x, frame_generator=xefg\n";
        s += "resolution     the title's output size this run: 2560x1440 from LARP_RESOLUTION\n";
        s += &at(1, "larp_gpu::xefg", "XeSS frame generation: its swap chain presents version=\"1.3.1\" asked=2 most=2 multiplier=2");
        s += &at(2, "larp_gpu::fsr", "FSR: the title's upscaler context made flags=0x29 max_render=1488x832 max_upscale=2560x1440");
        s += &at(4, "larp_gpu::xefg", "XeSS frame generation: 60.0 presents a second, 60.0 pictures shown; between presents longest 612.1 ms, 2 over 50 ms, 2 over 100 ms; 256 without inputs");
        s += &frame(5, "larp_gpu::host", 60.0, 0.1, 4);
        for i in 0..6u32 {
            let shown = if generating { 58.0 + i as f64 } else { 30.0 };
            s += &at(9 + 5 * i, "larp_gpu::xefg", &format!("XeSS frame generation: 30.0 presents a second, {shown:.1} pictures shown; between presents longest {} ms, {} over 50 ms, 0 over 100 ms; 9 without inputs", 40 + 10 * i, i % 2));
            s += &frame(10 + 5 * i, "larp_gpu::host", 30.0 + i as f64, 2.8, 10_000);
        }
        s
    }

    #[test]
    fn vodka_xess_lines() {
        let r = last_run(&vodka(true), "vodka", None).unwrap();
        assert_eq!((r.samples, r.fps.median), (6, 32.5));
        assert_eq!((r.shown, r.gap, r.over50, r.over100), (Some(60.5), Some(90.0), Some(3), Some(0)));
        let s = &r.setup;
        assert_eq!((s.console.as_deref(), s.output.as_deref(), s.render.as_deref(), s.mode.as_deref()), (Some("series-s"), Some("2560x1440"), Some("1488x832"), Some("balanced")));
        assert_eq!((s.upscaler.as_deref(), s.fg.as_deref(), s.fg_factor, s.rt), (Some("fsr"), Some("xess"), Some(2), None));
        // The same lines with as many pictures as presents: frame generation did not generate.
        let off = last_run(&vodka(false), "vodka", None).unwrap();
        assert_eq!((off.setup.fg.as_deref(), off.shown, off.gap), (Some("off"), None, Some(90.0)));
    }

    /// VIctory Bogdy: its script's log names the engine's own log, beside it.
    #[test]
    fn bogdy_follows_its_script_to_the_engine_log() {
        let root = std::env::temp_dir().join(format!("cta-bench-bogdy-{}", std::process::id()));
        let logs = root.join("bogdy").join("logs");
        fs::create_dir_all(&logs).unwrap();
        let mut own = at(0, "bogdy", "bogdy build build=\"BOGDY-BUILD-ID:dev;\"");
        own += &at(1, "bogdy_gpu::rt", "host ray tracing: on, the triangles' positions are copied into a pool mb=512");
        for i in 0..4u32 {
            own += &at(4 + 5 * i, "bogdy_gpu::xefg", "XeSS frame generation: 50.0 presents a second, 50.0 pictures shown; between presents longest 26.3 ms, 0 over 50 ms, 0 over 100 ms; 301 without inputs");
            own += &frame(5 + 5 * i, "bogdy_gpu::host", 50.0, 1.0, 6000);
        }
        fs::write(logs.join("20261220-170000-1-runtime.log"), own).unwrap();
        fs::write(logs.join("play.log"), "Output size 2560x1440 (picked in the F10 menu).\nBY BOGDY 6 PC EDITION (V3.0.0): Xbox Series X\nLog: D:\\elsewhere\\bogdy\\logs\\20261220-170000-1-runtime.log\nexit 0\n").unwrap();
        let e = engine("bogdy").unwrap();
        let r = last_run(&text_of(e, &logs.join("play.log")), "bogdy", None).unwrap();
        assert_eq!((r.samples, r.fps.median, r.setup.console.as_deref(), r.setup.output.as_deref()), (4, 50.0, Some("series-x"), Some("2560x1440")));
        assert_eq!((r.setup.fg.as_deref(), r.setup.rt, r.gap, r.over50), (Some("off"), Some(true), Some(26.3), Some(0)));
        let _ = fs::remove_dir_all(&root);
    }

    /// Mandy: a launcher's log holding many starts, its streams named, FSR's counts over the time between its lines.
    #[test]
    fn mandy_several_starts_in_one_log() {
        let run = |t0: u32, fg: bool, fps: f64| {
            let mut s = String::from("[launcher] Play • C:\\M\\leonida.exe\n[launcher] Game files: all 109 there\n");
            s += &format!("[stderr] {}", at(t0, "leonida_gpu::host", "Mandy (x): leonida build 2.1.2 build=\"2.1.2\""));
            s += "[stdout] launch         --console series-x --execute; LEONIDA_LOG=info\n";
            s += "[stdout] resolution     the title's output size this run: 3440x1440, auto for a 3440x1440 monitor\n";
            // The settings file asks for XeSS's frame generation, which could not start.
            s += "[stdout] settings       C:\\M\\settings.ini: 3 of 117 options set: frame_generation=2x, frame_generator=xefg, rt=on\n";
            s += &format!("[stderr] {}", at(t0, "leonida_gpu::xefg", "XeSS frame generation: not started (its files were not found); no frames are generated"));
            s += &format!("[stderr] {}", at(t0 + 1, "leonida_gpu::fsr", "FSR: the title's upscaler context made flags=0x29 max_render=2000x832 max_upscale=3440x1440"));
            for i in 0..5u32 {
                let t = t0 + 5 + 10 * i;
                if fg {
                    s += &format!("[stderr] {}", at(t - 1, "leonida_gpu::dlssfg", "  frame generation FSR 2x: 314 title frames, 0 evaluations (0 failed), presented 500 generated and 500 title pictures (59 late), 0 generated let go"));
                } else if i == 0 {
                    s += &format!("[stderr] {}", at(t - 1, "leonida_gpu::dlssfg", "  frame generation off: 1001 title frames, 0 evaluations (0 failed), presented 0 generated and 0 title pictures (0 late)"));
                }
                s += &format!("[stderr] {}", frame(t, "leonida_gpu::host", fps, 1.2, 4000));
            }
            s + "[launcher] Play finished\n"
        };
        let text = String::from("[launcher] Prepare Shaders • C:\\M\\leonida.exe\n[launcher] Prepare Shaders finished\n") + &run(0, false, 50.0) + &run(120, true, 70.0);
        let all = runs(&text, "mandy");
        assert_eq!(all.len(), 2, "the shaders' preparation never reached the game");
        assert_eq!((all[0].fps.median, all[0].setup.fg.as_deref(), all[0].shown), (50.0, Some("off"), None));
        let last = last_run(&text, "mandy", None).unwrap();
        assert_eq!(last, all[1]);
        // 1000 pictures in each 10 s between its lines (5 s before its first).
        assert_eq!((last.fps.median, last.setup.fg.as_deref(), last.setup.fg_factor, last.shown), (70.0, Some("fsr"), Some(2), Some(120.0)));
        assert_eq!((last.setup.console.as_deref(), last.setup.output.as_deref(), last.setup.mode.as_deref()), (Some("series-x"), Some("3440x1440"), Some("balanced")));
        assert_eq!(last.seconds, 45);
        assert!(last.id.starts_with("mandy-202612201702"), "{}", last.id);
    }

    #[test]
    fn differing_settings_are_told_apart() {
        let a = last_run(&larp(), "larp", None).unwrap().setup;
        let b = last_run(&vodka(true), "vodka", None).unwrap().setup;
        let differ: Vec<&str> = [("console", a.console == b.console), ("render", a.render == b.render), ("mode", a.mode == b.mode), ("fg", a.fg == b.fg), ("output", a.output == b.output)]
            .iter().filter(|x| !x.1).map(|x| x.0).collect();
        assert_eq!(differ, ["render", "mode", "fg"]);
        // Two Larp runs of the same settings: the same.
        assert_eq!(a, last_run(&larp().replace("36.0 fps", "20.0 fps"), "larp", None).unwrap().setup);
    }

    #[test]
    fn nothing_in_the_game_no_run() {
        assert!(last_run("", "larp", None).is_none());
        assert!(last_run(&(frame(5, "larp_gpu::host", 60.0, 0.1, 4) + &frame(10, "larp_gpu::host", 60.0, 0.1, 1200)), "larp", None).is_none());
    }

    #[test]
    fn the_history_keeps_one_entry_per_run_and_twenty_per_engine() {
        let r = last_run(&larp(), "larp", None).unwrap();
        let mut b = last_run(&larp(), "larp", Some(20)).unwrap();
        // A benchmark replaces the session of the same run; a session never replaces a benchmark.
        let h = merge(merge(vec![r.clone()], vec![b.clone()]), vec![r.clone()]);
        assert_eq!((h.len(), h[0].kind.as_str()), (1, "bench"));
        let many: Vec<Run> = (0..25)
            .map(|i| {
                b.id = format!("larp-{i}");
                b.at = format!("2026-12-{:02}T10:00:00Z", i + 1);
                b.clone()
            })
            .collect();
        let v = last_run(&vodka(true), "vodka", None).unwrap();
        let h = merge(h, many.into_iter().chain([v]).collect());
        assert_eq!(h.iter().filter(|r| r.engine == "larp").count(), 20);
        assert_eq!(h.iter().filter(|r| r.engine == "vodka").count(), 1);
        assert_eq!(h[0].at, "2026-12-25T10:00:00Z", "the newest first");
    }

    #[test]
    fn the_history_file_seeded_from_the_logs_then_kept() {
        let root = std::env::temp_dir().join(format!("cta-bench-hist-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("larp").join("logs")).unwrap();
        fs::create_dir_all(root.join("vodka").join("logs")).unwrap();
        fs::write(root.join("larp").join("logs").join("play.log"), larp()).unwrap();
        fs::write(root.join("larp").join("logs").join("play.2.log"), larp().replace("2026-12-20T17:", "2026-12-19T17:")).unwrap();
        fs::write(root.join("vodka").join("logs").join("play.log"), vodka(true)).unwrap();
        let h = history(&root);
        assert_eq!(h.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["larp-20261220170001", "vodka-20261220170000", "larp-20261219170001"]);
        let file: Value = serde_json::from_slice(&fs::read(history_path(&root)).unwrap()).unwrap();
        assert_eq!((file["version"].as_u64(), file["runs"].as_array().map(Vec::len)), (Some(1), Some(3)));
        assert_eq!(file["runs"][0]["setup"]["fg"], "fsr");
        // Read from the file from then on: a log gone leaves its run.
        fs::remove_file(root.join("vodka").join("logs").join("play.log")).unwrap();
        assert_eq!(history(&root).len(), 3);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn only_known_engines_and_durations_are_armed() {
        assert!(!arm("nope", 5) && !arm("larp", 3));
        assert!(arm("mandy", 10));
        assert_eq!(lock(&ARMED).take(), Some(("mandy".into(), 600)));
    }

    /// Run with `--ignored --nocapture` on a PC with a big log: how long the reading takes.
    #[test]
    #[ignore]
    fn a_big_log_is_read_quickly() {
        let Ok(paths) = std::env::var("CTA_BENCH_LOG") else { return };
        for path in paths.split(';') {
            let text = read(Path::new(path));
            let t = std::time::Instant::now();
            let all = runs(&text, "any");
            println!("{} bytes, {} runs, {:?}", text.len(), all.len(), t.elapsed());
            for r in &all {
                println!("{}", serde_json::to_string(r).unwrap());
            }
        }
    }

    #[test]
    fn a_three_megabyte_log_is_read_in_well_under_a_second() {
        let one = larp() + "\n" + &vodka(true);
        let mut text = String::new();
        while text.len() < 3 << 20 {
            text += &one;
            text += "2026-12-20T17:05:00.1Z  INFO larp_gpu::shadow:   windows of title memory outside buffers 0 alive 0 MB (0 MB mapped in the card's memory), 0 of them 0 MB\n";
        }
        let t = std::time::Instant::now();
        let n = runs(&text, "larp").len();
        assert!(n > 100 && t.elapsed() < Duration::from_millis(1500), "{n} runs in {:?}", t.elapsed());
    }
}
