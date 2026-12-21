//! What a run that just ended leaves to tell, read from the engine's log:
//! its figures (frames per second in the open world, the card's memory at
//! its highest), why it stopped when it stopped by itself, and an archive of
//! the logs for whoever is asked for help.

use serde_json::{json, Value};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A log line without the colours the engine writes it with.
fn plain(line: &str) -> String {
    regex::Regex::new("\x1b\\[[0-9;]*m").map(|r| r.replace_all(line, "").into_owned()).unwrap_or_else(|_| line.to_string())
}

/// The run's figures. The engine writes one frames line every five seconds:
/// only those of the open world count (1500 draws a frame or more, the rule
/// the runs are compared by), so menus and loading do not. `fps` is their
/// mean and `low` the lowest of them; both absent under three such lines.
/// `shown` is the mean of what frame generation showed, `card` the most the
/// card's own memory held and `budget` what Windows gave it, in MB.
pub fn summary(text: &str) -> Value {
    let frames = regex::Regex::new(r"\s(\d+(?:\.\d+)?) fps, \d+(?:\.\d+)? ms/frame.*?(\d+) draws/frame").unwrap();
    let shown = regex::Regex::new(r"frame generation shown: (\d+(?:\.\d+)?) pictures/s").unwrap();
    let card = regex::Regex::new(r"the card's own in use (\d+) MB of a budget of (\d+) MB").unwrap();
    let (mut fps, mut pictures, mut peak, mut budget) = (Vec::new(), Vec::new(), 0u64, 0u64);
    for line in text.lines() {
        if let Some(c) = frames.captures(line) {
            if c[2].parse::<u64>().unwrap_or(0) >= 1500 {
                fps.extend(c[1].parse::<f64>().ok());
            }
        } else if let Some(c) = shown.captures(line) {
            pictures.extend(c[1].parse::<f64>().ok());
        } else if let Some(c) = card.captures(line) {
            peak = peak.max(c[1].parse().unwrap_or(0));
            budget = c[2].parse().unwrap_or(budget);
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let round = |x: f64| (x * 10.0).round() / 10.0;
    let mut out = json!({"world": fps.len() * 5});
    if fps.len() >= 3 {
        out["fps"] = json!(round(mean(&fps)));
        out["low"] = json!(round(fps.iter().copied().fold(f64::INFINITY, f64::min)));
    }
    if pictures.len() >= 3 {
        out["shown"] = json!(round(mean(&pictures)));
    }
    if peak > 0 {
        out["card"] = json!(peak);
        out["budget"] = json!(budget);
    }
    out
}

/// Why a run stopped by itself, from its exit code and its log: `kind` is
/// `gpu_lost` (Windows took the card away: a driver fault, a command the
/// card refused, or its memory), `memory`, `no_rt` (the engine's code for a
/// card without ray tracing), `engine` (the engine's own fault) or `unknown`;
/// `detail` is the engine's last words, when it left some. None for a run
/// that ended well or was closed by the player.
pub fn diagnosis(text: &str, code: Option<i32>, asked: bool) -> Option<Value> {
    if asked || code == Some(0) {
        return None;
    }
    let last = text.lines().rev().map(plain).find(|l| l.starts_with("larp: "));
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let kind = if code == Some(78) {
        "no_rt"
    } else if has(&["device removed", "0x887A0006", "0x887a0006", "0x887A0005", "0x887a0005", "0x887A0007", "0x887a0007"]) {
        "gpu_lost"
    } else if has(&["E_OUTOFMEMORY", "0x8007000E", "0x8007000e", "out of memory"]) {
        "memory"
    } else if has(&["panicked at"]) || last.is_some() {
        "engine"
    } else {
        "unknown"
    };
    let detail: String = last.map(|l| l.trim_start_matches("larp: ").chars().take(240).collect()).unwrap_or_default();
    Some(json!({"kind": kind, "detail": detail, "code": code}))
}

/// Where the archives are made.
pub fn reports_dir(root: &Path) -> PathBuf {
    root.join("logs").join("reports")
}

/// An archive for whoever helps: the engine's last logs (five at most), its
/// settings and what it is, the launcher's settings and `about` (the PC and
/// the versions, written as `system.json`). Nothing else of the game's
/// folder goes in; the logs name the folder the game is in. Windows' own tar
/// writes the zip. The archive's path.
pub fn report(root: &Path, about: &Value) -> Result<PathBuf, String> {
    let dir = reports_dir(root);
    let id = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let tmp = dir.join(format!(".tmp-{id}"));
    fs::create_dir_all(&tmp).map_err(|e| format!("Rapport non fait : {e}"))?;
    let made = (|| -> Result<PathBuf, String> {
        let mut logs: Vec<PathBuf> = fs::read_dir(root.join("larp").join("logs"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("play")))
            .collect();
        logs.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
        let title = crate::saves::title_dir(root);
        let others = [
            title.join("settings.ini"),
            title.join("menu_style.ini"),
            root.join("larp").join("engine.txt"),
            crate::backend::store_dir(root).join("settings.json"),
        ];
        let mut n = 0;
        for from in logs.iter().take(5).chain(others.iter()) {
            if let Some(name) = from.file_name().filter(|_| from.is_file()) {
                fs::copy(from, tmp.join(name)).map_err(|e| format!("Rapport non fait : {e}"))?;
                n += 1;
            }
        }
        if n == 0 {
            return Err("Aucun journal à mettre dans le rapport.".into());
        }
        fs::write(tmp.join("system.json"), serde_json::to_string_pretty(about).unwrap_or_default()).map_err(|e| format!("Rapport non fait : {e}"))?;
        let zip = dir.join(format!("CTA rapport {id}.zip"));
        let tar = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join("tar.exe");
        let done = Command::new(tar).arg("-a").arg("-cf").arg(&zip).arg("-C").arg(&tmp).arg(".").creation_flags(CREATE_NO_WINDOW).status();
        if !done.is_ok_and(|s| s.success()) || !zip.is_file() {
            let _ = fs::remove_file(&zip);
            return Err("Rapport non fait : l'archive n'a pas pu être écrite.".into());
        }
        Ok(zip)
    })();
    let _ = fs::remove_dir_all(&tmp);
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\x1b[2m2026-12-12T22:18:30.1Z\x1b[0m \x1b[32m INFO\x1b[0m larp_gpu::host: 60.0 fps, 16.6 ms/frame (0.2 ms preparing), 11 draws/frame; the card about 5% busy
\x1b[2m2026-12-12T22:18:32.1Z\x1b[0m  INFO larp_gpu::host: 27.7 fps, 36.1 ms/frame (4.2 ms preparing: copies 0.1 ms 0.6 MB; 15.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 7080 draws/frame; dropped per frame: 0
\x1b[2m2026-12-12T22:18:32.2Z\x1b[0m  INFO larp_gpu::host:   card memory, the system's count: the card's own in use 10659 MB of a budget of 15408 MB
\x1b[2m2026-12-12T22:18:37.1Z\x1b[0m  INFO larp_gpu::host: 29.5 fps, 33.9 ms/frame (3.4 ms preparing), 7662 draws/frame; the card about 100% busy
\x1b[2m2026-12-12T22:18:37.2Z\x1b[0m  INFO larp_gpu::host:   card memory, the system's count: the card's own in use 9000 MB of a budget of 15408 MB
\x1b[2m2026-12-12T22:18:41.8Z\x1b[0m  INFO larp_gpu::dlssfg: frame generation shown: 58.7 pictures/s (147 generated, 147 the title's, 0 late and left out)
\x1b[2m2026-12-12T22:18:42.1Z\x1b[0m  INFO larp_gpu::host: 32.8 fps, 30.5 ms/frame (3.4 ms preparing), 1500 draws/frame; the card about 100% busy
\x1b[2m2026-12-12T22:18:46.8Z\x1b[0m  INFO larp_gpu::dlssfg: frame generation shown: 60.1 pictures/s (150 generated, 150 the title's, 0 late and left out)
\x1b[2m2026-12-12T22:18:51.8Z\x1b[0m  INFO larp_gpu::dlssfg: frame generation shown: 61.2 pictures/s (150 generated, 150 the title's, 0 late and left out)
";

    #[test]
    fn the_figures_of_the_open_world_only() {
        let s = summary(LOG);
        // The menu's 60 does not count; three lines of the world do.
        assert_eq!(s, json!({"world": 15, "fps": 30.0, "low": 27.7, "shown": 60.0, "card": 10659, "budget": 15408}));
        // Too little of the world: no figure rather than a wrong one.
        let short: String = LOG.lines().take(3).collect::<Vec<_>>().join("\n");
        assert_eq!(summary(&short), json!({"world": 5, "card": 10659, "budget": 15408}));
        assert_eq!(summary(""), json!({"world": 0}));
    }

    #[test]
    fn why_a_run_stopped_by_itself() {
        let lost = "\x1b[31mERROR\x1b[0m larp_gpu::host: host GPU device removed after 11 submissions\nlarp: host GPU failure: host GPU device removed after 11 submissions; device removed: (0x887A0006)\n";
        let d = diagnosis(lost, Some(1), false).unwrap();
        assert_eq!((d["kind"].as_str(), d["code"].as_i64()), (Some("gpu_lost"), Some(1)));
        assert!(d["detail"].as_str().unwrap().starts_with("host GPU failure: host GPU device removed"));
        assert_eq!(diagnosis("x\nCreateCommittedResource: E_OUTOFMEMORY\n", Some(1), false).unwrap()["kind"], "memory");
        assert_eq!(diagnosis(lost, Some(78), false).unwrap()["kind"], "no_rt");
        assert_eq!(diagnosis("thread 'main' panicked at src/x.rs:1\n", Some(101), false).unwrap()["kind"], "engine");
        assert_eq!(diagnosis("larp: the title's file is not there\n", Some(1), false).unwrap()["kind"], "engine");
        assert_eq!(diagnosis("all fine\n", Some(-1073741819), false).unwrap(), json!({"kind": "unknown", "detail": "", "code": -1073741819}));
        // Ended well, or closed by the player: nothing to explain.
        assert_eq!(diagnosis(lost, Some(0), false), None);
        assert_eq!(diagnosis(lost, Some(1), true), None);
    }

    #[test]
    fn the_archive_holds_the_logs_and_the_settings_only() {
        let root = std::env::temp_dir().join(format!("cta-report-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let logs = root.join("larp").join("logs");
        fs::create_dir_all(&logs).unwrap();
        fs::create_dir_all(crate::saves::saves_dir(&root)).unwrap();
        for i in 0..7 {
            fs::write(logs.join(format!("play.{i}.log")), format!("log {i}")).unwrap();
        }
        fs::write(logs.join("other.txt"), "no").unwrap();
        fs::write(crate::saves::title_dir(&root).join("settings.ini"), "frame_rate = 60\n").unwrap();
        fs::write(crate::saves::saves_dir(&root).join("slot"), "a save").unwrap();
        let zip = report(&root, &json!({"launcher": "0.8.1"})).unwrap();
        assert!(zip.starts_with(reports_dir(&root)) && zip.metadata().unwrap().len() > 100);
        let list = Command::new("tar").arg("-tf").arg(&zip).creation_flags(0x0800_0000).output().unwrap();
        let names = String::from_utf8_lossy(&list.stdout).replace("./", "");
        let mut names: Vec<&str> = names.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        names.sort();
        assert_eq!(names.iter().filter(|n| n.starts_with("play.")).count(), 5, "{names:?}");
        assert!(names.contains(&"settings.ini") && names.contains(&"system.json") && !names.iter().any(|n| n.contains("slot") || n.contains("other")), "{names:?}");
        // Nothing half-made stays.
        assert!(fs::read_dir(reports_dir(&root)).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().starts_with(".tmp-")));
        let _ = fs::remove_dir_all(&root);
    }
}
