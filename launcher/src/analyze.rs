//! Reads a run's log into the numbers we compare runs on (same rules as
//! `logs/compare/compare_runs.py`): only seconds in the open world (>= 1500 draws per
//! frame) and pacing slices slower than 20 ms count, so menus and loading do not.

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct RunResult {
    pub duration_s: f64,
    pub world_seconds: usize,
    pub fps: f64,
    pub ms_frame: f64,
    pub ms_median: f64,
    pub prep_ms: f64,
    pub copies_ms: f64,
    pub copies_mb: f64,
    pub gpu_ms: f64,
    pub copyback_ms: f64,
    pub copyback_mb: f64,
    pub draws: f64,
    pub p50: f64,
    pub p95: f64,
    pub p99: f64,
    pub max_avg: f64,
    pub spikes50_per_slice: f64,
    pub spikes100_per_slice: f64,
    pub present_wait_ms: f64,
    pub errors: usize,
    pub panicked: bool,
}

fn avg(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

fn seconds_of(line: &str) -> Option<f64> {
    // "2026-12-01T13:12:02.737457Z ..."
    let t = line.get(11..23)?;
    let h: f64 = t.get(0..2)?.parse().ok()?;
    let m: f64 = t.get(3..5)?.parse().ok()?;
    let s: f64 = t.get(6..12)?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

pub fn analyze(text: &str) -> RunResult {
    let fr = Regex::new(r"host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) preparing: copies ([\d.]+) ms ([\d.]+) MB.*?; ([\d.]+) on the GPU; ([\d.]+) copying back ([\d.]+) MB\), (\d+) draws/frame").unwrap();
    let pace = Regex::new(r"present pacing: n=\d+ avg=([\d.]+) ms.*?p50=([\d.]+) ms p95=([\d.]+) ms p99=([\d.]+) ms.*?max=([\d.]+) ms spikes50=(\d+) spikes100=(\d+)").unwrap();
    let sync = Regex::new(r"by what settled: a synchronous submission or present ([\d.]+) ms").unwrap();
    let mut frames: Vec<[f64; 9]> = Vec::new();
    let mut paces: Vec<[f64; 7]> = Vec::new();
    let mut waits = Vec::new();
    let (mut first, mut last) = (None, None);
    let mut r = RunResult::default();
    for line in text.lines() {
        if let Some(s) = seconds_of(line) {
            first.get_or_insert(s);
            last = Some(s);
        }
        if line.contains(" ERROR ") {
            r.errors += 1;
        }
        if line.contains("panicked") {
            r.panicked = true;
        }
        if let Some(c) = fr.captures(line) {
            let mut a = [0.0; 9];
            for (i, x) in a.iter_mut().enumerate() {
                *x = c[i + 1].parse().unwrap_or(0.0);
            }
            if a[8] >= 1500.0 {
                frames.push(a);
            }
        } else if let Some(c) = pace.captures(line) {
            let mut a = [0.0; 7];
            for (i, x) in a.iter_mut().enumerate() {
                *x = c[i + 1].parse().unwrap_or(0.0);
            }
            if a[0] > 20.0 {
                paces.push(a);
            }
        } else if let Some(c) = sync.captures(line) {
            let v: f64 = c[1].parse().unwrap_or(0.0);
            if v > 1.0 {
                waits.push(v);
            }
        }
    }
    if let (Some(a), Some(b)) = (first, last) {
        r.duration_s = if b >= a { b - a } else { b + 86400.0 - a };
    }
    let col = |i: usize| frames.iter().map(|f| f[i]).collect::<Vec<_>>();
    let pcol = |i: usize| paces.iter().map(|p| p[i]).collect::<Vec<_>>();
    r.world_seconds = frames.len();
    r.fps = avg(&col(0));
    r.ms_frame = avg(&col(1));
    let mut ms = col(1);
    ms.sort_by(|a, b| a.total_cmp(b));
    r.ms_median = ms.get(ms.len() / 2).copied().unwrap_or(0.0);
    r.prep_ms = avg(&col(2));
    r.copies_ms = avg(&col(3));
    r.copies_mb = avg(&col(4));
    r.gpu_ms = avg(&col(5));
    r.copyback_ms = avg(&col(6));
    r.copyback_mb = avg(&col(7));
    r.draws = avg(&col(8));
    r.p50 = avg(&pcol(1));
    r.p95 = avg(&pcol(2));
    r.p99 = avg(&pcol(3));
    r.max_avg = avg(&pcol(4));
    r.spikes50_per_slice = avg(&pcol(5));
    r.spikes100_per_slice = avg(&pcol(6));
    r.present_wait_ms = avg(&waits);
    r
}
