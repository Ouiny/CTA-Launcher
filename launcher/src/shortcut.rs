//! A shortcut to the launcher on the player's Desktop and in the Start menu, made when asked.
//!
//! Windows' own shell object writes the `.lnk` (through a hidden PowerShell, as the file pickers do): the
//! target is this exe where it is, started in its folder, with its own icon. Making it again replaces it,
//! so a launcher that was moved is repaired the same way.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const NAME: &str = "Claude Theft Auto.lnk";

/// Everything the script uses comes through the environment, never written into it.
const SCRIPT: &str = "$ErrorActionPreference='Stop'; \
    if($env:CTA_TO){$dirs=@($env:CTA_TO)}else{$dirs=@([Environment]::GetFolderPath('Desktop'),[Environment]::GetFolderPath('Programs'))}; \
    $s=New-Object -ComObject WScript.Shell; \
    foreach($d in $dirs){ if(-not $d){continue}; \
      $l=$s.CreateShortcut((Join-Path $d $env:CTA_NAME)); $l.TargetPath=$env:CTA_EXE; $l.WorkingDirectory=$env:CTA_DIR; \
      $l.IconLocation=$env:CTA_EXE+',0'; $l.Description='Claude Theft Auto'; $l.Save(); [Console]::Out.WriteLine($l.FullName) }";

/// Makes the shortcut to `exe` in `to`, or on the Desktop and in the Start menu when none is told.
/// The shortcuts written.
pub fn make(exe: &Path, to: Option<&Path>) -> Result<Vec<PathBuf>, String> {
    let dir = exe.parent().filter(|_| exe.is_file()).ok_or("Le launcher est introuvable à son emplacement.")?;
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]).env("CTA_EXE", exe).env("CTA_DIR", dir).env("CTA_NAME", NAME).env_remove("CTA_TO").creation_flags(CREATE_NO_WINDOW);
    if let Some(to) = to {
        cmd.env("CTA_TO", to);
    }
    let out = cmd.output().map_err(|e| format!("Raccourci impossible : {e}"))?;
    let made: Vec<PathBuf> = String::from_utf8_lossy(&out.stdout).lines().map(|l| PathBuf::from(l.trim())).filter(|p| p.is_file()).collect();
    if !out.status.success() || made.is_empty() {
        return Err("Le raccourci n'a pas pu être créé.".to_string());
    }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Really made by Windows, in a folder of the test: run by hand (`--ignored`), since it starts PowerShell.
    #[test]
    #[ignore]
    fn a_shortcut_is_written_where_told() {
        let d = std::env::temp_dir().join(format!("cta-shortcut-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let exe = d.join("Claude Theft Auto Launcher.exe");
        fs::write(&exe, b"MZ").unwrap();
        let made = make(&exe, Some(&d)).unwrap();
        assert_eq!(made, [d.join(NAME)]);
        let lnk = fs::read(&made[0]).unwrap();
        let wide: Vec<u8> = "Claude Theft Auto Launcher.exe".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert!(lnk.windows(wide.len()).any(|w| w == wide) || lnk.windows(30).any(|w| w == b"Claude Theft Auto Launcher.exe"));
        // Made again: replaced, not refused.
        assert!(make(&exe, Some(&d)).is_ok());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn no_shortcut_to_a_launcher_that_is_not_there() {
        assert!(make(Path::new("C:\\nowhere\\none.exe"), Some(&std::env::temp_dir())).is_err());
        assert!(SCRIPT.contains("$env:CTA_EXE") && !SCRIPT.contains("Users"));
    }
}
