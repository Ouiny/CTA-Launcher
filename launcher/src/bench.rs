//! The engine's benchmark (our AMD engine, from larp-amd 4.7.3): a camera ride
//! recorded once in the game and shown again, its frames timed. The game is
//! started with `LARP_BENCH=1`; the engine then makes two events of its
//! process, which [`ask`] sets: one records a route, one runs every route.
//! Its routes and results are in `larp\data\benchmark` (`route-<n>.txt`,
//! `results.csv`), read here for the page.
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn dir(root: &Path) -> Option<PathBuf> {
    Some(crate::backend::larp_dir(root)?.join("data").join("benchmark"))
}

/// Asks the engine running as process `pid` to `run` or to `record`. False
/// when it made no such event: an engine without the benchmark, or a game not
/// started for it.
pub fn ask(pid: u32, record: bool) -> bool {
    crate::capture::set_event(&format!("Local\\CTA-Larp-Bench-{}-{pid}", if record { "Record" } else { "Run" }))
}

/// The runs of the engine's `results.csv`, the newest first, at most `most`:
/// `time_utc,seconds,frames,average_fps,low_1_fps,low_01_fps,…`. Lines that
/// do not read as one are left out.
pub fn runs(text: &str, most: usize) -> Vec<Value> {
    let mut out: Vec<Value> = text
        .lines()
        .skip(1)
        .filter_map(|line| {
            let f: Vec<&str> = line.trim().split(',').collect();
            let n = |i: usize| f.get(i)?.parse::<f64>().ok();
            Some(json!({"when": f.first().filter(|w| !w.is_empty())?, "seconds": n(1)?, "frames": n(2)?,
                        "average": n(3)?, "low1": n(4)?, "low01": n(5)?, "p99": n(9)}))
        })
        .collect();
    out.reverse();
    out.truncate(most);
    out
}

/// How many routes there are to run, and the last runs.
pub fn info(root: &Path) -> Value {
    let Some(dir) = dir(root) else { return json!({"type": "bench", "routes": 0, "runs": []}) };
    let routes = std::fs::read_dir(&dir).map_or(0, |d| {
        d.flatten()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().to_lowercase();
                name.strip_prefix("route-").and_then(|n| n.strip_suffix(".txt")).is_some_and(|n| n.parse::<u32>().is_ok())
            })
            .count()
    });
    let text = std::fs::read_to_string(dir.join("results.csv")).unwrap_or_default();
    json!({"type": "bench", "routes": routes, "runs": runs(&text, 10)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_are_read_newest_first_and_bad_lines_left_out() {
        let text = "time_utc,seconds,frames,average_fps,low_1_fps,low_01_fps,least_fps,most_fps,median_ms,p99_ms,route\r\n\
                    2026-12-13 16:00:00,60.0,3000,50.00,40.00,30.00,20.00,70.00,19.000,28.000,all\r\n\
                    broken line\r\n\
                    2026-12-13 17:00:00,60.1,3600,59.90,45.50,33.25,21.00,80.00,16.000,25.000,1\r\n";
        let r = runs(text, 10);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0]["when"], "2026-12-13 17:00:00");
        assert_eq!(r[0]["average"], 59.9);
        assert_eq!(r[0]["low1"], 45.5);
        assert_eq!(r[1]["frames"], 3000.0);
        assert_eq!(runs(text, 1).len(), 1);
        assert!(runs("", 5).is_empty());
    }

    #[test]
    fn no_engine_asked_when_no_event() {
        assert!(!ask(u32::MAX - 7, false));
        assert!(!ask(u32::MAX - 7, true));
    }
}
