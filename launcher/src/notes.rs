//! What an engine's releases say they changed, for the player to tell whether an update is worth it:
//! the releases newer than the one installed, the newest first, each with its date and its author's text.
//!
//! - Larp: the list its update check reads already holds each release's text; it is kept as it comes
//!   ([`keep`]) and nothing more is asked of its server, whose robots.txt closes `/api/`.
//! - Mandy: its releases on GitHub, the second address of its own update check.
//! - Vodka: the list its update check asks for; its repository is closed, which is then said.
//! - VIctory Bogdy and EngineHook: none. The first one's catalogue only describes files, the second
//!   one's server closes the paths that would give the texts.
//!
//! `{"cmd":"engine_notes","engine","source"}` → `{"type":"engine_notes","engine","have","list":[{"tag",
//! "date","text"}],"mine":bool,"more":bool,"none":bool,"error"}`. `mine`: nothing newer, the list is the
//! installed release alone; `more`: older ones were left out.

use crate::{backend, mandy, vodka};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

/// The most releases told at once, and the most characters of each.
const MOST: usize = 12;
const LONGEST: usize = 20_000;

/// A release: its tag, its day (`2027-01-01`, empty when not given), whether it is a test version,
/// its text, the names of its files.
#[derive(Debug, Clone, PartialEq)]
struct Release {
    tag: String,
    date: String,
    test: bool,
    text: String,
    files: Vec<String>,
}

/// The lists the update checks read, by repository.
static KEPT: Mutex<Vec<(String, Vec<Release>)>> = Mutex::new(Vec::new());

/// A list of releases as Forgejo and GitHub give it, drafts left out.
fn read(all: &[Value]) -> Vec<Release> {
    let day = |r: &Value| {
        let d: String = r["published_at"].as_str().unwrap_or("").chars().take(10).collect();
        if d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }) { d } else { String::new() }
    };
    let one = |r: &Value| {
        let tag = r["tag_name"].as_str().filter(|t| t.len() <= 60 && t.bytes().any(|b| b.is_ascii_digit()))?;
        let files = r["assets"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect()).unwrap_or_default();
        Some(Release { tag: tag.to_string(), date: day(r), test: r["prerelease"] == true, text: shortened(r["body"].as_str().unwrap_or("")), files })
    };
    all.iter().filter(|r| r["draft"] != true).filter_map(one).collect()
}

/// A text of reasonable length: past [`LONGEST`] it is cut at the end of a line and says so with an ellipsis.
fn shortened(text: &str) -> String {
    match text.char_indices().nth(LONGEST) {
        None => text.trim().to_string(),
        Some((at, _)) => {
            let cut = &text[..at];
            format!("{}\n\n…", cut.rfind('\n').map_or(cut, |n| &cut[..n]).trim())
        }
    }
}

/// Keeps what an update check of `repo` just read.
pub(crate) fn keep(repo: &str, all: &[Value]) {
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|k| k.0 != repo);
    kept.push((repo.to_string(), read(all)));
}

fn kept(repo: &str) -> Option<Vec<Release>> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|k| k.0 == repo).map(|k| k.1.clone())
}

/// A tag as something to compare: its version's numbers, then a test version before the finished one,
/// a build or a fix made after it behind (`v1.4-rc.2` < `v1.4` = `1.4.0` < `city-1.4-1` < `city-1.4-2`).
fn order(tag: &str) -> (Vec<u32>, u8, Vec<u32>) {
    let numbers = |s: &str| s.split(|c: char| !c.is_ascii_digit()).filter(|n| !n.is_empty()).map(|n| n.parse().unwrap_or(u32::MAX)).collect::<Vec<u32>>();
    let v = backend::tag_version(tag);
    let (base, rest) = v.split_once('-').unwrap_or((v, ""));
    let mut base = numbers(base);
    while base.last() == Some(&0) {
        base.pop();
    }
    let low = rest.to_ascii_lowercase();
    let class = if rest.is_empty() {
        1
    } else if low.contains("fix") || !low.bytes().any(|b| b.is_ascii_alphabetic()) {
        2
    } else {
        0
    };
    (base, class, numbers(rest))
}

/// The releases over `have`, the newest first. With nothing newer, the installed one alone (`mine`);
/// with `have` unknown, the newest alone. `tests`: the test versions count too.
fn since(all: Vec<Release>, have: &str, tests: bool) -> Value {
    let mut all: Vec<Release> = all.into_iter().filter(|r| tests || !r.test || r.tag == have).collect();
    all.sort_by_key(|r| std::cmp::Reverse(order(&r.tag)));
    let known = have.bytes().any(|b| b.is_ascii_digit());
    let (mut list, mut mine) = (all.clone(), false);
    if known {
        let at = order(have);
        list.retain(|r| order(&r.tag) > at);
        if list.is_empty() {
            list = all.into_iter().filter(|r| r.tag == have).collect();
            mine = !list.is_empty();
        }
    }
    let most = if known { MOST } else { 1 };
    let more = known && list.len() > most;
    let list: Vec<Value> = list.into_iter().take(most).map(|r| json!({"tag": r.tag, "date": r.date, "text": r.text})).collect();
    json!({"have": if known { have } else { "" }, "list": list, "mine": mine, "more": more})
}

/// Larp's, in the edition `source` the page asks its updates for. Two editions count their versions
/// apart: with another one installed, the newest alone.
fn larp(root: &Path, source: &str, beta: bool) -> Result<Value, String> {
    let (_, repo, start, ending) = backend::ENGINES.iter().find(|e| e.0 == source).ok_or("Moteur inconnu")?;
    let all = match kept(repo) {
        Some(all) => all,
        // No check since the start, or it failed: the check itself, which keeps what it reads.
        None => {
            let asked = backend::engine_latest(source, beta);
            kept(repo).ok_or_else(|| asked.err().unwrap_or_default())?
        }
    };
    let (from, tag) = backend::engine_installed(root);
    Ok(larp_since(all, if from == source { &tag } else { "" }, start, ending, beta))
}

/// As the update check takes them: of a repository that holds several engines, this one's releases
/// only; the test versions when asked for, or when this archive has no finished version.
fn larp_since(all: Vec<Release>, have: &str, start: &str, ending: &str, beta: bool) -> Value {
    let holds = |r: &Release| r.files.iter().any(|f| f.starts_with(start) && f.ends_with(ending));
    let tests = beta || !all.iter().any(|r| !r.test && holds(r));
    since(all.into_iter().filter(|r| start.is_empty() || holds(r)).collect(), have, tests)
}

fn list_at(url: &str) -> Result<Vec<Release>, String> {
    let text = backend::text_within(url, 4 << 20)?;
    serde_json::from_str::<Vec<Value>>(&text).map(|l| read(&l)).map_err(|_| "Aucune version publiée à cette adresse (ou pas de connexion).".to_string())
}

/// The message for the page. Network, for Mandy and Vodka.
pub fn of(root: &Path, engine: &str, source: &str, beta: bool) -> Value {
    let got = match engine {
        "larp" => larp(root, source, beta),
        "mandy" => list_at(mandy::RELEASES).map(|l| since(l, &mandy::installed(root), false)),
        "vodka" => vodka::releases().map(|l| since(read(&l), &vodka::installed(root), false)),
        _ => Ok(json!({"none": true, "list": []})),
    };
    let mut m = got.unwrap_or_else(|e| json!({"error": e, "list": []}));
    m["type"] = json!("engine_notes");
    m["engine"] = json!(engine);
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(tag: &str, test: bool, files: &[&str]) -> Value {
        json!({"tag_name": tag, "prerelease": test, "published_at": "2027-01-01T01:47:30Z", "body": format!("text of {tag}"), "assets": files.iter().map(|f| json!({"name": f})).collect::<Vec<_>>()})
    }
    fn tags(v: &Value) -> Vec<&str> {
        v["list"].as_array().unwrap().iter().map(|x| x["tag"].as_str().unwrap()).collect()
    }

    #[test]
    fn versions_are_put_in_order_by_their_tags() {
        let up = ["v1.3.1", "v1.4-rc.1", "v1.4-rc.2", "v1.4", "v1.4-hotfix", "v1.4.3", "v1.10"];
        assert!(up.windows(2).all(|w| order(w[0]) < order(w[1])), "{up:?}");
        assert_eq!(order("3.3"), order("v3.3.0"));
        assert!(order("city-1.3.1-4") > order("city-1.3.1-3") && order("city-1.4-1") > order("city-1.3.1-4"));
    }

    #[test]
    fn only_what_is_newer_than_the_installed_version_is_told_newest_first() {
        let all = read(&[r("v2.2.5", false, &[]), r("v2.2.7", false, &[]), r("v2.2.6", false, &[]), r("v2.2.8", true, &[])]);
        let v = since(all.clone(), "v2.2.5", false);
        assert_eq!((tags(&v), v["mine"].clone(), v["more"].clone()), (vec!["v2.2.7", "v2.2.6"], json!(false), json!(false)));
        assert_eq!((v["list"][0]["date"].clone(), v["list"][0]["text"].clone()), (json!("2027-01-01"), json!("text of v2.2.7")));
        assert_eq!(tags(&since(all.clone(), "v2.2.5", true)), ["v2.2.8", "v2.2.7", "v2.2.6"], "the test versions when asked for");
        // Up to date: what the installed version brought. Not in the list: nothing is made up.
        let same = since(all.clone(), "v2.2.7", false);
        assert_eq!((tags(&same), same["mine"].clone()), (vec!["v2.2.7"], json!(true)));
        assert_eq!((tags(&since(all.clone(), "v3.0", false)), since(all.clone(), "v3.0", false)["mine"].clone()), (vec![], json!(false)));
        // No version known: the newest alone, and no version named as installed.
        let none = since(all, "", false);
        assert_eq!((tags(&none), none["have"].clone()), (vec!["v2.2.7"], json!("")));
        let many: Vec<Value> = (1..=20).map(|n| r(&format!("v1.{n}"), false, &[])).collect();
        let v = since(read(&many), "v1.1", false);
        assert_eq!((tags(&v).len(), tags(&v)[0], v["more"].clone()), (MOST, "v1.20", json!(true)));
    }

    #[test]
    fn a_list_is_read_with_care() {
        let all = read(&[json!({"tag_name": "v1", "draft": true}), json!({"tag_name": "latest"}), json!({"body": "x"}), json!({"tag_name": "v2", "published_at": "<b>", "body": null})]);
        assert_eq!(all, [Release { tag: "v2".into(), date: String::new(), test: false, text: String::new(), files: vec![] }]);
        let long = shortened(&"é line\n".repeat(5_000));
        assert!(long.chars().count() <= LONGEST + 3 && long.ends_with("é line\n\n…"), "cut at a line's end");
        assert_eq!(shortened(" a\r\nb \n"), "a\r\nb");
    }

    #[test]
    fn larps_notes_come_from_the_list_its_check_read() {
        let (nv, arc) = ("-windows-FULL.zip", "-windows-arc-FULL.zip");
        let list = [r("v1.4.3", false, &["larp-v1.4.3-windows-FULL.zip"]), r("v1.4.4-rc.1", true, &["a-windows-FULL.zip", "a-windows-arc-FULL.zip"]), r("v1.4", false, &[])];
        keep("test/larp", &list[1..]);
        keep("test/larp", &list);
        let all = kept("test/larp").unwrap();
        assert_eq!((all.len(), kept("test/other")), (3, None));
        assert_eq!(tags(&larp_since(all.clone(), "v1.4", "", nv, false)), ["v1.4.3"]);
        assert_eq!(tags(&larp_since(all.clone(), "v1.4", "", nv, true)), ["v1.4.4-rc.1", "v1.4.3"]);
        assert_eq!(tags(&larp_since(all, "v1.4", "", arc, false)), ["v1.4.4-rc.1", "v1.4.3"], "an edition with test versions only");
        // A repository of two engines: this one's only.
        let ours = read(&[r("cta-4.6.1-2", false, &["cta-engine-4.zip"]), r("city-1.3.1-4", false, &["cta-city-1-amd.zip"]), r("city-1.3.1-3", false, &["cta-city-0-amd.zip"])]);
        assert_eq!(tags(&larp_since(ours, "city-1.3.1-3", "cta-city-", "-amd.zip", false)), ["city-1.3.1-4"]);
    }

    #[test]
    fn an_engine_without_notes_says_so() {
        for e in ["bogdy", "enginehook", "other"] {
            let v = of(Path::new("."), e, "", false);
            assert_eq!((v["type"].as_str(), v["engine"].as_str(), v["none"].clone(), tags(&v).len()), (Some("engine_notes"), Some(e), json!(true), 0));
        }
        assert_eq!(of(Path::new("."), "larp", "nothing", false)["error"], "Moteur inconnu");
    }
}
