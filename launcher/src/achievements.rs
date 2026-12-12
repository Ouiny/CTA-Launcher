//! The game's achievements as our engine keeps them on this PC
//! (`LARP_ACHIEVEMENTS=1`): `achievements.txt` beside the saves, one line
//! per achievement, `id <tab> percent <tab> when (Unix seconds)`.

use serde::Serialize;
use std::path::Path;

/// One achievement: how far it is and when it got there.
#[derive(Debug, PartialEq, Serialize)]
pub struct Achievement {
    pub id: String,
    pub percent: u32,
    /// Milliseconds since 1970, 0 when the file does not say.
    pub at: u64,
}

fn parse(text: &str) -> Vec<Achievement> {
    let mut all: Vec<Achievement> = text
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let id = parts.next()?.trim();
            let percent: u32 = parts.next()?.trim().parse().ok()?;
            let at: u64 = parts.next().and_then(|a| a.trim().parse().ok()).unwrap_or(0);
            (!id.is_empty() && !id.starts_with('#')).then(|| Achievement { id: id.to_string(), percent: percent.min(100), at: at.saturating_mul(1000) })
        })
        .collect();
    // The last reached first.
    all.sort_by(|a, b| b.at.cmp(&a.at).then(a.id.cmp(&b.id)));
    all
}

/// What the engine has kept, the last reached first; none without the file.
pub fn list(root: &Path) -> Vec<Achievement> {
    std::fs::read_to_string(crate::saves::title_dir(root).join("achievements.txt")).map(|t| parse(&t)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engines_file_is_read_last_first() {
        let all = parse("# id\tpercent\twhen (Unix seconds)\n7\t100\t30\n12\t50\t40\nbad line\n3\t250\n");
        let got: Vec<(&str, u32, u64)> = all.iter().map(|a| (a.id.as_str(), a.percent, a.at)).collect();
        assert_eq!(got, [("12", 50, 40_000), ("7", 100, 30_000), ("3", 100, 0)]);
    }
}
