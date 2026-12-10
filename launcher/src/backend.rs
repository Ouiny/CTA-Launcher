//! Profiles, settings, capture of what a profile bat would launch, and the launch itself.
//!
//! The bats stay the source of truth: a profile is captured by running a copy of its bat
//! whose final `start ... run ...` line is replaced by a dump of the environment it built.
//! The launcher then applies the user's overrides on top and starts the exe itself.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The game executable `config.bat` names (`GAME_EXE`, with `%GAME_DIR%`
/// expanded), and whether that file exists.
pub fn game_exe(root: &Path) -> (Option<String>, bool) {
    let Ok(t) = fs::read_to_string(root.join("config.bat")) else { return (None, false) };
    let re = Regex::new(r#"(?im)^\s*set\s+"(GAME_DIR|GAME_EXE)=([^"]*)""#).unwrap();
    let (mut dir, mut exe) = (None, None);
    for c in re.captures_iter(&t) {
        if c[1].eq_ignore_ascii_case("GAME_DIR") {
            dir = Some(c[2].to_string());
        } else {
            exe = Some(c[2].to_string());
        }
    }
    let exe = exe.map(|e| match &dir {
        Some(d) => e.replace("%GAME_DIR%", d),
        None => e,
    });
    let ok = exe.as_deref().is_some_and(|e| Path::new(e).is_file());
    (exe, ok)
}

/// A Windows file dialog, in front of the launcher, for the game's
/// executable; `None` when cancelled.
pub fn pick_game_exe(start: Option<&str>) -> Option<PathBuf> {
    let dir = start
        .and_then(|s| Path::new(s).parent())
        .filter(|p| p.is_dir())
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{{TopMost=$true}}; \
         $d=New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title='Claude Theft Auto : choisis l''exe du jeu (game_scarlett_master.exe)'; \
         $d.Filter='Exe du jeu (*.exe)|*.exe'; $d.InitialDirectory='{}'; \
         if($d.ShowDialog($o) -eq 'OK'){{$d.FileName}}",
        dir.replace('\'', "''")
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
}

/// The names a player's own cover can have beside the launcher, with the
/// image type of each.
pub const COVERS: [(&str, &str); 3] = [("cover.webp", "webp"), ("cover.png", "png"), ("cover.jpg", "jpeg")];

/// A file dialog for the player's own cover; `None` when cancelled.
pub fn pick_cover() -> Option<PathBuf> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{TopMost=$true}; \
         $d=New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title='Claude Theft Auto : image'; \
         $d.Filter='Images (*.webp;*.png;*.jpg;*.jpeg)|*.webp;*.png;*.jpg;*.jpeg'; \
         if($d.ShowDialog($o) -eq 'OK'){$d.FileName}";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
}

/// Makes `picked` the cover (copied beside the launcher under the name of
/// its type), or with `None` goes back to the launcher's own drawing. The
/// cover there was is kept as `cover_precedente.*`, not deleted.
pub fn set_cover(root: &Path, picked: Option<&Path>) -> Result<(), String> {
    let name = match picked {
        Some(p) => Some(match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
            "webp" => "cover.webp",
            "png" => "cover.png",
            "jpg" | "jpeg" => "cover.jpg",
            _ => return Err("Image refusée : webp, png ou jpg.".into()),
        }),
        None => None,
    };
    let bytes = match picked {
        Some(p) => Some(fs::read(p).map_err(|e| format!("Image illisible : {e}"))?),
        None => None,
    };
    for (old, _) in COVERS {
        let from = root.join(old);
        if from.exists() {
            let _ = fs::rename(&from, root.join(old.replace("cover", "cover_precedente")));
        }
    }
    match (name, bytes) {
        (Some(name), Some(bytes)) => fs::write(root.join(name), bytes).map_err(|e| format!("Image non copiée : {e}")),
        _ => Ok(()),
    }
}

/// Writes `config.bat` for this game executable.
pub fn set_game_exe(root: &Path, exe: &Path) -> Result<(), String> {
    let dir = exe.parent().ok_or("chemin sans dossier")?;
    let name = exe.file_name().ok_or("chemin sans nom de fichier")?.to_string_lossy();
    let t = format!(
        "@echo off\r\nREM Claude Theft Auto: the game folder, written by the launcher (UTF-8 no BOM)\r\nset \"GAME_DIR={}\"\r\nset \"GAME_EXE=%GAME_DIR%\\{}\"\r\n",
        dir.display(),
        name
    );
    fs::write(root.join("config.bat"), t).map_err(|e| e.to_string())
}

const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;

pub const BAT_PREFIX: &str = "Claude Theft Auto - ";

/// Where the emulator lives: next to this exe when `config.bat` is there, else the
/// `--root <dir>` argument, else the known local folder.
pub fn find_root() -> PathBuf {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--root" {
            if let Some(p) = args.next() {
                return PathBuf::from(p);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("config.bat").exists() {
                return dir.to_path_buf();
            }
            if let Some(up) = dir.parent() {
                let sib = up.join("game");
                if sib.join("config.bat").exists() {
                    return sib;
                }
            }
        }
    }
    // A first start: everything is made beside the launcher.
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)).unwrap_or_default()
}

/// Launcher data: settings, run history and kept logs (`<root>\logs\launcher`).
pub fn store_dir(root: &Path) -> PathBuf {
    let d = root.join("logs").join("launcher");
    let _ = fs::create_dir_all(d.join("runs"));
    d
}

#[derive(Serialize, Clone)]
pub struct Profile {
    pub id: String,
    pub file: String,
}

pub fn profiles(root: &Path) -> Vec<Profile> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(root) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if let Some(rest) = name.strip_prefix(BAT_PREFIX) {
                if let Some(id) = rest.strip_suffix(".bat") {
                    out.push(Profile { id: id.to_string(), file: name.clone() });
                }
            }
        }
    }
    let rank = |id: &str| match id {
        "MERGE" => 0,
        "PATCH" => 1,
        "W16" => 2,
        "DIAG" => 3,
        _ => 4,
    };
    out.sort_by(|a, b| rank(&a.id).cmp(&rank(&b.id)).then(a.id.cmp(&b.id)));
    out
}

fn default_console() -> String {
    "series-s".into()
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub profile: String,
    pub framegen: bool,
    pub safe: bool,
    pub cpu_path: String,
    /// The console the title sees (`--console`): `series-s` or `series-x`.
    #[serde(default = "default_console")]
    pub console: String,
    /// `Some(v)`: set the variable to `v`; `None`: remove it.
    pub overrides: BTreeMap<String, Option<String>>,
    /// Choices the interface turns into variables (output height, aspect, ...).
    #[serde(default)]
    pub display: BTreeMap<String, String>,
}

pub fn load_settings(root: &Path, profiles: &[Profile]) -> Settings {
    let path = store_dir(root).join("settings.json");
    if let Ok(t) = fs::read_to_string(&path) {
        if let Ok(s) = serde_json::from_str::<Settings>(&t) {
            return s;
        }
    }
    // First start: follow the dev launcher's frame generation choice.
    let framegen = fs::read_to_string(root.join("launcher_prefs.bat"))
        .map(|t| t.contains("XEN_FRAMEGEN=1"))
        .unwrap_or(false);
    let profile = profiles
        .iter()
        .find(|p| p.id == "MERGE")
        .or_else(|| profiles.iter().find(|p| p.id == "PATCH"))
        .or(profiles.first())
        .map(|p| p.id.clone())
        .unwrap_or_default();
    Settings { profile, framegen, safe: false, cpu_path: "auto".into(), console: default_console(), overrides: BTreeMap::new(), display: BTreeMap::new() }
}

pub fn save_settings(root: &Path, s: &Settings) -> Result<(), String> {
    let t = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(store_dir(root).join("settings.json"), t).map_err(|e| e.to_string())
}

#[derive(Serialize, Clone)]
pub struct Captured {
    /// Every `VICTORY_*` the bat set, before the user's overrides.
    pub env: BTreeMap<String, String>,
    pub exe: String,
    pub args: Vec<String>,
    pub variant: Option<String>,
    pub log_file: Option<String>,
}

/// Run a copy of the profile's bat that dumps its environment instead of starting the game.
pub fn capture(root: &Path, s: &Settings) -> Result<Captured, String> {
    let file = format!("{BAT_PREFIX}{}.bat", s.profile);
    let src = fs::read(root.join(&file)).map_err(|e| format!("Profil introuvable ({file}) : {e}"))?;
    let text = String::from_utf8_lossy(&src);
    let start = Regex::new(r#"(?i)^\s*start\s+""\s+(?:/\S+\s+)*("[^"]+"|\S+)\s+(.*)$"#).unwrap();
    let mut out = Vec::new();
    let mut found = false;
    for line in text.split('\n') {
        let line = line.trim_end_matches('\r');
        let t = line.trim().to_ascii_lowercase();
        if !found {
            if let Some(c) = start.captures(line) {
                if c[2].to_ascii_lowercase().contains("run ") {
                    let exe = c[1].trim_matches('"');
                    out.push(r#">"%XEN_ENV_DUMP%" set"#.to_string());
                    out.push(format!(r#">>"%XEN_ENV_DUMP%" echo XEN_LAUNCH_EXE={exe}"#));
                    out.push(format!(r#">>"%XEN_ENV_DUMP%" echo XEN_LAUNCH_ARGS={}"#, &c[2]));
                    out.push("exit /b 0".to_string());
                    found = true;
                    continue;
                }
            }
        }
        if t == "pause" || t.starts_with("pause ") || t.starts_with("pause>") {
            out.push("rem pause".to_string());
        } else {
            out.push(line.to_string());
        }
    }
    if !found {
        return Err(format!("Ligne de lancement introuvable dans {file}"));
    }
    let store = store_dir(root);
    let tmp = root.join(format!(".xen_capture_{}.bat", s.profile));
    let dump = store.join("capture_env.txt");
    let _ = fs::remove_file(&dump);
    fs::write(&tmp, out.join("\r\n")).map_err(|e| e.to_string())?;
    let line = format!(
        r#"/d /c call "{}" --no-gui {} {}"#,
        tmp.display(),
        if s.framegen { "--fg" } else { "--nofg" },
        if s.safe { "--safe" } else { "--main" }
    );
    let res = Command::new("cmd")
        .raw_arg(line)
        .current_dir(root)
        .env("XEN_ENV_DUMP", &dump)
        .env("XEN_CPU_PATH", &s.cpu_path)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let _ = fs::remove_file(&tmp);
    let res = res.map_err(|e| e.to_string())?;
    let bytes = fs::read(&dump).map_err(|_| {
        let msg = String::from_utf8_lossy(&res.stdout);
        let last = msg.lines().filter(|l| !l.trim().is_empty()).last().unwrap_or("").trim().to_string();
        format!("Le bat s'est arrêté avant le lancement. {last}")
    })?;
    let _ = fs::remove_file(&dump);
    let text = String::from_utf8_lossy(&bytes);
    let mut env = BTreeMap::new();
    let (mut exe, mut args, mut variant) = (String::new(), String::new(), None);
    for l in text.lines() {
        let Some((k, v)) = l.split_once('=') else { continue };
        match k {
            "XEN_LAUNCH_EXE" => exe = v.trim().to_string(),
            "XEN_LAUNCH_ARGS" => args = v.trim().to_string(),
            "XEN_VARIANT" => variant = Some(v.trim().to_string()),
            _ if k.starts_with("VICTORY_") => {
                env.insert(k.to_string(), v.to_string());
            }
            _ => {}
        }
    }
    if exe.is_empty() || !Path::new(&exe).exists() {
        return Err(format!("Exe introuvable : {exe}"));
    }
    let log_file = env.get("VICTORY_LOG_FILE").cloned();
    let mut args = split_args(&args);
    // The console chosen in the launcher replaces the bat's `--console`.
    if matches!(s.console.as_str(), "series-s" | "series-x") {
        if let Some(i) = args.iter().position(|a| a == "--console") {
            if i + 1 < args.len() {
                args[i + 1] = s.console.clone();
            }
        }
    }
    Ok(Captured { env, exe, args, variant, log_file })
}

/// Split a command line on spaces, keeping quoted parts together (quotes removed).
fn split_args(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut q) = (Vec::new(), String::new(), false);
    for ch in s.chars() {
        match ch {
            '"' => q = !q,
            ' ' if !q => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The profile's environment with the user's overrides applied.
pub fn final_env(cap: &Captured, s: &Settings) -> BTreeMap<String, String> {
    let mut env = cap.env.clone();
    for (k, v) in &s.overrides {
        match v {
            Some(v) => {
                env.insert(k.clone(), v.clone());
            }
            None => {
                env.remove(k);
            }
        }
    }
    env
}

pub fn launch(root: &Path, cap: &Captured, env: &BTreeMap<String, String>) -> Result<Child, String> {
    let mut cmd = Command::new(&cap.exe);
    cmd.args(&cap.args).current_dir(root);
    for (k, _) in std::env::vars() {
        if k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    cmd.envs(env);
    cmd.creation_flags(CREATE_NEW_CONSOLE | ABOVE_NORMAL_PRIORITY_CLASS);
    cmd.spawn().map_err(|e| format!("Lancement impossible : {e}"))
}

/// Makes the host pipelines earlier runs drew with (`warm --used`), with the
/// run's own environment so that they are the ones the run will ask for. It
/// goes on where it stopped; with nothing left it takes a second or two.
/// `said` is given each line it prints; the last one is returned.
pub fn warm(root: &Path, cap: &Captured, env: &BTreeMap<String, String>, mut said: impl FnMut(&str)) -> Result<String, String> {
    use std::io::{BufRead, BufReader};
    let mut cmd = Command::new(&cap.exe);
    cmd.args(["warm", "--used"]).current_dir(root);
    for (k, _) in std::env::vars() {
        if k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    cmd.envs(env).env_remove("VICTORY_LOG_FILE");
    cmd.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    cmd.creation_flags(CREATE_NO_WINDOW);
    let mut child = cmd.spawn().map_err(|e| format!("Préchauffage impossible : {e}"))?;
    let mut last = String::new();
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let line = line.trim().to_string();
            if !line.is_empty() {
                said(&line);
                last = line;
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() {
        Ok(last)
    } else {
        Err(format!("Le préchauffage s'est arrêté ({status}). {last}"))
    }
}

pub fn open_in_explorer(path: &Path) {
    let mut cmd = Command::new("explorer");
    if path.is_file() {
        cmd.raw_arg(format!(r#"/select,"{}""#, path.display()));
    } else {
        cmd.arg(path);
    }
    let _ = cmd.spawn();
}

#[derive(Serialize, Default, Clone)]
pub struct Hardware {
    pub cpu: String,
    pub gpu: String,
    pub ram_gb: f64,
    pub avx2: bool,
    pub avx512: bool,
    /// The primary screen's size in pixels (0 if unknown).
    pub screen_w: u32,
    pub screen_h: u32,
}

static SCREEN: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();

/// Records the primary screen's size, read from the window system at start.
pub fn set_screen(w: u32, h: u32) {
    let _ = SCREEN.set((w, h));
}

pub fn hardware() -> Hardware {
    let mut hw = Hardware {
        avx2: std::arch::is_x86_feature_detected!("avx2"),
        avx512: std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("avx512bw")
            && std::arch::is_x86_feature_detected!("avx512vl")
            && std::arch::is_x86_feature_detected!("avx512dq"),
        ..Default::default()
    };
    (hw.screen_w, hw.screen_h) = SCREEN.get().copied().unwrap_or((0, 0));
    let ps = "$c=(Get-CimInstance Win32_Processor|Select -First 1).Name; \
              $g=(Get-CimInstance Win32_VideoController|Where-Object {$_.Name -notmatch 'Basic|Virtual|Remote'}|Select -First 1).Name; \
              $r=(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory; \
              Write-Output \"$c`n$g`n$r\"";
    if let Ok(o) = Command::new("powershell")
        .args(["-NoProfile", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        let t = String::from_utf8_lossy(&o.stdout);
        let mut l = t.lines();
        hw.cpu = l.next().unwrap_or("").trim().to_string();
        hw.gpu = l.next().unwrap_or("").trim().to_string();
        hw.ram_gb = l.next().unwrap_or("0").trim().parse::<f64>().unwrap_or(0.0) / 1_073_741_824.0;
    }
    hw
}

/// The folder of the Larp engine, when it is installed beside the launcher
/// (`<root>\larp`, laid out as Larp's own package: `bin\larp.exe`,
/// `cache`, `data`, `logs`).
pub fn larp_dir(root: &Path) -> Option<PathBuf> {
    let d = root.join("larp");
    d.join("bin").join("larp.exe").is_file().then_some(d)
}

/// Whether the run uses the Larp engine: it is the engine wherever it is installed.
pub fn larp_chosen(root: &Path, _s: &Settings) -> bool {
    larp_dir(root).is_some()
}

/// Starts the game with the Larp engine, as its own `launch.ps1` does:
/// the console, the frame rate and the stream budget from the settings,
/// its output in `<larp>\logs\play.log`. The log's path is returned.
pub fn launch_larp(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    let dir = larp_dir(root).ok_or("Moteur Larp introuvable (larp\\bin\\larp.exe)")?;
    let (game, ok) = game_exe(root);
    let game = game.filter(|_| ok).ok_or("Exe du jeu introuvable")?;
    let bin = dir.join("bin");
    let logs = dir.join("logs");
    for d in [dir.join("cache"), dir.join("data"), logs.clone()] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    // Over the whole screen unless the player chose otherwise, in the file so
    // that the choice stays the player's.
    if larp_settings(root).iter().any(|s| s.key == "borderless" && s.value == "default") {
        let _ = set_larp_setting(root, "borderless", "on");
    }
    let log = logs.join("play.log");
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    let get = |k: &str, d: &str| s.display.get(k).cloned().unwrap_or_else(|| d.to_string());
    let mut cmd = Command::new(bin.join("larp.exe"));
    cmd.arg("run").arg(&game).arg("--execute");
    if s.console == "series-s" {
        cmd.args(["--console", "series-s"]);
    }
    let budget = get("larp_stream_budget", "default");
    if budget.parse::<u32>().is_ok() {
        cmd.args(["--stream-budget", &budget]);
    }
    cmd.arg("--");
    if get("larp_intro", "0") != "1" {
        cmd.arg("-skipToIIS");
    }
    cmd.current_dir(&dir);
    for (k, _) in std::env::vars() {
        if k.starts_with("LARP_") || k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    // The frame rate, the upscaler and the rest come from the engine's own
    // settings file, which this launcher and the menu over the game both write.
    cmd.env("LARP_CACHE_DIR", dir.join("cache"))
        .env("LARP_DATA_DIR", dir.join("data"))
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_FSR_PATH", bin.join("fsr"));
    // How the game prepares its shaders at its menu: the workers, and what it waits for.
    let workers = get("larp_workers", "");
    if ["low", "medium", "high", "max"].contains(&workers.as_str()) {
        cmd.env("LARP_PIPELINE_WORKERS", &workers);
    }
    if get("larp_hold", "") == "drawn" {
        cmd.env("LARP_PIPELINE_HOLD", "drawn");
    }
    // The variables the settings name themselves (`LARP_*` overrides).
    for (k, v) in &s.overrides {
        if let (true, Some(v)) = (k.starts_with("LARP_"), v) {
            cmd.env(k, v);
        }
    }
    cmd.stdout(out).stderr(err);
    cmd.creation_flags(ABOVE_NORMAL_PRIORITY_CLASS);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

/// One option of the Larp engine's settings file (the one its menu over
/// the game, F10, reads and writes): `data\7952987A\settings.ini`.
#[derive(Serialize, Clone)]
pub struct LarpSetting {
    pub key: String,
    pub section: String,
    pub label: String,
    pub about: String,
    pub values: Vec<String>,
    pub value: String,
}

fn larp_settings_file(root: &Path) -> Option<PathBuf> {
    Some(larp_dir(root)?.join("data").join("7952987A").join("settings.ini"))
}

/// The options of the file as it describes them itself: the comment above
/// each key gives its label, what it does, and its values.
pub fn larp_settings(root: &Path) -> Vec<LarpSetting> {
    let Some(text) = larp_settings_file(root).and_then(|p| fs::read_to_string(p).ok()) else {
        return Vec::new();
    };
    let (mut out, mut section, mut notes) = (Vec::new(), String::new(), Vec::<String>::new());
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if let Some(c) = line.strip_prefix(';') {
            notes.push(c.trim().to_string());
        } else if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            notes.clear();
        } else if let Some((k, v)) = line.split_once('=') {
            let first = notes.iter().rev().find(|n| !n.starts_with("Values:")).cloned().unwrap_or_default();
            let (label, about) = first.split_once(". ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((first.clone(), String::new()));
            let values = notes
                .iter()
                .find_map(|n| n.strip_prefix("Values:"))
                .map(|v| v.split(". Takes effect").next().unwrap_or("").split(", ").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default();
            out.push(LarpSetting { key: k.trim().to_string(), section: section.clone(), label, about, values, value: v.trim().to_string() });
            notes.clear();
        } else {
            notes.clear();
        }
    }
    out
}

/// Sets one option in the file, its comments kept; only a value the file
/// lists for that key is written.
pub fn set_larp_setting(root: &Path, key: &str, value: &str) -> Result<(), String> {
    let known = larp_settings(root);
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let path = larp_settings_file(root).ok_or("Moteur Larp introuvable")?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines: Vec<String> = text
        .lines()
        .map(|l| match l.split_once('=') {
            Some((k, _)) if !l.trim_start().starts_with(';') && k.trim() == key => format!("{key} = {value}"),
            _ => l.to_string(),
        })
        .collect();
    fs::write(&path, lines.join(nl) + nl).map_err(|e| e.to_string())
}

/// Empties the Larp engine's shader caches (translations and pipelines); the
/// next start makes them again.
pub fn clear_larp_cache(root: &Path) -> Result<(), String> {
    let cache = larp_dir(root).ok_or("Moteur Larp introuvable")?.join("cache");
    for name in ["shaders", "pipelines"] {
        let d = cache.join(name);
        if d.is_dir() {
            fs::remove_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    Ok(())
}

/// The pad controls Larp's mouse and keyboard reads from `bindings.ini`
/// (larp-hle `gameinput/mnk.rs`: `BUTTON_NAMES` and `AXES`), in its spelling.
pub const LARP_CONTROLS: [&str; 24] = [
    "MoveUp", "MoveDown", "MoveLeft", "MoveRight", "A", "X", "LS", "RT", "LT", "B", "RB", "LB", "RS", "Y", "DpadRight", "DpadLeft",
    "DpadUp", "DpadDown", "Menu", "View", "LookUp", "LookDown", "LookLeft", "LookRight",
];

/// The key names the engine reads (`mnk::key`) besides a letter, a digit and `0x` and a
/// virtual key, in its spelling.
const LARP_KEY_NAMES: [&str; 19] = [
    "Mouse1", "Mouse2", "Mouse3", "Mouse4", "Mouse5", "WheelUp", "WheelDown", "Backspace", "Tab", "Enter", "Shift", "Ctrl", "Alt", "Esc",
    "Space", "Left", "Up", "Right", "Down",
];

/// The file the Larp package ships: Darner's keys (the engine's `DEFAULT_BINDINGS`,
/// without its `Sensitivity`, which the engine skips) under the package's comments.
/// The engine does not write the file back when it is missing (it then uses those
/// keys from memory), so restoring the defaults writes this text.
const LARP_BINDINGS_DEFAULT: &str = "# Keys for mouse and keyboard as in Darner (darner_mouse = on in options.ini).
# One line per pad control: control = key, key, ...  (# starts a comment)
# Keys: letters and digits, Space, Enter, Esc, Tab, Shift, Ctrl, Alt, Backspace,
# Up, Down, Left, Right, Mouse1 (left), Mouse2 (right), Mouse3 (middle), Mouse4, Mouse5.
# Read at the start: a change takes effect at the next start.
MoveUp = W
MoveDown = S
MoveLeft = A
MoveRight = D
RT = Mouse1
LT = Mouse2
A = Shift, Enter
B = R, Backspace
X = Space
Y = F
LB = Tab
RB = Q
LS = Ctrl
RS = Mouse3
Menu = Esc
View = V
DpadUp = Up
DpadDown = Down
DpadLeft = Left
DpadRight = Right
";

/// One pad control of `bindings.ini` and the keys that press it, as the file names them.
#[derive(Serialize, Clone)]
pub struct LarpBinding {
    pub control: String,
    pub keys: Vec<String>,
    /// What the file says after `#` on the control's lines.
    pub note: String,
}

/// The keys of every control, whether the file is there (without it the engine uses
/// the defaults), and the first line the engine would refuse: one such line and the
/// engine drops the whole file for the defaults.
#[derive(Serialize, Clone)]
pub struct LarpBindings {
    pub items: Vec<LarpBinding>,
    pub file: bool,
    pub problem: Option<String>,
}

fn larp_bindings_file(root: &Path) -> Option<PathBuf> {
    Some(larp_dir(root)?.join("bindings.ini"))
}

/// A key as the engine reads it, in its spelling: a letter (a US keyboard's, by its
/// place for the letters the engine reads so), a digit, a name, or `0x` and a
/// virtual key from 1 to 254. `None` for what the engine refuses.
fn larp_key(name: &str) -> Option<String> {
    let n = name.trim();
    if n.len() == 1 && n.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(n.to_ascii_uppercase());
    }
    if let Some(hex) = n.strip_prefix("0x").or_else(|| n.strip_prefix("0X")) {
        let vk = u8::from_str_radix(hex, 16).ok().filter(|v| *v > 0 && *v < 255)?;
        return Some(format!("0x{vk:02X}"));
    }
    LARP_KEY_NAMES.iter().find(|k| k.eq_ignore_ascii_case(n)).map(|k| k.to_string())
}

/// Keys the engine keeps for itself while the game runs: F6 (the mouse let go), F7 to
/// F10 (its own), and the virtual keys of `[` and `]` (the mouse's sensitivity).
fn larp_key_reserved(key: &str) -> bool {
    key.strip_prefix("0x").and_then(|h| u8::from_str_radix(h, 16).ok()).is_some_and(|vk| (0x75..=0x79).contains(&vk) || vk == 0xDB || vk == 0xDD)
}

/// A line's code and its comment (from `#`), as the engine splits them.
fn code_and_note(line: &str) -> (&str, &str) {
    line.find('#').map_or((line, ""), |i| (&line[..i], &line[i..]))
}

fn parse_larp_bindings(text: &str) -> (Vec<LarpBinding>, Option<String>) {
    let mut items: Vec<LarpBinding> = LARP_CONTROLS.iter().map(|c| LarpBinding { control: c.to_string(), keys: Vec::new(), note: String::new() }).collect();
    let mut problem = None;
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let (code, note) = code_and_note(line);
        if code.trim().is_empty() {
            continue;
        }
        let mut bad = || if problem.is_none() { problem = Some(format!("{} : {}", i + 1, line.trim())) };
        let Some((name, keys)) = code.split_once('=') else {
            bad();
            continue;
        };
        // The old stick mode's setting, which the engine skips.
        if name.trim().eq_ignore_ascii_case("Sensitivity") {
            continue;
        }
        let Some(b) = items.iter_mut().find(|b| b.control.eq_ignore_ascii_case(name.trim())) else {
            bad();
            continue;
        };
        for k in keys.split(',') {
            match larp_key(k) {
                Some(k) if !b.keys.contains(&k) => b.keys.push(k),
                Some(_) => {}
                None => bad(),
            }
        }
        let note = note.trim_start_matches('#').trim();
        if !note.is_empty() {
            b.note = if b.note.is_empty() { note.to_string() } else { format!("{} {note}", b.note) };
        }
    }
    (items, problem)
}

/// Larp's mouse and keyboard keys (`<larp>\bindings.ini`); the package's defaults when
/// the file is missing, as the engine does. Nothing without the engine.
pub fn larp_bindings(root: &Path) -> LarpBindings {
    let Some(path) = larp_bindings_file(root) else {
        return LarpBindings { items: Vec::new(), file: false, problem: None };
    };
    let text = fs::read_to_string(&path).ok();
    let (items, problem) = parse_larp_bindings(text.as_deref().unwrap_or(LARP_BINDINGS_DEFAULT));
    LarpBindings { items, file: text.is_some(), problem }
}

/// `text` with each control of `changes` bound to its keys: its first line rewritten
/// in place (its indent and comment kept), its other lines dropped, a line added at
/// the end for a control the file lacks; a control left with no key loses its lines,
/// since an empty one is refused. Every other byte is kept.
fn rebind(text: &str, changes: &[(String, Vec<String>)]) -> Result<String, String> {
    let mut want: Vec<(&str, Vec<String>, bool)> = Vec::new();
    for (control, keys) in changes {
        let c = *LARP_CONTROLS.iter().find(|c| c.eq_ignore_ascii_case(control.trim())).ok_or(format!("Commande inconnue : {control}"))?;
        let mut ks: Vec<String> = Vec::new();
        for k in keys {
            let k = larp_key(k).ok_or(format!("Touche refusée par le moteur : {k}"))?;
            if larp_key_reserved(&k) {
                return Err(format!("Touche réservée par le moteur : {k}"));
            }
            if !ks.contains(&k) {
                ks.push(k);
            }
        }
        want.push((c, ks, false));
    }
    let (bom, text) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::from(bom);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let (code, note) = code_and_note(body);
        let hit = code.split_once('=').and_then(|(name, _)| want.iter_mut().find(|w| w.0.eq_ignore_ascii_case(name.trim())));
        let Some(w) = hit else {
            out.push_str(line);
            continue;
        };
        if !w.2 && !w.1.is_empty() {
            let indent = &code[..code.len() - code.trim_start().len()];
            let sep = if note.is_empty() { "" } else { " " };
            out.push_str(&format!("{indent}{} = {}{sep}{note}{}", w.0, w.1.join(", "), &line[body.len()..]));
        }
        w.2 = true;
    }
    for (c, keys, _) in want.iter().filter(|w| !w.2 && !w.1.is_empty()) {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(nl);
        }
        out.push_str(&format!("{c} = {}{nl}", keys.join(", ")));
    }
    Ok(out)
}

/// Binds controls to keys in `bindings.ini` ([`rebind`]): one control, or two at once
/// when a key moves from one to another. Made from the defaults when the file is
/// missing; only names the engine reads and does not keep for itself are written.
pub fn set_larp_binding(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let path = larp_bindings_file(root).ok_or("Moteur Larp introuvable")?;
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LARP_BINDINGS_DEFAULT.to_string(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let new = rebind(&text, changes)?;
    fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))
}

/// Puts the package's `bindings.ini` back, the file before kept as `bindings.ini.bak`.
pub fn reset_larp_bindings(root: &Path) -> Result<(), String> {
    let path = larp_bindings_file(root).ok_or("Moteur Larp introuvable")?;
    if path.is_file() {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("bindings.ini.bak: {e}"))?;
    }
    fs::write(&path, LARP_BINDINGS_DEFAULT).map_err(|e| format!("{}: {e}", path.display()))
}

/// `larp warm` with no game running, in the environment a run gets so that
/// the pipelines it counts or makes are the ones the run asks for; its
/// output piped, no window.
fn larp_warm_cmd(root: &Path, s: &Settings) -> Result<Command, String> {
    let dir = larp_dir(root).ok_or("Moteur Larp introuvable")?;
    let bin = dir.join("bin");
    let mut cmd = Command::new(bin.join("larp.exe"));
    cmd.arg("warm").current_dir(&dir);
    for (k, _) in std::env::vars() {
        if k.starts_with("LARP_") || k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    cmd.env("LARP_CACHE_DIR", dir.join("cache"))
        .env("LARP_DATA_DIR", dir.join("data"))
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_FSR_PATH", bin.join("fsr"));
    let workers = s.display.get("larp_workers").cloned().unwrap_or_default();
    if ["low", "medium", "high", "max"].contains(&workers.as_str()) {
        cmd.env("LARP_PIPELINE_WORKERS", &workers);
    }
    for (k, v) in &s.overrides {
        if let (true, Some(v)) = (k.starts_with("LARP_") && k != "LARP_PIPELINE_HOLD", v) {
            cmd.env(k, v);
        }
    }
    cmd.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    cmd.creation_flags(CREATE_NO_WINDOW);
    Ok(cmd)
}

/// Makes the host pipelines earlier runs listed (`larp warm`). `started` is
/// given the process's id, `said` each count (made, of); the last count is
/// returned. Stopped part-way, a later one goes on from what is on disk.
pub fn warm_larp(root: &Path, s: &Settings, started: impl FnOnce(u32), mut said: impl FnMut(u64, u64)) -> Result<(u64, u64), String> {
    use std::io::{BufRead, BufReader};
    let mut child = larp_warm_cmd(root, s)?.spawn().map_err(|e| format!("Préchauffe impossible : {e}"))?;
    started(child.id());
    let mut last = (0, 0);
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            // `warm <made> / <of>`, and `warm done <made> / <of> in <s> s` at the end.
            let n: Vec<u64> = line.split_whitespace().filter_map(|w| w.parse().ok()).collect();
            if line.starts_with("warm") && n.len() >= 2 {
                last = (n[0], n[1]);
                said(n[0], n[1]);
            }
        }
    }
    let _ = child.wait();
    Ok(last)
}

/// How many of the pipelines earlier runs listed a warm-up would still make,
/// as `larp warm --check` counts them: (missing, of). `None` when the engine
/// cannot say: an engine without `--check` (an error from its command line),
/// no answer within 20 s, or a line of a real warm-up, which is then stopped
/// at once so that a check never makes anything.
pub fn warm_check_larp(root: &Path, s: &Settings) -> Option<(u64, u64)> {
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::{Duration, Instant};
    let mut child = larp_warm_cmd(root, s).ok()?.arg("--check").spawn().ok()?;
    let end = Instant::now() + Duration::from_secs(20);
    // The lines come through a thread so that a silent engine is waited for no longer than the deadline.
    let (tx, rx) = std::sync::mpsc::channel();
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
    }
    let mut found = None;
    let ended = loop {
        match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(line) => match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["warm", "check", missing, "/", of] => found = missing.parse().ok().zip(of.parse().ok()),
                ["warm", ..] => break false,
                _ => {}
            },
            Err(RecvTimeoutError::Disconnected) => break true,
            Err(RecvTimeoutError::Timeout) => break false,
        }
    };
    // Its output closed: the process is ending, and has until the deadline to.
    while ended && Instant::now() < end {
        match child.try_wait() {
            Ok(Some(status)) => return found.filter(|_| status.success()),
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

/// Each engine the launcher can install: where its releases are, and how
/// the name of its archive ends there. larp-amd is the Radeon fork this
/// launcher was made for and our fork (the one with `larp warm`) goes over
/// it; LarpCity, the project both come from, has one archive per card maker.
pub const ENGINES: [(&str, &str, &str); 5] = [
    ("larp", "iceboerg00/larp-amd", ".zip"),
    ("cta", "Ouiny/CTA-Engine", ".zip"),
    ("city-nv", "larpcity/larp", "-windows-FULL.zip"),
    ("city-amd", "larpcity/larp", "-windows-amd-FULL.zip"),
    ("city-arc", "larpcity/larp", "-windows-arc-FULL.zip"),
];

/// The engine made for this PC's graphics card: a GeForce takes LarpCity's
/// NVIDIA build, an Arc its Intel one, anything else larp-amd. With several
/// cards it is the one with the most memory that counts (the registry holds
/// the whole figure, the display adapter's own property stops at 4 GB).
pub fn engine_for_gpu() -> &'static str {
    static FOUND: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    FOUND.get_or_init(|| {
        const BY_MEMORY: &str = r"Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' -ErrorAction SilentlyContinue | Where-Object { $_.'HardwareInformation.qwMemorySize' } | Sort-Object { [uint64]$_.'HardwareInformation.qwMemorySize' } -Descending | ForEach-Object { $_.DriverDesc }";
        let names = Command::new("powershell")
            .args(["-NoProfile", "-Command", BY_MEMORY])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase())
            .unwrap_or_default();
        engine_for_card(names.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or(""))
    })
}

/// The engine for a card of this name, in lower case.
fn engine_for_card(name: &str) -> &'static str {
    if name.contains("nvidia") || name.contains("geforce") {
        "city-nv"
    } else if name.contains("intel") && name.contains("arc") {
        "city-arc"
    } else {
        "larp"
    }
}

/// The engine an update of ours installed, as (source, release tag); empty
/// strings for one put there by hand. Kept in `larp\engine.txt`.
pub fn engine_installed(root: &Path) -> (String, String) {
    let text = fs::read_to_string(root.join("larp").join("engine.txt")).unwrap_or_default();
    let mut words = text.split_whitespace();
    (words.next().unwrap_or("").to_string(), words.next().unwrap_or("").to_string())
}

/// Whether the installed engine has `larp warm` (the official one has not).
pub fn engine_warms(root: &Path) -> bool {
    larp_dir(root).is_some_and(|dir| {
        Command::new(dir.join("bin").join("larp.exe"))
            .args(["warm", "--help"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|o| o.status.success())
    })
}

fn curl() -> Command {
    let mut cmd = Command::new("curl.exe");
    cmd.args(["-sSL", "--fail", "-A", "cta-launcher"]).creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// The newest release of an engine that holds its archive: the tag, the
/// archive with its size, and whether it is a test version. A finished
/// version is taken before a test one, which is taken when there is no
/// other (LarpCity's Intel build). An error also when the releases cannot
/// be seen (none yet, or a repository that is not public).
pub fn engine_latest(source: &str) -> Result<(String, String, u64, bool), String> {
    let (_, repo, ending) = ENGINES.iter().find(|(s, _, _)| *s == source).ok_or("Moteur inconnu")?;
    let out = curl()
        .args(["-H", "Accept: application/vnd.github+json", &format!("https://api.github.com/repos/{repo}/releases?per_page=40")])
        .output()
        .map_err(|e| format!("curl : {e}"))?;
    let none = "Aucune version publiée à cette adresse (ou pas de connexion).";
    if !out.status.success() {
        return Err(none.into());
    }
    let all: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let with_archive = |test: bool| {
        all.as_array()?.iter().filter(|r| r["draft"] != true && (r["prerelease"] == true) == test).find_map(|r| {
            let zip = r["assets"].as_array()?.iter().find(|x| x["name"].as_str().is_some_and(|n| n.ends_with(ending)))?;
            Some((
                r["tag_name"].as_str().unwrap_or("").to_string(),
                zip["browser_download_url"].as_str().unwrap_or("").to_string(),
                zip["size"].as_u64().unwrap_or(0),
                test,
            ))
        })
    };
    with_archive(false).or_else(|| with_archive(true)).ok_or_else(|| none.to_string())
}

/// The folder under `at` that holds `bin\larp.exe`: `at` itself or the one
/// folder an archive wraps everything in.
fn unpacked_root(at: &Path) -> Option<PathBuf> {
    if at.join("bin").join("larp.exe").exists() {
        return Some(at.to_path_buf());
    }
    fs::read_dir(at).ok()?.flatten().map(|e| e.path()).find(|p| p.join("bin").join("larp.exe").exists())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// Installs the newest release of an engine into `larp\bin` and returns its
/// tag. The official archive replaces the whole `bin` (the one before kept
/// as `bin_avant_maj`); our fork's holds only what it builds, `larp.exe` and
/// `shader-replace`, and goes over an installed official `bin` (its
/// `larp.exe` kept as `larp.exe.bak_avant_maj`). `cache` and `data` are not
/// touched. `said` is given each step: "download", "unpack", "install".
pub fn engine_update(root: &Path, source: &str, mut said: impl FnMut(&str)) -> Result<String, String> {
    let (tag, url, _, _) = engine_latest(source)?;
    let dir = root.join("larp");
    let bin = dir.join("bin");
    if source == "cta" && !bin.join("larp.exe").exists() {
        return Err("Installe d'abord Larp officiel : notre fork se pose par-dessus.".into());
    }
    if source == "cta" && engine_installed(root).0.starts_with("city") {
        return Err("Notre fork se pose sur larp-amd, pas sur LarpCity : installe d'abord larp-amd.".into());
    }
    let tmp = dir.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| e.to_string())?;
    let done = (|| {
        said("download");
        let zip = tmp.join("engine.zip");
        if !curl().arg("-o").arg(&zip).arg(&url).status().is_ok_and(|s| s.success()) {
            return Err("Téléchargement interrompu.".to_string());
        }
        said("unpack");
        // Windows' own tar reads zip archives.
        let tar = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join("tar.exe");
        let unpacked = Command::new(tar).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(CREATE_NO_WINDOW).status();
        if !unpacked.is_ok_and(|s| s.success()) {
            return Err("Archive illisible.".to_string());
        }
        let new = unpacked_root(&tmp.join("x")).ok_or("L'archive ne contient pas bin\\larp.exe.")?.join("bin");
        said("install");
        if source == "cta" {
            fs::copy(bin.join("larp.exe"), bin.join("larp.exe.bak_avant_maj")).map_err(|e| e.to_string())?;
            copy_dir(&new, &bin).map_err(|e| format!("Moteur non installé : {e}"))?;
        } else {
            let before = dir.join("bin_avant_maj");
            let _ = fs::remove_dir_all(&before);
            if bin.exists() {
                fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
            }
            if let Err(e) = fs::rename(&new, &bin).or_else(|_| copy_dir(&new, &bin)) {
                let _ = fs::remove_dir_all(&bin);
                let _ = fs::rename(&before, &bin);
                return Err(format!("Moteur non installé : {e}"));
            }
        }
        fs::write(dir.join("engine.txt"), format!("{source} {tag}")).map_err(|e| e.to_string())?;
        Ok(tag.clone())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(items: &[LarpBinding], c: &str) -> Vec<String> {
        items.iter().find(|b| b.control == c).unwrap().keys.clone()
    }

    #[test]
    fn the_package_file_reads_as_the_engine_reads_it() {
        let (items, problem) = parse_larp_bindings(LARP_BINDINGS_DEFAULT);
        assert_eq!(problem, None);
        assert_eq!(items.len(), 24);
        assert_eq!(keys(&items, "A"), ["Shift", "Enter"]);
        assert_eq!(keys(&items, "RT"), ["Mouse1"]);
        assert!(keys(&items, "LookUp").is_empty());
        // One line the engine refuses, and it drops the file: named.
        let (_, problem) = parse_larp_bindings("\u{feff}A = Shift\nB = Pause\n");
        assert_eq!(problem.as_deref(), Some("2 : B = Pause"));
        assert_eq!(parse_larp_bindings("sensitivity = 0.1\nx = 0x7b, 9\n").1, None);
    }

    #[test]
    fn keys_are_written_in_the_engines_spelling_or_refused() {
        assert_eq!(larp_key(" space "), Some("Space".into()));
        assert_eq!(larp_key("0xbc"), Some("0xBC".into()));
        assert_eq!(larp_key("q"), Some("Q".into()));
        assert_eq!(larp_key("0x00"), None);
        assert_eq!(larp_key("F1"), None);
        assert!(larp_key_reserved("0x75") && larp_key_reserved("0xDD") && !larp_key_reserved("0x7A"));
        let ch = |c: &str, k: &[&str]| vec![(c.to_string(), k.iter().map(|s| s.to_string()).collect::<Vec<_>>())];
        assert!(rebind(LARP_BINDINGS_DEFAULT, &ch("Jump", &["G"])).is_err());
        assert!(rebind(LARP_BINDINGS_DEFAULT, &ch("X", &["0x77"])).is_err());
        assert!(rebind(LARP_BINDINGS_DEFAULT, &ch("X", &["Pause"])).is_err());
    }

    #[test]
    fn a_binding_changes_in_place_and_every_other_byte_stays() {
        let text = "\u{feff}# keys\r\nMoveUp = W\r\n  a = Shift, Enter  # sprint\r\nB = R\r\nb = Backspace\r\n# end";
        let ch = vec![("A".to_string(), vec!["g".to_string()]), ("b".to_string(), vec!["Backspace".to_string()]), ("LookUp".to_string(), vec!["I".to_string()])];
        assert_eq!(
            rebind(text, &ch).unwrap(),
            "\u{feff}# keys\r\nMoveUp = W\r\n  A = G # sprint\r\nB = Backspace\r\n# end\r\nLookUp = I\r\n"
        );
        // A key moved off a control that had only it: its line goes, the engine refusing an empty one.
        let out = rebind(LARP_BINDINGS_DEFAULT, &[("Y".into(), vec![]), ("X".into(), vec!["F".into()])]).unwrap();
        assert!(!out.contains("Y =") && out.contains("X = F\n"));
        assert_eq!(parse_larp_bindings(&out).1, None);
        assert_eq!(out.lines().count(), LARP_BINDINGS_DEFAULT.lines().count() - 1);
    }
}

/// Where the launcher's own releases are.
const LAUNCHER_REPO: &str = "Ouiny/CTA-Launcher";

/// This launcher's version, as its releases are tagged.
pub fn launcher_version() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

/// A release tag's numbers (`v0.2.0` is 0, 2, 0), to tell newer from older.
fn version_numbers(tag: &str) -> Vec<u32> {
    tag.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// The newest release of the launcher: its tag, its archive, and whether it
/// is newer than this one.
pub fn launcher_latest() -> Result<(String, String, bool), String> {
    let out = curl()
        .args(["-H", "Accept: application/vnd.github+json", &format!("https://api.github.com/repos/{LAUNCHER_REPO}/releases/latest")])
        .output()
        .map_err(|e| format!("curl : {e}"))?;
    if !out.status.success() {
        return Err("Version non trouvée (pas de connexion ?).".into());
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().unwrap_or("").to_string();
    let zip = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str().is_some_and(|n| n.ends_with(".zip"))))
        .and_then(|x| x["browser_download_url"].as_str())
        .ok_or("Cette version n'a pas d'archive.")?;
    let newer = version_numbers(&tag) > version_numbers(&launcher_version());
    Ok((tag, zip.to_string(), newer))
}

/// Puts the newest release's launcher in place of this one and returns its
/// tag: the running exe is renamed aside (Windows allows that, not a write
/// over it) as `*.old`, which the next start removes. The new one runs from
/// the next start.
pub fn launcher_update(root: &Path) -> Result<String, String> {
    let (tag, url, _) = launcher_latest()?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp = store_dir(root).join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| e.to_string())?;
    let done = (|| {
        let zip = tmp.join("launcher.zip");
        if !curl().arg("-o").arg(&zip).arg(&url).status().is_ok_and(|s| s.success()) {
            return Err("Téléchargement interrompu.".to_string());
        }
        let tar = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join("tar.exe");
        let unpacked = Command::new(tar).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(CREATE_NO_WINDOW).status();
        if !unpacked.is_ok_and(|s| s.success()) {
            return Err("Archive illisible.".to_string());
        }
        let new = fs::read_dir(tmp.join("x"))
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == "exe"))
            .ok_or("L'archive ne contient pas le launcher.")?;
        let old = exe.with_extension("old");
        let _ = fs::remove_file(&old);
        fs::rename(&exe, &old).map_err(|e| format!("Launcher non remplacé : {e}"))?;
        if let Err(e) = fs::copy(&new, &exe) {
            let _ = fs::rename(&old, &exe);
            return Err(format!("Launcher non remplacé : {e}"));
        }
        Ok(tag.clone())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

/// What an update of the launcher left behind (`launcher_update`).
pub fn remove_old_launcher() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(exe.with_extension("old"));
    }
}
