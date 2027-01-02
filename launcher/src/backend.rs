//! Profiles, settings, capture of what a profile bat would launch, and the launch itself.
//!
//! The bats stay the source of truth: a profile is captured by running a copy of its bat
//! whose final `start ... run ...` line is replaced by a dump of the environment it built.
//! The launcher then applies the user's overrides on top and starts the exe itself.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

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

/// A Windows file dialog, in front of the launcher, for an engine's program
/// (`larp.exe` or `vodka.exe`); `None` when cancelled.
pub fn pick_engine_exe() -> Option<PathBuf> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{TopMost=$true}; \
         $d=New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title='Claude Theft Auto : choisis larp.exe, vodka.exe, victory-amd.exe, leonida.exe ou enginehook.exe, dans le dossier du moteur'; \
         $d.Filter='Moteur (larp.exe, vodka.exe, victory-amd.exe, leonida.exe, enginehook.exe)|larp.exe;vodka.exe;victory-amd.exe;leonida.exe;enginehook.exe'; \
         if($d.ShowDialog($o) -eq 'OK'){$d.FileName}";
    let out = Command::new("powershell").args(["-NoProfile", "-STA", "-Command", script]).creation_flags(CREATE_NO_WINDOW).output().ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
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

/// The names the player's own background video has in the launcher's data
/// (`store_dir`), with the type of each: a copy of the file picked.
pub const VIDEOS: [(&str, &str); 2] = [("background.mp4", "video/mp4"), ("background.webm", "video/webm")];

/// The background video there is, with its type and its size.
pub fn video_file(root: &Path) -> Option<(PathBuf, &'static str, u64)> {
    VIDEOS.iter().find_map(|(name, kind)| {
        let p = store_dir(root).join(name);
        let len = fs::metadata(&p).ok().filter(|m| m.is_file())?.len();
        Some((p, *kind, len))
    })
}

/// A file dialog for the player's own background video; `None` when cancelled.
pub fn pick_video() -> Option<PathBuf> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{TopMost=$true}; \
         $d=New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title='Claude Theft Auto : video'; \
         $d.Filter='Videos (*.mp4;*.webm)|*.mp4;*.webm'; \
         if($d.ShowDialog($o) -eq 'OK'){$d.FileName}";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
}

/// Makes `picked` the background video (copied into the launcher's data
/// under the name of its type; the one there was is replaced only once the
/// copy is whole), or with `None` removes it: the cover is shown again.
/// The player's own file is never touched.
pub fn set_video(root: &Path, picked: Option<&Path>) -> Result<(), String> {
    let store = store_dir(root);
    let Some(p) = picked else {
        for (old, _) in VIDEOS {
            let _ = fs::remove_file(store.join(old));
        }
        return Ok(());
    };
    let name = match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "mp4" => "background.mp4",
        "webm" => "background.webm",
        _ => return Err("Vidéo refusée : mp4 ou webm.".into()),
    };
    let tmp = store.join("background.tmp");
    if let Err(e) = fs::copy(p, &tmp) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Vidéo non copiée : {e}"));
    }
    for (old, _) in VIDEOS {
        let _ = fs::remove_file(store.join(old));
    }
    fs::rename(&tmp, store.join(name)).map_err(|e| format!("Vidéo non copiée : {e}"))
}

/// The names the player's own launcher music has in the launcher's data,
/// with the type of each: a copy of the file picked.
pub const MUSICS: [(&str, &str); 5] =
    [("music.mp3", "audio/mpeg"), ("music.ogg", "audio/ogg"), ("music.wav", "audio/wav"), ("music.m4a", "audio/mp4"), ("music.flac", "audio/flac")];

/// The launcher music there is, with its type and its size.
pub fn music_file(root: &Path) -> Option<(PathBuf, &'static str, u64)> {
    MUSICS.iter().find_map(|(name, kind)| {
        let p = store_dir(root).join(name);
        let len = fs::metadata(&p).ok().filter(|m| m.is_file())?.len();
        Some((p, *kind, len))
    })
}

/// A file dialog for the player's own music; `None` when cancelled.
pub fn pick_music() -> Option<PathBuf> {
    let script = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; \
         $o=New-Object System.Windows.Forms.Form -Property @{TopMost=$true}; \
         $d=New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title='Claude Theft Auto : musique'; \
         $d.Filter='Musiques (*.mp3;*.ogg;*.wav;*.m4a;*.flac)|*.mp3;*.ogg;*.wav;*.m4a;*.flac'; \
         if($d.ShowDialog($o) -eq 'OK'){$d.FileName}";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!p.is_empty()).then(|| PathBuf::from(p))
}

/// Makes `picked` the launcher's music (copied into the launcher's data under
/// the name of its type, the one there was replaced only once the copy is
/// whole), or with `None` removes it. The player's own file is never touched.
pub fn set_music(root: &Path, picked: Option<&Path>) -> Result<(), String> {
    let store = store_dir(root);
    let Some(p) = picked else {
        for (old, _) in MUSICS {
            let _ = fs::remove_file(store.join(old));
        }
        return Ok(());
    };
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let Some((name, _)) = MUSICS.iter().find(|(n, _)| n.strip_prefix("music.") == Some(ext.as_str())) else {
        return Err("Musique refusée : mp3, ogg, wav, m4a ou flac.".into());
    };
    let _ = fs::create_dir_all(&store);
    let tmp = store.join("music.tmp");
    if let Err(e) = fs::copy(p, &tmp) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Musique non copiée : {e}"));
    }
    for (old, _) in MUSICS {
        let _ = fs::remove_file(store.join(old));
    }
    fs::rename(&tmp, store.join(name)).map_err(|e| format!("Musique non copiée : {e}"))
}

/// The bytes of a file of `total` bytes to answer a request with, first and
/// last, for its `Range` header (`bytes=a-b`, `bytes=a-`, `bytes=-n`; none:
/// from the start), at most `most` of them: a player asks for the rest in
/// its next requests. `None` for a range the file does not have.
pub fn video_range(header: Option<&str>, total: u64, most: u64) -> Option<(u64, u64)> {
    if total == 0 || most == 0 {
        return None;
    }
    let (start, end) = match header {
        None => (0, total - 1),
        Some(h) => {
            let (a, b) = h.trim().strip_prefix("bytes=")?.split(',').next()?.trim().split_once('-')?;
            match (a.trim().parse::<u64>().ok(), b.trim().parse::<u64>().ok()) {
                (Some(a), b) => (a, b.unwrap_or(total - 1).min(total - 1)),
                (None, Some(n)) if a.trim().is_empty() && n > 0 => (total.saturating_sub(n), total - 1),
                _ => return None,
            }
        }
    };
    (start <= end && start < total).then(|| (start, end.min(start.saturating_add(most - 1))))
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
pub(crate) const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;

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

/// One of the interface's own choices (`display.<key>`) as the settings file
/// has it, for what the page needs before it has started: its colour theme,
/// whether its opening plays.
pub fn display_setting(root: &Path, key: &str) -> Option<String> {
    let t = fs::read_to_string(store_dir(root).join("settings.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&t).ok()?;
    v["display"][key].as_str().map(str::to_string)
}

/// Whether the player asked for the engines' test versions (`display.engine_beta`).
pub fn engine_beta(root: &Path) -> bool {
    display_setting(root, "engine_beta").as_deref() == Some("1")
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

/// A web address in the player's own browser.
pub fn open_page(url: &str) {
    if url.starts_with("https://") {
        let _ = Command::new("explorer").arg(url).creation_flags(0x0800_0000).spawn();
    }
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

/// Where the engine looks for mods: every `.dll` and `.asi` of this folder is
/// loaded into the game when it starts.
pub fn mods_dir(root: &Path) -> PathBuf {
    root.join("larp").join("mods")
}

/// What a mod's file is put aside as: the engine loads `.dll` and `.asi` only.
const MOD_OFF: &str = ".off";

/// A mod's file name as the engine takes it, if `file` is one (on) or one put aside (off).
fn mod_name(file: &str) -> Option<(&str, bool)> {
    let (name, on) = match file.strip_suffix(MOD_OFF) {
        Some(n) => (n, false),
        None => (file, true),
    };
    let lower = name.to_ascii_lowercase();
    (lower.ends_with(".dll") || lower.ends_with(".asi")).then_some((name, on))
}

/// The mods folder of an engine by its word (`larp`, `vodka`, `bogdy`, `mandy`): Larp's always, another's when it is installed.
pub fn engine_mods_dir(root: &Path, engine: &str) -> Option<PathBuf> {
    match engine {
        "" | "larp" => Some(mods_dir(root)),
        "vodka" => crate::vodka::dir(root).map(|d| d.join("mods")),
        "bogdy" => crate::bogdy::dir(root).map(|_| crate::bogdy::mods_dir(root)),
        "mandy" => crate::mandy::dir(root).map(|_| crate::mandy::mods_dir(root)),
        "enginehook" => crate::enginehook::dir(root).map(|_| crate::enginehook::programs_dir(root)),
        _ => None,
    }
}

/// What VIctory Bogdy's package loads the `.asi` files with: no mod to list or put aside (our
/// achievements file is loaded by it too).
const BOGDY_HOST: &str = "vicehook.dll";

/// The mods of the other engines installed, each by its word, listed as Larp's are.
pub fn other_mods(root: &Path) -> BTreeMap<&'static str, Vec<(String, bool)>> {
    ["vodka", "bogdy", "mandy", "enginehook"]
        .into_iter()
        .filter_map(|e| Some((e, mods_in(&engine_mods_dir(root, e)?).into_iter().filter(|(n, _)| e != "bogdy" || !n.eq_ignore_ascii_case(BOGDY_HOST)).collect())))
        .collect()
}

/// The mods in the engine's folder, by name, each with whether it is on.
pub fn mods(root: &Path) -> Vec<(String, bool)> {
    mods_in(&mods_dir(root))
}

/// The mods of a folder, by name, each with whether it is on.
fn mods_in(dir: &Path) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| mod_name(&e.file_name().to_string_lossy()).map(|(n, on)| (n.to_string(), on)))
        // Our own file for the achievements is no mod of the player's: neither listed nor counted.
        .filter(|(n, _)| !n.eq_ignore_ascii_case(crate::succes::NAME))
        .collect();
    out.sort_by_key(|(n, _)| n.to_lowercase());
    // A mod present both ways counts once, as on (the engine loads it).
    out.dedup_by(|b, a| a.0.eq_ignore_ascii_case(&b.0) && { a.1 |= b.1; true });
    out
}

/// Whether a run keeps achievements: asked for, and the mods loaded allow them (the mods all left alone
/// for the run, or the folder's on mods allowed by the owner's rule: no menu, no mod the launcher does
/// not know; [`crate::modsx::achievements_with`]). Runs use [`larp_counts`], which sees every folder.
#[cfg(test)]
pub fn achievements_run(asked: bool, mods_off: bool, mods: &[(String, bool)]) -> bool {
    asked && (mods_off || crate::modsx::achievements_with("larp", &crate::modsx::of_names(mods)).0)
}

/// Whether a Larp run leaves its mods folder alone: the player's setting, or this run asked without mods.
pub fn larp_mods_off(s: &Settings) -> bool {
    s.display.get("larp_mods").map(String::as_str) == Some("off") || crate::modsx::run_off(s)
}

/// Whether a Larp run keeps achievements: asked for, and what it loads allows them ([`crate::modsx`]):
/// its folder unless left alone, and a proxy beside it unless this run is without mods (put aside then).
pub fn larp_counts(root: &Path, s: &Settings) -> bool {
    s.display.get("larp_achievements").map(String::as_str) == Some("1")
        && crate::modsx::achievements_with("larp", &crate::modsx::loaded(root, "larp", larp_mods_off(s), crate::modsx::run_off(s))).0
}

#[test]
fn no_achievements_with_a_mod_loaded() {
    let (on, off) = (vec![("a.dll".to_string(), false), ("b.asi".to_string(), true)], vec![("a.dll".to_string(), false)]);
    assert!(achievements_run(true, false, &[]) && achievements_run(true, false, &off) && achievements_run(true, true, &on));
    assert!(!achievements_run(true, false, &on) && !achievements_run(false, true, &[]));
}

/// What each mod's file says of itself (the description, version and maker
/// its author wrote in it, when there are any), with its size and date, by
/// the mod's name (Larp's) or `<engine>/<name>` (another engine's). Windows reads the files' own
/// notes; a file is not run.
pub fn mods_about(root: &Path) -> BTreeMap<String, serde_json::Value> {
    let mut all = mods_about_in(&mods_dir(root));
    for engine in ["vodka", "bogdy", "mandy", "enginehook"] {
        if let Some(dir) = engine_mods_dir(root, engine) {
            all.extend(mods_about_in(&dir).into_iter().map(|(name, about)| (format!("{engine}/{name}"), about)));
        }
    }
    all
}

fn mods_about_in(dir: &Path) -> BTreeMap<String, serde_json::Value> {
    let script = "Get-ChildItem -LiteralPath $env:CTA_DIR -File | Where-Object { $_.Name -match '\\.(dll|asi)(\\.off)?$' } | ForEach-Object { $v=$_.VersionInfo;         [pscustomobject]@{ name=($_.Name -replace '\\.off$',''); about=[string]$v.FileDescription; version=[string]$v.FileVersion; maker=[string]$v.CompanyName; size=$_.Length; at=$_.LastWriteTime.ToString('yyyy-MM-dd') } } | ConvertTo-Json -Compress";
    let out = Command::new("powershell").args(["-NoProfile", "-Command", script]).env("CTA_DIR", dir).creation_flags(CREATE_NO_WINDOW).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    let items = match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(serde_json::Value::Array(a)) => a,
        Ok(one @ serde_json::Value::Object(_)) => vec![one],
        _ => Vec::new(),
    };
    items.into_iter().filter_map(|i| Some((i["name"].as_str()?.to_string(), i))).collect()
}

/// Puts a mod of an engine's folder aside or back: its file renamed, nothing else touched.
pub fn mod_toggle(root: &Path, engine: &str, name: &str) -> Result<(), String> {
    if name.contains(['\\', '/', ':']) || mod_name(name).is_none_or(|(_, on)| !on) || (engine == "bogdy" && name.eq_ignore_ascii_case(BOGDY_HOST)) {
        return Err("Mod inconnu".into());
    }
    let dir = engine_mods_dir(root, engine).ok_or("Mod inconnu")?;
    let (on, off) = (dir.join(name), dir.join(format!("{name}{MOD_OFF}")));
    let (from, to) = if on.is_file() { (on, off) } else if off.is_file() { (off, on) } else { return Err("Mod inconnu".into()) };
    if to.exists() {
        let _ = fs::remove_file(&to);
    }
    fs::rename(&from, &to).map_err(|e| format!("Mod non changé : {e}"))
}

/// Whether the run uses the Larp engine: it is the engine wherever it is installed.
pub fn larp_chosen(root: &Path, _s: &Settings) -> bool {
    larp_dir(root).is_some()
}

/// Whether our achievements file goes in Larp's mods folder for a run: an engine we did not build,
/// the achievements asked for and counting, and the mods folder not left alone. With an engine that
/// keeps the achievements itself (LarpCity 1.4) the file only keeps the progress and the game's photos,
/// so it goes in whatever the achievements' setting and the player's mods.
pub fn larp_takes_our_file(root: &Path, s: &Settings) -> bool {
    let words = engine_words(root);
    !words.achievements && !larp_mods_off(s) && (words.keeps || larp_counts(root, s))
}

/// Whether that file also takes the game's own photos (its photo and studio modes) in a Larp run:
/// when the engine takes none itself and the player did not turn them off.
pub fn larp_photos_by_our_file(root: &Path, s: &Settings) -> bool {
    larp_takes_our_file(root, s) && !engine_words(root).photos && s.display.get("shot_game").map(String::as_str) != Some("0")
}

/// Starts the game with the Larp engine, as its own `launch.ps1` does:
/// the console, the frame rate and the stream budget from the settings,
/// its output in `<larp>\logs\play.log`. The log's path is returned.
pub fn launch_larp(root: &Path, s: &Settings) -> Result<(Child, PathBuf), String> {
    launch_larp_as(root, s, false)
}

/// [`launch_larp`]; with `preload`, the engine's own run that only makes the pipelines earlier
/// runs listed and leaves before any input (`LARP_PRELOAD=1`).
fn launch_larp_as(root: &Path, s: &Settings, preload: bool) -> Result<(Child, PathBuf), String> {
    let dir = larp_dir(root).ok_or("Moteur Larp introuvable (larp\\bin\\larp.exe)")?;
    let (game, ok) = game_exe(root);
    let game = game.filter(|_| ok).ok_or("Exe du jeu introuvable")?;
    let bin = dir.join("bin");
    let logs = dir.join("logs");
    for d in [dir.join("cache"), dir.join("data"), logs.clone()] {
        fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    // Over the whole screen unless the player chose otherwise, in the file so
    // that the choice stays the player's. LarpCity keeps the choice in another
    // file (`menu_style.ini`, written by Alt+Enter and its menu): until that file
    // holds one, the start is asked over the whole screen, and never after, the
    // variable going before the file.
    let city = city_engine(root);
    let whole_screen = city && !city_display_chosen(&dir);
    if !city && engine_settings(root, "larp").iter().any(|s| s.key == "borderless" && s.value == "default") {
        let _ = set_engine_setting(root, "larp", "borderless", "on");
    }
    let log = logs.join("play.log");
    keep_logs(&logs);
    let out = fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = out.try_clone().map_err(|e| e.to_string())?;
    let get = |k: &str, d: &str| s.display.get(k).cloned().unwrap_or_else(|| d.to_string());
    let mut cmd = Command::new(bin.join("larp.exe"));
    cmd.arg("run").arg(&game).arg("--execute");
    // Named either way: left out, LarpCity takes the console its own settings last chose.
    cmd.args(["--console", if s.console == "series-s" { "series-s" } else { "series-x" }]);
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
    // larp-amd's own: LarpCity reads neither, and its nearest variable lifts the
    // limit it sets on Radeon cards against a driver crash, so nothing is passed to it.
    let workers = get("larp_workers", "");
    if !city && ["low", "medium", "high", "max"].contains(&workers.as_str()) {
        cmd.env("LARP_PIPELINE_WORKERS", &workers);
    }
    if !city && get("larp_hold", "") == "drawn" {
        cmd.env("LARP_PIPELINE_HOLD", "drawn");
    }
    if whole_screen {
        cmd.env("LARP_DISPLAY_MODE", "borderless");
    }
    // The mods folder left alone for this run, to tell a mod's crash from the engine's.
    if larp_mods_off(s) {
        cmd.env("LARP_NO_MODS", "1");
    }
    // The achievements kept on this PC by our engine, when the player asked for them:
    // the title is then told it is online, and still reaches nothing.
    // Not with a mod loaded: an achievement then says nothing of the game as it is.
    let kept = larp_counts(root, s);
    if kept {
        cmd.env("LARP_ACHIEVEMENTS", "1");
    }
    // An engine that does not keep them itself (LarpCity as published): our file in its mods folder does,
    // unless the folder is left alone for this run; with one of our builds the file is taken out.
    let words = engine_words(root);
    if let Some(file) = crate::succes::ready_in(&mods_dir(root), larp_takes_our_file(root, s), root)? {
        cmd.env(crate::succes::WHERE, file);
        // LarpCity 1.4 keeps the achievements without being asked, in the same file: ours leaves them to it
        // and only keeps the progress (the story's percentage, the region).
        if words.keeps {
            cmd.env(crate::succes::ACHIEVEMENTS, "0");
        }
        // The game's photos (its photo and studio modes), which that engine does not take: our file reads
        // them from the frames shown and keeps them where the launcher's pictures are.
        if larp_photos_by_our_file(root, s) {
            cmd.env(crate::succes::PHOTO_DIR, crate::capture::dir(root));
        } else {
            cmd.env(crate::succes::PHOTO_GAME, "0");
        }
    }
    // The engine keeps its photos where the launcher's pictures are: the ones the launcher asks
    // for (its key, an achievement) and, unless turned off, the game's own (its photo mode).
    cmd.env("LARP_PHOTO_DIR", crate::capture::dir(root));
    if get("shot_game", "1") == "0" {
        cmd.env("LARP_PHOTO_GAME", "0");
    }
    // The performance panel from the start, when the player asked for it: the one
    // line (`mini`) or the whole panel. Off, nothing is passed and the engine's own
    // menu keeps its say. F9 in game still shows and hides it.
    if let Some(size) = perf_overlay(&get("larp_overlay", "")) {
        cmd.env("LARP_PERF_OVERLAY", size);
    }
    // The controller options chosen in the launcher (`pad_options`), for the engine that names them
    // (LarpCity): before the variables the settings name themselves, which go last.
    if city {
        for (var, value) in crate::pad_options::env("larp", &s.display) {
            cmd.env(var, value);
        }
    }
    // The variables the settings name themselves (`LARP_*` overrides).
    for (k, v) in &s.overrides {
        if let (true, Some(v)) = (k.starts_with("LARP_"), v) {
            cmd.env(k, v);
        }
    }
    // What Vodka keeps in its file and this engine takes at its start (the window's mode), from the shared settings.
    if city {
        for (var, value) in larp_passed(root) {
            cmd.env(var, value);
        }
    }
    // LarpCity reads its keys from the file the launcher edits: named first, so no other copy goes before it.
    if city {
        cmd.env("LARP_CONTROLS_INI", city_controls_file(&dir));
    }
    if preload {
        cmd.env("LARP_PRELOAD", "1");
    }
    cmd.stdout(out).stderr(err);
    cmd.creation_flags(ABOVE_NORMAL_PRIORITY_CLASS);
    cmd.spawn().map(|c| (c, log)).map_err(|e| format!("Lancement impossible : {e}"))
}

/// `LARP_PERF_OVERLAY` for the launcher's choice (`larp_overlay`): `mini` is the
/// engine's small panel (one line: the frame rate, then the frame time and the
/// 1 % low), `full` its medium one; anything else passes nothing.
fn perf_overlay(choice: &str) -> Option<&'static str> {
    match choice {
        "mini" => Some("mini"),
        "full" => Some("medium"),
        _ => None,
    }
}

/// Whether LarpCity's own file holds a choice of window (`display_mode` in
/// `data\7952987A\menu_style.ini`, plain text or UTF-16).
fn city_display_chosen(dir: &Path) -> bool {
    let bytes = fs::read(dir.join("data").join("7952987A").join("menu_style.ini")).unwrap_or_default();
    let text: String = String::from_utf8_lossy(&bytes).chars().filter(|c| *c != '\0').collect();
    text.lines().any(|l| l.trim_start().starts_with("display_mode"))
}

/// Keeps the logs of the four runs before this one beside `play.log`, which
/// each start empties: `play.1.log` is the last run's, `play.4.log` the oldest.
pub(crate) fn keep_logs(logs: &Path) {
    let at = |n: u32| logs.join(if n == 0 { "play.log".to_string() } else { format!("play.{n}.log") });
    if fs::metadata(at(0)).map(|m| m.len()).unwrap_or(0) == 0 {
        return;
    }
    let _ = fs::remove_file(at(4));
    for n in (0..4).rev() {
        let _ = fs::rename(at(n), at(n + 1));
    }
}

/// What the last run took, read in its log (the engine writes both counts
/// every five seconds): the most of the card's own memory in use and the
/// budget Windows gave the game, then the most memory of the PC the game
/// held and the PC's whole, all in MB. The run before when the last one
/// did not get that far.
pub fn last_run_memory(root: &Path) -> Option<[u64; 4]> {
    let logs = larp_dir(root)?.join("logs");
    ["play.log", "play.1.log"].iter().find_map(|name| run_memory(&String::from_utf8_lossy(&fs::read(logs.join(name)).ok()?)))
}

fn run_memory(log: &str) -> Option<[u64; 4]> {
    let most = |pattern: &str| {
        let re = regex::Regex::new(pattern).ok()?;
        re.captures_iter(log).filter_map(|c| Some((c[1].parse::<u64>().ok()?, c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0)))).max()
    };
    let (card, budget) = most(r"the card's own in use (\d+) MB of a budget of (\d+) MB")?;
    let (held, _) = most(r"process (\d+) MB private")?;
    let (whole, _) = most(r"(\d+) MB of RAM")?;
    Some([card, budget, held, whole])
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
    /// When the engine says a change takes effect, from the option's comment:
    /// `now`, `reset` (at once, the picture made again) or `start`; empty when
    /// the comment does not say.
    #[serde(default)]
    pub when: String,
}

/// When a change takes effect, as the comment above a key says it.
fn setting_when(comment: &str) -> &'static str {
    if comment.contains("Takes effect at the next start") {
        "start"
    } else if comment.contains("Takes effect at once: the title makes") {
        "reset"
    } else if comment.contains("Takes effect at once") {
        "now"
    } else {
        ""
    }
}

/// Whether the installed engine reads its settings file again while the game
/// runs (our fork since city-1.3.1-2): its exe names the switch that turns
/// that off. Read from the exe, not from `engine.txt`, so that an exe put
/// there by hand counts too.
pub fn engine_rereads(root: &Path) -> bool {
    engine_words(root).rereads
}

/// What the installed engine's exe names (see [`engine_words`]).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct EngineWords {
    /// The switch of the settings file read again during the game.
    pub rereads: bool,
    /// The layer's own frame generator, `mvfg` (LarpCity 1.3.1).
    pub mvfg: bool,
    /// Intel XeSS, upscaler and frame generator (`LARP_XESS_PATH`; our AMD
    /// engine from 0.8.1 on).
    pub xess: bool,
    /// The interface laid out on the whole ultrawide screen (`ultrawide_interface`).
    pub ultrawide: bool,
    /// Achievements kept by the engine itself (`LARP_ACHIEVEMENTS`, our builds only).
    pub achievements: bool,
    /// The game's own photos kept by the engine (`LARP_PHOTO_GAME`, our builds only).
    pub photos: bool,
    /// Achievements kept by the engine without being asked, in the same file (LarpCity 1.4).
    pub keeps: bool,
    /// A run that only prepares the pipelines and leaves (`LARP_PRELOAD`, LarpCity 1.4).
    pub preload: bool,
}

/// What the installed engine's exe names, read once for each exe (its size
/// and time): the switch of the settings file read again, the layer's own
/// frame generator by the text of its option, and the variables of XeSS's
/// folder and of the ultrawide interface. An engine whose exe does not name
/// one does not know it: the launcher then neither offers nor writes it.
pub fn engine_words(root: &Path) -> EngineWords {
    static SEEN: std::sync::Mutex<Option<(PathBuf, u64, Option<std::time::SystemTime>, EngineWords)>> = std::sync::Mutex::new(None);
    let Some(exe) = larp_dir(root).map(|d| d.join("bin").join("larp.exe")) else { return EngineWords::default() };
    let Ok(meta) = fs::metadata(&exe) else { return EngineWords::default() };
    let key = (meta.len(), meta.modified().ok());
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, len, at, found)) = seen.as_ref() {
        if *p == exe && (*len, *at) == key {
            return *found;
        }
    }
    let has = |b: &[u8], word: &[u8]| b.windows(word.len()).any(|w| w == word);
    let found = fs::read(&exe)
        .map(|b| EngineWords {
            rereads: has(&b, b"LARP_SETTINGS_WATCH"),
            mvfg: has(&b, b"MVFG, the layer's own"),
            xess: has(&b, b"LARP_XESS_PATH"),
            ultrawide: has(&b, b"LARP_ULTRAWIDE_INTERFACE"),
            achievements: has(&b, b"LARP_ACHIEVEMENTS"),
            photos: has(&b, b"LARP_PHOTO_GAME"),
            keeps: has(&b, b"larp achievement progress"),
            preload: has(&b, b"pipelines: preload done, leaving"),
        })
        .unwrap_or_default();
    *seen = Some((exe, key.0, key.1, found));
    found
}

/// The engine whose settings file the page asked for (0 none asked, 1 Larp,
/// 2 Vodka, 3 VIctory Bogdy, 4 Mandy): the one that runs while a game runs, else the one chosen there.
static SETTINGS_WISH: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Asks for `engine`'s settings file from now on (anything else: no wish).
pub fn settings_engine_ask(engine: &str) {
    SETTINGS_WISH.store(match engine { "larp" => 1, "vodka" => 2, "bogdy" => 3, "mandy" => 4, "enginehook" => 5, _ => 0 }, std::sync::atomic::Ordering::SeqCst);
}

/// The engine whose settings file is read and written: the one asked for when
/// it is installed, else Larp, else Vodka when it is the only one there.
pub fn settings_engine(root: &Path) -> &'static str {
    // VIctory Bogdy's options are its own list, never mixed with the two others': when it is asked for, or the only engine there.
    let (wish, larp, vodka) = (SETTINGS_WISH.load(std::sync::atomic::Ordering::SeqCst), larp_dir(root).is_some(), crate::vodka::dir(root).is_some());
    // Mandy's are its own list too, the same way.
    let bogdy = crate::bogdy::dir(root).is_some();
    // EngineHook's too: when it is asked for, or the only engine there.
    if crate::enginehook::dir(root).is_some() && (wish == 5 || (!larp && !vodka && !bogdy && crate::mandy::dir(root).is_none())) {
        return "enginehook";
    }
    if crate::mandy::dir(root).is_some() && (wish == 4 || (!larp && !vodka && !bogdy)) {
        return "mandy";
    }
    if bogdy && (wish == 3 || (!larp && !vodka)) {
        return "bogdy";
    }
    settings_engine_of(SETTINGS_WISH.load(std::sync::atomic::Ordering::SeqCst), larp_dir(root).is_some(), crate::vodka::dir(root).is_some())
}

fn settings_engine_of(wish: u8, larp: bool, vodka: bool) -> &'static str {
    match wish {
        2 if vodka => "vodka",
        1 if larp => "larp",
        _ if vodka && !larp => "vodka",
        _ => "larp",
    }
}

/// An engine's settings file: both keep it under their own data folder, at
/// the same place in it (the keys differ, so the two never share one file).
fn engine_settings_file(root: &Path, engine: &str) -> Option<PathBuf> {
    let home = match engine {
        "vodka" => crate::vodka::dir(root)?,
        "bogdy" => crate::bogdy::dir(root)?,
        "mandy" => crate::mandy::dir(root)?,
        VODKA_KEPT => return Some(crate::vodka::dir(root)?.join("data").join("7952987A").join("launcher-passed.ini")),
        LARP_KEPT => return Some(larp_dir(root)?.join("data").join("7952987A").join("launcher-passed.ini")),
        _ => larp_dir(root)?,
    };
    Some(home.join("data").join("7952987A").join("settings.ini"))
}

/// Where the launcher keeps what Vodka takes at its start ([`VODKA_PASSED`]) on a PC without Larp:
/// a file of its own beside Vodka's settings, written as Larp writes its file and read the same way.
/// With Larp installed its file holds them and this one is left alone.
const VODKA_KEPT: &str = "vodka-kept";
const VODKA_KEPT_TEXT: &str = "[picture]\r\n\
; Language. Display language of the game.\r\n\
; Values: default, en, de, fr, pl, tr, zh-CN, zh-TW, es, pt-BR, ru, it. Takes effect at the next start.\r\n\
language = default\r\n\r\n\
; Resolution. Output size the title renders at: its window, its back buffers and the targets sized from the output (the render size is a part of it).\r\n\
; Values: default, 3840x2160, 5120x1440, 3440x1440, 3840x1200, 2560x1440, 1920x1080, 1664x936, 1280x720. Takes effect at the next start.\r\n\
resolution = default\r\n\r\n\
; Ultrawide interface. On a native ultrawide resolution (3440x1440, 5120x1440, 3840x1200), the title lays out its whole interface (HUD, minimap, menus, prompts) across the screen's full width instead of a 16:9 area in the middle. Experimental.\r\n\
; Values: default, off, on. Takes effect at the next start.\r\n\
ultrawide_interface = default\r\n\r\n\
; HDR paper white (nits). How bright the SDR parts (the HUD and the menus) are on an HDR10 output.\r\n\
; Values: default, 80, 100, 120, 150, 203, 250, 300, 400, 500. Takes effect at the next start.\r\n\
hdr_paper_white = default\r\n\r\n\
; Weather fix. Experimental: puts right the title's stuck weather. Game build 1.0.2.1 only.\r\n\
; Values: default, off, on. Takes effect at the next start.\r\n\
weather_fix = default\r\n";

/// The same for Larp on a PC without Vodka ([`LARP_PASSED`]: its window mode).
const LARP_KEPT: &str = "larp-kept";
const LARP_KEPT_TEXT: &str = "[picture]\r\n\
; Window mode. Borderless: fills the whole monitor. Windowed: standard movable window with a frame.\r\n\
; Values: default, borderless, windowed. Takes effect at the next start.\r\n\
display_mode = default\r\n";

/// The engine whose file lends `engine` the settings it takes at its start, with their table: the
/// other one's (Larp's for Vodka, Vodka's for Larp) when it has a settings list, else the launcher's
/// own file for `engine`, made when it is not there.
fn lender_now(root: &Path, engine: &str) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
    let (other, keys) = lender(engine)?;
    if !engine_settings(root, other).is_empty() {
        return Some((other, keys));
    }
    let (kept, text) = if engine == "vodka" { (VODKA_KEPT, VODKA_KEPT_TEXT) } else { (LARP_KEPT, LARP_KEPT_TEXT) };
    let file = engine_settings_file(root, kept)?;
    if !file.is_file() {
        if let Some(d) = file.parent() {
            let _ = fs::create_dir_all(d);
        }
        let _ = fs::write(&file, text);
    }
    Some((kept, keys))
}

/// What Vodka's own launcher was set to (`pairs`: a key of [`VODKA_PASSED`] and its value), taken with an
/// imported Vodka on a PC without Larp, where the launcher keeps them: each one its list holds. With
/// Larp installed nothing is written: its file is the player's own choice already.
pub fn vodka_take_passed(root: &Path, pairs: &[(String, String)]) -> usize {
    match lender_now(root, "vodka") {
        Some((VODKA_KEPT, _)) => pairs.iter().filter(|(k, v)| set_engine_setting(root, VODKA_KEPT, k, v).is_ok()).count(),
        _ => 0,
    }
}

/// Settings Vodka has but does not write in its file: its own launcher passes them at the start
/// (`launcher/src-tauri/src/process/environment.rs` and the `env` of `crates/larp-game/src/settings.rs`,
/// Vodka 0.8.1). The key in Larp's file and the variable Vodka reads it from.
pub const VODKA_PASSED: &[(&str, &str)] = &[
    ("resolution", "LARP_RESOLUTION"),
    ("ultrawide_interface", "LARP_ULTRAWIDE"),
    ("language", "LARP_GAME_LANGUAGE"),
    ("weather_fix", "LARP_WEATHER_FIX"),
    ("hdr_paper_white", "LARP_HDR_PAPER_WHITE"),
];

/// The other way: what Vodka keeps in its file and LarpCity takes at its start.
pub const LARP_PASSED: &[(&str, &str)] = &[("display_mode", "LARP_DISPLAY_MODE")];

/// A value of Larp's file as Vodka's variable wants it; `None` for one Vodka has no word for.
fn vodka_word(key: &str, value: &str) -> Option<String> {
    Some(match (key, value) {
        ("ultrawide_interface" | "weather_fix", "on") => "1".into(),
        ("ultrawide_interface", "off") => "0".into(),
        ("weather_fix", _) => return None,
        ("language", "en") => "en-US".into(),
        ("language", "es") => "es-ES".into(),
        ("language", l @ ("de" | "fr" | "pl" | "ru" | "it")) => format!("{l}-{}", l.to_uppercase()),
        ("language", l @ ("zh-CN" | "zh-TW" | "pt-BR")) => l.into(),
        ("language", _) => return None,
        (_, v) => v.into(),
    })
}

/// Those settings as Larp's file holds them, for a start of Vodka: nothing for one left at its default or
/// one Vodka's own file holds.
pub fn vodka_passed(root: &Path) -> Vec<(&'static str, String)> {
    let from = lender_now(root, "vodka").map_or("larp", |l| l.0);
    passed(&engine_settings(root, from), &engine_settings(root, "vodka"), VODKA_PASSED, vodka_word)
}

/// Vodka's settings LarpCity takes at its start, as Vodka's file holds them.
pub fn larp_passed(root: &Path) -> Vec<(&'static str, String)> {
    let from = lender_now(root, "larp").map_or("vodka", |l| l.0);
    passed(&engine_settings(root, from), &engine_settings(root, "larp"), LARP_PASSED, |_, v| Some(v.to_string()))
}

fn passed(from: &[LarpSetting], to: &[LarpSetting], table: &[(&'static str, &'static str)], word: impl Fn(&str, &str) -> Option<String>) -> Vec<(&'static str, String)> {
    table
        .iter()
        .filter(|(k, _)| !to.iter().any(|s| s.key == *k))
        .filter_map(|(k, var)| from.iter().find(|s| s.key == *k && s.value != "default").and_then(|s| word(k, &s.value)).map(|v| (*var, v)))
        .collect()
}

#[test]
fn what_one_engine_keeps_in_its_file_is_passed_to_the_other_at_its_start() {
    let set = |key: &str, value: &str| LarpSetting { key: key.into(), section: "picture".into(), label: String::new(), about: String::new(), values: vec![], value: value.into(), when: String::new() };
    let larp = [set("resolution", "3440x1440"), set("ultrawide_interface", "on"), set("language", "fr"), set("weather_fix", "default"), set("hdr_paper_white", "203")];
    let got = passed(&larp, &[set("hdr_paper_white", "default")], VODKA_PASSED, vodka_word);
    assert_eq!(got, [("LARP_RESOLUTION", "3440x1440".to_string()), ("LARP_ULTRAWIDE", "1".to_string()), ("LARP_GAME_LANGUAGE", "fr-FR".to_string())]);
    assert_eq!((vodka_word("language", "tr"), vodka_word("language", "en"), vodka_word("weather_fix", "off"), vodka_word("ultrawide_interface", "off")), (None, Some("en-US".into()), None, Some("0".into())));
    assert_eq!(passed(&[set("display_mode", "windowed")], &larp, LARP_PASSED, |_, v| Some(v.to_string())), [("LARP_DISPLAY_MODE", "windowed".to_string())]);
}

/// The options of the engine whose settings are shown ([`settings_engine`]), as the page lists
/// them: that engine's own, never another's ([`engine_list`]).
pub fn larp_settings(root: &Path) -> Vec<LarpSetting> {
    engine_list(root, settings_engine(root))
}

/// Where an engine takes at its start options another engine's file holds: that engine and the
/// keys ([`VODKA_PASSED`], [`LARP_PASSED`]).
fn lender(engine: &str) -> Option<(&'static str, &'static [(&'static str, &'static str)])> {
    match engine {
        "vodka" => Some(("larp", VODKA_PASSED)),
        "larp" => Some(("vodka", LARP_PASSED)),
        _ => None,
    }
}

/// `engine`'s options: its file's, as the file describes them itself (the comment above each
/// key gives its label, what it does, and its values), and those it takes at its start from
/// the other engine's file when its own does not hold them (Vodka's resolution is Larp's
/// line), at the end of their section.
pub fn engine_list(root: &Path, engine: &str) -> Vec<LarpSetting> {
    let mut out = engine_settings(root, engine);
    if out.is_empty() {
        return out;
    }
    let Some((other, keys)) = lender_now(root, engine) else { return out };
    if engine_settings_file(root, other).is_none() {
        return out;
    }
    let theirs = engine_settings(root, other);
    for (k, _) in keys {
        if out.iter().any(|s| s.key == *k) {
            continue;
        }
        if let Some(s) = theirs.iter().find(|s| s.key == *k) {
            let at = out.iter().rposition(|o| o.section == s.section).map_or(out.len(), |i| i + 1);
            out.insert(at, s.clone());
        }
    }
    out
}

/// The engine whose file holds `engine`'s option `key`: its own, or the one it takes it from.
fn holder(root: &Path, engine: &'static str, key: &str) -> &'static str {
    match lender_now(root, engine) {
        Some((other, keys)) if keys.iter().any(|(k, _)| *k == key) && !engine_settings(root, engine).iter().any(|s| s.key == key) => other,
        _ => engine,
    }
}

/// The engines installed, each with its settings list (an engine without one yet is left out).
fn engines_with_settings(root: &Path) -> Vec<&'static str> {
    crate::settings_sync::ENGINES.into_iter().filter(|e| engine_settings_file(root, e).is_some() && !engine_settings(root, e).is_empty()).collect()
}

/// Which engines keep each option of the page's engine at one value for the player: that engine,
/// then every other one with settings whose own list has the same option ([`sync_setting`]
/// writes to them). With the engines that have settings at all, so the page can mark an option
/// fewer of them have.
pub fn settings_shared(root: &Path) -> (Vec<&'static str>, BTreeMap<String, Vec<&'static str>>) {
    let shown = settings_engine(root);
    let have = engines_with_settings(root);
    // An engine whose options are kept apart from the others' (EngineHook): nothing to mark.
    if !have.contains(&shown) {
        return (have, BTreeMap::new());
    }
    let others: Vec<(&'static str, Vec<String>)> = have.iter().copied().filter(|e| *e != shown).map(|e| (e, engine_settings(root, e).into_iter().map(|s| s.key).collect())).collect();
    let keys: Vec<String> = larp_settings(root).into_iter().map(|s| s.key).collect();
    (have, shared_of(shown, &keys, &others))
}

/// Each of `keys` (the options of `shown`) with `shown` and the engines of `others` whose list
/// holds the same option under their own key.
fn shared_of(shown: &'static str, keys: &[String], others: &[(&'static str, Vec<String>)]) -> BTreeMap<String, Vec<&'static str>> {
    keys.iter().map(|k| {
        let mut with = vec![shown];
        with.extend(others.iter().filter(|(e, list)| crate::settings_sync::key_in(shown, k, e).is_some_and(|t| list.contains(&t))).map(|(e, _)| *e));
        (k.clone(), with)
    }).collect()
}

/// `from`'s `key = value` given to every other installed engine that has the same option, in
/// its key and its words ([`crate::settings_sync`]), when it lists that value and holds another.
/// No question and no word: one option keeps one value for the player. The `(engine, key)` written.
pub fn sync_setting(root: &Path, from: &str, key: &str, value: &str) -> Vec<(&'static str, String)> {
    let others: Vec<&'static str> = engines_with_settings(root).into_iter().filter(|e| *e != from).collect();
    let mut written = Vec::new();
    for (e, k, v) in crate::settings_sync::fan_out(from, key, value, &others) {
        let list = engine_settings(root, e);
        let Some(s) = list.iter().find(|s| s.key == k) else { continue };
        if s.value != v && s.values.contains(&v) && set_engine_setting(root, e, &k, &v).is_ok() {
            written.push((e, k));
        }
    }
    written
}

/// What `engine`'s own menu changed during a run (`keys`, now in its file) given to the others.
pub fn sync_changed(root: &Path, engine: &str, keys: &[String]) {
    let now = engine_settings(root, engine);
    for s in now.iter().filter(|s| keys.contains(&s.key)) {
        sync_setting(root, engine, &s.key, &s.value);
    }
}

/// Once per engine, the first time it has a settings list: it joins the others, noted in the
/// launcher's folder (`settings_sync.txt`). The first one is the reference (the one with the most
/// options off `default`, Larp when equal). One that joins later with nothing chosen yet (every
/// option at `default`, as a new install writes it) takes the reference's values, in its own
/// words, its file kept beside as `settings.ini.avant_partage`; one that holds the player's own
/// choices already keeps them all. Larp and Vodka count as joined already when the list of both
/// of earlier versions shared them (`settings_shared.txt`): their values are those it wrote to
/// both. `(engine, keys it took)` for each that joined.
pub fn settings_join(root: &Path) -> Vec<(&'static str, Vec<String>)> {
    let note = store_dir(root).join("settings_sync.txt");
    let text = fs::read_to_string(&note).unwrap_or_default();
    let mut joined: Vec<String> = text.split_whitespace().map(String::from).collect();
    let old = !note.exists() && store_dir(root).join("settings_shared.txt").is_file();
    let have = engines_with_settings(root);
    if old {
        joined.extend(["larp", "vodka"].into_iter().filter(|e| have.contains(e)).map(String::from));
    }
    let set = |e: &str| engine_settings(root, e).iter().filter(|s| s.value != "default" && !s.value.is_empty()).count();
    let mut out = Vec::new();
    let waiting: Vec<&'static str> = have.iter().copied().filter(|e| !joined.iter().any(|j| j == e)).collect();
    if waiting.is_empty() {
        return out;
    }
    let reference = have.iter().copied().find(|e| *e == settings_engine(root) && joined.iter().any(|j| j == e)).or_else(|| have.iter().copied().find(|e| joined.iter().any(|j| j == e)));
    let reference = reference.or_else(|| waiting.iter().copied().fold(None::<&str>, |best, e| if best.is_none_or(|b| set(e) > set(b)) { Some(e) } else { best }));
    for e in waiting {
        let mut took = Vec::new();
        if let Some(r) = reference.filter(|r| *r != e && set(e) == 0) {
            if let Some(file) = engine_settings_file(root, e).filter(|f| f.is_file()) {
                let _ = fs::copy(&file, file.with_extension("ini.avant_partage"));
            }
            let mine = engine_list(root, e);
            for s in engine_list(root, r) {
                for (_, k, v) in crate::settings_sync::fan_out(r, &s.key, &s.value, &[e]) {
                    let Some(t) = mine.iter().find(|t| t.key == k) else { continue };
                    if t.value != v && t.values.contains(&v) && set_engine_setting(root, holder(root, e, &k), &k, &v).is_ok() {
                        took.push(k);
                    }
                }
            }
        }
        joined.push(e.to_string());
        out.push((e, took));
    }
    let _ = fs::create_dir_all(store_dir(root));
    let _ = fs::write(&note, joined.join("\n") + "\n");
    out
}

/// The values of `engine`'s file by key: what a run starts from, to tell at
/// its end what the engine's own menu (F10) changed.
pub fn settings_values(root: &Path, engine: &str) -> HashMap<String, String> {
    engine_settings(root, engine).into_iter().map(|s| (s.key, s.value)).collect()
}

/// Vodka's settings file as Vodka 0.8.1 writes it when there is none (rebuilt from its
/// `crates/larp-game/src/settings.rs` and `crates/larp-hle/src/settings/{file,panels}.rs`, GPL-3.0
/// like this launcher): every option at `default` under the two comment lines the page reads.
/// The engine writes it only at a game's start and only when the file is missing, and afterwards
/// only its own menu (F10) adds a line, so a file from an older Vodka never gets the newer options.
const VODKA_FILE: &str = include_str!("vodka-settings-0.8.1.ini");

/// The template's options in its order: `(section, key, the block's lines)`, the block being the
/// empty line, the comments and `key = default`.
fn vodka_blocks() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    let (mut out, mut section, mut block): (Vec<(&str, &str, Vec<&str>)>, &str, Vec<&str>) = (Vec::new(), "", Vec::new());
    for l in VODKA_FILE.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            section = t.trim_matches(|c| c == '[' || c == ']');
            block.clear();
        } else if t.is_empty() {
            block = vec![""];
        } else if t.starts_with(';') {
            block.push(l);
        } else if let Some((k, _)) = t.split_once('=') {
            block.push(l);
            out.push((section, k.trim(), std::mem::take(&mut block)));
        }
    }
    out
}

/// The template without its options: the opening comments and each section's own.
fn vodka_skeleton() -> String {
    let (mut out, mut held): (Vec<&str>, Vec<&str>) = (Vec::new(), Vec::new());
    for l in VODKA_FILE.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            out.append(&mut held);
            out.push(l);
        } else if !t.is_empty() && !t.starts_with(';') {
            held.clear();
        } else {
            if t.is_empty() && out.iter().any(|o| o.trim().starts_with('[')) {
                held.clear();
            }
            held.push(l);
        }
    }
    out.join("\n") + "\n"
}

/// `text` (Vodka's settings file; none for a missing one) with the template's options it lacks
/// and the engine names (`knows`), each at `default`: after the option it follows in the template
/// when the file holds that one, else at the end of its section. None when nothing is to add.
fn vodka_file_completed(text: Option<&str>, knows: &dyn Fn(&str) -> bool) -> Option<String> {
    let skeleton = vodka_skeleton();
    let text = text.filter(|t| !t.trim().is_empty()).unwrap_or(&skeleton);
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let key_of = |l: &str| (!l.trim_start().starts_with(';')).then(|| l.split_once('=').map(|(k, _)| k.trim().to_string())).flatten();
    let header = |l: &str, section: &str| l.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')) == Some(section);
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let (mut added, mut before): (bool, Option<(&str, &str)>) = (false, None);
    for (section, key, block) in vodka_blocks() {
        let follows = before.filter(|(s, _)| *s == section).map(|(_, k)| k);
        before = Some((section, key));
        if lines.iter().any(|l| key_of(l).as_deref() == Some(key)) || !knows(key) {
            continue;
        }
        let after = follows.and_then(|f| lines.iter().position(|l| key_of(l).as_deref() == Some(f)));
        let at = match after {
            Some(i) => i + 1,
            None => match lines.iter().position(|l| header(l, section)) {
                Some(start) => {
                    let end = lines[start + 1..].iter().position(|l| l.trim_start().starts_with('[')).map_or(lines.len(), |n| start + 1 + n);
                    (start + 1..end).rev().find(|&i| key_of(&lines[i]).is_some()).unwrap_or(start) + 1
                }
                None => {
                    lines.push(String::new());
                    lines.push(format!("[{section}]"));
                    lines.len()
                }
            },
        };
        lines.splice(at..at, block.iter().map(|l| l.to_string()));
        added = true;
    }
    added.then(|| lines.join(nl) + nl)
}

/// Completes Vodka's settings file, or writes it when Vodka has not yet ([`vodka_file_completed`]),
/// with the options its exe names: they can then be set without a game's start or a change in the
/// game's own menu first. The exe is read once per size.
fn vodka_complete(root: &Path) {
    static KNOWN: std::sync::Mutex<Option<(PathBuf, u64, Vec<&'static str>)>> = std::sync::Mutex::new(None);
    let Some(path) = engine_settings_file(root, "vodka") else { return };
    let text = fs::read_to_string(&path).ok();
    let held: Vec<&str> = text.as_deref().unwrap_or("").lines().filter(|l| !l.trim_start().starts_with(';')).filter_map(|l| l.split_once('=').map(|(k, _)| k.trim())).collect();
    let blocks = vodka_blocks();
    if blocks.iter().all(|b| held.contains(&b.1)) {
        return;
    }
    let Some(exe) = crate::vodka::dir(root).map(|d| d.join("bin").join("vodka.exe")) else { return };
    let Ok(size) = fs::metadata(&exe).map(|m| m.len()) else { return };
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if !known.as_ref().is_some_and(|(p, s, _)| *p == exe && *s == size) {
        let bytes = fs::read(&exe).unwrap_or_default();
        let names = blocks.iter().map(|b| b.1).filter(|k| memchr::memmem::find(&bytes, k.as_bytes()).is_some()).collect();
        *known = Some((exe, size, names));
    }
    let names = known.as_ref().map(|k| k.2.clone()).unwrap_or_default();
    if let Some(new) = vodka_file_completed(text.as_deref(), &|k| names.contains(&k)) {
        let tmp = path.with_extension("ini.cta");
        if path.parent().is_some_and(|d| fs::create_dir_all(d).is_ok()) && fs::write(&tmp, new).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}

#[test]
fn vodkas_settings_file_is_written_or_completed_with_what_the_engine_names() {
    // No file yet: the engine's own, whole.
    let whole = vodka_file_completed(None, &|_| true).unwrap();
    assert_eq!(whole, VODKA_FILE);
    let got = parse_larp_settings(&whole);
    assert_eq!((got.len(), vodka_blocks().len()), (128, 128));
    let of = |all: &[LarpSetting], k: &str| all.iter().find(|s| s.key == k).cloned().unwrap();
    assert_eq!(of(&got, "perf_alerts").values, ["default", "auto", "always", "off"]);
    assert_eq!((of(&got, "hdr_black_level").values.len(), of(&got, "left_stick_curve").section, of(&got, "lod_scale").section, of(&got, "right_stick_curve").label), (22, "picture".to_string(), "untested".to_string(), "Right stick curve".to_string()));
    // An engine that names nothing gets no file; one that names some gets those, in the engine's order.
    assert_eq!(vodka_file_completed(None, &|_| false), None);
    let some = parse_larp_settings(&vodka_file_completed(None, &|k| ["lod_scale", "hdr", "frame_rate"].contains(&k)).unwrap());
    assert_eq!(some.iter().map(|s| (s.key.as_str(), s.section.as_str())).collect::<Vec<_>>(), [("hdr", "picture"), ("frame_rate", "picture"), ("lod_scale", "untested")]);
    // A file from before 0.8: its values stay, the nine newer options come where the engine lists them.
    let new9 = ["hdr_peak_brightness", "hdr_black_level", "hdr_brightness", "hdr_paper_white", "perf_alerts", "left_stick_sensitivity", "left_stick_curve", "right_stick_sensitivity", "right_stick_curve"];
    let old: String = vodka_file_completed(None, &|k| !new9.contains(&k)).unwrap().replace("\nhdr = default\n", "\nhdr = on\n").replace("\nlod_scale = default\n", "\nlod_scale = 2\n").replace('\n', "\r\n");
    assert_eq!(parse_larp_settings(&old).len(), 119);
    let new = vodka_file_completed(Some(&old), &|_| true).unwrap();
    assert_eq!(new, VODKA_FILE.replace("\nhdr = default\n", "\nhdr = on\n").replace("\nlod_scale = default\n", "\nlod_scale = 2\n").replace('\n', "\r\n"));
    assert_eq!((vodka_file_completed(Some(&new), &|_| true), vodka_file_completed(Some(&old), &|_| false)), (None, None));
    // Vodka's own launcher writes keys alone: the rest comes under them, and theirs stay.
    let bare = vodka_file_completed(Some("[picture]\nupscaler = fsr\nframe_rate = 120\n"), &|_| true).unwrap();
    let all = parse_larp_settings(&bare);
    assert_eq!((of(&all, "frame_rate").value, of(&all, "panel_scale").section, bare.matches("\nframe_rate = ").count()), ("120".to_string(), "picture".to_string(), 1));
}

/// The options of `engine`'s file. Vodka's is taken as it is written (the
/// engine lists every option it has); what an older Larp file does not say
/// is added from what its exe names.
pub fn engine_settings(root: &Path, engine: &str) -> Vec<LarpSetting> {
    if engine == "vodka" {
        vodka_complete(root);
    }
    if engine == "bogdy" {
        if let Some(list) = crate::bogdy::settings(root, crate::vodka::card_of(engine_for_gpu()) == "amd") {
            return list;
        }
        crate::bogdy::settings_ready(root);
    }
    if engine == "mandy" {
        return crate::mandy::settings(root).unwrap_or_default();
    }
    if engine == "enginehook" {
        return crate::enginehook::settings(root).unwrap_or_default();
    }
    let mut out = engine_settings_file(root, engine).and_then(|p| fs::read_to_string(p).ok()).map(|text| parse_larp_settings(&text)).unwrap_or_default();
    if engine == "vodka" || engine == "bogdy" || engine == VODKA_KEPT || engine == LARP_KEPT {
        return out;
    }
    if city_engine(root) {
        city_more(&mut out);
    }
    engine_more(&mut out, engine_words(root));
    out
}

/// What a file written by an older engine does not say (the engine writes the
/// comments once), when the installed exe knows it (`words`): the layer's own
/// frame generator, the only one past 2x on a card without DLSS; Intel XeSS
/// as an upscaler and a frame generator; the ultrawide interface; and when the
/// first-person view takes effect. Nothing is added for an exe that does not
/// name it, so a value the engine would ignore is never offered.
fn engine_more(out: &mut Vec<LarpSetting>, words: EngineWords) {
    let mut add = |key: &str, value: &str| {
        if let Some(s) = out.iter_mut().find(|s| s.key == key) {
            if !s.values.is_empty() && !s.values.iter().any(|v| v == value) {
                s.values.push(value.into());
            }
        }
    };
    if words.mvfg {
        add("frame_generator", "mvfg");
    }
    if words.xess {
        add("upscaler", "xess");
        add("frame_generator", "xess");
    }
    if words.ultrawide && !out.iter().any(|s| s.key == "ultrawide_interface") {
        if let Some(at) = out.iter().position(|s| s.key == "resolution") {
            // After the radar's two lines when they are there, the other options of an ultrawide screen.
            let after = out.iter().rposition(|s| s.key == "hud_placement" || s.key == "hud_scale").unwrap_or(at);
            let s = LarpSetting {
                key: "ultrawide_interface".into(),
                section: out[at].section.clone(),
                label: "Ultrawide interface".into(),
                about: "On a native ultrawide resolution (3440x1440, 5120x1440, 3840x1200), the whole interface across the screen's full width.".into(),
                values: ["default", "off", "on"].map(String::from).to_vec(),
                value: "default".into(),
                when: "start".into(),
            };
            out.insert(after + 1, s);
        }
    }
    for s in out.iter_mut().filter(|s| s.when.is_empty() && s.key == "first_person") {
        s.when = "now".into();
    }
}

/// What LarpCity 1.3.0 takes and a settings file written by an older engine
/// does not list (the engine writes the comments once, and only its own menu
/// writes them again): the ultrawide output sizes (3840x1200 since 1.3.1), and the two keys of the
/// radar on an ultrawide output, `(key, label, about, values)`.
const CITY_WIDE: [&str; 3] = ["3840x1200", "3440x1440", "5120x1440"];
const CITY_KEYS: [(&str, &str, &str, &[&str]); 2] = [
    ("hud_placement", "HUD placement", "Experimental radar placement on native ultrawide output.", &["default", "centered", "screen edges"]),
    ("hud_scale", "HUD scale", "Experimental radar size, anchored at the bottom left.", &["default", "50%", "75%", "100%", "125%", "150%"]),
];

fn city_more(out: &mut Vec<LarpSetting>) {
    let Some(at) = out.iter().position(|s| s.key == "resolution") else { return };
    for size in CITY_WIDE {
        if !out[at].values.iter().any(|v| v == size) {
            // After the largest 16:9 size, as the engine lists them.
            let after = out[at].values.iter().position(|v| v == "3840x2160").map_or(out[at].values.len(), |i| i + 1);
            out[at].values.insert(after, size.to_string());
        }
    }
    let section = out[at].section.clone();
    for (i, (key, label, about, values)) in CITY_KEYS.iter().enumerate() {
        if !out.iter().any(|s| s.key == *key) {
            let s = LarpSetting { key: key.to_string(), section: section.clone(), label: label.to_string(), about: about.to_string(), values: values.iter().map(|v| v.to_string()).collect(), value: "default".into(), when: "start".into() };
            out.insert((at + 1 + i).min(out.len()), s);
        }
    }
}

/// The values a comment lists after `Values:`, as the ones that can be
/// written: the list stops at its full stop, `0 to 30` is every whole number
/// between, `default (off)` is `default`, and a description in place of a
/// value (`a folder's path`) is not one.
fn setting_values(listed: &str) -> Vec<String> {
    let list = listed.split(". ").next().unwrap_or("").trim().trim_end_matches('.');
    let mut out = Vec::new();
    for v in list.split(", ") {
        let v = v.split(" (").next().unwrap_or("").trim();
        let range = v.split_once(" to ").and_then(|(a, b)| Some((a.trim().parse::<i32>().ok()?, b.trim().parse::<i32>().ok()?)));
        match range {
            Some((a, b)) if a <= b && b - a <= 200 => out.extend((a..=b).map(|n| n.to_string())),
            _ if v.is_empty() || ["a ", "an ", "any "].iter().any(|w| v.starts_with(w)) => {}
            _ => out.push(v.to_string()),
        }
    }
    out
}

fn parse_larp_settings(text: &str) -> Vec<LarpSetting> {
    let (mut out, mut section, mut notes) = (Vec::new(), String::new(), Vec::<String>::new());
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if let Some(c) = line.strip_prefix(';') {
            notes.push(c.trim().to_string());
        } else if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']').to_string();
            notes.clear();
        } else if let Some((k, v)) = line.split_once('=') {
            // The comment above the key, which may run over several lines: what the
            // option is, then its values.
            let at = notes.iter().position(|n| n.starts_with("Values:")).unwrap_or(notes.len());
            let first = notes[..at].join(" ");
            let (label, about) = first.split_once(". ").map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((first.clone(), String::new()));
            let values = notes.get(at).map(|_| setting_values(notes[at..].join(" ").trim_start_matches("Values:"))).unwrap_or_default();
            let when = setting_when(&notes.join(" ")).to_string();
            out.push(LarpSetting { key: k.trim().to_string(), section: section.clone(), label, about, values, value: v.trim().to_string(), when });
            notes.clear();
        } else {
            notes.clear();
        }
    }
    out
}

/// Sets one option of the engine whose settings are shown, in the file that holds it (its own,
/// or the other's for one it takes at its start), its comments kept; only a value that file lists
/// for that key is written. Then every other engine with the same option takes it
/// ([`sync_setting`]).
pub fn set_larp_setting(root: &Path, key: &str, value: &str) -> Result<(), String> {
    let first = settings_engine(root);
    let at = holder(root, first, key);
    set_engine_setting(root, at, key, value)?;
    // The launcher's own file for Vodka speaks Larp's words: given to the others as Larp's would be.
    sync_setting(root, match at { VODKA_KEPT => "larp", LARP_KEPT => "vodka", _ => at }, key, value);
    Ok(())
}

/// The same in `engine`'s file.
/// Vodka's "PS5 Pro" console profile: the game runs as Series X with these detail settings raised over
/// it (the list of Vodka 0.8.1's own launcher, `launcher/src/graphics-presets.ts`, without its two
/// NVIDIA-only lines).
pub const PS5_PRO: &[(&str, &str)] = &[
    ("bvh_quality", "ultra"), ("rt_directional_shadows", "low"), ("rt_lod_light_shadows", "on"), ("rt_dynamic_shadows", "on"),
    ("global_illumination_quality", "high"), ("reflection_quality", "high"), ("mirror_quality", "high"),
    ("directional_shadow_quality", "high"), ("local_shadow_quality", "high"), ("shadow_soft_shadows", "high"),
    ("directional_screen_space_shadow_quality", "2"), ("lighting_quality", "high"), ("particle_quality", "high"),
    ("subsurface_scatter_quality", "high"), ("tessellation", "high"), ("texture_quality", "high"), ("volumetrics_quality", "medium"),
    ("water_quality", "high"), ("async_compute_enabled", "on"), ("damage_models_enabled", "on"), ("decal_quality", "high"),
    ("decoration_resolution_shift", "0"), ("deepsurface_quality", "high"), ("fur_display_quality", "high"),
    ("hair_gpu_memory_budget", "high"), ("hair_simulation_quality", "high"), ("texture_streaming_quality", "medium"),
    ("ped_max_texture_quality", "high"), ("ped_prop_max_texture_quality", "high"), ("pom_quality", "high"),
    ("shadow_alpha_shadow_quality", "high"), ("shadow_alpha_tinted_shadows", "on"), ("shadow_grass_shadows", "high"),
    ("shadow_long_shadows", "on"), ("shadow_particle_shadows", "on"), ("tree_tessellation_enabled", "off"),
    ("vehicle_max_texture_quality", "ultra"), ("vehicle_hd_count", "2"), ("volumetrics_lighting_quality", "medium"),
    ("volumetrics_raymarch_resolution_unclamped", "on"), ("water_lighting_quality", "high"), ("water_simulation_quality", "high"),
    ("water_surface_wave_sim_quality", "high"), ("weapon_max_texture_quality", "medium"), ("map_msaa", "on"), ("vrs_enabled", "on"),
    ("timecycle_quality", "medium"),
];

/// Where the values the profile replaced are kept, for the way back.
fn ps5_pro_kept(root: &Path) -> Option<PathBuf> {
    engine_settings_file(root, "vodka").map(|f| f.with_file_name("settings-before-ps5-pro.txt"))
}

/// Whether the profile is on (more than half of its settings hold its values, as Vodka's launcher
/// judges it) and whether there is a way back.
pub fn ps5_pro_state(root: &Path) -> (bool, bool) {
    let now = engine_settings(root, "vodka");
    let same = PS5_PRO.iter().filter(|(k, v)| now.iter().any(|s| s.key == *k && s.value == *v)).count();
    (same * 2 > PS5_PRO.len(), ps5_pro_kept(root).is_some_and(|f| f.is_file()))
}

/// Writes several of an engine's settings at once, the file replaced once; a key the file does not
/// hold or a value it does not offer is left out. How many were written.
fn set_engine_settings(root: &Path, engine: &str, wanted: &[(String, String)]) -> Result<usize, String> {
    let known = engine_settings(root, engine);
    let take: Vec<&(String, String)> = wanted.iter().filter(|(k, v)| known.iter().any(|s| s.key == *k && s.values.iter().any(|x| x == v))).collect();
    let path = engine_settings_file(root, engine).ok_or("Moteur introuvable")?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let key_of = |l: &str| (!l.trim_start().starts_with(';')).then(|| l.split_once('=').map(|(k, _)| k.trim().to_string())).flatten();
    let lines: Vec<String> = text
        .lines()
        .map(|l| match key_of(l).and_then(|k| take.iter().find(|(w, _)| *w == k)) {
            Some((k, v)) => format!("{k} = {v}"),
            None => l.to_string(),
        })
        .collect();
    let new = path.with_extension("ini.cta");
    fs::write(&new, lines.join(nl) + nl).map_err(|e| e.to_string())?;
    fs::rename(&new, &path).map_err(|e| e.to_string())?;
    Ok(take.len())
}

/// Turns Vodka's PS5 Pro profile on: the values it replaces are kept first (unless a way back is
/// already kept, which is the player's own settings), then its list is written. How many settings changed.
pub fn ps5_pro_on(root: &Path) -> Result<usize, String> {
    let now = engine_settings(root, "vodka");
    if now.is_empty() {
        return Err("Vodka n'a pas encore écrit ses réglages : lance le jeu une fois avec Vodka.".into());
    }
    let kept = ps5_pro_kept(root).ok_or("Moteur introuvable")?;
    if !kept.is_file() {
        let before: String = PS5_PRO.iter().filter_map(|(k, _)| now.iter().find(|s| s.key == *k).map(|s| format!("{k} = {}\n", s.value))).collect();
        fs::write(&kept, before).map_err(|e| e.to_string())?;
    }
    let wanted: Vec<(String, String)> = PS5_PRO.iter().filter(|(k, v)| !now.iter().any(|s| s.key == *k && s.value == *v)).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    set_engine_settings(root, "vodka", &wanted)
}

/// The way back: the values kept by [`ps5_pro_on`] are written again and the kept file removed.
pub fn ps5_pro_off(root: &Path) -> Result<usize, String> {
    let kept = ps5_pro_kept(root).ok_or("Moteur introuvable")?;
    let text = fs::read_to_string(&kept).map_err(|_| "Rien à remettre : les réglages d'avant le profil ne sont pas gardés.".to_string())?;
    let wanted: Vec<(String, String)> = text.lines().filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))).collect();
    let n = set_engine_settings(root, "vodka", &wanted)?;
    let _ = fs::remove_file(&kept);
    Ok(n)
}

#[test]
fn vodkas_ps5_pro_profile_goes_on_and_back_to_the_players_own_settings() {
    let root = std::env::temp_dir().join(format!("cta-ps5pro-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("vodka").join("data").join("7952987A");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(root.join("vodka").join("bin")).unwrap();
    fs::write(root.join("vodka").join("bin").join("vodka.exe"), b"x").unwrap();
    let mut text = String::from("; Resolution.\r\n; Values: default, 1080p. Takes effect at once.\r\nresolution = default\r\n");
    for (k, v) in PS5_PRO {
        // The player's own: the lowest choice, except one already at the profile's value and one the file does not offer it for.
        let (values, own) = match *k {
            "vrs_enabled" => ("default, off, on", "on"),
            "map_msaa" => ("default, off", "off"),
            _ if ["on", "off"].contains(v) => ("default, off, on", "default"),
            _ if v.parse::<u32>().is_ok() => ("default, 0, 1, 2, 3", "default"),
            _ => ("default, low, medium, high, ultra", "low"),
        };
        text += &format!("\r\n; {k}.\r\n; Values: {values}. Takes effect at once.\r\n{k} = {own}\r\n");
    }
    fs::write(dir.join("settings.ini"), &text).unwrap();
    assert_eq!(ps5_pro_state(&root), (false, false));
    // Every one but the two already there (one of them at the lowest choice) and the one not offered.
    assert_eq!(ps5_pro_on(&root), Ok(PS5_PRO.len() - 3));
    assert_eq!(ps5_pro_state(&root), (true, true));
    let now = engine_settings(&root, "vodka");
    let at = |k: &str| now.iter().find(|s| s.key == k).map(|s| s.value.clone()).unwrap();
    assert_eq!((at("bvh_quality"), at("map_msaa"), at("resolution")), ("ultra".to_string(), "off".to_string(), "default".to_string()));
    // On again keeps the first way back, and the way back gives the file as it was.
    assert_eq!(ps5_pro_on(&root), Ok(0));
    assert!(ps5_pro_off(&root).is_ok());
    assert_eq!(fs::read_to_string(dir.join("settings.ini")).unwrap(), text);
    assert_eq!(ps5_pro_state(&root), (false, false));
    assert!(ps5_pro_off(&root).is_err());
    let _ = fs::remove_dir_all(&root);
}

pub fn set_engine_setting(root: &Path, engine: &str, key: &str, value: &str) -> Result<(), String> {
    if engine == "mandy" {
        return crate::mandy::set_setting(root, key, value);
    }
    if engine == "enginehook" {
        return crate::enginehook::set_setting(root, key, value);
    }
    if engine == "bogdy" {
        let amd = crate::vodka::card_of(engine_for_gpu()) == "amd";
        if crate::bogdy::settings(root, amd).is_some() {
            return crate::bogdy::set_setting(root, amd, key, value);
        }
    }
    let known = engine_settings(root, engine);
    let s = known.iter().find(|s| s.key == key).ok_or("Réglage inconnu")?;
    if !s.values.iter().any(|v| v == value) {
        return Err(format!("Valeur refusée pour {key} : {value}"));
    }
    let path = engine_settings_file(root, engine).ok_or("Moteur Larp introuvable")?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let is = |l: &str, key: &str| !l.trim_start().starts_with(';') && l.split_once('=').is_some_and(|(k, _)| k.trim() == key);
    let mut lines: Vec<String> = text.lines().map(|l| if is(l, key) { format!("{key} = {value}") } else { l.to_string() }).collect();
    // A key the file does not hold yet (one of `CITY_KEYS`): written after the resolution's line, in its section.
    if !text.lines().any(|l| is(l, key)) {
        let at = lines.iter().position(|l| is(l, "resolution")).map_or(lines.len(), |i| i + 1);
        lines.insert(at, format!("{key} = {value}"));
    }
    // Through a new file put in its place: an engine that reads the file again
    // during the game never sees half of it.
    let new = path.with_extension("ini.cta");
    fs::write(&new, lines.join(nl) + nl).map_err(|e| e.to_string())?;
    fs::rename(&new, &path).map_err(|e| e.to_string())
}

/// What `larp recommend` says for this PC, as `(key, value)` lines.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Recommended {
    /// The PC as the engine names it (card, memory, threads, display).
    pub pc: String,
    /// What it would change now, against the title's own files.
    pub changes: Vec<(String, String)>,
    /// Those and what it recommends on a new install: the values to mark, an
    /// option already on its recommended value included.
    pub values: BTreeMap<String, String>,
}

/// The lines of `larp recommend`'s output: the PC (`this PC        <line>`),
/// then under `Recommended (now -> recommended):` each `  <key> : <now> -> <value>`
/// at two spaces (its reason and its source, further in, and the advice
/// after are left). `None` for anything else, an engine without the command.
fn parse_recommend(out: &str) -> Option<(String, Vec<(String, String)>)> {
    let pc = out.lines().find_map(|l| l.strip_prefix("this PC"))?.trim().to_string();
    let mut lines = Vec::new();
    for l in out.lines().skip_while(|l| !l.starts_with("Recommended (")).skip(1) {
        let Some(l) = l.strip_prefix("  ").filter(|l| !l.starts_with(' ')) else { continue };
        let Some((key, rest)) = l.split_once(" : ") else { continue };
        let Some((_, value)) = rest.rsplit_once(" -> ") else { continue };
        let (key, value) = (key.trim(), value.trim());
        if !key.is_empty() && !value.is_empty() && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            lines.push((key.to_string(), value.to_string()));
        }
    }
    Some((pc, lines))
}

/// `larp recommend` (never `--apply`: it only prints), no window, in a run's
/// folders or, `blank`, with a data folder that does not exist so that it
/// answers for a new install. `None` when the engine has no such command
/// (an error from its command line) or says nothing within 20 s.
fn larp_recommend_out(root: &Path, blank: bool) -> Option<String> {
    use std::io::Read;
    use std::time::Duration;
    let dir = larp_dir(root)?;
    let mut cmd = Command::new(dir.join("bin").join("larp.exe"));
    cmd.arg("recommend").current_dir(&dir);
    for (k, _) in std::env::vars() {
        if k.starts_with("LARP_") || k.starts_with("VICTORY_") {
            cmd.env_remove(k);
        }
    }
    let data = if blank { store_dir(root).join("recommend-new-install") } else { dir.join("data") };
    cmd.env("LARP_CACHE_DIR", dir.join("cache")).env("LARP_DATA_DIR", data);
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null());
    cmd.creation_flags(CREATE_NO_WINDOW);
    let mut child = cmd.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = out.read_to_end(&mut bytes);
        let _ = tx.send(bytes);
    });
    let bytes = rx.recv_timeout(Duration::from_secs(20)).ok();
    if bytes.is_none() {
        let _ = child.kill();
    }
    let ok = child.wait().is_ok_and(|s| s.success());
    bytes.filter(|_| ok).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// What the engine recommends for this PC; `None` when it cannot say (no
/// engine, or one without `recommend`: older builds).
pub fn larp_recommended(root: &Path) -> Option<Recommended> {
    let (pc, changes) = parse_recommend(&larp_recommend_out(root, false)?)?;
    let new = larp_recommend_out(root, true).and_then(|o| parse_recommend(&o)).map(|(_, l)| l).unwrap_or_default();
    let values = new.into_iter().chain(changes.iter().cloned()).collect();
    Some(Recommended { pc, changes, values })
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
    /// `city` for a LarpCity engine (its `controls.ini`); absent for larp-amd's `bindings.ini`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<&'static str>,
    /// LarpCity: the profile the engine takes the file as (classic, modern or custom).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<&'static str>,
    /// LarpCity: whether keyboard driving is on (the vehicle's own keys need it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driving: Option<bool>,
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
/// F10 (its own), and the virtual keys of `[` and `]` (the mouse's sensitivity); and
/// the launcher's own over the game, F1 and F2.
fn larp_key_reserved(key: &str) -> bool {
    key.strip_prefix("0x").and_then(|h| u8::from_str_radix(h, 16).ok()).is_some_and(|vk| (0x75..=0x79).contains(&vk) || matches!(vk, 0xDB | 0xDD | 0x70 | 0x71))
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
        return LarpBindings { items: Vec::new(), file: false, problem: None, model: None, profile: None, driving: None };
    };
    if city_engine(root) {
        return city_bindings(path.parent().unwrap_or(root));
    }
    let text = fs::read_to_string(&path).ok();
    let (items, problem) = parse_larp_bindings(text.as_deref().unwrap_or(LARP_BINDINGS_DEFAULT));
    LarpBindings { items, file: text.is_some(), problem, model: None, profile: None, driving: None }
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

/// Binds controls to keys in `bindings.ini` ([`rebind`]), or actions in LarpCity's `controls.ini`
/// ([`city_rebind`]): one, or several at once when a key moves from one to others. Made from the
/// defaults when the file is missing; only names the engine reads and does not keep for itself are written.
pub fn set_larp_binding(root: &Path, changes: &[(String, Vec<String>)]) -> Result<(), String> {
    let path = larp_bindings_file(root).ok_or("Moteur Larp introuvable")?;
    if city_engine(root) {
        let path = city_controls_file(path.parent().unwrap_or(root));
        return city_write(&path, &city_rebind(&city_text(&path)?.0, changes)?);
    }
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LARP_BINDINGS_DEFAULT.to_string(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let new = rebind(&text, changes)?;
    fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))
}

/// Puts the package's `bindings.ini` back, the file before kept as `bindings.ini.bak`; with LarpCity,
/// the keys of `profile` (classic or modern) in `controls.ini`, kept likewise.
pub fn reset_larp_bindings(root: &Path, profile: &str) -> Result<(), String> {
    let path = larp_bindings_file(root).ok_or("Moteur Larp introuvable")?;
    if city_engine(root) {
        return reset_city(path.parent().unwrap_or(root), profile);
    }
    if path.is_file() {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("bindings.ini.bak: {e}"))?;
    }
    fs::write(&path, LARP_BINDINGS_DEFAULT).map_err(|e| format!("{}: {e}", path.display()))
}
// --- LarpCity's keys: `controls.ini` (larpcity/larp v1.3.0, larp-hle `modules/gameinput/mouse.rs`) ---
// Each action is a line `name = key, key` (`none` unbinds it); a name the engine does not know is skipped,
// and an action with no name it knows keeps its built-in key. The file is read once, when the game starts;
// the engine's menu (F10 -> Controls) writes it back whole, from what it read then.

/// One action of `controls.ini`: its name, the names the engine looks it up by, in its order (older
/// spellings first for some), its built-in keys (virtual keys) when the file names none, and whether the
/// engine takes only the first key.
pub(crate) struct CityControl {
    pub(crate) key: &'static str,
    pub(crate) names: &'static [&'static str],
    default: &'static [u8],
    pub(crate) single: bool,
}

const fn cc(key: &'static str, names: &'static [&'static str], default: &'static [u8], single: bool) -> CityControl {
    CityControl { key, names, default, single }
}

/// The actions `build_bindings` reads, in its order. `melee` adds keys to `jump`'s (both press X).
pub(crate) const CITY_CONTROLS: [CityControl; 45] = [
    cc("menu", &["menu", "start"], &[0x1B], false),
    cc("pause", &["pause"], b"P", false),
    cc("view", &["view", "back", "select"], b"V", false),
    cc("map", &["map"], b"M", false),
    cc("sprint", &["a", "sprint"], &[0x10], false),
    cc("confirm", &["confirm"], &[0x0D], false),
    cc("jump", &["x", "jump"], &[0x20], false),
    cc("reload", &["b", "reload"], b"R", false),
    cc("cancel", &["cancel"], &[0x08], false),
    cc("enter_vehicle", &["y", "enter_vehicle"], b"F", false),
    cc("interact", &["interact"], b"E", false),
    cc("weapon_wheel", &["lb", "weapon_wheel"], &[0x09], false),
    cc("cover", &["rb", "cover"], b"Q", false),
    cc("crouch", &["ls", "crouch"], &[0x11], false),
    cc("look_behind", &["rs", "look_behind"], b"C", false),
    cc("dpad_up", &["dpadup", "dpad_up"], &[0x26], false),
    cc("dpad_down", &["dpaddown", "dpad_down"], &[0x28], false),
    cc("dpad_left", &["dpadleft", "dpad_left"], &[0x25], false),
    cc("dpad_right", &["dpadright", "dpad_right"], &[0x27], false),
    cc("melee", &["melee"], &[], false),
    cc("focus", &["focus"], &[0x14], false),
    cc("aim_key", &["lt", "aim_key"], b"Z", true),
    cc("shoot_key", &["rt", "shoot_key"], b"X", true),
    cc("move_up", &["moveup", "move_up"], b"W", false),
    cc("move_down", &["movedown", "move_down"], b"S", false),
    cc("move_left", &["moveleft", "move_left"], b"A", false),
    cc("move_right", &["moveright", "move_right"], b"D", false),
    cc("handbrake", &["handbrake"], &[0x20], true),
    cc("right_stick_mouse", &["rightstickmouse", "right_stick_mouse"], &[0x12], true),
    cc("walk", &["walk"], &[], false),
    cc("horn", &["horn"], &[], false),
    cc("radio_wheel", &["radio_wheel"], &[], false),
    cc("headlights", &["headlights"], &[], false),
    cc("left_stick_drag", &["left_stick_drag"], &[], false),
    cc("right_stick_drag", &["right_stick_drag"], &[], false),
    cc("flight_throttle_up", &["flight_throttle_up", "flightthrottleup"], &[], false),
    cc("flight_throttle_down", &["flight_throttle_down", "flightthrottledown"], &[], false),
    cc("flight_yaw_left", &["flight_yaw_left", "flightyawleft"], &[], false),
    cc("flight_yaw_right", &["flight_yaw_right", "flightyawright"], &[], false),
    cc("flight_pitch_down", &["flight_pitch_down", "flightpitchdown"], &[], false),
    cc("flight_pitch_up", &["flight_pitch_up", "flightpitchup"], &[], false),
    cc("flight_roll_left", &["flight_roll_left", "flightrollleft"], &[], false),
    cc("flight_roll_right", &["flight_roll_right", "flightrollright"], &[], false),
    cc("flight_fire", &["flight_fire", "flightfire"], &[], false),
    cc("flight_gear", &["flight_gear", "flightgear"], &[], false),
];

/// The Classic PC profile, the engine's default (`CLASSIC_PRESET`): what a file without bindings means.
const CITY_CLASSIC: &[(&str, &str)] = &[
    ("move_up", "W"), ("move_down", "S"), ("move_left", "A"), ("move_right", "D"), ("walk", "G"),
    ("sprint", "SPACE"), ("jump", "B"), ("crouch", "SHIFT"), ("reload", "CTRL"), ("enter_vehicle", "F, E"),
    ("interact", "none"), ("weapon_wheel", "TAB"), ("cover", "Q, MOUSE3"), ("look_behind", "C"), ("focus", "CAPSLOCK"),
    ("confirm", "ENTER"), ("cancel", "BACKSPACE"), ("view", "V, M"), ("menu", "ESC"), ("pause", "P"), ("map", "none"),
    ("dpad_up", "UP, T"), ("dpad_down", "DOWN"), ("dpad_left", "LEFT"), ("dpad_right", "RIGHT"), ("aim_key", "Z"),
    ("shoot_key", "X"), ("handbrake", "SPACE"), ("right_stick_mouse", "ALT"), ("horn", "G"), ("radio_wheel", "Q"),
    ("headlights", "H"), ("left_stick_drag", "MOUSE4"), ("right_stick_drag", "R, MOUSE5"),
    ("flight_throttle_up", "W, NUMADD"), ("flight_throttle_down", "S, NUMSUBTRACT"), ("flight_yaw_left", "A, NUM7"),
    ("flight_yaw_right", "D, NUM9"), ("flight_pitch_down", "NUM8, I"), ("flight_pitch_up", "NUM5, K"),
    ("flight_roll_left", "NUM4, J"), ("flight_roll_right", "NUM6, L"), ("flight_fire", "SPACE, NUM0"), ("flight_gear", "G"),
];

/// Classic keys added after the profile first shipped: a Classic file without them is still Classic (`PRESET_ADDITIONS`).
const CITY_ADDITIONS: [&str; 12] = [
    "left_stick_drag", "right_stick_drag", "flight_throttle_up", "flight_throttle_down", "flight_yaw_left", "flight_yaw_right",
    "flight_pitch_down", "flight_pitch_up", "flight_roll_left", "flight_roll_right", "flight_fire", "flight_gear",
];

/// The file written when there is none: the Classic profile, as the engine takes a missing file.
fn city_default_text() -> String {
    let mut t = String::from("; Mouse and keyboard keys for LarpCity (larp.exe), read when the game starts.\n; The game's menu (F10 -> Controls) and the launcher both write this file.\nprofile = classic\nkeyboard_driving = 1\n");
    for (k, v) in CITY_CLASSIC {
        t.push_str(&format!("{k} = {v}\n"));
    }
    t
}

/// A key name as the engine reads it (`parse_vk`): its virtual key, mouse buttons 1, 2, 4, 5, 6.
pub(crate) fn city_vk(name: &str) -> Option<u8> {
    let s = name.trim().to_ascii_uppercase();
    if s.len() == 1 && s.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(s.as_bytes()[0]);
    }
    if let Some(hex) = s.strip_prefix("0X") {
        return u8::from_str_radix(hex, 16).ok();
    }
    let vk = match s.as_str() {
        "MOUSE1" | "LMB" | "LEFTMOUSE" => 0x01,
        "MOUSE2" | "RMB" | "RIGHTMOUSE" => 0x02,
        "MOUSE3" | "MMB" => 0x04,
        "MOUSE4" | "XBUTTON1" => 0x05,
        "MOUSE5" | "XBUTTON2" => 0x06,
        "SPACE" | "SPACEBAR" => 0x20,
        "SHIFT" => 0x10,
        "LSHIFT" | "LEFT_SHIFT" | "LEFTSHIFT" => 0xA0,
        "RSHIFT" | "RIGHT_SHIFT" | "RIGHTSHIFT" => 0xA1,
        "CTRL" | "CONTROL" => 0x11,
        "LCTRL" | "LCONTROL" | "LEFT_CTRL" | "LEFTCTRL" => 0xA2,
        "RCTRL" | "RCONTROL" | "RIGHT_CTRL" | "RIGHTCTRL" => 0xA3,
        "ALT" | "MENU" => 0x12,
        "LALT" | "LMENU" | "LEFT_ALT" | "LEFTALT" => 0xA4,
        "RALT" | "RMENU" | "RIGHT_ALT" | "RIGHTALT" => 0xA5,
        "TAB" => 0x09,
        "ENTER" | "RETURN" => 0x0D,
        "ESC" | "ESCAPE" => 0x1B,
        "BACKSPACE" | "BACK" => 0x08,
        "UP" | "ARROW_UP" => 0x26,
        "DOWN" | "ARROW_DOWN" => 0x28,
        "LEFT" | "ARROW_LEFT" => 0x25,
        "RIGHT" | "ARROW_RIGHT" => 0x27,
        "CAPSLOCK" | "CAPS" => 0x14,
        "INSERT" | "INS" => 0x2D,
        "DELETE" | "DEL" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" | "PGUP" => 0x21,
        "PAGEDOWN" | "PGDN" => 0x22,
        "NUMMULTIPLY" | "NUMPADMULTIPLY" | "NUM*" => 0x6A,
        "NUMADD" | "NUMPADADD" | "NUMPLUS" | "NUM+" => 0x6B,
        "NUMSUBTRACT" | "NUMPADSUBTRACT" | "NUMMINUS" | "NUM-" => 0x6D,
        "NUMDECIMAL" | "NUMPADDECIMAL" | "NUM." => 0x6E,
        "NUMDIVIDE" | "NUMPADDIVIDE" | "NUM/" => 0x6F,
        "MINUS" | "-" => 0xBD,
        "EQUALS" | "PLUS" | "=" => 0xBB,
        "COMMA" | "," => 0xBC,
        "PERIOD" | "DOT" | "." => 0xBE,
        "SLASH" | "/" => 0xBF,
        "SEMICOLON" | ";" => 0xBA,
        "LBRACKET" | "[" => 0xDB,
        "RBRACKET" | "]" => 0xDD,
        "BACKSLASH" | "\\" => 0xDC,
        "GRAVE" | "TILDE" | "`" => 0xC0,
        "QUOTE" | "'" => 0xDE,
        f if f.len() <= 3 && f.starts_with('F') => return f[1..].parse::<u8>().ok().filter(|n| (1..=12).contains(n)).map(|n| 0x6F + n),
        n if n.len() >= 4 && (n.starts_with("NUM")) => {
            let d = n.trim_start_matches("NUMPAD").trim_start_matches("NUM");
            return d.parse::<u8>().ok().filter(|d| *d <= 9).map(|d| 0x60 + d);
        }
        _ => return None,
    };
    Some(vk)
}

/// A virtual key in the engine's own spelling (`vk_name`), as its menu writes the file.
pub(crate) fn city_name(vk: u8) -> String {
    let named = match vk {
        b'0'..=b'9' | b'A'..=b'Z' => return (vk as char).to_string(),
        0x70..=0x7B => return format!("F{}", vk - 0x6F),
        0x60..=0x69 => return format!("Num{}", vk - 0x60),
        0x01 => "Mouse1", 0x02 => "Mouse2", 0x04 => "Mouse3", 0x05 => "Mouse4", 0x06 => "Mouse5",
        0x20 => "Space", 0x10 => "Shift", 0xA0 => "LShift", 0xA1 => "RShift", 0x11 => "Ctrl", 0xA2 => "LCtrl", 0xA3 => "RCtrl",
        0x12 => "Alt", 0xA4 => "LAlt", 0xA5 => "RAlt", 0x09 => "Tab", 0x0D => "Enter", 0x1B => "Esc", 0x08 => "Backspace",
        0x26 => "Up", 0x28 => "Down", 0x25 => "Left", 0x27 => "Right", 0x14 => "CapsLock", 0x2D => "Insert", 0x2E => "Delete",
        0x24 => "Home", 0x23 => "End", 0x21 => "PageUp", 0x22 => "PageDown", 0x6A => "NumMultiply", 0x6B => "NumAdd",
        0x6D => "NumSubtract", 0x6E => "NumDecimal", 0x6F => "NumDivide", 0xBD => "Minus", 0xBB => "Equals", 0xBC => "Comma",
        0xBE => "Period", 0xBF => "Slash", 0xBA => "Semicolon", 0xDB => "LBracket", 0xDD => "RBracket", 0xDC => "Backslash",
        0xC0 => "Grave", 0xDE => "Quote",
        _ => return format!("0x{vk:02X}"),
    };
    named.to_string()
}

/// A virtual key in the page's spelling, the one `bindings.ini` uses (a letter or digit, a few names, `0x` and the key).
pub(crate) fn city_page_name(vk: u8) -> String {
    let named = match vk {
        b'0'..=b'9' | b'A'..=b'Z' => return (vk as char).to_string(),
        0x01 => "Mouse1", 0x02 => "Mouse2", 0x04 => "Mouse3", 0x05 => "Mouse4", 0x06 => "Mouse5",
        0x08 => "Backspace", 0x09 => "Tab", 0x0D => "Enter", 0x10 => "Shift", 0x11 => "Ctrl", 0x12 => "Alt", 0x1B => "Esc",
        0x20 => "Space", 0x25 => "Left", 0x26 => "Up", 0x27 => "Right", 0x28 => "Down",
        _ => return format!("0x{vk:02X}"),
    };
    named.to_string()
}

/// Keys the engine keeps for itself while the game runs: F5 (on-foot keys at the wheel), F6 (the mouse let go),
/// F7 (first person), F8 (the vehicle camera), F9 (the performance panel), F10 (its menu), the virtual keys of
/// `[` and `]` (the mouse's sensitivity), and 1 to 4, always the D-pad besides any binding; and the launcher's
/// own over the game, F1 and F2.
fn city_reserved(vk: u8) -> bool {
    (0x74..=0x79).contains(&vk) || matches!(vk, 0xDB | 0xDD | b'1'..=b'4' | 0x70 | 0x71)
}

/// A key the engine can read and that is not its own: a mouse button, or a keyboard key it polls (0x08 to 0xFE),
/// the Windows keys apart.
fn city_key_ok(vk: u8) -> bool {
    matches!(vk, 0x01 | 0x02 | 0x04..=0x06) || ((0x08..=0xFE).contains(&vk) && !matches!(vk, 0x5B | 0x5C) && !city_reserved(vk))
}

/// The file's values by key, as the engine reads them (`parse_ini_text`): text before `;` or `#`, keys in
/// lower case, sections skipped, an empty value ignored, the last line of a key counting.
pub(crate) fn city_entries(text: &str) -> HashMap<String, String> {
    text.trim_start_matches('\u{feff}').lines().filter_map(city_line).filter(|(_, v)| !v.is_empty()).collect()
}

/// A line's key (lower case) and value, when it sets one.
pub(crate) fn city_line(line: &str) -> Option<(String, String)> {
    let code = line.split([';', '#']).next().unwrap_or("").trim();
    if code.starts_with('[') {
        return None;
    }
    let (k, v) = code.split_once('=')?;
    let k = k.trim().trim_start_matches('\u{feff}').to_ascii_lowercase();
    (!k.is_empty()).then(|| (k, v.trim().to_string()))
}

pub(crate) fn city_none(v: &str) -> bool {
    v.eq_ignore_ascii_case("none") || v.eq_ignore_ascii_case("unbound")
}

/// The keys an action presses with these values (`build_bindings`): the first of its names with a key the
/// engine knows, none for `none`, else its built-in keys; the first only for a one-key action.
pub(crate) fn city_resolve(entries: &HashMap<String, String>, c: &CityControl) -> Vec<u8> {
    let mut keys = c.default.to_vec();
    for name in c.names {
        let Some(v) = entries.get(*name) else { continue };
        if city_none(v.trim()) {
            keys.clear();
            break;
        }
        let parsed: Vec<u8> = v.split(',').filter_map(city_vk).collect();
        if !parsed.is_empty() {
            keys = parsed;
            break;
        }
    }
    keys.dedup();
    if c.single {
        keys.truncate(1);
    }
    keys
}

/// Every action's keys: what decides whether two files press the same keys.
pub(crate) fn city_layout(entries: &HashMap<String, String>) -> Vec<Vec<u8>> {
    CITY_CONTROLS.iter().map(|c| city_resolve(entries, c)).collect()
}

fn city_preset(p: &[(&str, &str)]) -> HashMap<String, String> {
    p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn city_has(entries: &HashMap<String, String>, key: &str) -> bool {
    CITY_CONTROLS.iter().find(|c| c.key == key).is_some_and(|c| c.names.iter().any(|n| entries.contains_key(*n)))
}

/// `entries` with the Classic keys added later filled in where the file has none (`with_preset_additions`).
fn city_with_additions(entries: &HashMap<String, String>) -> HashMap<String, String> {
    let mut filled = entries.clone();
    for (k, v) in CITY_CLASSIC.iter().filter(|(k, _)| CITY_ADDITIONS.contains(k) && !city_has(entries, k)) {
        filled.insert(k.to_string(), v.to_string());
    }
    filled
}

/// Whether the file presses the Classic keys, as now or as earlier versions of the profile were
/// (`matches_preset`, `matches_previous_classic`): such a file is Classic, and the engine rewrites it so.
fn city_is_classic(entries: &HashMap<String, String>) -> bool {
    let filled = city_with_additions(entries);
    let classic = city_preset(CITY_CLASSIC);
    if city_layout(&classic) == city_layout(&filled) {
        return true;
    }
    // Before the puzzle drag changed (R added) and before Mouse3 moved from melee to cover.
    let before_drag = |mut actual: HashMap<String, String>, mut previous: HashMap<String, String>| {
        previous.insert("right_stick_drag".into(), "MOUSE5".into());
        if !entries.contains_key("right_stick_drag") {
            actual.insert("right_stick_drag".into(), "MOUSE5".into());
        }
        let actual = city_layout(&actual);
        let mut same = actual == city_layout(&previous);
        previous.insert("cover".into(), "Q".into());
        previous.insert("jump".into(), "MOUSE3, B".into());
        same |= actual == city_layout(&previous);
        previous.insert("jump".into(), "none".into());
        previous.insert("melee".into(), "MOUSE3, B".into());
        same || actual == city_layout(&previous)
    };
    if before_drag(filled.clone(), classic.clone()) {
        return true;
    }
    // The first flight keys, on the move keys and the numpad.
    let (mut previous, mut actual) = (classic, filled);
    for (k, v) in [("flight_throttle_up", "NUMADD"), ("flight_throttle_down", "NUMSUBTRACT"), ("flight_yaw_left", "Q, NUM7"),
        ("flight_yaw_right", "E, NUM9"), ("flight_pitch_down", "W, NUM8"), ("flight_pitch_up", "S, NUM5"),
        ("flight_roll_left", "A, NUM4"), ("flight_roll_right", "D, NUM6")]
    {
        previous.insert(k.into(), v.into());
        if !city_has(entries, k) {
            actual.insert(k.into(), v.into());
        }
    }
    city_layout(&actual) == city_layout(&previous) || before_drag(actual, previous)
}

/// The profile the engine takes the file as (`infer_profile`): Classic for a file without bindings or with
/// Classic's keys (unless it says otherwise), Modern for the built-in keys, Custom for anything else, whatever
/// its `profile` line says.
fn city_profile(entries: &HashMap<String, String>) -> &'static str {
    let named = entries.get("profile").map(|v| v.trim().to_ascii_lowercase());
    let named = match named.as_deref() {
        Some("classic") => Some("classic"),
        Some("modern" | "default") => Some("modern"),
        Some("custom") => Some("custom"),
        _ => None,
    };
    let bound = CITY_CONTROLS.iter().flat_map(|c| c.names.iter()).any(|n| entries.contains_key(*n));
    match named {
        Some("classic") | None if !bound || city_is_classic(entries) => "classic",
        Some("modern") | None if city_layout(entries) == city_layout(&HashMap::new()) => "modern",
        _ => "custom",
    }
}

/// Where the engine finds `controls.ini` under the launcher (`store`): beside its `bin` folder, in its data
/// folder, beside `larp.exe`; the first that is there, else the first place (where its menu would write it).
pub fn city_controls_file(larp: &Path) -> PathBuf {
    let places = [larp.join("controls.ini"), larp.join("data").join("7952987A").join("controls.ini"), larp.join("bin").join("controls.ini")];
    places.iter().find(|p| p.is_file()).unwrap_or(&places[0]).clone()
}

/// `text` (without its byte order mark) with `key = value`: the first line setting it or one of `aliases`
/// rewritten in place, its indent and comment kept; the others dropped; a line added at the end when none.
pub(crate) fn city_upsert(text: &str, key: &str, aliases: &[&str], value: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (mut out, mut done) = (String::new(), false);
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        match city_line(body) {
            Some((k, _)) if k == key || aliases.contains(&k.as_str()) => {
                if !done {
                    let indent = &body[..body.len() - body.trim_start().len()];
                    let note = body.find([';', '#']).map_or("", |i| &body[i..]);
                    let sep = if note.is_empty() { "" } else { " " };
                    out.push_str(&format!("{indent}{key} = {value}{sep}{note}{}", &line[body.len()..]));
                    done = true;
                }
            }
            _ => out.push_str(line),
        }
    }
    if !done {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(nl);
        }
        out.push_str(&format!("{key} = {value}{nl}"));
    }
    out
}

/// `text` without the lines setting any of `names`.
pub(crate) fn city_remove(text: &str, names: &[&str]) -> String {
    text.split_inclusive('\n').filter(|l| !city_line(l).is_some_and(|(k, _)| names.contains(&k.as_str()))).collect()
}

/// `text` with a profile's keys (Classic's, or none for Modern's built-in ones), its other options kept, as
/// the engine's menu switches profiles (`apply_profile_to`) but each line rewritten where it is.
fn city_apply(text: &str, preset: &[(&str, &str)], profile: &str) -> String {
    let mut t = text.to_string();
    for c in &CITY_CONTROLS {
        let aliases: Vec<&str> = c.names.iter().copied().filter(|n| *n != c.key).collect();
        t = match preset.iter().find(|(k, _)| *k == c.key) {
            Some((k, v)) => city_upsert(&t, k, &aliases, v),
            None => city_remove(&t, c.names),
        };
    }
    city_upsert(&t, "profile", &[], profile)
}

/// `text` with each action of `changes` bound to its keys (the page's names; none unbinds it). The profile
/// the file was taken as is written out first, so that every other key stays; then the profile becomes Custom,
/// as any change in the engine's menu makes it, and keyboard driving keeps the value the engine gave it.
fn city_rebind(text: &str, changes: &[(String, Vec<String>)]) -> Result<String, String> {
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text), |t| ("\u{feff}", t));
    let entries = city_entries(body);
    let profile = city_profile(&entries);
    let mut t = if profile == "classic" { city_apply(body, CITY_CLASSIC, "classic") } else { body.to_string() };
    if !entries.contains_key("keyboard_driving") {
        t = city_upsert(&t, "keyboard_driving", &[], if profile == "classic" { "1" } else { "0" });
    }
    for (control, keys) in changes {
        let c = CITY_CONTROLS.iter().find(|c| c.key == control.trim() && c.key != "melee").ok_or(format!("Commande inconnue : {control}"))?;
        let mut vks: Vec<u8> = Vec::new();
        for k in keys {
            let vk = city_vk(k).ok_or(format!("Touche refusée par le moteur : {k}"))?;
            if !city_key_ok(vk) {
                return Err(format!("Touche réservée par le moteur : {k}"));
            }
            if !vks.contains(&vk) {
                vks.push(vk);
            }
        }
        if c.single && vks.len() > 1 {
            return Err(format!("Une seule touche pour {}", c.key));
        }
        let value = if vks.is_empty() { "none".to_string() } else { vks.iter().map(|&v| city_name(v)).collect::<Vec<_>>().join(", ") };
        // `melee` adds keys to `jump`'s: the action's keys are all on its own line from now on.
        let mut aliases: Vec<&str> = c.names.iter().copied().filter(|n| *n != c.key).collect();
        if c.key == "jump" {
            aliases.push("melee");
        }
        t = city_upsert(&t, c.key, &aliases, &value);
    }
    Ok(format!("{bom}{}", city_upsert(&t, "profile", &[], "custom")))
}

/// The keys as the page shows them: each action (`melee`'s keys under `jump`), in the page's spelling, of the
/// profile the engine will take; the first value it cannot read, by line.
fn city_parse(text: &str) -> LarpBindings {
    let entries = city_entries(text);
    let profile = city_profile(&entries);
    let shown = if profile == "classic" { city_preset(CITY_CLASSIC) } else { entries.clone() };
    let mut items: Vec<LarpBinding> = Vec::new();
    for c in CITY_CONTROLS.iter().filter(|c| c.key != "melee") {
        let mut vks = city_resolve(&shown, c);
        if c.key == "jump" {
            vks.extend(city_resolve(&shown, CITY_CONTROLS.iter().find(|c| c.key == "melee").unwrap()).into_iter().filter(|v| !vks.contains(v)).collect::<Vec<_>>());
        }
        items.push(LarpBinding { control: c.key.to_string(), keys: vks.into_iter().map(city_page_name).collect(), note: String::new() });
    }
    let names: Vec<&str> = CITY_CONTROLS.iter().flat_map(|c| c.names.iter().copied()).collect();
    let problem = text.trim_start_matches('\u{feff}').lines().enumerate().find_map(|(i, l)| {
        let (k, v) = city_line(l)?;
        let bad = names.contains(&k.as_str()) && !city_none(&v) && v.split(',').any(|p| city_vk(p).is_none());
        bad.then(|| format!("{} : {}", i + 1, l.trim()))
    });
    let driving = entries.get("keyboard_driving").map_or(profile == "classic", |v| ["1", "true", "on"].contains(&v.to_ascii_lowercase().as_str()));
    LarpBindings { items, file: true, problem, model: Some("city"), profile: Some(profile), driving: Some(driving) }
}

/// Whether the installed engine is one of LarpCity's, whose keys are in `controls.ini`.
pub fn city_engine(root: &Path) -> bool {
    engine_installed(root).0.starts_with("city")
}

/// The file's text, or the default one when it is missing.
fn city_text(path: &Path) -> Result<(String, bool), String> {
    match fs::read(path) {
        Ok(b) => Ok((String::from_utf8_lossy(&b).into_owned(), true)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((city_default_text(), false)),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn city_bindings(larp: &Path) -> LarpBindings {
    let (text, file) = city_text(&city_controls_file(larp)).unwrap_or_else(|_| (city_default_text(), false));
    LarpBindings { file, ..city_parse(&text) }
}

/// Writes `controls.ini` in place (through a new file, as the engine does).
pub(crate) fn city_write(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("ini.new");
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).map_err(|e| format!("{}: {e}", path.display()))
}

/// Turns keyboard driving on or off (the vehicle keys work only with it); the rest of the file kept.
pub fn set_city_driving(root: &Path, on: bool) -> Result<(), String> {
    let path = city_controls_file(&larp_dir(root).ok_or("Moteur Larp introuvable")?);
    let (text, _) = city_text(&path)?;
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text.as_str()), |t| ("\u{feff}", t));
    city_write(&path, &format!("{bom}{}", city_upsert(body, "keyboard_driving", &[], if on { "1" } else { "0" })))
}

/// Puts a profile's keys back (Classic's, or Modern's built-in ones) with the file's other options, the file
/// before kept as `controls.ini.bak`; keyboard driving keeps the value the engine gave it.
fn reset_city(larp: &Path, profile: &str) -> Result<(), String> {
    let preset: &[(&str, &str)] = match profile {
        "classic" => CITY_CLASSIC,
        "modern" => &[],
        _ => return Err(format!("Profil inconnu : {profile}")),
    };
    let path = city_controls_file(larp);
    let (text, file) = city_text(&path)?;
    if file {
        fs::copy(&path, path.with_extension("ini.bak")).map_err(|e| format!("controls.ini.bak: {e}"))?;
    }
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text.as_str()), |t| ("\u{feff}", t));
    let entries = city_entries(body);
    let mut t = city_apply(body, preset, profile);
    if !entries.contains_key("keyboard_driving") {
        t = city_upsert(&t, "keyboard_driving", &[], if city_profile(&entries) == "classic" { "1" } else { "0" });
    }
    city_write(&path, &format!("{bom}{t}"))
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
    if !city_engine(root) && ["low", "medium", "high", "max"].contains(&workers.as_str()) {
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
    if warms_by_preload(root) {
        return preload_larp(root, s, started, said);
    }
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

/// Whether the warm-up is the engine's own preload run: an engine without `larp warm` that has it.
pub fn warms_by_preload(root: &Path) -> bool {
    engine_words(root).preload && !engine_warms(root)
}

/// The pipeline files under the engine's cache written since `since`.
fn blobs_since(cache: &Path, since: std::time::SystemTime) -> u64 {
    fn walk(dir: &Path, since: std::time::SystemTime, n: &mut u64) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            match e.metadata() {
                Ok(m) if m.is_dir() => walk(&e.path(), since, n),
                Ok(m) if m.modified().is_ok_and(|t| t >= since) => *n += 1,
                _ => {}
            }
        }
    }
    let mut n = 0;
    for d in fs::read_dir(cache.join("pipelines")).into_iter().flatten().flatten().map(|e| e.path()) {
        if d.is_dir() && d.file_name().is_some_and(|f| f.to_string_lossy().starts_with("blobs-")) {
            walk(&d, since, &mut n);
        }
    }
    n
}

/// What a preload run's log says at its end: the pipelines made and its exit code.
fn preload_end(log: &str) -> Option<(u64, i32)> {
    let line = log.lines().rev().find(|l| l.contains("pipelines: preload done, leaving"))?;
    let plain: String = strip_colours(line);
    let field = |name: &str| plain.split_whitespace().find_map(|w| w.strip_prefix(name)).map(str::to_string);
    Some((field("made=")?.parse().ok()?, field("exit_code=")?.parse().ok()?))
}

/// A log line without the terminal's colour codes.
fn strip_colours(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The warm-up of an engine that has no `larp warm`: its own preload run, the game started with
/// `LARP_PRELOAD=1`, which makes the pipelines earlier runs listed and leaves by itself. `said` hears the
/// pipeline files written so far (no total: the engine names none in its log); the count the engine
/// gives at its end is returned.
fn preload_larp(root: &Path, s: &Settings, started: impl FnOnce(u32), mut said: impl FnMut(u64, u64)) -> Result<(u64, u64), String> {
    let cache = larp_dir(root).ok_or("Moteur Larp introuvable")?.join("cache");
    let began = std::time::SystemTime::now();
    let (mut child, log) = launch_larp_as(root, s, true)?;
    started(child.id());
    let mut written = 0;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(_) => break None,
        }
        // Counted every few seconds: the folder holds a couple of hundred thousand files.
        std::thread::sleep(std::time::Duration::from_secs(4));
        written = blobs_since(&cache, began);
        said(written, 0);
    };
    let text = String::from_utf8_lossy(&fs::read(&log).unwrap_or_default()).into_owned();
    match preload_end(&text) {
        Some((made, 0)) => Ok((made, made)),
        Some((made, _)) => Ok((written.min(made), made)),
        // Stopped by the player, or the engine left another way: what was written stays for the next time.
        None if status.is_some_and(|s| s.success()) => Ok((written, written)),
        None => Ok((written, 0)),
    }
}

#[test]
fn a_preload_runs_end_is_read_and_the_pipeline_files_counted() {
    let line = "\u{1b}[2m2026-12-16T15:06:35Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m larp_gpu::pipeline::make\u{1b}[2m:\u{1b}[0m pipelines: preload done, leaving \u{1b}[3mmade\u{1b}[0m\u{1b}[2m=\u{1b}[0m89700 \u{1b}[3mblobs_not_written\u{1b}[0m\u{1b}[2m=\u{1b}[0m0 \u{1b}[3mblobs_skipped_full\u{1b}[0m\u{1b}[2m=\u{1b}[0m0 \u{1b}[3mexit_code\u{1b}[0m\u{1b}[2m=\u{1b}[0m0";
    assert_eq!(preload_end(&format!("x\n{line}\ny")), Some((89700, 0)));
    assert_eq!(preload_end("pipelines: preload done, leaving made=12 blobs_not_written=3 blobs_skipped_full=0 exit_code=1"), Some((12, 1)));
    assert_eq!(preload_end("pipelines: every queued one is made, startup warmup complete made=5"), None);
    let cache = std::env::temp_dir().join(format!("cta-preload-{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache);
    let blobs = cache.join("pipelines").join("blobs-windows-v1-x").join("00");
    fs::create_dir_all(&blobs).unwrap();
    fs::write(cache.join("pipelines").join("created-pipelines.bin"), b"x").unwrap();
    fs::write(blobs.join("a"), b"x").unwrap();
    let before = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    assert_eq!((blobs_since(&cache, before), blobs_since(&cache, std::time::SystemTime::now() + std::time::Duration::from_secs(60))), (1, 0));
    let _ = fs::remove_dir_all(&cache);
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
/// the name of its archive starts and ends there. larp-amd is the Radeon
/// fork this launcher was made for; LarpCity, the project it comes from,
/// has one archive per card maker. Each of ours (the ones with `larp warm`)
/// is only the changed files, laid over the engine `engine_base` names.
pub const ENGINES: [(&str, &str, &str, &str); 8] = [
    ("larp", "iceboerg00/larp-amd", "", ".zip"),
    ("cta", "Ouiny/CTA-Engine", "cta-engine-", ".zip"),
    ("city-nv", "larpcity/larp", "", "-windows-FULL.zip"),
    ("city-amd", "larpcity/larp", "", "-windows-amd-FULL.zip"),
    ("city-arc", "larpcity/larp", "", "-windows-arc-FULL.zip"),
    ("city-nv-cta", "Ouiny/CTA-Engine", "cta-city-", "-nvidia.zip"),
    ("city-amd-cta", "Ouiny/CTA-Engine", "cta-city-", "-amd.zip"),
    ("city-arc-cta", "Ouiny/CTA-Engine", "cta-city-", "-arc.zip"),
];

/// The engine one of ours is laid over; none for an engine that comes whole.
fn engine_base(source: &str) -> Option<&'static str> {
    match source {
        "cta" => Some("larp"),
        "city-nv-cta" => Some("city-nv"),
        "city-amd-cta" => Some("city-amd"),
        "city-arc-cta" => Some("city-arc"),
        _ => None,
    }
}

/// The engine made for this PC's graphics card: LarpCity's build for its
/// maker (NVIDIA, AMD, Intel Arc), larp-amd for a card that names none. With several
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
    } else if name.contains("radeon") || name.contains("amd") {
        "city-amd"
    } else {
        "larp"
    }
}

/// Whether our Larp build is offered for download. Not at the moment: its releases are not published,
/// so the launcher installs LarpCity as its project publishes it, without our build over it.
pub const FORK_OFFERED: bool = false;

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

/// A program of Windows itself, by its full path: a file of the same name
/// beside the launcher is never the one started.
pub(crate) fn system32(name: &str) -> PathBuf {
    let at = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32").join(name);
    if at.is_file() { at } else { PathBuf::from(name) }
}

/// curl for a short answer: it gives up when the address does not answer
/// within 15 seconds or the whole answer takes more than 40.
fn curl() -> Command {
    let mut cmd = Command::new(system32("curl.exe"));
    cmd.args(["-sSL", "--fail", "-A", "cta-launcher", "--connect-timeout", "15", "--max-time", "40"]).creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// The text a short address answers with (a list, a catalogue), a megabyte at most.
pub(crate) fn text_at(url: &str) -> Result<String, String> {
    text_within(url, 1 << 20)
}

/// [`text_at`] with another limit, in bytes.
pub(crate) fn text_within(url: &str, most: u32) -> Result<String, String> {
    let out = curl().args(["--max-filesize", &most.to_string(), url]).output().map_err(|e| format!("curl : {e}"))?;
    if !out.status.success() {
        return Err("Aucune version publiée à cette adresse (ou pas de connexion).".into());
    }
    String::from_utf8(out.stdout).map_err(|_| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string())
}

/// Downloads `url` into `to`. A download that stalls (under 2 kB a second
/// for 30 seconds) is given up instead of being waited on for ever, and
/// when the release names the file's SHA-256 a file that differs is refused.
pub(crate) fn fetch(url: &str, to: &Path, sha256: &str) -> Result<(), String> {
    fetch_watched(url, to, sha256, &mut |_| {}, None)
}

/// [`fetch`], telling `got` the bytes already written about four times a
/// second, and given up (the part written removed) once `stop` is set.
pub(crate) fn fetch_watched(url: &str, to: &Path, sha256: &str, got: &mut dyn FnMut(u64), stop: Option<&AtomicBool>) -> Result<(), String> {
    fetch_with(url, to, sha256, &[], got, stop)
}

/// [`fetch_watched`] with more of curl's own arguments (a header, a size it must not pass).
pub(crate) fn fetch_with(url: &str, to: &Path, sha256: &str, more: &[&str], got: &mut dyn FnMut(u64), stop: Option<&AtomicBool>) -> Result<(), String> {
    let lost = || "Téléchargement interrompu (connexion coupée ou trop lente).".to_string();
    let mut child = Command::new(system32("curl.exe"))
        .args(["-sSL", "--fail", "-A", "cta-launcher", "--connect-timeout", "15", "--speed-limit", "2000", "--speed-time", "30", "--retry", "2"])
        .args(more)
        .arg("-o")
        .arg(to)
        .arg(url)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|_| lost())?;
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) => {}
            Err(_) => break false,
        }
        if stop.is_some_and(|s| s.load(Ordering::SeqCst)) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(to);
            return Err("Téléchargement annulé : rien n'a été installé.".into());
        }
        got(fs::metadata(to).map(|m| m.len()).unwrap_or(0));
        std::thread::sleep(std::time::Duration::from_millis(250));
    };
    if !ok {
        return Err(lost());
    }
    check_sha256(to, sha256)
}

/// Refuses a file whose SHA-256 is not `sha256` (none named: any file).
fn check_sha256(file: &Path, sha256: &str) -> Result<(), String> {
    if sha256.is_empty() {
        return Ok(());
    }
    match file_sha256(file) {
        Some(found) if found.eq_ignore_ascii_case(sha256) => Ok(()),
        Some(_) => Err("Fichier téléchargé différent de celui publié (empreinte SHA-256) : rien n'a été installé.".into()),
        None => Err("Empreinte du fichier téléchargé non calculée : rien n'a été installé.".into()),
    }
}

/// A file's SHA-256 in hexadecimal, from Windows' own certutil.
pub(crate) fn file_sha256(file: &Path) -> Option<String> {
    let out = Command::new(system32("certutil.exe")).arg("-hashfile").arg(file).arg("SHA256").creation_flags(CREATE_NO_WINDOW).output().ok()?;
    String::from_utf8_lossy(&out.stdout).lines().map(|l| l.replace(' ', "")).find(|l| l.len() == 64 && l.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Intel XeSS, Intel's own archive of its SDK (nothing of Intel's is in our
/// releases): the address, its size and the SHA-256 GitHub publishes for it.
pub const XESS_URL: &str = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip";
pub const XESS_SIZE: u64 = 76_839_749;
const XESS_SHA256: &str = "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990";
/// What the engine loads from its folder `xess` beside `larp.exe`: the
/// upscaler, then frame generation's two; Intel's licence is kept beside them.
const XESS_DLLS: [&str; 3] = ["libxess.dll", "libxess_fg.dll", "libxell.dll"];
const XESS_LICENSE: &str = "LICENSE.txt";
/// Set to give up the XeSS download under way.
pub static XESS_STOP: AtomicBool = AtomicBool::new(false);

/// The folder the engine reads XeSS from: `larp\bin\xess`.
fn xess_dir(root: &Path) -> Option<PathBuf> {
    Some(larp_dir(root)?.join("bin").join("xess"))
}

/// Whether a folder holds the whole of XeSS: the three libraries and Intel's licence.
fn xess_whole(dir: &Path) -> bool {
    XESS_DLLS.iter().chain([&XESS_LICENSE]).all(|f| dir.join(f).is_file())
}

/// XeSS for the settings screen: whether the installed engine takes it, and
/// whether its files are in place.
#[derive(Serialize, Debug, PartialEq)]
pub struct XessState {
    pub engine: bool,
    pub installed: bool,
    pub ultrawide: bool,
    pub size: u64,
    pub url: &'static str,
}

pub fn xess_state(root: &Path) -> XessState {
    let w = engine_words(root);
    XessState { engine: w.xess, installed: xess_dir(root).is_some_and(|d| xess_whole(&d)), ultrawide: w.ultrawide, size: XESS_SIZE, url: XESS_URL }
}

/// Downloads Intel's archive and puts its four files in `larp\bin\xess`,
/// `said` told the step and the bytes downloaded. The archive is refused
/// unless its SHA-256 is the published one and Intel signed the libraries;
/// it is removed once read, whatever happened.
pub fn xess_install(root: &Path, said: &mut dyn FnMut(&str, u64)) -> Result<(), String> {
    let dir = larp_dir(root).ok_or("Moteur Larp introuvable")?;
    if !engine_words(root).xess {
        return Err("Ce moteur ne prend pas XeSS en charge : rien n'a été téléchargé.".into());
    }
    XESS_STOP.store(false, Ordering::SeqCst);
    let tmp = dir.join("xess_telechargement");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).map_err(|e| format!("XeSS non installé : {e}"))?;
    let done = (|| {
        let zip = tmp.join("XeSS_SDK.zip");
        said("download", 0);
        fetch_watched(XESS_URL, &zip, "", &mut |n| said("download", n), Some(&XESS_STOP))?;
        said("check", XESS_SIZE);
        xess_put(&zip, &dir.join("bin").join("xess"), XESS_SHA256, &xess_signed)
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

/// Puts the four files of the archive `zip` in the folder `xess`, through a
/// new folder put in its place: refused, and nothing changed, unless the
/// archive's SHA-256 is `sha256`, it holds all four, and `signed` accepts the
/// libraries. The archive is unpacked beside itself, in `x`.
fn xess_put(zip: &Path, xess: &Path, sha256: &str, signed: &dyn Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    if sha256.is_empty() {
        return Err("Empreinte du fichier téléchargé non calculée : rien n'a été installé.".into());
    }
    check_sha256(zip, sha256)?;
    let x = zip.with_file_name("x");
    let _ = fs::remove_dir_all(&x);
    fs::create_dir_all(&x).map_err(|e| format!("XeSS non installé : {e}"))?;
    // Windows' own tar reads zip archives.
    let unpacked = Command::new(system32("tar.exe")).arg("-xf").arg(zip).arg("-C").arg(&x).creation_flags(CREATE_NO_WINDOW).status();
    if !unpacked.is_ok_and(|s| s.success()) {
        return Err("Archive XeSS illisible : rien n'a été installé.".into());
    }
    let top = xess_top(&x).ok_or("L'archive XeSS ne contient pas les fichiers attendus : rien n'a été installé.")?;
    let new = xess.with_file_name("xess.new");
    let _ = fs::remove_dir_all(&new);
    let copied = (|| {
        fs::create_dir_all(&new)?;
        for f in XESS_DLLS {
            fs::copy(top.join("bin").join(f), new.join(f))?;
        }
        fs::copy(top.join(XESS_LICENSE), new.join(XESS_LICENSE)).map(|_| ())
    })();
    let placed = copied.map_err(|e| format!("XeSS non installé : {e}")).and_then(|_| signed(&new)).and_then(|_| {
        if xess.exists() {
            fs::remove_dir_all(xess).map_err(|e| format!("XeSS en cours d'utilisation, ferme le jeu : {e}"))?;
        }
        fs::rename(&new, xess).map_err(|e| format!("XeSS non installé : {e}"))
    });
    if placed.is_err() {
        let _ = fs::remove_dir_all(&new);
    }
    let _ = fs::remove_dir_all(&x);
    placed
}

/// Where the unpacked archive keeps `bin\<the three libraries>` and the
/// licence: its own top, or the one folder it is all in.
fn xess_top(x: &Path) -> Option<PathBuf> {
    let subs = fs::read_dir(x).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    std::iter::once(x.to_path_buf())
        .chain(subs)
        .find(|d| XESS_DLLS.iter().all(|f| d.join("bin").join(f).is_file()) && d.join(XESS_LICENSE).is_file())
}

/// Whether Windows finds Intel's valid signature on each library of `dir`
/// (Get-AuthenticodeSignature; the folder is handed over in the variable
/// `CTA_XESS`, never inside the command).
fn xess_signed(dir: &Path) -> Result<(), String> {
    const ASK: &str = "Get-ChildItem -LiteralPath $env:CTA_XESS -Filter *.dll | ForEach-Object { $s = Get-AuthenticodeSignature -LiteralPath $_.FullName; $n = ''; if ($s.SignerCertificate) { $n = $s.SignerCertificate.Subject }; $_.Name + '|' + $s.Status + '|' + $n }";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ASK])
        .env("CTA_XESS", dir)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|_| "Signature d'Intel non vérifiée : rien n'a été installé.".to_string())?;
    xess_signers(&String::from_utf8_lossy(&out.stdout))
}

/// The answer of [`xess_signed`], one `name|status|subject` line per
/// library: each of the three must be `Valid` and signed by Intel Corporation.
fn xess_signers(out: &str) -> Result<(), String> {
    for f in XESS_DLLS {
        let good = out.lines().any(|l| {
            let mut p = l.trim().splitn(3, '|');
            p.next().is_some_and(|n| n.eq_ignore_ascii_case(f)) && p.next() == Some("Valid") && p.next().is_some_and(|s| s.contains("O=Intel Corporation"))
        });
        if !good {
            return Err(format!("Signature d'Intel absente ou non valide, rien n'a été installé : {f}"));
        }
    }
    Ok(())
}

/// Removes XeSS's folder; an option left on XeSS goes back to its default
/// (the engine would fall back to FSR). The options put back are named.
pub fn xess_remove(root: &Path) -> Result<Vec<String>, String> {
    let dir = xess_dir(root).ok_or("Moteur Larp introuvable")?;
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("XeSS en cours d'utilisation, ferme le jeu : {e}"))?;
    }
    let mut back = Vec::new();
    // In each engine's file that takes them from this folder, whichever engine's settings are shown.
    for engine in ["larp", "vodka"] {
        for s in engine_settings(root, engine).into_iter().filter(|s| (s.key == "upscaler" || s.key == "frame_generator") && s.value == "xess") {
            if set_engine_setting(root, engine, &s.key, "default").is_ok() && !back.contains(&s.key) {
                back.push(s.key);
            }
        }
    }
    Ok(back)
}

/// XeSS follows the engine an update or a return puts in place: copied from
/// the folder of the engine before (`from`) when the new `bin` has none.
fn carry_xess(from: &Path, bin: &Path) {
    let (old, new) = (from.join("xess"), bin.join("xess"));
    if xess_whole(&old) && !new.exists() && bin.join("larp.exe").is_file() {
        let _ = copy_dir(&old, &new);
    }
}

/// One release's archive for an engine: the tag, the archive with its size,
/// whether it is a test version, and the SHA-256 the release names for it
/// (empty when it names none).
#[derive(Debug, Clone, PartialEq)]
pub struct EngineRelease {
    pub tag: String,
    pub url: String,
    pub size: u64,
    pub test: bool,
    pub sha256: String,
    /// The release's list of SHA-256 sums, where the archive carries none itself (LarpCity's own site).
    pub sums: String,
}

/// The version a release tag names: `v1.3.0` and `amd-4.6.1` are 1.3.0 and
/// 4.6.1, `v1.3.1-arc-rc.4` is 1.3.1-arc-rc.4.
pub(crate) fn tag_version(tag: &str) -> &str {
    tag.trim_start_matches(|c: char| !c.is_ascii_digit())
}

/// The version of the engine one of ours was built from, read in its tag:
/// `city-1.3.0-1` and `cta-4.6.1-1` (our first build of each) are from 1.3.0 and 4.6.1.
fn base_version(tag: &str) -> &str {
    let v = tag_version(tag);
    v.rsplit_once('-').map_or(v, |(base, _)| base)
}

/// The release to take among a repository's (newest first): the newest
/// finished version that holds the archive, else the newest test version
/// (LarpCity's Intel build has no other). With `version`, only the release
/// of that very version. With `beta` (the player asked for the test
/// versions), the newest that holds the archive, finished or not.
pub(crate) fn pick_release(all: &[serde_json::Value], start: &str, ending: &str, version: Option<&str>, beta: bool) -> Option<EngineRelease> {
    let with_archive = |wanted: Option<bool>| {
        all.iter().filter(|r| r["draft"] != true && wanted.is_none_or(|t| (r["prerelease"] == true) == t)).find_map(|r| {
            let test = r["prerelease"] == true;
            let tag = r["tag_name"].as_str().unwrap_or("");
            if version.is_some_and(|v| tag_version(tag) != v) {
                return None;
            }
            let zip = r["assets"].as_array()?.iter().find(|x| x["name"].as_str().is_some_and(|n| n.starts_with(start) && n.ends_with(ending)))?;
            Some(EngineRelease {
                tag: tag.to_string(),
                url: zip["browser_download_url"].as_str().unwrap_or("").to_string(),
                size: zip["size"].as_u64().unwrap_or(0),
                test,
                sha256: zip["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("").to_string(),
                sums: r["assets"].as_array()?.iter().find(|x| x["name"] == "SHA256SUMS.txt").and_then(|x| x["browser_download_url"].as_str()).unwrap_or("").to_string(),
            })
        })
    };
    if beta {
        return with_archive(None);
    }
    with_archive(Some(false)).or_else(|| with_archive(Some(true)))
}

/// Every release of a repository, newest first: read a hundred at a time, up
/// to three hundred (LarpCity publishes test versions almost daily, and its
/// finished one must still be seen behind them).
pub(crate) fn releases(repo: &str) -> Result<Vec<serde_json::Value>, String> {
    let mut all = Vec::new();
    for page in 1..=3 {
        let out = curl()
            .args(["-H", "Accept: application/vnd.github+json", &releases_url(repo, page)])
            .output()
            .map_err(|e| format!("curl : {e}"))?;
        if !out.status.success() {
            if all.is_empty() {
                return Err("Aucune version publiée à cette adresse (ou pas de connexion).".into());
            }
            break;
        }
        let got: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
        let last = got.len() < per_page(repo);
        all.extend(got);
        if last {
            break;
        }
    }
    Ok(all)
}

/// LarpCity's own server, where it publishes since it left GitHub: the same list of releases, fifty at a time.
const CITY_REPO: &str = "larpcity/larp";
const CITY_HOST: &str = "https://git.larpcity.xyz";

fn per_page(repo: &str) -> usize {
    if repo == CITY_REPO { 50 } else { 100 }
}

fn releases_url(repo: &str, page: u32) -> String {
    if repo == CITY_REPO {
        format!("{CITY_HOST}/api/v1/repos/{repo}/releases?limit=50&page={page}")
    } else {
        format!("https://api.github.com/repos/{repo}/releases?per_page=100&page={page}")
    }
}

/// The SHA-256 of `name` in a `SHA256SUMS.txt` (`<sum>  <name>` a line, the name sometimes after `*`).
pub(crate) fn sum_of(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let (sum, file) = l.trim().split_once(char::is_whitespace)?;
        (file.trim().trim_start_matches('*') == name && sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit())).then(|| sum.to_ascii_lowercase())
    })
}

fn engine_release(source: &str, version: Option<&str>, beta: bool) -> Result<EngineRelease, String> {
    let (_, repo, start, ending) = ENGINES.iter().find(|e| e.0 == source).ok_or("Moteur inconnu")?;
    let all = releases(repo)?;
    // What each release says it changed comes with the list: kept for the page (`notes`).
    crate::notes::keep(repo, &all);
    let mut r = pick_release(&all, start, ending, version, beta).ok_or_else(|| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string())?;
    // An archive without its own sum is checked against the release's list, and not installed without it.
    if r.sha256.is_empty() {
        let name = r.url.rsplit('/').next().unwrap_or("");
        let text = curl().arg(&r.sums).output().ok().filter(|o| o.status.success() && !r.sums.is_empty()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        r.sha256 = text.and_then(|t| sum_of(&t, name)).ok_or("Cette version n'a pas de somme de contrôle : rien n'est installé.")?;
    }
    Ok(r)
}

#[test]
fn larpcitys_own_server_is_read_and_its_sums_checked() {
    assert_eq!(releases_url("larpcity/larp", 2), "https://git.larpcity.xyz/api/v1/repos/larpcity/larp/releases?limit=50&page=2");
    assert_eq!(releases_url("skuza-oss/vodka", 1), "https://api.github.com/repos/skuza-oss/vodka/releases?per_page=100&page=1");
    let sum = "a".repeat(64);
    let text = format!("{}  other.zip\n{}  larp-v1.4-amd-rc.2-windows-amd-FULL.zip\nbad  x.zip\n", "b".repeat(64), sum.to_uppercase());
    assert_eq!(sum_of(&text, "larp-v1.4-amd-rc.2-windows-amd-FULL.zip"), Some(sum));
    assert_eq!((sum_of(&text, "x.zip"), sum_of(&text, "none.zip")), (None, None));
    // The list as that server gives it: the archive for the card, its sums beside it.
    let all: Vec<serde_json::Value> = serde_json::from_str(r#"[{"tag_name":"v1.4-rc.2","prerelease":true,"assets":[{"name":"SHA256SUMS.txt","browser_download_url":"https://h/s.txt"},{"name":"larp-v1.4-amd-rc.2-windows-amd-FULL.zip","size":7,"browser_download_url":"https://h/a.zip"},{"name":"larp-v1.4-rc.2-windows-FULL.zip","size":8,"browser_download_url":"https://h/n.zip"}]},
        {"tag_name":"v1.3.1","prerelease":false,"assets":[{"name":"larp-v1.3.1-amd-windows-amd-FULL.zip","size":5,"browser_download_url":"https://h/o.zip"}]}]"#).unwrap();
    let (stable, test) = (pick_release(&all, "", "-windows-amd-FULL.zip", None, false).unwrap(), pick_release(&all, "", "-windows-amd-FULL.zip", None, true).unwrap());
    assert_eq!((stable.tag.as_str(), stable.sums.as_str(), stable.sha256.as_str()), ("v1.3.1", "", ""));
    assert_eq!((test.tag.as_str(), test.url.as_str(), test.sums.as_str()), ("v1.4-rc.2", "https://h/a.zip", "https://h/s.txt"));
    assert_eq!(pick_release(&all, "", "-windows-FULL.zip", None, true).unwrap().url, "https://h/n.zip");
}

/// The newest release of an engine that holds its archive: the tag, the
/// archive with its size, and whether it is a test version. A finished
/// version is taken before a test one, which is taken when there is no
/// other (LarpCity's Intel build). An error also when the releases cannot
/// be seen (none yet, or a repository that is not public). With `beta`, the
/// newest of all, test versions included.
pub fn engine_latest(source: &str, beta: bool) -> Result<(String, String, u64, bool), String> {
    engine_release(source, None, beta).map(|r| (r.tag, r.url, r.size, r.test))
}

/// The folder under `at` that holds `bin\larp.exe`: `at` itself or the one
/// folder an archive wraps everything in.
fn unpacked_root(at: &Path) -> Option<PathBuf> {
    if at.join("bin").join("larp.exe").exists() {
        return Some(at.to_path_buf());
    }
    fs::read_dir(at).ok()?.flatten().map(|e| e.path()).find(|p| p.join("bin").join("larp.exe").exists())
}

pub(crate) fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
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

/// Whether the engine under one of ours is the version ours was built from
/// (`version`). `has` is what `engine.txt` holds: the source, its tag, and
/// under one of ours the tag of the engine it went over.
fn base_fits(has: &[&str], source: &str, base: &str, version: &str) -> bool {
    match has {
        [s, tag, ..] if *s == base => tag_version(tag) == version,
        [s, _, under] if *s == source => tag_version(under) == version,
        // One of ours installed before the launcher noted what it went over: it went
        // over the newest engine of its day, taken as the one its own tag names.
        [s, tag] if *s == source => base_version(tag) == version,
        _ => false,
    }
}

/// Installs the newest release of an engine into `larp\bin` and returns its
/// tag. The official archive replaces the whole `bin` (the one before kept
/// as `bin_avant_maj`); our fork's holds only what it builds, `larp.exe` and
/// `shader-replace`, and goes over the official engine of the very version
/// it was built from, which is installed first when another one (or none)
/// is there (its `larp.exe` kept as `larp.exe.bak_avant_maj`). `cache` and
/// `data` are not touched. `said` is given each step: "download", "unpack",
/// "install". With `beta`, the newest release of all, test versions included.
pub fn engine_update(root: &Path, source: &str, beta: bool, mut said: impl FnMut(&str)) -> Result<String, String> {
    let new = engine_release(source, None, beta)?;
    let dir = root.join("larp");
    let Some(base) = engine_base(source) else {
        engine_put(root, source, &new, "", true, &mut said)?;
        return Ok(new.tag);
    };
    let version = base_version(&new.tag);
    let noted = fs::read_to_string(dir.join("engine.txt")).unwrap_or_default();
    let has: Vec<&str> = noted.split_whitespace().collect();
    let mut keep = true;
    let mut under = match has[..] {
        [s, tag, ..] if s == base => tag.to_string(),
        [_, _, under] => under.to_string(),
        _ => format!("v{version}"),
    };
    if !(dir.join("bin").join("larp.exe").exists() && base_fits(&has, source, base, version)) {
        let below = engine_release(base, Some(version), false).map_err(|_| {
            format!("Cette version ({}) se pose sur le moteur {version}, qui n'est plus publié : rien n'a été changé. Prends le moteur officiel en attendant.", new.tag)
        })?;
        engine_put(root, base, &below, "", true, &mut said)?;
        under = below.tag;
        // The engine before the update is kept already: not the one just put under ours.
        keep = false;
    }
    engine_put(root, source, &new, &under, keep, &mut said)?;
    Ok(new.tag)
}

/// The engine the last update kept (`larp\bin_avant_maj`): whether one is
/// there, and its release tag when the update noted it.
pub fn engine_before(root: &Path) -> (bool, String) {
    let before = root.join("larp").join("bin_avant_maj");
    let tag = fs::read_to_string(before.join("engine.txt")).unwrap_or_default().split_whitespace().nth(1).unwrap_or("").to_string();
    (before.join("larp.exe").is_file(), tag)
}

/// Puts the kept engine back in place of the installed one, which is kept in
/// its turn: asked again, the newer one comes back. `cache` and `data` are
/// not touched. The tag of the engine now in place, empty when not noted.
pub fn engine_rollback(root: &Path) -> Result<String, String> {
    let dir = root.join("larp");
    let (bin, before, held) = (dir.join("bin"), dir.join("bin_avant_maj"), dir.join("bin_echange"));
    if !before.join("larp.exe").is_file() {
        return Err("Aucun moteur précédent n'est gardé.".into());
    }
    let _ = fs::remove_dir_all(&held);
    let note = dir.join("engine.txt");
    let now = fs::read_to_string(&note).ok();
    fs::rename(&bin, &held).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
    if let Err(e) = fs::rename(&before, &bin) {
        let _ = fs::rename(&held, &bin);
        return Err(format!("Moteur précédent non remis : {e}"));
    }
    let _ = fs::rename(&held, &before);
    carry_xess(&before, &bin);
    // Each folder's note of what it is goes with it.
    let theirs = fs::read_to_string(bin.join("engine.txt")).ok();
    let _ = fs::remove_file(bin.join("engine.txt"));
    match &theirs {
        Some(t) => fs::write(&note, t).map_err(|e| e.to_string())?,
        None => {
            let _ = fs::remove_file(&note);
        }
    }
    if let Some(n) = now {
        let _ = fs::write(before.join("engine.txt"), n);
    }
    Ok(theirs.unwrap_or_default().split_whitespace().nth(1).unwrap_or("").to_string())
}

/// A copy of the engine's folder without the single files kept by hand or by
/// an earlier update (`*.bak_*`).
fn copy_engine(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else if !e.file_name().to_string_lossy().contains(".bak_") {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(())
}

/// Puts one release in place: over the installed engine for one of ours
/// (`under` is that engine's tag), in place of the whole `bin` otherwise.
/// The engine there before stays whole as `bin_avant_maj` with its note
/// (`keep`: unless this update kept it already), for [`engine_rollback`].
fn engine_put(root: &Path, source: &str, new: &EngineRelease, under: &str, keep: bool, said: &mut dyn FnMut(&str)) -> Result<(), String> {
    let dir = root.join("larp");
    let bin = dir.join("bin");
    let over = engine_base(source).is_some();
    let tmp = dir.join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| e.to_string())?;
    let done = (|| {
        said("download");
        let zip = tmp.join("engine.zip");
        fetch(&new.url, &zip, &new.sha256)?;
        said("unpack");
        // Windows' own tar reads zip archives.
        let unpacked = Command::new(system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(CREATE_NO_WINDOW).status();
        if !unpacked.is_ok_and(|s| s.success()) {
            return Err("Archive illisible.".to_string());
        }
        let fresh = unpacked_root(&tmp.join("x")).ok_or("L'archive ne contient pas bin\\larp.exe.")?.join("bin");
        said("install");
        let before = dir.join("bin_avant_maj");
        let note = |before: &Path| {
            if before.is_dir() {
                let _ = fs::copy(dir.join("engine.txt"), before.join("engine.txt"));
            }
        };
        if over {
            if keep {
                let _ = fs::remove_dir_all(&before);
                copy_engine(&bin, &before).map_err(|e| format!("Moteur d'avant non gardé, rien n'a été changé : {e}"))?;
                note(&before);
            }
            fs::copy(bin.join("larp.exe"), bin.join("larp.exe.bak_avant_maj")).map_err(|e| e.to_string())?;
            copy_dir(&fresh, &bin).map_err(|e| format!("Moteur non installé : {e}"))?;
        } else {
            let _ = fs::remove_dir_all(&before);
            if bin.exists() {
                fs::rename(&bin, &before).map_err(|e| format!("Moteur en cours d'utilisation : {e}"))?;
                note(&before);
            }
            if let Err(e) = fs::rename(&fresh, &bin).or_else(|_| copy_dir(&fresh, &bin)) {
                let _ = fs::remove_dir_all(&bin);
                let _ = fs::rename(&before, &bin);
                return Err(format!("Moteur non installé : {e}"));
            }
        }
        carry_xess(&before, &bin);
        fs::write(dir.join("engine.txt"), format!("{source} {} {under}", new.tag).trim_end()).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_before_comes_back_and_the_newer_one_is_kept_in_its_turn() {
        let root = std::env::temp_dir().join(format!("cta-engine-back-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join("larp");
        assert_eq!(engine_before(&root), (false, String::new()));
        assert!(engine_rollback(&root).is_err());
        // As an update leaves things: the new engine in `bin`, the one before whole beside it with its note.
        fs::create_dir_all(dir.join("bin").join("shader-replace")).unwrap();
        fs::write(dir.join("bin").join("larp.exe"), "old").unwrap();
        fs::write(dir.join("bin").join("larp.exe.bak_avant_essai"), "by hand").unwrap();
        fs::write(dir.join("bin").join("shader-replace").join("a"), "old shader").unwrap();
        fs::write(dir.join("engine.txt"), "city-amd-cta city-1.3.1-1 v1.3.1").unwrap();
        copy_engine(&dir.join("bin"), &dir.join("bin_avant_maj")).unwrap();
        fs::copy(dir.join("engine.txt"), dir.join("bin_avant_maj").join("engine.txt")).unwrap();
        assert!(!dir.join("bin_avant_maj").join("larp.exe.bak_avant_essai").exists(), "single kept files are not carried");
        fs::write(dir.join("bin").join("larp.exe"), "new").unwrap();
        fs::write(dir.join("bin").join("shader-replace").join("a"), "new shader").unwrap();
        fs::write(dir.join("engine.txt"), "city-amd-cta city-1.3.1-2 v1.3.1").unwrap();
        assert_eq!(engine_before(&root), (true, "city-1.3.1-1".to_string()));
        // Back.
        assert_eq!(engine_rollback(&root).as_deref(), Ok("city-1.3.1-1"));
        assert_eq!(fs::read_to_string(dir.join("bin").join("larp.exe")).unwrap(), "old");
        assert_eq!(fs::read_to_string(dir.join("bin").join("shader-replace").join("a")).unwrap(), "old shader");
        assert_eq!(engine_installed(&root), ("city-amd-cta".to_string(), "city-1.3.1-1".to_string()));
        assert!(!dir.join("bin").join("engine.txt").exists() && !dir.join("bin_echange").exists());
        assert_eq!(engine_before(&root), (true, "city-1.3.1-2".to_string()));
        // And forth again.
        assert_eq!(engine_rollback(&root).as_deref(), Ok("city-1.3.1-2"));
        assert_eq!(fs::read_to_string(dir.join("bin").join("larp.exe")).unwrap(), "new");
        assert_eq!(engine_before(&root), (true, "city-1.3.1-1".to_string()));
        // One kept by an earlier launcher has no note: it comes back as an engine put by hand.
        fs::remove_file(dir.join("bin_avant_maj").join("engine.txt")).unwrap();
        assert_eq!(engine_rollback(&root).as_deref(), Ok(""));
        assert_eq!(engine_installed(&root), (String::new(), String::new()));
        let _ = fs::remove_dir_all(&root);
    }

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
        // F1 and F2 are the launcher's over the game, for either engine.
        assert!(larp_key_reserved("0x70") && larp_key_reserved("0x71") && !city_key_ok(0x70) && !city_key_ok(0x71) && city_key_ok(0x7A));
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

    /// `larp recommend` as LarpCity 1.3.1 prints it: the changes at two spaces are
    /// read, their reasons, their sources and the advice are not.
    #[test]
    fn the_engines_recommendation_is_read_from_its_output() {
        let out = [
            "this PC        AMD Radeon RX 7800 XT, 16 GB \u{b7} 32 GB RAM \u{b7} 16 threads \u{b7} Windows 11 \u{b7} 3440x1440 100 Hz",
            "class          Rdna3, Gb16",
            "settings       D:\\larp\\data\\7952987A\\settings.ini",
            "",
            "Recommended (now -> recommended):",
            "  upscaler_mode : balanced -> quality",
            "      The mode barely changes the frame rate : a -> b",
            "      [settings-by-spec: 8 reports]",
            "  texture_detail : default -> 2 levels down",
            "      Why.",
            "  console : series-x -> series-s",
            "      (the series-s.cmd and series-x.cmd launchers name the console themselves: start series-s.cmd)",
            "",
            "Conseils (larp ne modifie pas ceci) :",
            "  - If the menu closes : set the VRAM limit -> default.",
            "",
            "Nothing was changed. `larp recommend --apply` writes these lines.",
        ]
        .join("\r\n");
        let (pc, lines) = parse_recommend(&out).unwrap();
        assert!(pc.starts_with("AMD Radeon RX 7800 XT, 16 GB") && pc.ends_with("100 Hz"), "{pc}");
        let want = [("upscaler_mode", "quality"), ("texture_detail", "2 levels down"), ("console", "series-s")];
        assert_eq!(lines, want.map(|(k, v)| (k.to_string(), v.to_string())));
        // Nothing to change is an answer too; another command's output, or an error's, is none.
        let same = "this PC        a card\nclass          Rdna3, Gb16\n\nNothing to change: the settings match the recommendation for this PC.\n";
        assert_eq!(parse_recommend(same), Some(("a card".to_string(), vec![])));
        assert_eq!(parse_recommend("error: unrecognized subcommand 'recommend'\n\nUsage: larp.exe <COMMAND>\n"), None);
        assert_eq!(parse_recommend(""), None);
    }

    #[test]
    fn the_performance_panel_asked_at_launch() {
        assert_eq!([perf_overlay(""), perf_overlay("mini"), perf_overlay("full"), perf_overlay("1")], [None, Some("mini"), Some("medium"), None]);
    }

    #[test]
    fn the_settings_file_gives_values_that_can_be_written() {
        let text = "; About the file.\n\n[picture]\n\n; Gamma. The picture's gamma, 2.4 at the title's default of 15.\n; Values: default, 0 to 30. Takes effect at once.\ngamma = default\n\
            \n; Upscaler sharpening. Sharpening of the picture.\n; Values: default, off, 0.1, 0.9, 1. Takes effect at once. LARP_SHARPENING wins over it.\nupscaler_sharpening = 0.7\nfirst_person = off\n\
            \n[layer]\n\n; Pipeline cache folder. Where compiled pipelines are kept, in place of the `pipelines` folder. A path with `;` in it\n; cannot be written here (the variable takes any).\n\
            ; Values: default, a folder's path. Takes effect at the next start. LARP_PIPELINE_CACHE_DIR wins over it.\npipeline_cache_dir = default\n\
            \n; Keep warmed graphics pipelines resident in system RAM. Enable only on PCs with 64 GB\n; or more of installed system RAM and sufficient commit headroom.\n\
            ; Values: default (off), off, on. Takes effect at the next start. LARP_KEEP_GRAPHICS_PIPELINES wins.\nkeep_graphics_pipelines = default\n\
            \n; Texture detail. Coarser textures.\n; Values: default, full, 1 level down, 2 levels down. Takes effect at once.\ntexture_detail = default\n";
        let all = parse_larp_settings(text);
        let of = |k: &str| all.iter().find(|s| s.key == k).unwrap();
        assert_eq!(of("gamma").values.len(), 32);
        assert_eq!(of("gamma").values[..3], ["default", "0", "1"]);
        assert_eq!(of("gamma").values[31], "30");
        assert_eq!(of("upscaler_sharpening").values, ["default", "off", "0.1", "0.9", "1"]);
        // A key the engine's menu added without its comment: no value is known for it.
        assert!(of("first_person").values.is_empty() && of("first_person").label.is_empty());
        assert_eq!(of("pipeline_cache_dir").values, ["default"]);
        assert_eq!(of("pipeline_cache_dir").label, "Pipeline cache folder");
        assert_eq!(of("pipeline_cache_dir").section, "layer");
        assert_eq!(of("keep_graphics_pipelines").values, ["default", "off", "on"]);
        assert_eq!(of("keep_graphics_pipelines").about, "Enable only on PCs with 64 GB or more of installed system RAM and sufficient commit headroom.");
        assert_eq!(of("texture_detail").values, ["default", "full", "1 level down", "2 levels down"]);
    }

    #[test]
    fn the_finished_version_is_taken_before_a_test_one_and_ours_asks_for_its_own_base() {
        let rel = |tag: &str, test: bool, names: &[&str]| {
            let assets: Vec<_> = names.iter().map(|n| serde_json::json!({"name": n, "browser_download_url": format!("u/{n}"), "size": 7, "digest": "sha256:ab"})).collect();
            serde_json::json!({"tag_name": tag, "prerelease": test, "draft": false, "assets": assets})
        };
        let city = [
            rel("v1.3.1-arc-rc.4", true, &["larp-v1.3.1-arc-rc.4-windows-arc-FULL.zip"]),
            rel("v1.3.1-rc.4", true, &["larp-v1.3.1-rc.4-windows-FULL.zip"]),
            rel("v1.3.0", false, &["larp-v1.3.0-windows-FULL.zip", "larp-v1.3.0-amd-windows-amd-FULL.zip"]),
            rel("v1.2.0", false, &["larp-v1.2.0-windows-FULL.zip"]),
        ];
        let got = pick_release(&city, "", "-windows-FULL.zip", None, false).unwrap();
        assert_eq!((got.tag.as_str(), got.test, got.sha256.as_str()), ("v1.3.0", false, "ab"));
        assert_eq!(pick_release(&city, "", "-windows-amd-FULL.zip", None, false).unwrap().url, "u/larp-v1.3.0-amd-windows-amd-FULL.zip");
        // Intel: only test versions hold its archive.
        let arc = pick_release(&city, "", "-windows-arc-FULL.zip", None, false).unwrap();
        assert_eq!((arc.tag.as_str(), arc.test), ("v1.3.1-arc-rc.4", true));
        // The engine under one of ours is the version ours names, or none.
        assert_eq!(base_version("city-1.3.0-1"), "1.3.0");
        assert_eq!(base_version("cta-4.6.1-1"), "4.6.1");
        assert_eq!(tag_version("amd-4.6.1"), "4.6.1");
        assert_eq!(pick_release(&city, "", "-windows-FULL.zip", Some("1.2.0"), false).unwrap().tag, "v1.2.0");
        // Asked for the test versions: the newest that holds the archive, finished or not.
        let beta = pick_release(&city, "", "-windows-FULL.zip", None, true).unwrap();
        assert!(beta.tag == "v1.3.1-rc.4" && beta.test);
        let amd = pick_release(&city, "", "-windows-amd-FULL.zip", None, true).unwrap();
        assert!(amd.tag == "v1.3.0" && !amd.test);
        assert_eq!(pick_release(&city, "", "-windows-arc-FULL.zip", Some("1.3.0"), false), None);
        assert!(base_fits(&["city-amd", "v1.3.0"], "city-amd-cta", "city-amd", "1.3.0"));
        assert!(!base_fits(&["city-amd", "v1.3.1"], "city-amd-cta", "city-amd", "1.3.0"));
        assert!(base_fits(&["city-amd-cta", "city-1.3.0-1"], "city-amd-cta", "city-amd", "1.3.0"));
        assert!(base_fits(&["city-amd-cta", "city-1.3.0-1", "v1.3.0"], "city-amd-cta", "city-amd", "1.3.0"));
        assert!(!base_fits(&["city-arc-cta", "city-1.3.0-1", "v1.3.1-arc-rc.4"], "city-arc-cta", "city-arc", "1.3.0"));
        assert!(!base_fits(&["city-amd-cta", "city-1.3.0-1"], "city-amd-cta", "city-amd", "1.3.1"));
        assert!(!base_fits(&[], "cta", "larp", "4.6.1") && !base_fits(&["city-nv", "v1.3.0"], "city-amd-cta", "city-amd", "1.3.0"));
    }

    #[test]
    fn the_memory_of_the_last_run_is_read_in_its_log() {
        let log = "memory         32373 MB of RAM; commit limit 65141 MB\n\
            INFO larp_gpu::host:   card memory, the system's count: the card's own in use 1714 MB of a budget of 15408 MB, the PC's shared\n\
            INFO larp_gpu::shadow: memory: process 5013 MB private and resident; host copies\n\
            INFO larp_gpu::host:   card memory, the system's count: the card's own in use 9638 MB of a budget of 15408 MB, the PC's shared\n\
            INFO larp_gpu::shadow: memory: process 11802 MB private and resident; host copies\n";
        assert_eq!(run_memory(log), Some([9638, 15408, 11802, 32373]));
        assert_eq!(run_memory("nothing of the kind"), None);
    }

    #[test]
    fn the_logs_of_the_runs_before_are_kept() {
        let dir = std::env::temp_dir().join(format!("cta_logs_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for run in 1..=6 {
            keep_logs(&dir);
            std::fs::write(dir.join("play.log"), format!("run {run}")).unwrap();
        }
        assert_eq!(fs::read_to_string(dir.join("play.1.log")).unwrap(), "run 5");
        assert_eq!(fs::read_to_string(dir.join("play.4.log")).unwrap(), "run 2");
        assert!(!dir.join("play.5.log").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// A fake engine for the settings screen: an exe naming `words`, and a
    /// settings file as an engine from before XeSS wrote it.
    fn fake_engine(name: &str, words: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cta-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let data = root.join("larp").join("data").join("7952987A");
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(root.join("larp").join("bin")).unwrap();
        fs::write(root.join("larp").join("bin").join("larp.exe"), format!("MZ {words}")).unwrap();
        let ini = "[picture]\r\n; Resolution. The output size.\r\n; Values: default, 1920x1080, 3440x1440. Takes effect at the next start.\r\nresolution = default\r\n\
                   ; Upscaler. What upscales the picture.\r\n; Values: default, off, dlss, fsr, dittosr. Takes effect at once: the title makes the picture again.\r\nupscaler = default\r\n\
                   ; Frame generator. What generates the pictures between.\r\n; Values: default, dlss, fsr, mvfg, ditto. Takes effect at once.\r\nframe_generator = fsr\r\n";
        fs::write(data.join("settings.ini"), ini).unwrap();
        root
    }

    #[test]
    fn xess_and_the_ultrawide_interface_are_offered_only_by_an_engine_that_names_them() {
        let old = fake_engine("xess-old", "LARP_SETTINGS_WATCH");
        let keys = |root: &Path| larp_settings(root).into_iter().map(|s| (s.key, s.values)).collect::<Vec<_>>();
        let had = keys(&old);
        assert!(!had.iter().any(|(k, v)| k == "ultrawide_interface" || v.iter().any(|v| v == "xess")), "{had:?}");
        assert_eq!(set_larp_setting(&old, "upscaler", "xess"), Err("Valeur refusée pour upscaler : xess".into()));
        assert_eq!(set_larp_setting(&old, "ultrawide_interface", "on"), Err("Réglage inconnu".into()));
        assert!(!xess_state(&old).engine);
        assert!(xess_install(&old, &mut |_, _| {}).unwrap_err().contains("ne prend pas XeSS"), "nothing is downloaded for it");
        let _ = fs::remove_dir_all(&old);

        let new = fake_engine("xess-new", "LARP_SETTINGS_WATCH LARP_XESS_PATH LARP_ULTRAWIDE_INTERFACE");
        let got = keys(&new);
        let of = |k: &str| got.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()).unwrap();
        assert_eq!(of("upscaler"), ["default", "off", "dlss", "fsr", "dittosr", "xess"]);
        assert_eq!(of("frame_generator"), ["default", "dlss", "fsr", "mvfg", "ditto", "xess"]);
        assert_eq!(of("ultrawide_interface"), ["default", "off", "on"]);
        let state = xess_state(&new);
        assert!(state.engine && state.ultrawide && !state.installed && state.size == 76_839_749);
        set_larp_setting(&new, "upscaler", "xess").unwrap();
        set_larp_setting(&new, "frame_generator", "xess").unwrap();
        set_larp_setting(&new, "ultrawide_interface", "on").unwrap();
        let ini = fs::read_to_string(new.join("larp").join("data").join("7952987A").join("settings.ini")).unwrap();
        assert!(ini.contains("\r\nresolution = default\r\nultrawide_interface = on\r\n"), "{ini}");
        assert!(ini.contains("\r\nupscaler = xess\r\n") && ini.contains("\r\nframe_generator = xess\r\n"));
        // An engine that lists them itself gets them once.
        assert_eq!(keys(&new).iter().filter(|(k, _)| k == "ultrawide_interface").count(), 1);
        // Removing XeSS puts the options left on it back to their default.
        fs::create_dir_all(new.join("larp").join("bin").join("xess")).unwrap();
        assert_eq!(xess_remove(&new).unwrap(), ["upscaler", "frame_generator"]);
        assert!(!new.join("larp").join("bin").join("xess").exists());
        let ini = fs::read_to_string(new.join("larp").join("data").join("7952987A").join("settings.ini")).unwrap();
        assert!(ini.contains("\r\nupscaler = default\r\n") && ini.contains("\r\nframe_generator = default\r\n"), "{ini}");
        let _ = fs::remove_dir_all(&new);
    }

    /// An archive laid out as Intel's, one folder above `bin` (`top`), made with Windows' tar.
    fn fake_xess_zip(at: &Path, top: &str, files: &[&str]) -> PathBuf {
        let src = at.join("src");
        for f in files {
            let p = src.join(top).join(f);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, format!("not really {f}")).unwrap();
        }
        let zip = at.join("dl").join("XeSS_SDK.zip");
        fs::create_dir_all(zip.parent().unwrap()).unwrap();
        let made = Command::new(system32("tar.exe")).arg("-a").arg("-cf").arg(&zip).arg("-C").arg(&src).arg(".").status().unwrap();
        assert!(made.success());
        zip
    }

    #[test]
    fn an_xess_archive_other_than_intels_is_refused_and_nothing_is_installed() {
        let at = std::env::temp_dir().join(format!("cta-xess-zip-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        let all = ["bin/libxess.dll", "bin/libxess_fg.dll", "bin/libxell.dll", "LICENSE.txt", "bin/libxess_dx11.dll", "samples/readme.md"];
        let zip = fake_xess_zip(&at, "XeSS_SDK", &all);
        let xess = at.join("bin").join("xess");
        fs::create_dir_all(&xess).unwrap();
        fs::write(xess.join("libxess.dll"), "the one before").unwrap();
        let signed = |_: &Path| Ok(());
        // Not the published archive: refused before it is even unpacked, the folder there kept as it was.
        let wrong = "0".repeat(64);
        assert_eq!(xess_put(&zip, &xess, &wrong, &signed), Err("Fichier téléchargé différent de celui publié (empreinte SHA-256) : rien n'a été installé.".into()));
        assert_eq!(fs::read_to_string(xess.join("libxess.dll")).unwrap(), "the one before");
        assert!(!zip.with_file_name("x").exists() && !xess.with_file_name("xess.new").exists());
        assert!(xess_put(&zip, &xess, "", &signed).is_err(), "no hash named is no check made");
        let sha = file_sha256(&zip).unwrap();
        // Libraries Intel did not sign: refused too.
        let unsigned = |_: &Path| Err("Signature d'Intel absente ou non valide, rien n'a été installé : libxess.dll".to_string());
        assert!(xess_put(&zip, &xess, &sha, &unsigned).is_err());
        assert_eq!(fs::read_to_string(xess.join("libxess.dll")).unwrap(), "the one before");
        // The published one: exactly the four files, nothing else of the SDK.
        xess_put(&zip, &xess, &sha, &signed).unwrap();
        let mut got: Vec<String> = fs::read_dir(&xess).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        got.sort();
        assert_eq!(got, ["LICENSE.txt", "libxell.dll", "libxess.dll", "libxess_fg.dll"]);
        assert_eq!(fs::read_to_string(xess.join("libxess_fg.dll")).unwrap(), "not really bin/libxess_fg.dll");
        assert!(xess_whole(&xess) && !zip.with_file_name("x").exists() && !xess.with_file_name("xess.new").exists());
        // An archive without the licence is not taken.
        let bare = fake_xess_zip(&at.join("bare"), "", &all[..3]);
        let sha = file_sha256(&bare).unwrap();
        assert!(xess_put(&bare, &at.join("bare").join("xess"), &sha, &signed).unwrap_err().contains("fichiers attendus"));
        let _ = fs::remove_dir_all(&at);
    }

    #[test]
    fn xess_is_taken_only_with_intels_valid_signature_on_each_library() {
        let line = |n: &str, st: &str, who: &str| format!("{n}|{st}|CN={who}, O={who}, L=Santa Clara, S=California, C=US\r\n");
        let all = |st: &str, who: &str| ["libxess.dll", "libxess_fg.dll", "libxell.dll"].map(|n| line(n, st, who)).concat();
        assert_eq!(xess_signers(&all("Valid", "Intel Corporation")), Ok(()));
        assert!(xess_signers(&all("NotSigned", "Intel Corporation")).is_err());
        assert!(xess_signers(&all("HashMismatch", "Intel Corporation")).is_err());
        assert!(xess_signers(&all("Valid", "Someone Else")).is_err());
        assert_eq!(xess_signers(&line("libxess.dll", "Valid", "Intel Corporation")), Err("Signature d'Intel absente ou non valide, rien n'a été installé : libxess_fg.dll".into()));
        assert!(xess_signers("").is_err());
    }

    #[test]
    fn xess_goes_with_the_engine_put_in_place() {
        let at = std::env::temp_dir().join(format!("cta-xess-carry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&at);
        let (before, bin) = (at.join("bin_avant_maj"), at.join("bin"));
        for f in ["libxess.dll", "libxess_fg.dll", "libxell.dll", "LICENSE.txt"] {
            fs::create_dir_all(before.join("xess")).unwrap();
            fs::write(before.join("xess").join(f), f).unwrap();
        }
        fs::create_dir_all(&bin).unwrap();
        carry_xess(&before, &bin);
        assert!(!bin.join("xess").exists(), "no engine there, nothing carried");
        fs::write(bin.join("larp.exe"), "MZ").unwrap();
        carry_xess(&before, &bin);
        assert!(xess_whole(&bin.join("xess")));
        let _ = fs::remove_dir_all(&at);
    }

    #[test]
    fn a_download_that_differs_from_the_published_one_is_told() {
        let file = std::env::temp_dir().join(format!("cta_sha_{}.txt", std::process::id()));
        std::fs::write(&file, "abc").unwrap();
        assert_eq!(file_sha256(&file).as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        let _ = fs::remove_file(&file);
    }

    fn city_keys(b: &LarpBindings, c: &str) -> Vec<String> {
        keys(&b.items, c)
    }

    fn ch(c: &str, k: &[&str]) -> Vec<(String, Vec<String>)> {
        vec![(c.to_string(), k.iter().map(|s| s.to_string()).collect())]
    }

    /// A Classic file as a player copies it: comments, options, the Classic keys without the later ones.
    const CITY_COPY: &str = "; my keys\r\nprofile = classic\r\nsensitivity = 1.5\r\nmove_up = W\r\nmove_down = S\r\nmove_left = A\r\nmove_right = D\r\nwalk = G\r\n\
        sprint = SPACE\r\njump = B ; melee\r\ncrouch = SHIFT\r\nreload = CTRL\r\nenter_vehicle = F, E\r\ninteract = none\r\nweapon_wheel = TAB\r\n\
        cover = Q, MOUSE3\r\nlook_behind = C\r\nfocus = CAPSLOCK\r\nconfirm = ENTER\r\ncancel = BACKSPACE\r\nview = V, M\r\nmenu = ESC\r\npause = P\r\n\
        map = none\r\ndpad_up = UP, T\r\ndpad_down = DOWN\r\ndpad_left = LEFT\r\ndpad_right = RIGHT\r\naim_key = Z\r\nshoot_key = X\r\nhandbrake = SPACE\r\n\
        right_stick_mouse = ALT\r\nhorn = G\r\nradio_wheel = Q\r\nheadlights = H\r\n";

    #[test]
    fn a_missing_or_copied_city_file_is_the_classic_profile() {
        let b = city_parse(&city_default_text());
        assert_eq!((b.profile, b.driving, b.problem.as_deref(), b.model), (Some("classic"), Some(true), None, Some("city")));
        assert_eq!(b.items.len(), 44);
        assert_eq!(city_keys(&b, "sprint"), ["Space"]);
        assert_eq!(city_keys(&b, "cover"), ["Q", "Mouse3"]);
        assert_eq!(city_keys(&b, "flight_throttle_up"), ["W", "0x6B"]);
        assert_eq!(city_keys(&b, "right_stick_drag"), ["R", "Mouse5"]);
        assert!(city_keys(&b, "interact").is_empty());
        // Without the later puzzle and flight keys it is still Classic, and they are shown.
        let b = city_parse(CITY_COPY);
        assert_eq!(b.profile, Some("classic"));
        assert_eq!(city_keys(&b, "flight_gear"), ["G"]);
        // Options only, or nothing: Classic too; the built-in keys: Modern; a key changed: Custom, whatever it says.
        assert_eq!(city_parse("sensitivity = 2\n").profile, Some("classic"));
        assert_eq!(city_parse("").profile, Some("classic"));
        let modern = city_parse("profile = modern\n");
        assert_eq!((modern.profile, modern.driving), (Some("modern"), Some(false)));
        assert_eq!(city_keys(&modern, "sprint"), ["Shift"]);
        assert!(city_keys(&modern, "flight_fire").is_empty());
        assert_eq!(city_parse(&CITY_COPY.replace("horn = G", "horn = J")).profile, Some("custom"));
        assert_eq!(city_parse("profile = modern\nsprint = SPACE\n").profile, Some("custom"));
        // The first flight keys, an earlier Classic: still Classic.
        assert_eq!(city_parse(&format!("{CITY_COPY}flight_pitch_down = W, NUM8\n")).profile, Some("classic"));
    }

    #[test]
    fn city_values_read_as_the_engine_reads_them() {
        // Older spellings first, `melee` with `jump`, `none`, a name it does not know skipped, all unknown: the built-in key.
        let b = city_parse("profile = custom\na = LShift\nsprint = Enter\njump = B\nmelee = Mouse4\nreload = none\ncover = Q, Foo # x\nview = Bar\naim_key = Z, Y\n");
        assert_eq!(city_keys(&b, "sprint"), ["0xA0"]);
        assert_eq!(city_keys(&b, "jump"), ["B", "Mouse4"]);
        assert!(city_keys(&b, "reload").is_empty());
        assert_eq!(city_keys(&b, "cover"), ["Q"]);
        assert_eq!(city_keys(&b, "view"), ["V"]);
        assert_eq!(city_keys(&b, "aim_key"), ["Z"]);
        assert_eq!(b.problem.as_deref(), Some("7 : cover = Q, Foo # x"));
        for (_, v) in CITY_CLASSIC {
            for k in v.split(", ").filter(|k| *k != "none") {
                let vk = city_vk(k).unwrap();
                assert_eq!(city_vk(&city_name(vk)), Some(vk), "{k}");
                assert_eq!(city_vk(&city_page_name(vk)), Some(vk), "{k}");
            }
        }
        assert_eq!((city_vk("F12"), city_vk("f13"), city_vk("Num+"), city_vk("numpad7"), city_vk("NumLock")), (Some(0x7B), None, Some(0x6B), Some(0x67), None));
    }

    #[test]
    fn a_city_key_changes_in_place_and_the_profile_turns_custom() {
        // From Classic: the keys written out where they are, comments and options kept, driving kept on.
        let out = city_rebind(&format!("\u{feff}{CITY_COPY}"), &ch("jump", &["g", "0x6B"])).unwrap();
        assert!(out.starts_with("\u{feff}; my keys\r\nprofile = custom\r\nsensitivity = 1.5\r\nmove_up = W\r\n"));
        assert!(out.contains("\r\njump = G, NumAdd ; melee\r\n") && out.contains("\r\nkeyboard_driving = 1\r\n"));
        assert!(out.contains("\r\nflight_gear = G\r\n") && !out.replace("\r\n", "").contains('\n'), "every line ends as the file's do");
        let b = city_parse(&out);
        assert_eq!(b.profile, Some("custom"));
        assert_eq!(city_keys(&b, "jump"), ["G", "0x6B"]);
        assert_eq!(city_keys(&b, "cover"), ["Q", "Mouse3"]);
        assert_eq!(b.driving, Some(true));
        // From Modern: only that action written, the built-in keys kept, driving kept off; older spellings replaced.
        let out = city_rebind("profile = modern\na = Shift\n", &[("sprint".into(), vec!["Mouse4".into()]), ("reload".into(), vec![])]).unwrap();
        assert_eq!(out, "profile = custom\nsprint = Mouse4\nkeyboard_driving = 0\nreload = none\n");
        assert_eq!(city_keys(&city_parse(&out), "weapon_wheel"), ["Tab"]);
        // `melee` goes with `jump`.
        let out = city_rebind("profile = custom\njump = B\nmelee = Mouse4\n", &ch("jump", &["B"])).unwrap();
        assert_eq!(out, "profile = custom\njump = B\nkeyboard_driving = 0\n");
    }

    #[test]
    fn city_keys_the_engine_keeps_or_cannot_read_are_refused() {
        let base = city_default_text();
        for k in ["0x79", "0x74", "0xDB", "0xDD", "1", "4", "0x5B", "Foo", "0x03"] {
            assert!(city_rebind(&base, &ch("pause", &[k])).is_err(), "{k}");
        }
        for k in ["5", "0", "Mouse1", "Mouse5", "0x7A", "0xBC", "Esc"] {
            assert!(city_rebind(&base, &ch("pause", &[k])).is_ok(), "{k}");
        }
        assert!(city_rebind(&base, &ch("aim_key", &["Z", "Y"])).is_err());
        assert!(city_rebind(&base, &ch("melee", &["Z"])).is_err());
        assert!(city_rebind(&base, &ch("nothing", &["Z"])).is_err());
    }

    #[test]
    fn a_city_profile_comes_back_with_the_other_options() {
        let custom = city_rebind(CITY_COPY, &ch("jump", &["G"])).unwrap();
        let modern = city_apply(&custom, &[], "modern");
        assert!(modern.starts_with("; my keys\r\nprofile = modern\r\nsensitivity = 1.5\r\n") && !modern.contains("jump"));
        assert_eq!(city_parse(&modern).profile, Some("modern"));
        let classic = city_apply(&modern, CITY_CLASSIC, "classic");
        assert_eq!(city_parse(&classic).profile, Some("classic"));
        assert_eq!(city_entries(&classic).len(), CITY_CLASSIC.len() + 3);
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
    // The digits each part starts with: `v1.0.5-beta` is 1, 0, 5.
    tag.trim_start_matches('v').split('.').map(|n| n.split(|c: char| !c.is_ascii_digit()).next().unwrap_or("").parse().unwrap_or(0)).collect()
}

/// Whether the player asked for the launcher's own beta versions (`display.launcher_beta`).
pub fn launcher_beta(root: &Path) -> bool {
    display_setting(root, "launcher_beta").as_deref() == Some("1")
}

/// A release's archive of the launcher: the one of its name when the release carries other archives
/// too (the beta's has the sessions' mod beside), else its only one.
fn launcher_zip(release: &serde_json::Value) -> Option<&serde_json::Value> {
    let zips: Vec<_> = release["assets"].as_array()?.iter().filter(|x| x["name"].as_str().is_some_and(|n| n.ends_with(".zip"))).collect();
    zips.iter().find(|x| x["name"] == "Claude-Theft-Auto-Launcher.zip").or(zips.first()).copied()
}

/// Of the launcher's releases, the one to offer: the highest version that is not a draft, betas
/// (GitHub's pre-releases) counted only when asked for.
fn launcher_pick(all: &[serde_json::Value], beta: bool) -> Option<&serde_json::Value> {
    all.iter()
        .filter(|r| r["draft"] != true && (beta || r["prerelease"] != true))
        .max_by_key(|r| (version_numbers(r["tag_name"].as_str().unwrap_or("")), r["prerelease"] != true))
}

/// The newest release of the launcher: its tag, its archive (the address,
/// then after a space the SHA-256 the release names for it, when it names
/// one), and whether it is newer than this one.
pub fn launcher_latest(beta: bool) -> Result<(String, String, bool), String> {
    // Without the betas, the one GitHub names the latest; with them, the list is read.
    let at = if beta { "releases?per_page=30" } else { "releases/latest" };
    let out = curl()
        .args(["-H", "Accept: application/vnd.github+json", &format!("https://api.github.com/repos/{LAUNCHER_REPO}/{at}")])
        .output()
        .map_err(|e| format!("curl : {e}"))?;
    if !out.status.success() {
        return Err("Version non trouvée (pas de connexion ?).".into());
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let v = match v.as_array() {
        Some(all) => launcher_pick(all, true).cloned().ok_or("Version non trouvée (pas de connexion ?).")?,
        None => v,
    };
    let tag = v["tag_name"].as_str().unwrap_or("").to_string();
    let zip = launcher_zip(&v).ok_or("Cette version n'a pas d'archive.")?;
    let url = zip["browser_download_url"].as_str().ok_or("Cette version n'a pas d'archive.")?;
    let sha256 = zip["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("");
    let newer = version_numbers(&tag) > version_numbers(&launcher_version());
    Ok((tag, format!("{url} {sha256}"), newer))
}

#[cfg(test)]
mod launcher_release_tests {
    use super::*;

    #[test]
    fn the_launchers_release_to_offer() {
        assert_eq!(version_numbers("v1.0.5-beta"), [1, 0, 5]);
        assert!(version_numbers("v1.0.5-beta") > version_numbers("v1.0.4") && version_numbers("v1.0.6") > version_numbers("v1.0.5-beta"));
        let all: Vec<serde_json::Value> = serde_json::from_str(
            r#"[{"tag_name":"v1.0.7-beta","prerelease":true,"draft":true},{"tag_name":"v1.0.5-beta","prerelease":true,"draft":false},
                {"tag_name":"v1.0.4","prerelease":false,"draft":false},{"tag_name":"v1.0.3","prerelease":false,"draft":false}]"#,
        )
        .unwrap();
        let tag = |beta| launcher_pick(&all, beta).map(|r| r["tag_name"].as_str().unwrap().to_string());
        assert_eq!(tag(false).as_deref(), Some("v1.0.4"));
        assert_eq!(tag(true).as_deref(), Some("v1.0.5-beta"));
        // The stable version of the same number comes before its beta.
        let mut more = all.clone();
        more.push(serde_json::json!({"tag_name": "v1.0.5", "prerelease": false, "draft": false}));
        assert_eq!(launcher_pick(&more, true).unwrap()["tag_name"], "v1.0.5");
        assert!(launcher_pick(&[], true).is_none());
        let r = serde_json::json!({"assets": [{"name": "Menyoo-Online-CTA-beta.zip"}, {"name": "notes.txt"}, {"name": "Claude-Theft-Auto-Launcher.zip"}]});
        assert_eq!(launcher_zip(&r).unwrap()["name"], "Claude-Theft-Auto-Launcher.zip");
        assert_eq!(launcher_zip(&serde_json::json!({"assets": [{"name": "a.txt"}, {"name": "launcher.zip"}]})).unwrap()["name"], "launcher.zip");
        assert!(launcher_zip(&serde_json::json!({"assets": [{"name": "a.txt"}]})).is_none());
    }
}

/// Puts the newest release's launcher in place of this one and returns its
/// tag: the running exe is renamed aside (Windows allows that, not a write
/// over it) as `*.old`, which the next start removes. The new one runs from
/// the next start.
pub fn launcher_update(root: &Path) -> Result<String, String> {
    let (tag, archive, _) = launcher_latest(launcher_beta(root))?;
    let (url, sha256) = archive.split_once(' ').unwrap_or((&archive, ""));
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp = store_dir(root).join("update");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| e.to_string())?;
    let done = (|| {
        let zip = tmp.join("launcher.zip");
        fetch(url, &zip, sha256)?;
        let unpacked = Command::new(system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(CREATE_NO_WINDOW).status();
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
        // Discord's file for the Friends panel comes with the archive: put beside the launcher too.
        // One in use stays as it is; the launcher works without it.
        let _ = discord_put(&tmp.join("x"), root);
        Ok(tag.clone())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

/// Copies the archive's `discord` folder (Discord's file for the Friends panel and its notices)
/// beside the launcher. Whether Discord's file is there afterwards.
fn discord_put(unpacked: &Path, root: &Path) -> bool {
    let (from, to) = (unpacked.join("discord"), root.join("discord"));
    let _ = fs::create_dir_all(&to);
    for f in fs::read_dir(&from).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file()) {
        if let Some(name) = f.file_name() {
            let _ = fs::copy(&f, to.join(name));
        }
    }
    crate::discord_sdk::dll_path(root).is_file()
}

/// Fetches Discord's file for the Friends panel from the launcher's own newest release, for a
/// launcher that came without it (updated from a version before 0.9.3).
pub fn discord_fetch(root: &Path) -> Result<(), String> {
    let (_, archive, _) = launcher_latest(launcher_beta(root))?;
    let (url, sha256) = archive.split_once(' ').unwrap_or((&archive, ""));
    let tmp = store_dir(root).join("discord-fetch");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("x")).map_err(|e| e.to_string())?;
    let done = (|| {
        let zip = tmp.join("launcher.zip");
        fetch(url, &zip, sha256)?;
        let unpacked = Command::new(system32("tar.exe")).arg("-xf").arg(&zip).arg("-C").arg(tmp.join("x")).creation_flags(CREATE_NO_WINDOW).status();
        if !unpacked.is_ok_and(|s| s.success()) {
            return Err("Archive illisible.".to_string());
        }
        discord_put(&tmp.join("x"), root).then_some(()).ok_or_else(|| crate::discord_sdk::E_MISSING.to_string())
    })();
    let _ = fs::remove_dir_all(&tmp);
    done
}

#[test]
fn discords_file_is_put_beside_the_launcher_from_an_archive() {
    let root = std::env::temp_dir().join(format!("cta-discord-put-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let x = root.join("x");
    fs::create_dir_all(x.join("discord")).unwrap();
    // An archive without the folder: nothing, and no failure.
    assert!(!discord_put(&root.join("none"), &root));
    fs::write(x.join("discord").join("License-Notices.txt"), b"n").unwrap();
    assert!(!discord_put(&x, &root));
    fs::write(x.join("discord").join(crate::discord_sdk::DLL), b"d").unwrap();
    assert!(discord_put(&x, &root) && root.join("discord").join("License-Notices.txt").is_file());
    let _ = fs::remove_dir_all(&root);
}

/// What an update of the launcher left behind (`launcher_update`).
pub fn remove_old_launcher() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(exe.with_extension("old"));
    }
}

#[test]
fn mods_are_listed_and_put_aside() {
    let root = std::env::temp_dir().join(format!("cta-mods-{}", std::process::id()));
    let dir = mods_dir(&root);
    fs::create_dir_all(&dir).unwrap();
    for f in ["Trainer.asi", "hook.DLL", "old.dll.off", "readme.txt", "both.asi", "both.asi.off"] {
        fs::write(dir.join(f), b"x").unwrap();
    }
    let on = |n: &str| mods(&root).into_iter().find(|m| m.0 == n).map(|m| m.1);
    assert_eq!(mods(&root).len(), 4);
    assert_eq!((on("Trainer.asi"), on("hook.DLL"), on("old.dll"), on("both.asi"), on("readme.txt")), (Some(true), Some(true), Some(false), Some(true), None));
    mod_toggle(&root, "", "Trainer.asi").unwrap();
    assert!(dir.join("Trainer.asi.off").is_file() && !dir.join("Trainer.asi").exists());
    assert_eq!(on("Trainer.asi"), Some(false));
    mod_toggle(&root, "", "Trainer.asi").unwrap();
    mod_toggle(&root, "larp", "old.dll").unwrap();
    assert_eq!((on("Trainer.asi"), on("old.dll")), (Some(true), Some(true)));
    for bad in ["..\\x.dll", "readme.txt", "none.dll", "old.dll.off", ""] {
        assert!(mod_toggle(&root, "", bad).is_err(), "{bad}");
    }
    // The other engines' mods: none while they are not installed; listed and put aside as Larp's once they are,
    // but for what VIctory Bogdy loads the `.asi` files with.
    assert!(other_mods(&root).is_empty() && mod_toggle(&root, "bogdy", "BogdyMenu.asi").is_err());
    for (exe, folder, files) in [("vodka\\bin\\vodka.exe", "vodka\\mods", &["v.dll"][..]), ("bogdy\\bin\\victory-amd.exe", "bogdy\\bin\\mods", &["ViceHook.dll", "BogdyMenu.asi", "ViceHook.log"][..])] {
        fs::create_dir_all(root.join(exe).parent().unwrap()).unwrap();
        fs::write(root.join(exe), b"x").unwrap();
        fs::create_dir_all(root.join(folder)).unwrap();
        for f in files {
            fs::write(root.join(folder).join(f), b"x").unwrap();
        }
    }
    let others = other_mods(&root);
    assert_eq!((others["vodka"].clone(), others["bogdy"].clone()), (vec![("v.dll".to_string(), true)], vec![("BogdyMenu.asi".to_string(), true)]));
    mod_toggle(&root, "bogdy", "BogdyMenu.asi").unwrap();
    mod_toggle(&root, "vodka", "v.dll").unwrap();
    assert!(root.join("bogdy\\bin\\mods\\BogdyMenu.asi.off").is_file() && root.join("vodka\\mods\\v.dll.off").is_file() && on("Trainer.asi") == Some(true));
    assert!(mod_toggle(&root, "bogdy", "ViceHook.dll").is_err() && mod_toggle(&root, "other", "v.dll").is_err());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn mandys_mods_are_listed_and_switched_beside_its_engine() {
    let root = std::env::temp_dir().join(format!("cta-mods-mandy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("mandy\\bin\\mods");
    fs::create_dir_all(dir.join("palmline")).unwrap();
    for f in ["palmline.dll", "launcher-mods.json", "palmline\\palmline_core.dll"] {
        fs::write(dir.join(f), b"x").unwrap();
    }
    assert!(!other_mods(&root).contains_key("mandy"), "not installed: not listed");
    fs::write(root.join("mandy\\bin\\leonida.exe"), b"x").unwrap();
    assert_eq!(other_mods(&root)["mandy"], vec![("palmline.dll".to_string(), true)]);
    mod_toggle(&root, "mandy", "palmline.dll").unwrap();
    assert!(dir.join("palmline.dll.off").is_file() && other_mods(&root)["mandy"] == vec![("palmline.dll".to_string(), false)]);
    assert!(mod_toggle(&root, "mandy", "launcher-mods.json").is_err());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn city_settings_gain_ultrawide() {
    let text = "[picture]\n; Resolution. Output size.\n; Values: default, 3840x2160, 2560x1440, 1280x720. Takes effect at the next start.\nresolution = 2560x1440\n\n[layer]\n; Log. What.\n; Values: default, on.\nlog = default\n";
    let mut s = parse_larp_settings(text);
    city_more(&mut s);
    assert_eq!(s[0].values, ["default", "3840x2160", "5120x1440", "3440x1440", "3840x1200", "2560x1440", "1280x720"]);
    assert_eq!(s.iter().map(|s| (s.key.as_str(), s.section.as_str())).collect::<Vec<_>>(), [("resolution", "picture"), ("hud_placement", "picture"), ("hud_scale", "picture"), ("log", "layer")]);
    let n = s.len();
    city_more(&mut s);
    assert_eq!((s.len(), s[0].values.len()), (n, 7));
}

#[cfg(test)]
#[test]
fn the_launcher_music_is_copied_under_its_type_replaced_and_removed() {
    let root = std::env::temp_dir().join(format!("cta-music-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    assert!(music_file(&root).is_none());
    let picked = root.join("Ma Chanson.MP3");
    fs::write(&picked, b"0123456789").unwrap();
    set_music(&root, Some(&picked)).unwrap();
    let (file, kind, len) = music_file(&root).unwrap();
    assert!(file.ends_with("music.mp3") && kind == "audio/mpeg" && len == 10 && picked.exists());
    let other = root.join("b.flac");
    fs::write(&other, b"abc").unwrap();
    set_music(&root, Some(&other)).unwrap();
    let (file, kind, len) = music_file(&root).unwrap();
    assert!(file.ends_with("music.flac") && kind == "audio/flac" && len == 3 && !store_dir(&root).join("music.mp3").exists());
    assert_eq!(set_music(&root, Some(&root.join("x.exe"))).unwrap_err(), "Musique refusée : mp3, ogg, wav, m4a ou flac.");
    assert!(music_file(&root).is_some());
    set_music(&root, None).unwrap();
    assert!(music_file(&root).is_none() && other.exists());
    let _ = fs::remove_dir_all(&root);
}

/// The engine whose settings are shown is one for the whole launcher: the tests that change it take turns.
#[cfg(test)]
static WISH_TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
#[test]
fn each_engine_keeps_its_own_settings_file() {
    let _turn = WISH_TURN.lock().unwrap_or_else(|e| e.into_inner());
    let root = std::env::temp_dir().join(format!("cta-seteng-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (engine, exe) in [("larp", "larp.exe"), ("vodka", "vodka.exe")] {
        fs::create_dir_all(root.join(engine).join("bin")).unwrap();
        fs::write(root.join(engine).join("bin").join(exe), b"x").unwrap();
        fs::create_dir_all(root.join(engine).join("data").join("7952987A")).unwrap();
    }
    let file = |e: &str| root.join(e).join("data").join("7952987A").join("settings.ini");
    fs::write(file("larp"), "[picture]\n; Frame-rate cap. Frames a second.\n; Values: default, 30, 60. Takes effect at once.\nframe_rate = 30\n").unwrap();
    // As Vodka 0.7.6 writes it: the same shape, its own options.
    let vodka = "; The compatibility layer's settings for this title.\r\n\r\n[picture]\r\n\r\n; Crowd density. Scales ambient pedestrian and scenario spawn density live (0% to 150%) to cut CPU AI and draw load (1.0.2.1).\r\n; Values: default, 0%, 10%, 100%, 150%. Takes effect at once. LARP_CROWD_DENSITY wins over it.\r\ncrowd_density = default\r\n\r\n; First-person FOV. Base horizontal field of view at 16:9. Zoom still works.\r\n; Values: default, 70 to 120. Takes effect at once.\r\nfirst_person_fov = default\r\n\r\n[untested]\r\n\r\n; Reflection quality. Quality of reflections.\r\n; Values: default, low, medium, high, ultra. Takes effect at the next start (a crash was reported after changing reflections during play).\r\nreflection_quality = default\r\n";
    fs::write(file("vodka"), vodka).unwrap();
    let v = engine_settings(&root, "vodka");
    assert_eq!(v.iter().map(|s| (s.key.as_str(), s.section.as_str(), s.when.as_str())).collect::<Vec<_>>(), [("crowd_density", "picture", "now"), ("first_person_fov", "picture", "now"), ("reflection_quality", "untested", "start")]);
    assert_eq!((v[0].label.as_str(), v[0].values.as_slice()), ("Crowd density", &["default", "0%", "10%", "100%", "150%"].map(String::from)[..]));
    assert_eq!(v[1].values.len(), 52);
    set_engine_setting(&root, "vodka", "crowd_density", "10%").unwrap();
    let after = fs::read_to_string(file("vodka")).unwrap();
    assert_eq!(after, vodka.replace("crowd_density = default", "crowd_density = 10%"));
    assert!(fs::read_to_string(file("larp")).unwrap().contains("frame_rate = 30"));
    // Larp's keys are not Vodka's, and the other way round.
    assert!(set_engine_setting(&root, "vodka", "frame_rate", "60").is_err());
    assert!(set_engine_setting(&root, "larp", "crowd_density", "10%").is_err());
    assert!(set_engine_setting(&root, "vodka", "crowd_density", "12%").is_err());
    // Whose file: the one asked for when it is installed, else Larp, else Vodka alone.
    assert_eq!([settings_engine_of(0, true, true), settings_engine_of(2, true, true), settings_engine_of(1, true, true)], ["larp", "vodka", "larp"]);
    // Each engine's own list, never the other's; a change goes to the other's file too, under its key.
    fs::write(file("larp"), "[picture]\n; Frame-rate cap. Frames a second.\n; Values: default, 30, 60. Takes effect at once.\nframe_rate = 30\n; Crowd density. People.\n; Values: default, 10%, 100%. Takes effect at once.\ncrowd_density = 100%\n").unwrap();
    settings_engine_ask("");
    let keys = |root: &Path| larp_settings(root).iter().map(|s| (s.key.clone(), s.value.clone())).collect::<Vec<_>>();
    let pair = |k: &str, v: &str| (k.to_string(), v.to_string());
    assert_eq!(keys(&root), [pair("frame_rate", "30"), pair("crowd_density", "100%")]);
    settings_engine_ask("vodka");
    assert_eq!(keys(&root), [pair("crowd_density", "10%"), pair("first_person_fov", "default"), pair("reflection_quality", "default")]);
    settings_engine_ask("");
    set_larp_setting(&root, "crowd_density", "default").unwrap();
    set_larp_setting(&root, "frame_rate", "60").unwrap();
    assert!(set_larp_setting(&root, "crowd_density", "12%").is_err() && set_larp_setting(&root, "nothing", "on").is_err());
    // Larp's own options are refused under Vodka, and the other way round.
    assert_eq!(set_larp_setting(&root, "first_person_fov", "90"), Err("Réglage inconnu".into()));
    settings_engine_ask("vodka");
    set_larp_setting(&root, "first_person_fov", "90").unwrap();
    let (l, v) = (settings_values(&root, "larp"), settings_values(&root, "vodka"));
    assert_eq!((l["crowd_density"].as_str(), v["crowd_density"].as_str(), v["first_person_fov"].as_str(), l["frame_rate"].as_str()), ("default", "default", "90", "60"));
    // An option one engine renamed is written under each engine's own key.
    let add = |e: &str, key: &str| fs::write(file(e), fs::read_to_string(file(e)).unwrap() + &format!("; Texture distance, all. Scale.\n; Values: default, 0.5, 1, 2. Takes effect at once.\n{key} = default\n")).unwrap();
    add("larp", "texture_distance_all");
    add("vodka", "tex_lod_scale_global");
    assert!(larp_settings(&root).iter().any(|s| s.key == "tex_lod_scale_global") && !larp_settings(&root).iter().any(|s| s.key == "texture_distance_all"));
    set_larp_setting(&root, "tex_lod_scale_global", "0.5").unwrap();
    assert_eq!((settings_values(&root, "larp")["texture_distance_all"].as_str(), settings_values(&root, "vodka")["tex_lod_scale_global"].as_str()), ("0.5", "0.5"));
    settings_engine_ask("larp");
    set_larp_setting(&root, "texture_distance_all", "2").unwrap();
    assert_eq!(settings_values(&root, "vodka")["tex_lod_scale_global"], "2");
    // What a run's own menu changed goes to the other: only those keys, and only a value the other lists.
    set_engine_setting(&root, "vodka", "crowd_density", "0%").unwrap();
    sync_changed(&root, "vodka", &["crowd_density".to_string()]);
    assert_eq!(settings_values(&root, "larp")["crowd_density"], "default");
    set_engine_setting(&root, "vodka", "crowd_density", "100%").unwrap();
    set_engine_setting(&root, "vodka", "tex_lod_scale_global", "1").unwrap();
    sync_changed(&root, "vodka", &["crowd_density".to_string()]);
    assert_eq!((settings_values(&root, "larp")["crowd_density"].as_str(), settings_values(&root, "larp")["texture_distance_all"].as_str()), ("100%", "2"));
    assert_eq!([settings_engine_of(2, true, false), settings_engine_of(1, false, true), settings_engine_of(0, false, true), settings_engine_of(0, false, false)], ["larp", "vodka", "vodka", "larp"]);
    settings_engine_ask("");
    let _ = fs::remove_dir_all(&root);
}

/// A root with the four engines, each with a settings file of its own kind: Larp's and Vodka's as
/// they write them, VIctory Bogdy's schema beside its file, Mandy's table and `launch.ini`.
#[cfg(test)]
fn four_engines(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cta-four-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for (engine, exe) in [("larp", "larp.exe"), ("vodka", "vodka.exe"), ("bogdy", "victory-amd.exe"), ("mandy", "leonida.exe")] {
        fs::create_dir_all(root.join(engine).join("bin")).unwrap();
        fs::write(root.join(engine).join("bin").join(exe), b"x").unwrap();
        fs::create_dir_all(root.join(engine).join("data").join("7952987A")).unwrap();
    }
    let opt = |label: &str, values: &str, key: &str, value: &str| format!("; {label}. What it does.\n; Values: {values}. Takes effect at once.\n{key} = {value}\n");
    let larp = String::from("[picture]\n") + &opt("Resolution", "default, 1920x1080, 2560x1440", "resolution", "1920x1080")
        + &opt("Frame generator", "default, dlss, fsr, mvfg, xess", "frame_generator", "fsr")
        + &opt("Language", "default, en, fr, es", "language", "fr")
        + &opt("Ultrawide interface", "default, off, on", "ultrawide_interface", "off")
        + &opt("Exposure", "default, 0.0, +0.5", "exposure", "+0.5")
        + "[untested]\n" + &opt("Texture distance, all", "default, 0.5, 1, 2", "texture_distance_all", "default");
    fs::write(root.join("larp/data/7952987A/settings.ini"), larp).unwrap();
    let vodka = String::from("[picture]\n") + &opt("Window mode", "default, borderless, windowed", "display_mode", "default")
        + &opt("Frame generator", "default, dlss, fsr, xess", "frame_generator", "default")
        + "[untested]\n" + &opt("Texture distance, all", "default, 0.5, 1, 2", "tex_lod_scale_global", "default");
    fs::write(root.join("vodka/data/7952987A/settings.ini"), vodka).unwrap();
    let schema = serde_json::json!({"settings": [
        {"key": "resolution", "group": "display", "type": "choice", "values": ["2560x1440", "1920x1080"], "section": "picture"},
        {"key": "language", "group": "display", "type": "choice", "values": ["en", "es"], "section": "picture"},
        {"key": "frame_generator", "group": "upscaling", "type": "choice", "values": ["dlss", "fsr", "xess"], "section": "picture"},
        {"key": "tex_lod_scale_global", "group": "untested", "type": "choice", "values": ["0.5", "1", "2"], "section": "untested"},
        {"key": "ultrawide", "group": "game", "type": "choice", "values": ["auto", "on", "off"], "section": "picture"}]});
    fs::write(root.join("bogdy/data/7952987A/settings.schema.json"), schema.to_string()).unwrap();
    fs::write(root.join("bogdy/data/7952987A/settings.ini"), "[picture]\nlanguage = en\n").unwrap();
    root
}

#[cfg(test)]
#[test]
fn one_change_is_written_in_every_engines_file_in_its_own_words() {
    let _turn = WISH_TURN.lock().unwrap_or_else(|e| e.into_inner());
    let root = four_engines("fan");
    let v = |e: &str, k: &str| settings_values(&root, e).get(k).cloned().unwrap_or_default();
    // Vodka's page: its own options and what it takes from Larp's file at its start, nothing else.
    settings_engine_ask("vodka");
    let keys: Vec<String> = larp_settings(&root).into_iter().map(|s| s.key).collect();
    assert!(keys.contains(&"display_mode".to_string()) && keys.contains(&"resolution".to_string()) && keys.contains(&"ultrawide_interface".to_string()), "{keys:?}");
    assert!(!keys.contains(&"exposure".to_string()) && !keys.contains(&"texture_distance_all".to_string()), "{keys:?}");
    // Intel's generator chosen under Vodka: Larp, VIctory Bogdy and Mandy (its word `xefg`) take it.
    set_larp_setting(&root, "frame_generator", "xess").unwrap();
    assert_eq!([v("vodka", "frame_generator"), v("larp", "frame_generator"), v("bogdy", "frame_generator"), v("mandy", "frame_generator")], ["xess", "xess", "xess", "xefg"]);
    assert!(fs::read_to_string(root.join("mandy/data/7952987A/settings.ini")).unwrap().contains("frame_generator = xefg"));
    // A renamed option: under each engine's key.
    set_larp_setting(&root, "tex_lod_scale_global", "2").unwrap();
    assert_eq!([v("larp", "texture_distance_all"), v("bogdy", "tex_lod_scale_global"), v("mandy", "texture_distance_all")], ["2", "2", "2"]);
    // Larp's resolution changed from Vodka's page: Larp's file, then the others that list the value.
    set_larp_setting(&root, "resolution", "2560x1440").unwrap();
    assert_eq!([v("larp", "resolution"), v("bogdy", "resolution"), v("mandy", "resolution")], ["2560x1440", "2560x1440", "2560x1440"]);
    assert!(!fs::read_to_string(root.join("vodka/data/7952987A/settings.ini")).unwrap().contains("resolution"));
    // `default` goes between Larp and Vodka only; the others keep theirs.
    settings_engine_ask("larp");
    set_larp_setting(&root, "frame_generator", "default").unwrap();
    assert_eq!([v("larp", "frame_generator"), v("vodka", "frame_generator"), v("bogdy", "frame_generator"), v("mandy", "frame_generator")], ["default", "default", "xess", "xefg"]);
    // The game's language is not VIctory Bogdy's menus' language; Mandy takes it.
    set_larp_setting(&root, "language", "es").unwrap();
    assert_eq!([v("bogdy", "language"), v("mandy", "language")], ["en", "es"]);
    // Larp's ultrawide interface is not VIctory Bogdy's ultrawide; Vodka still takes Larp's at its start.
    set_larp_setting(&root, "ultrawide_interface", "on").unwrap();
    assert_eq!(v("bogdy", "ultrawide"), "default");
    assert!(vodka_passed(&root).contains(&("LARP_ULTRAWIDE", "1".to_string())));
    // A value an engine does not list is left alone there: VIctory Bogdy and Vodka have no `mvfg`, Mandy has.
    set_larp_setting(&root, "frame_generator", "mvfg").unwrap();
    assert_eq!([v("vodka", "frame_generator"), v("bogdy", "frame_generator"), v("mandy", "frame_generator")], ["default", "xess", "mvfg"]);
    // Switching engine shows the same value.
    settings_engine_ask("mandy");
    assert_eq!(larp_settings(&root).iter().find(|s| s.key == "language").map(|s| s.value.clone()).as_deref(), Some("es"));
    settings_engine_ask("");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(test)]
#[test]
fn the_engines_join_once_and_nothing_the_player_chose_is_lost() {
    let _turn = WISH_TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Before: the list of both had shared Larp's and Vodka's values (its note there), the others never.
    let root = four_engines("join");
    let v = |e: &str, k: &str| settings_values(&root, e).get(k).cloned().unwrap_or_default();
    fs::create_dir_all(store_dir(&root)).unwrap();
    fs::write(store_dir(&root).join("settings_shared.txt"), "larp \n").unwrap();
    settings_engine_ask("larp");
    let joined = settings_join(&root);
    // VIctory Bogdy holds a choice of the player's (its language): it keeps everything. Mandy, untouched, takes Larp's.
    let took = |e: &str| joined.iter().find(|(x, _)| *x == e).map(|(_, k)| k.clone());
    assert_eq!(took("bogdy"), Some(vec![]));
    assert_eq!(took("mandy").map(|mut k| { k.sort(); k }), Some(vec!["exposure".to_string(), "frame_generator".into(), "language".into(), "resolution".into()]));
    assert_eq!((took("larp"), took("vodka")), (None, None));
    assert_eq!([v("mandy", "resolution"), v("mandy", "language"), v("mandy", "exposure"), v("mandy", "frame_generator")], ["1920x1080", "fr", "+0.5", "fsr"]);
    assert_eq!([v("bogdy", "language"), v("bogdy", "resolution"), v("vodka", "frame_generator")], ["en", "default", "default"]);
    let note = fs::read_to_string(store_dir(&root).join("settings_sync.txt")).unwrap();
    assert_eq!(note.split_whitespace().collect::<Vec<_>>(), ["larp", "vodka", "bogdy", "mandy"]);
    // Once only.
    set_engine_setting(&root, "mandy", "resolution", "default").unwrap();
    assert!(settings_join(&root).is_empty());
    assert_eq!(v("mandy", "resolution"), "default");
    let _ = fs::remove_dir_all(&root);

    // A first start of this version with no note at all: the most set-up engine is the reference; a new Vodka takes its values.
    let root = four_engines("first");
    let v = |e: &str, k: &str| settings_values(&root, e).get(k).cloned().unwrap_or_default();
    fs::remove_dir_all(root.join("bogdy")).unwrap();
    fs::remove_dir_all(root.join("mandy")).unwrap();
    settings_engine_ask("vodka");
    let joined = settings_join(&root);
    assert_eq!(joined.iter().map(|(e, _)| *e).collect::<Vec<_>>(), ["larp", "vodka"]);
    assert_eq!(joined[1].1, ["frame_generator"]);
    assert_eq!(v("vodka", "frame_generator"), "fsr");
    assert!(root.join("vodka/data/7952987A/settings.ini.avant_partage").is_file());
    settings_engine_ask("");
    let _ = fs::remove_dir_all(&root);
}

/// A real settings file (`CTA_TEST_SETTINGS_INI=<file>`): every option has
/// its label, its values with `default` first, and its own value among them.
#[cfg(test)]
#[test]
#[ignore]
fn a_real_settings_file_is_read_whole() {
    let text = fs::read_to_string(std::env::var("CTA_TEST_SETTINGS_INI").unwrap()).unwrap();
    let all = parse_larp_settings(&text);
    let odd: Vec<_> = all.iter().filter(|s| s.label.is_empty() || s.values.first().map(String::as_str) != Some("default") || !s.values.contains(&s.value) || s.when.is_empty()).map(|s| s.key.clone()).collect();
    println!("{} options, {} in picture, odd: {odd:?}", all.len(), all.iter().filter(|s| s.section == "picture").count());
    assert!(all.len() > 20 && odd.is_empty());
}

/// Two real settings files (`CTA_TEST_SETTINGS_LARP`, `CTA_TEST_SETTINGS_VODKA`): each line of the
/// table of renamed options names, in both files that hold it, an option of the same label; and no option of the same label and values is left out of the table.
#[cfg(test)]
#[test]
#[ignore]
fn two_real_settings_files_agree_with_the_table_of_renamed_options() {
    let read = |v: &str| parse_larp_settings(&fs::read_to_string(std::env::var(v).unwrap()).unwrap());
    let (l, v) = (read("CTA_TEST_SETTINGS_LARP"), read("CTA_TEST_SETTINGS_VODKA"));
    let mut both = 0;
    for row in crate::settings_sync::RENAMED {
        if let (Some(a), Some(b)) = (l.iter().find(|s| s.key == row[0]), v.iter().find(|s| s.key == row[1])) {
            // The same words, one of them saying the unit (`HDR peak brightness (nits)`).
            assert!(a.label.starts_with(&b.label) || b.label.starts_with(&a.label), "{row:?}: {} / {}", a.label, b.label);
            both += 1;
        }
    }
    let missed: Vec<_> = l.iter().filter(|s| !v.iter().any(|t| t.key == s.key)).filter(|s| v.iter().any(|t| t.label == s.label && t.values == s.values && !l.iter().any(|m| m.key == t.key))).filter(|s| crate::settings_sync::key_in("larp", &s.key, "vodka").is_none_or(|k| k == s.key)).map(|s| s.key.clone()).collect();
    println!("{both} renamed options in both files; left out of the table: {missed:?}");
    assert!(missed.is_empty());
}

#[cfg(test)]
#[test]
fn an_option_is_shared_with_the_engines_whose_list_has_it_under_their_key() {
    let keys: Vec<String> = ["resolution", "texture_distance_all", "pad_a", "language", "trainer"].iter().map(|k| k.to_string()).collect();
    let others = vec![("vodka", vec!["resolution".to_string(), "tex_lod_scale_global".to_string(), "pad_a".to_string()]),
        ("bogdy", vec!["language".to_string(), "tex_lod_scale_global".to_string()]), ("mandy", vec!["resolution".to_string(), "language".to_string()])];
    let got = shared_of("larp", &keys, &others);
    // Same key, a renamed key, a pad key never carried, VIctory Bogdy's own `language`, an option no other engine has.
    assert_eq!(got["resolution"], ["larp", "vodka", "mandy"]);
    assert_eq!(got["texture_distance_all"], ["larp", "vodka", "bogdy"]);
    assert_eq!(got["pad_a"], ["larp"]);
    assert_eq!(got["language"], ["larp", "mandy"]);
    assert_eq!(got["trainer"], ["larp"]);
}

#[cfg(test)]
#[test]
fn vodka_alone_keeps_what_it_takes_at_its_start_in_the_launchers_own_file() {
    let root = std::env::temp_dir().join(format!("cta-vodka-alone-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("vodka/bin")).unwrap();
    fs::create_dir_all(root.join("vodka/data/7952987A")).unwrap();
    fs::write(root.join("vodka/bin/vodka.exe"), b"v").unwrap();
    let own = "[picture]\n; Window mode. How the window is shown.\n; Values: default, borderless, windowed. Takes effect at the next start.\ndisplay_mode = default\n";
    fs::write(root.join("vodka/data/7952987A/settings.ini"), own).unwrap();
    // No Larp on this PC: the resolution and the rest are listed all the same, from the launcher's own file.
    let keys: Vec<String> = engine_list(&root, "vodka").into_iter().map(|s| s.key).collect();
    for k in ["resolution", "ultrawide_interface", "hdr_paper_white", "weather_fix"] {
        assert!(keys.contains(&k.to_string()), "{k} in {keys:?}");
    }
    assert!(vodka_passed(&root).is_empty());
    // A change goes to that file, never to Vodka's own, and is passed at the next start.
    assert_eq!(holder(&root, "vodka", "resolution"), VODKA_KEPT);
    set_engine_setting(&root, holder(&root, "vodka", "resolution"), "resolution", "2560x1440").unwrap();
    assert_eq!(vodka_passed(&root), [("LARP_RESOLUTION", "2560x1440".to_string())]);
    assert!(!fs::read_to_string(root.join("vodka/data/7952987A/settings.ini")).unwrap().contains("resolution"));
    assert_eq!(engine_list(&root, "vodka").into_iter().find(|s| s.key == "resolution").map(|s| s.value).as_deref(), Some("2560x1440"));
    // What its own launcher was set to comes with an import: what the list holds, nothing else.
    let theirs = [("resolution".to_string(), "1920x1080".to_string()), ("ultrawide_interface".to_string(), "on".to_string()), ("resolution".to_string(), "12x7".to_string())];
    assert_eq!(vodka_take_passed(&root, &theirs), 2);
    assert_eq!(vodka_passed(&root), [("LARP_RESOLUTION", "1920x1080".to_string()), ("LARP_ULTRAWIDE", "1".to_string())]);
    // With Larp installed its file is the one: the launcher's own is left alone, an import writes nothing.
    fs::create_dir_all(root.join("larp/bin")).unwrap();
    fs::create_dir_all(root.join("larp/data/7952987A")).unwrap();
    fs::write(root.join("larp/bin/larp.exe"), b"l").unwrap();
    fs::write(root.join("larp/data/7952987A/settings.ini"), "[picture]\n; Resolution. Output size.\n; Values: default, 3840x2160, 2560x1440. Takes effect at the next start.\nresolution = 3840x2160\n").unwrap();
    assert_eq!(holder(&root, "vodka", "resolution"), "larp");
    assert_eq!(vodka_take_passed(&root, &theirs), 0);
    assert_eq!(vodka_passed(&root), [("LARP_RESOLUTION", "3840x2160".to_string())]);
    // The other way, Larp alone: its window mode, which it takes at its start, is listed and passed too.
    fs::remove_dir_all(root.join("vodka")).unwrap();
    assert!(engine_list(&root, "larp").iter().any(|s| s.key == "display_mode") && larp_passed(&root).is_empty());
    assert_eq!(holder(&root, "larp", "display_mode"), LARP_KEPT);
    set_engine_setting(&root, LARP_KEPT, "display_mode", "windowed").unwrap();
    assert_eq!(larp_passed(&root), [("LARP_DISPLAY_MODE", "windowed".to_string())]);
    assert!(!fs::read_to_string(root.join("larp/data/7952987A/settings.ini")).unwrap().contains("display_mode"));
    let _ = fs::remove_dir_all(&root);
}
