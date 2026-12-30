//! What the PC does during a VIrage benchmark, read by the launcher once a second in a thread of its
//! own (lowest priority, a few system calls a second): the processor's use (the whole PC's and the
//! game's process), the memory (RAM used of all, the commit charge of its limit, which is RAM plus the
//! page file, and the game's own), the page file's reads from disk, the graphics card's use (its busiest
//! engine, as Task Manager shows it, the PC's and the game's), its own memory and the PC's memory it
//! borrows, and its temperature and fan where its driver reports them to Windows.
//!
//! Everything comes from Windows itself, for every make of card: the performance counters
//! (`\GPU Engine(*)\Utilization Percentage`, `\GPU Adapter Memory(*)\Dedicated Usage`,
//! `\GPU Process Memory(*)\Dedicated Usage`, `\Memory\Pages Input/sec`, `\Paging File(_Total)\% Usage`)
//! and the card's performance data that Task Manager shows (`D3DKMTQueryAdapterInfo`, its temperature
//! in tenths of a degree). No rights beyond the player's own, no driver installed, no program run.
//! The processor's temperature is not read: Windows gives it to no program without a driver of its
//! own (the `Thermal Zone` counters are the motherboard's zones, not the processor), so it is left out
//! rather than made up.
//!
//! The samples go to `system.jsonl` in the run's folder, the summary into the run's record.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ffi::c_void;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// --- One sample ---

/// One reading, a second after the one before. `None`: not read on this PC (or not yet: the rates need
/// two readings). Memory in megabytes, use in percent, the temperature in degrees Celsius.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Sample {
    /// Seconds since the run started.
    pub t: f64,
    /// The pass VIrage flies (0 while the game loads or between).
    #[serde(default)]
    pub pass: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_game: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_total_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_limit_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_ram_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_commit_mb: Option<f64>,
    /// Pages read back from the disk a second (the page file and mapped files): high, the PC lacks RAM.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_in: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagefile_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_game: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_shared_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_game_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_temp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_fan_rpm: Option<f64>,
}

// --- What the counters say, read (pure: the tests give the names and values) ---

/// The process id and the engine kind of a `GPU Engine` instance
/// (`pid_1234_luid_0x00000000_0x0000D1A2_phys_0_eng_3_engtype_Copy`), with its card's LUID part.
fn engine_instance(name: &str) -> Option<(u32, &str, &str)> {
    let rest = name.strip_prefix("pid_")?;
    let (pid, rest) = rest.split_once('_')?;
    let luid = rest.strip_prefix("luid_")?;
    let luid = luid.split("_phys_").next()?;
    let kind = name.rsplit_once("_engtype_").map_or("", |x| x.1);
    Some((pid.parse().ok()?, luid, kind))
}

/// The card's use, as Task Manager shows it: for each card and each kind of engine (3D, Copy, Video
/// Decode, Compute...) the use of all its instances added, and the busiest of them; for the PC and for
/// the process `pid`. `None` when the counters gave nothing.
pub fn gpu_usage(items: &[(String, f64)], pid: Option<u32>) -> (Option<f64>, Option<f64>) {
    let mut all: HashMap<(&str, &str), f64> = HashMap::new();
    let mut game: HashMap<(&str, &str), f64> = HashMap::new();
    for (name, v) in items {
        let Some((p, luid, kind)) = engine_instance(name) else { continue };
        *all.entry((luid, kind)).or_default() += v;
        if Some(p) == pid {
            *game.entry((luid, kind)).or_default() += v;
        }
    }
    let top = |m: &HashMap<(&str, &str), f64>| m.values().copied().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v)))).map(|v| v.clamp(0.0, 100.0));
    (top(&all), if pid.is_some() { top(&game).or(Some(0.0)).filter(|_| !all.is_empty()) } else { None })
}

/// The card the game uses, of those `GPU Adapter Memory` lists (`luid_0x00000000_0x0000D1A2_phys_0`):
/// the one with the most of its own memory in use. Its instance name and that use in bytes.
pub fn busiest_adapter(items: &[(String, f64)]) -> Option<(String, f64)> {
    items.iter().filter(|(n, _)| n.starts_with("luid_")).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, v)| (n.clone(), *v))
}

/// The value of one adapter's instance in a list of the same counter's instances.
pub fn of_adapter(items: &[(String, f64)], adapter: &str) -> Option<f64> {
    items.iter().find(|(n, _)| n == adapter).map(|x| x.1)
}

/// The memory a process holds on the card (`GPU Process Memory`, instances `pid_<pid>_luid_..._phys_0`), in bytes.
pub fn of_process(items: &[(String, f64)], pid: u32) -> Option<f64> {
    let prefix = format!("pid_{pid}_");
    let found: Vec<f64> = items.iter().filter(|(n, _)| n.starts_with(&prefix)).map(|x| x.1).collect();
    (!found.is_empty()).then(|| found.iter().sum())
}

/// The LUID of an adapter's instance name (`luid_0x00000000_0x0000D1A2_phys_0`): its low and high parts.
pub fn luid_of(name: &str) -> Option<(u32, i32)> {
    let rest = name.strip_prefix("luid_")?;
    let mut parts = rest.split('_');
    let high = u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok()?;
    let low = u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok()?;
    Some((low, high as i32))
}

/// The processor's use from the system's times between two readings (100 ns units; the kernel's time
/// holds the idle time).
pub fn cpu_percent(idle: u64, kernel: u64, user: u64) -> Option<f64> {
    let total = kernel + user;
    (total > 0).then(|| (100.0 * total.saturating_sub(idle) as f64 / total as f64).clamp(0.0, 100.0))
}

/// The game's process among the processes running (id, parent's id, program's name): the one named
/// `exe` below the runner `root` (VIrage starts it, sometimes through a step of its own).
pub fn game_below(list: &[(u32, u32, String)], root: u32, exe: &str) -> Option<u32> {
    let parent: HashMap<u32, u32> = list.iter().map(|(p, pp, _)| (*p, *pp)).collect();
    let below = |mut p: u32| {
        for _ in 0..16 {
            match parent.get(&p) {
                Some(&pp) if pp == root => return true,
                Some(&pp) if pp != 0 && pp != p => p = pp,
                _ => return false,
            }
        }
        false
    };
    list.iter().find(|(p, _, n)| n.eq_ignore_ascii_case(exe) && below(*p)).map(|x| x.0)
}

// --- The summary ---

/// The run's figures from its samples: those of the passes flown when there are any (the load left
/// out), else all. Averages and peaks; `ram_full`, `vram_full` and `paging` say a run was measured with
/// the memory, the card's memory or the page file at their limit, which the comparison flags.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Summary {
    pub samples: u32,
    /// Whether the figures are those of the passes alone.
    #[serde(default)]
    pub passes_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_peak: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_game_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_peak: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_game_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_avg_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_peak_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ram_total_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_peak_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_limit_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_ram_peak_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_avg_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_peak_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_total_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_shared_peak_mb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_temp_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_temp_max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_in_avg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagefile_peak_pct: Option<f64>,
    #[serde(default)]
    pub ram_full: bool,
    #[serde(default)]
    pub vram_full: bool,
    #[serde(default)]
    pub paging: bool,
}

/// RAM or the card's memory counted full from this part of it on.
const FULL: f64 = 0.95;
/// Pages read back from the disk a second, on average over the passes, from which the page file is
/// said to be in heavy use (about 1 MB/s of reads the game waits for).
const PAGING: f64 = 250.0;

fn r1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// The summary of `all` samples; `vram_total_mb` the card's own memory (from its driver's key), when known.
pub fn summary(all: &[Sample], vram_total_mb: Option<f64>) -> Summary {
    let flown: Vec<&Sample> = all.iter().filter(|s| s.pass > 0).collect();
    let passes_only = !flown.is_empty();
    let s: Vec<&Sample> = if passes_only { flown } else { all.iter().collect() };
    let vals = |f: &dyn Fn(&Sample) -> Option<f64>| s.iter().filter_map(|x| f(x)).collect::<Vec<f64>>();
    let avg = |f: &dyn Fn(&Sample) -> Option<f64>| {
        let v = vals(f);
        (!v.is_empty()).then(|| r1(v.iter().sum::<f64>() / v.len() as f64))
    };
    let peak = |f: &dyn Fn(&Sample) -> Option<f64>| vals(f).into_iter().fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v)))).map(r1);
    let ram_total = peak(&|x| x.ram_total_mb);
    let ram_peak = peak(&|x| x.ram_mb);
    let vram_peak = peak(&|x| x.vram_mb);
    let shared_peak = peak(&|x| x.vram_shared_mb);
    let page_in = avg(&|x| x.page_in);
    let ram_full = matches!((ram_peak, ram_total), (Some(p), Some(t)) if t > 0.0 && p >= FULL * t);
    // The card's memory full: its own nearly all in use, or most of it with more than a gigabyte
    // borrowed from the PC's (what the engine could not keep on the card).
    let vram_full = matches!((vram_peak, vram_total_mb), (Some(p), Some(t)) if t > 0.0 && (p >= FULL * t || (p >= 0.9 * t && shared_peak.unwrap_or(0.0) >= 1024.0)));
    Summary {
        samples: s.len() as u32,
        passes_only,
        cpu_avg: avg(&|x| x.cpu),
        cpu_peak: peak(&|x| x.cpu),
        cpu_game_avg: avg(&|x| x.cpu_game),
        gpu_avg: avg(&|x| x.gpu),
        gpu_peak: peak(&|x| x.gpu),
        gpu_game_avg: avg(&|x| x.gpu_game),
        ram_avg_mb: avg(&|x| x.ram_mb),
        ram_peak_mb: ram_peak,
        ram_total_mb: ram_total,
        commit_peak_mb: peak(&|x| x.commit_mb),
        commit_limit_mb: peak(&|x| x.commit_limit_mb),
        game_ram_peak_mb: peak(&|x| x.game_ram_mb),
        vram_avg_mb: avg(&|x| x.vram_mb),
        vram_peak_mb: vram_peak,
        vram_total_mb: vram_total_mb.map(r1),
        vram_shared_peak_mb: shared_peak,
        gpu_temp_avg: avg(&|x| x.gpu_temp),
        gpu_temp_max: peak(&|x| x.gpu_temp),
        page_in_avg: page_in,
        pagefile_peak_pct: peak(&|x| x.pagefile_pct),
        ram_full,
        vram_full,
        paging: page_in.is_some_and(|p| p >= PAGING),
    }
}

/// The samples of a `system.jsonl`, the lines that cannot be read left out.
#[cfg(test)]
pub fn read_jsonl(text: &str) -> Vec<Sample> {
    text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

// --- Windows ---

#[repr(C)]
struct PdhItem {
    name: *const u16,
    status: u32,
    value: f64,
}

/// `PDH_FMT_COUNTERVALUE` read as a double.
#[repr(C)]
struct PdhValue {
    status: u32,
    value: f64,
}

#[link(name = "pdh", kind = "raw-dylib")]
extern "system" {
    fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut isize) -> u32;
    fn PdhAddEnglishCounterW(query: isize, path: *const u16, user: usize, counter: *mut isize) -> u32;
    fn PdhCollectQueryData(query: isize) -> u32;
    fn PdhGetFormattedCounterArrayW(counter: isize, format: u32, size: *mut u32, count: *mut u32, items: *mut PdhItem) -> u32;
    fn PdhGetFormattedCounterValue(counter: isize, format: u32, kind: *mut u32, value: *mut PdhValue) -> u32;
    fn PdhCloseQuery(query: isize) -> u32;
}

#[repr(C)]
struct ProcessEntry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(status: *mut u64) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn GetProcessTimes(process: *mut c_void, created: *mut u64, ended: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut usize, size: u32) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
    fn Process32FirstW(snapshot: *mut c_void, entry: *mut ProcessEntry) -> i32;
    fn Process32NextW(snapshot: *mut c_void, entry: *mut ProcessEntry) -> i32;
    fn WaitForSingleObject(handle: *mut c_void, ms: u32) -> u32;
    fn GetCurrentThread() -> *mut c_void;
    fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
}

/// `D3DKMT_OPENADAPTERFROMLUID`.
#[repr(C)]
struct OpenLuid {
    low: u32,
    high: i32,
    adapter: u32,
}

/// `D3DKMT_QUERYADAPTERINFO`.
#[repr(C)]
struct AdapterQuery {
    adapter: u32,
    kind: u32,
    data: *mut c_void,
    size: u32,
}

/// `D3DKMT_ADAPTER_PERFDATA` (Windows 10 1809 and later): what Task Manager shows of a card.
#[repr(C)]
#[derive(Default)]
struct PerfData {
    physical: u32,
    memory_frequency: u64,
    max_memory_frequency: u64,
    max_memory_frequency_oc: u64,
    memory_bandwidth: u64,
    pcie_bandwidth: u64,
    fan_rpm: u32,
    power: u32,
    temperature: u32,
    power_state_override: u8,
}

#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn D3DKMTOpenAdapterFromLuid(open: *mut OpenLuid) -> i32;
    fn D3DKMTQueryAdapterInfo(query: *const AdapterQuery) -> i32;
    fn D3DKMTCloseAdapter(close: *const u32) -> i32;
}

/// `KMTQAITYPE_ADAPTERPERFDATA`.
const ADAPTER_PERF_DATA: u32 = 62;
const PDH_FMT_DOUBLE: u32 = 0x200;
const PDH_FMT_NOCAP100: u32 = 0x8000;
const PDH_MORE_DATA: u32 = 0x8000_07D2;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const SYNCHRONIZE: u32 = 0x0010_0000;
const PROCESS_VM_READ: u32 = 0x10;
const TH32CS_SNAPPROCESS: u32 = 2;
const THREAD_PRIORITY_LOWEST: i32 = -2;
const MB: f64 = 1048576.0;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: a string PDH ended with a 0, inside the buffer it filled.
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 && n < 4096 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}

/// The counters read each second, in one query.
struct Counters {
    query: isize,
    engine: Option<isize>,
    adapter: Option<isize>,
    shared: Option<isize>,
    process: Option<isize>,
    page_in: Option<isize>,
    pagefile: Option<isize>,
}

impl Counters {
    fn open() -> Option<Counters> {
        let mut query = 0isize;
        // SAFETY: a query of this process, closed in `drop`.
        if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut query) } != 0 {
            return None;
        }
        let add = |path: &str| {
            let mut c = 0isize;
            // SAFETY: a counter added to the query just opened.
            (unsafe { PdhAddEnglishCounterW(query, wide(path).as_ptr(), 0, &mut c) } == 0).then_some(c)
        };
        Some(Counters {
            query,
            engine: add(r"\GPU Engine(*)\Utilization Percentage"),
            adapter: add(r"\GPU Adapter Memory(*)\Dedicated Usage"),
            shared: add(r"\GPU Adapter Memory(*)\Shared Usage"),
            process: add(r"\GPU Process Memory(*)\Dedicated Usage"),
            page_in: add(r"\Memory\Pages Input/sec"),
            pagefile: add(r"\Paging File(_Total)\% Usage"),
        })
    }

    fn collect(&self) {
        // SAFETY: the query this holds.
        unsafe { PdhCollectQueryData(self.query) };
    }

    /// A counter's instances by name; empty when it has none yet (a rate's first reading).
    fn list(&self, counter: Option<isize>) -> Vec<(String, f64)> {
        let Some(c) = counter else { return Vec::new() };
        let (mut size, mut count) = (0u32, 0u32);
        // SAFETY: the size asked first, then a buffer of that size (in items of 24 bytes, aligned) filled.
        unsafe {
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, std::ptr::null_mut()) != PDH_MORE_DATA || size == 0 {
                return Vec::new();
            }
            let n = (size as usize).div_ceil(std::mem::size_of::<PdhItem>());
            let mut buf: Vec<PdhItem> = (0..n).map(|_| PdhItem { name: std::ptr::null(), status: 0, value: 0.0 }).collect();
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut size, &mut count, buf.as_mut_ptr()) != 0 {
                return Vec::new();
            }
            buf.iter().take(count as usize).filter(|i| i.status <= 1).map(|i| (from_wide(i.name), i.value)).collect()
        }
    }

    fn one(&self, counter: Option<isize>) -> Option<f64> {
        let c = counter?;
        let mut v = PdhValue { status: 0, value: 0.0 };
        let mut kind = 0u32;
        // SAFETY: a counter of the query this holds.
        (unsafe { PdhGetFormattedCounterValue(c, PDH_FMT_DOUBLE | PDH_FMT_NOCAP100, &mut kind, &mut v) } == 0 && v.status <= 1).then_some(v.value)
    }
}

impl Drop for Counters {
    fn drop(&mut self) {
        // SAFETY: the query this holds, closed once.
        unsafe { PdhCloseQuery(self.query) };
    }
}

/// The card's temperature (degrees) and fan (turns a minute), as its driver reports them to Windows;
/// `None` for what it does not report (a driver older than WDDM 2.5, some laptops' cards).
fn card_perf(luid: (u32, i32)) -> (Option<f64>, Option<f64>) {
    let mut open = OpenLuid { low: luid.0, high: luid.1, adapter: 0 };
    // SAFETY: an adapter opened from its LUID, asked one structure of known size, closed.
    unsafe {
        if D3DKMTOpenAdapterFromLuid(&mut open) != 0 {
            return (None, None);
        }
        let mut data = PerfData::default();
        let q = AdapterQuery { adapter: open.adapter, kind: ADAPTER_PERF_DATA, data: std::ptr::from_mut(&mut data).cast(), size: std::mem::size_of::<PerfData>() as u32 };
        let ok = D3DKMTQueryAdapterInfo(&q) == 0;
        D3DKMTCloseAdapter(&open.adapter);
        if !ok {
            return (None, None);
        }
        let t = f64::from(data.temperature) / 10.0;
        ((t > 0.0 && t < 150.0).then_some(t), (data.fan_rpm > 0 && data.fan_rpm < 20000).then_some(f64::from(data.fan_rpm)))
    }
}

/// The processes running: id, parent's id, program's name.
pub fn processes() -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    // SAFETY: a snapshot of the processes, walked and closed.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap as isize == -1 || snap.is_null() {
            return out;
        }
        let mut e = ProcessEntry { size: std::mem::size_of::<ProcessEntry>() as u32, usage: 0, pid: 0, heap: 0, module: 0, threads: 0, parent: 0, priority: 0, flags: 0, exe: [0; 260] };
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            out.push((e.pid, e.parent, from_wide(e.exe.as_ptr())));
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    out
}

/// What the sampler keeps between two readings.
struct State {
    counters: Option<Counters>,
    times: Option<(u64, u64, u64)>,
    game: Option<(u32, *mut c_void)>,
    game_times: Option<(u64, Instant)>,
    threads: f64,
}

impl State {
    fn new() -> State {
        State { counters: Counters::open(), times: None, game: None, game_times: None, threads: std::thread::available_parallelism().map_or(1, |n| n.get()) as f64 }
    }

    fn read(&mut self, s: &mut Sample, game: Option<u32>) {
        // The whole PC's processor.
        let (mut idle, mut kernel, mut user) = (0u64, 0u64, 0u64);
        // SAFETY: three numbers written by Windows.
        if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0 {
            if let Some((i, k, u)) = self.times {
                s.cpu = cpu_percent(idle.saturating_sub(i), kernel.saturating_sub(k), user.saturating_sub(u)).map(r1);
            }
            self.times = Some((idle, kernel, user));
        }
        // The memory: MEMORYSTATUSEX, its length first, then the RAM's total and free, the commit's limit and free.
        let mut m = [0u64; 8];
        m[0] = 64;
        // SAFETY: the structure Windows fills, its length set.
        if unsafe { GlobalMemoryStatusEx(m.as_mut_ptr()) } != 0 {
            s.ram_total_mb = Some(r1(m[1] as f64 / MB));
            s.ram_mb = Some(r1(m[1].saturating_sub(m[2]) as f64 / MB));
            s.commit_limit_mb = Some(r1(m[3] as f64 / MB));
            s.commit_mb = Some(r1(m[3].saturating_sub(m[4]) as f64 / MB));
        }
        // The game's process: opened once, read each time, let go when it is gone.
        if game.is_none() {
            self.close_game();
        }
        if let Some(pid) = game {
            if self.game.is_none_or(|g| g.0 != pid) {
                self.close_game();
                // SAFETY: a process of the player's own, opened to read its times and memory.
                let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ | SYNCHRONIZE, 0, pid) };
                if !h.is_null() {
                    self.game = Some((pid, h));
                }
            }
        }
        // A process that ended is let go (its handle would still answer, with nothing in it).
        // SAFETY: the process opened above, asked without waiting whether it ended.
        if self.game.is_some_and(|(_, h)| unsafe { WaitForSingleObject(h, 0) } == 0) {
            self.close_game();
        }
        if let Some((_, h)) = self.game {
            let (mut a, mut b, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
            // SAFETY: the process opened above.
            if unsafe { GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u) } != 0 {
                let now = Instant::now();
                if let Some((before, at)) = self.game_times {
                    let wall = now.duration_since(at).as_secs_f64() * 1e7 * self.threads;
                    if wall > 0.0 {
                        s.cpu_game = Some(r1((100.0 * (k + u).saturating_sub(before) as f64 / wall).clamp(0.0, 100.0)));
                    }
                }
                self.game_times = Some((k + u, now));
            }
            // PROCESS_MEMORY_COUNTERS_EX: its size first; the working set third, the private bytes tenth.
            let mut c = [0usize; 10];
            c[0] = 80;
            // SAFETY: the structure Windows fills, its size set.
            if unsafe { K32GetProcessMemoryInfo(h, c.as_mut_ptr(), 80) } != 0 {
                s.game_ram_mb = Some(r1(c[2] as f64 / MB));
                s.game_commit_mb = Some(r1(c[9] as f64 / MB));
            }
        }
        // The counters.
        let Some(c) = &self.counters else { return };
        c.collect();
        let (all, mine) = gpu_usage(&c.list(c.engine), game);
        s.gpu = all.map(r1);
        s.gpu_game = mine.map(r1);
        let adapters = c.list(c.adapter);
        if let Some((name, bytes)) = busiest_adapter(&adapters) {
            s.vram_mb = Some(r1(bytes / MB));
            s.vram_shared_mb = of_adapter(&c.list(c.shared), &name).map(|b| r1(b / MB));
            if let Some(l) = luid_of(&name) {
                (s.gpu_temp, s.gpu_fan_rpm) = card_perf(l);
            }
        }
        if let Some(pid) = game {
            s.vram_game_mb = of_process(&c.list(c.process), pid).map(|b| r1(b / MB));
        }
        s.page_in = c.one(c.page_in).map(r1);
        s.pagefile_pct = c.one(c.pagefile).map(r1);
    }

    fn close_game(&mut self) {
        if let Some((_, h)) = self.game.take() {
            // SAFETY: the handle opened in `read`, closed once.
            unsafe { CloseHandle(h) };
        }
        self.game_times = None;
    }
}

impl Drop for State {
    fn drop(&mut self) {
        self.close_game();
    }
}

// --- The thread ---

/// The sampler of a run: started with the runner, stopped at its end.
pub struct Sampler {
    stop: Arc<AtomicBool>,
    last: Arc<Mutex<Option<Sample>>>,
    thread: Option<std::thread::JoinHandle<Vec<Sample>>>,
}

impl Sampler {
    /// Reads once a second until stopped, each sample appended to `file`: the game found as the process
    /// named `exe` below the runner `runner`, `pass` the pass VIrage flies now.
    pub fn start(file: PathBuf, runner: u32, exe: String, pass: Arc<AtomicU32>) -> Sampler {
        let stop = Arc::new(AtomicBool::new(false));
        let last = Arc::new(Mutex::new(None));
        let (st, la) = (stop.clone(), last.clone());
        let thread = std::thread::Builder::new()
            .name("virage-system".into())
            .spawn(move || {
                // SAFETY: this thread's own priority, lowered: it never takes a core from the game.
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
                let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&file).ok();
                let began = Instant::now();
                let mut state = State::new();
                let mut game: Option<u32> = None;
                let mut all = Vec::new();
                let mut looked = 0u32;
                while !st.load(Ordering::SeqCst) {
                    let at = Instant::now();
                    // The game's process looked for until found (every 2 s), and again if it went.
                    if game.is_none() && looked % 2 == 0 {
                        game = game_below(&processes(), runner, &exe);
                    }
                    looked += 1;
                    let mut s = Sample { t: r1(began.elapsed().as_secs_f64()), pass: pass.load(Ordering::SeqCst), ..Default::default() };
                    state.read(&mut s, game);
                    if game.is_some() && s.game_ram_mb.is_none() {
                        game = None;
                    }
                    if let Some(f) = out.as_mut() {
                        let _ = writeln!(f, "{}", serde_json::to_string(&s).unwrap_or_default());
                    }
                    *la.lock().unwrap_or_else(|e| e.into_inner()) = Some(s.clone());
                    all.push(s);
                    // A second between two readings, the stop heard within a tenth of it.
                    while !st.load(Ordering::SeqCst) && at.elapsed() < Duration::from_secs(1) {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
                all
            })
            .ok();
        Sampler { stop, last, thread }
    }

    /// The newest sample, once (`None` until a new one came).
    pub fn take_last(&self) -> Option<Sample> {
        self.last.lock().unwrap_or_else(|e| e.into_inner()).take()
    }

    /// Stops the thread and gives every sample.
    pub fn stop(mut self) -> Vec<Sample> {
        self.stop.store(true, Ordering::SeqCst);
        self.thread.take().and_then(|t| t.join().ok()).unwrap_or_default()
    }
}

/// The card's own memory in megabytes, from its driver's key (the card with the most).
pub fn vram_total_mb() -> Option<f64> {
    crate::stats::machine()["gpus"].as_array()?.iter().filter_map(|g| g["vram_mb"].as_f64()).fold(None, |a: Option<f64>, v| Some(a.map_or(v, |a| a.max(v))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(n: &str, v: f64) -> (String, f64) {
        (n.to_string(), v)
    }

    #[test]
    fn the_cards_use_is_its_busiest_engine_for_the_pc_and_the_game() {
        let l = "luid_0x00000000_0x0000D1A2";
        let items = vec![
            it(&format!("pid_100_{l}_phys_0_eng_0_engtype_3D"), 60.0),
            it(&format!("pid_100_{l}_phys_0_eng_0_engtype_3D"), 20.0),
            it(&format!("pid_100_{l}_phys_0_eng_5_engtype_Copy"), 5.0),
            it(&format!("pid_200_{l}_phys_0_eng_0_engtype_3D"), 10.0),
            it(&format!("pid_200_{l}_phys_0_eng_7_engtype_Compute_0"), 30.0),
            it("pid_300_luid_0x00000000_0x0000AAAA_phys_0_eng_0_engtype_3D", 15.0),
            it("_Total", 99.0),
        ];
        assert_eq!(gpu_usage(&items, Some(100)), (Some(90.0), Some(80.0)), "3D of every process, then the game's own");
        assert_eq!(gpu_usage(&items, Some(999)), (Some(90.0), Some(0.0)), "a game that uses the card not at all");
        assert_eq!(gpu_usage(&items, None).1, None);
        assert_eq!(gpu_usage(&[], Some(1)), (None, None));
        assert_eq!(gpu_usage(&[it(&format!("pid_1_{l}_phys_0_eng_0_engtype_3D"), 130.0)], None).0, Some(100.0));
    }

    #[test]
    fn the_card_its_memory_and_its_luid() {
        let a = vec![it("luid_0x00000000_0x0000AAAA_phys_0", 300.0 * MB), it("luid_0x00000000_0x0000D1A2_phys_0", 9000.0 * MB)];
        let (name, bytes) = busiest_adapter(&a).unwrap();
        assert_eq!((name.as_str(), bytes / MB), ("luid_0x00000000_0x0000D1A2_phys_0", 9000.0));
        assert_eq!(of_adapter(&[it("luid_0x00000000_0x0000D1A2_phys_0", 7.0)], &name), Some(7.0));
        assert_eq!(luid_of(&name), Some((0xD1A2, 0)));
        assert_eq!(luid_of("luid_0x00000001_0x00010000_phys_0"), Some((0x10000, 1)));
        assert_eq!(luid_of("pid_1"), None);
        let p = vec![it("pid_100_luid_0x00000000_0x0000D1A2_phys_0", 2.0), it("pid_100_luid_0x00000000_0x0000AAAA_phys_0", 3.0), it("pid_1000_luid_0x00000000_0x0000D1A2_phys_0", 50.0)];
        assert_eq!(of_process(&p, 100), Some(5.0), "pid_100 is not pid_1000");
        assert_eq!(of_process(&p, 7), None);
    }

    #[test]
    fn the_processor_and_the_game_found_below_the_runner() {
        assert_eq!(cpu_percent(750, 1000, 1000), Some(62.5));
        assert_eq!(cpu_percent(0, 0, 0), None);
        let list = vec![(10, 4, "virage.exe".to_string()), (11, 10, "conhost.exe".into()), (12, 10, "larp.exe".into()), (13, 1, "larp.exe".into()), (14, 12, "x.exe".into())];
        assert_eq!(game_below(&list, 10, "LARP.EXE"), Some(12));
        assert_eq!(game_below(&[(20, 21, "larp.exe".into()), (21, 10, "step.exe".into())], 10, "larp.exe"), Some(20), "through a step of the runner's");
        assert_eq!(game_below(&list, 99, "larp.exe"), None, "another run's");
        assert_eq!(game_below(&[(5, 5, "larp.exe".into())], 10, "larp.exe"), None, "a loop is no parent");
    }

    fn s(pass: u32, cpu: f64, ram: f64, vram: f64, temp: Option<f64>) -> Sample {
        Sample { pass, cpu: Some(cpu), ram_mb: Some(ram), ram_total_mb: Some(32000.0), commit_mb: Some(ram + 5000.0), commit_limit_mb: Some(64000.0), vram_mb: Some(vram), gpu_temp: temp, page_in: Some(10.0), ..Default::default() }
    }

    #[test]
    fn the_summary_of_the_passes_and_what_was_full() {
        let all = vec![s(0, 100.0, 31000.0, 15900.0, None), s(1, 40.0, 20000.0, 9000.0, Some(60.0)), s(1, 60.0, 22000.0, 11000.0, Some(70.0)), s(2, 50.0, 21000.0, 10000.0, None)];
        let m = summary(&all, Some(16176.0));
        assert!(m.passes_only && m.samples == 3, "the load left out");
        assert_eq!((m.cpu_avg, m.cpu_peak, m.ram_peak_mb, m.ram_total_mb, m.commit_peak_mb), (Some(50.0), Some(60.0), Some(22000.0), Some(32000.0), Some(27000.0)));
        assert_eq!((m.vram_avg_mb, m.vram_peak_mb, m.gpu_temp_avg, m.gpu_temp_max, m.gpu_avg), (Some(10000.0), Some(11000.0), Some(65.0), Some(70.0), None));
        assert!(!m.ram_full && !m.vram_full && !m.paging);
        // The load alone (a run that never flew): every sample, and what was full said.
        let m = summary(&all[..1], Some(16176.0));
        assert!(!m.passes_only && m.ram_full && m.vram_full);
        // The card's memory nearly full and more than a gigabyte borrowed from the PC's.
        let mut x = s(1, 1.0, 1.0, 14800.0, None);
        x.vram_shared_mb = Some(1500.0);
        assert!(summary(&[x.clone()], Some(16176.0)).vram_full);
        assert!(!summary(&[x], None).vram_full, "the card's size unknown: not said");
        let mut p = s(1, 1.0, 1.0, 1.0, None);
        p.page_in = Some(900.0);
        assert!(summary(&[p], None).paging);
        assert_eq!(summary(&[], None), Summary::default());
    }

    #[test]
    fn the_samples_written_and_read_back() {
        let a = s(3, 12.5, 100.0, 200.0, Some(55.5));
        let line = serde_json::to_string(&a).unwrap();
        assert!(!line.contains("gpu_game"), "what was not read is not written");
        let back = read_jsonl(&format!("{line}\nnot json\n{line}\n"));
        assert_eq!(back, vec![a.clone(), a]);
    }

    /// What the counters give on this PC: `cargo test --offline probe_this_pc -- --ignored --nocapture`.
    /// Only reads (the counters, the card's data); starts nothing.
    #[test]
    #[ignore]
    fn probe_this_pc() {
        let mut st = State::new();
        let c = st.counters.as_ref().unwrap();
        println!("counters: engine {:?} adapter {:?} shared {:?} process {:?} page_in {:?} pagefile {:?}", c.engine.is_some(), c.adapter.is_some(), c.shared.is_some(), c.process.is_some(), c.page_in.is_some(), c.pagefile.is_some());
        let me = std::process::id();
        for i in 0..3 {
            let mut s = Sample::default();
            st.read(&mut s, Some(me));
            println!("{i}: {}", serde_json::to_string(&s).unwrap());
            std::thread::sleep(Duration::from_secs(1));
        }
        let c = st.counters.as_ref().unwrap();
        let a = c.list(c.adapter);
        println!("adapters: {a:?}");
        println!("engines listed: {}", c.list(c.engine).len());
        println!("card total: {:?}", vram_total_mb());
    }
}
