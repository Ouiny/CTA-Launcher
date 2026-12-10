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

/// Where each engine's releases are: the official Larp build this launcher
/// is made for, and our fork of it (the one with `larp warm`).
pub const ENGINES: [(&str, &str); 2] = [("larp", "iceboerg00/larp-amd"), ("cta", "Ouiny/CTA-Engine")];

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

/// The newest release of an engine: its tag, and its first `.zip` with its
/// size. An error also when the releases cannot be seen (none yet, or a
/// repository that is not public).
pub fn engine_latest(source: &str) -> Result<(String, String, u64), String> {
    let repo = ENGINES.iter().find(|(s, _)| *s == source).ok_or("Moteur inconnu")?.1;
    let out = curl()
        .args(["-H", "Accept: application/vnd.github+json", &format!("https://api.github.com/repos/{repo}/releases/latest")])
        .output()
        .map_err(|e| format!("curl : {e}"))?;
    if !out.status.success() {
        return Err("Aucune version publiée à cette adresse (ou pas de connexion).".into());
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let zip = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str().is_some_and(|n| n.ends_with(".zip"))))
        .ok_or("Cette version n'a pas d'archive.")?;
    Ok((
        v["tag_name"].as_str().unwrap_or("").to_string(),
        zip["browser_download_url"].as_str().unwrap_or("").to_string(),
        zip["size"].as_u64().unwrap_or(0),
    ))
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
    let (tag, url, _) = engine_latest(source)?;
    let dir = root.join("larp");
    let bin = dir.join("bin");
    if source == "cta" && !bin.join("larp.exe").exists() {
        return Err("Installe d'abord Larp officiel : notre fork se pose par-dessus.".into());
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
