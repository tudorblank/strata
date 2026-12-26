use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

// Which files are different, and what they were like before. What that means for each piece of code is in compare.rs

pub type Texts = BTreeMap<String, String>; // a file's path, and what's in it

// what to compare with
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub enum Since {
    #[default]
    Commit, // the last one. Nothing changed since then? Then what that one changed
    Main,   // where this branch left the main one
    Looked, // the last time you said "I've seen it all"
    At(String, String), // a commit, a branch or a tag, and what to call it
}

#[derive(Default)]
pub struct Changes {
    pub since: String,          // in words, behind "Changed"
    pub commit: Option<String>, // the one we compare with
    pub files: Vec<Changed>,
    pub hidden: Vec<String>, // files that are different and still there, but not on the map: broken, or nothing leads to them
    pub trouble: String, // why it isn't what you asked for
}

// `before` and `now`: its path. None: it wasn't there, or it isn't anymore. `text`: what was in it
#[derive(Debug, PartialEq)]
pub struct Changed { pub before: Option<String>, pub now: Option<String>, pub text: String }

// a commit, a branch or a tag you can choose
#[derive(Clone, PartialEq, Debug)]
pub struct Past { pub rev: String, pub name: String, pub when: u64, pub title: String }

impl Changes {
    pub fn read(root: &Path, since: &Since, texts: &Texts) -> Self {
        let Some(head) = commit(root, "HEAD") else {
            let words = if git(root, &["rev-parse", "--git-dir"]).is_some() { "(there’s no commit yet to compare with)" } else { "(there’s no git here to compare with)" };
            return Self { since: words.into(), ..Self::default() }
        };
        let mut trouble = String::new();
        match since {
            Since::Main => match main(root) {
                Some((name, base)) => return Self { since: format!("since {name}"), trouble, commit: Some(base.clone()), ..different(root, &base, texts) },
                None => trouble = "There’s no main branch to compare with, or nothing here that it doesn’t have. So this is since the last commit.".into(),
            },
            Since::At(rev, name) => match commit(root, rev) {
                Some(base) => return Self { since: format!("since “{name}”"), trouble, commit: Some(base.clone()), ..different(root, &base, texts) },
                None => trouble = format!("There’s no “{name}” in this project’s git. So this is since the last commit."),
            },
            Since::Commit | Since::Looked => {}
        }
        let found = different(root, &head, texts);
        let before = if found.files.is_empty() && found.hidden.is_empty() { commit(root, "HEAD~1") } else { None };
        let Some(before) = before else { return Self { since: "since the last commit".into(), commit: Some(head), trouble, ..found } };
        let title = git(root, &["log", "-1", "--format=%s"]).unwrap_or_default();
        Self { since: format!("in the last commit: {}", title.trim()), trouble, commit: Some(before.clone()), ..different(root, &before, texts) }
    }

    // compared with a copy, and not with git
    pub fn from(root: &Path, old: &Texts, texts: &Texts) -> Self {
        let (hidden, mut left): (Vec<&String>, Vec<&String>) = old.keys().filter(|path| !texts.contains_key(*path)).partition(|path| root.join(path).is_file());
        let mut files = Vec::new();
        for (path, text) in texts {
            match old.get(path) {
                Some(was) if was == text => {}
                Some(was) => files.push(Changed { before: Some(path.clone()), now: Some(path.clone()), text: was.clone() }),
                // the same text under another name
                None => {
                    let was = left.iter().position(|p| old[*p] == *text).map(|at| left.remove(at).clone());
                    files.push(Changed { before: was.clone(), now: Some(path.clone()), text: if was.is_some() { text.clone() } else { String::new() } });
                }
            }
        }
        files.extend(left.into_iter().map(|path| Changed { before: Some(path.clone()), now: None, text: old[path].clone() }));
        Self { since: "since you last looked".into(), files, hidden: hidden.into_iter().cloned().collect(), ..Self::default() }
    }
}

// the commit the files are exactly at. None: something changed since then, or there's no git
pub fn clean(root: &Path, texts: &Texts) -> Option<String> { commit(root, "HEAD").filter(|head| { let found = different(root, head, texts); found.files.is_empty() && found.hidden.is_empty() }) }

// where this branch left the main one, and what that is called. With several to choose from: the closest
pub fn main(root: &Path) -> Option<(String, String)> {
    let remote = git(root, &["symbolic-ref", "--quiet", "--short", "refs/remotes/origin/HEAD"]).map(|name| name.trim().to_string());
    let names = ["main", "master"].map(String::from).into_iter().chain(remote).chain(["origin/main", "origin/master"].map(String::from));
    names.filter_map(|name| {
        let base = git(root, &["merge-base", "HEAD", &name])?.trim().to_string();
        let far: usize = git(root, &["rev-list", "--count", &format!("{base}..HEAD")])?.trim().parse().ok()?;
        Some((far, name, base))
    }).filter(|it| it.0 > 0).min_by_key(|it| it.0).map(|(_, name, base)| (name, base))
}

// what you can choose from: branches and tags, then the commits, newest first
pub fn past(root: &Path) -> Vec<Past> {
    let mut seen = HashSet::new();
    let refs = git(root, &["for-each-ref", "--sort=-creatordate", "--count=2000", "--format=%(refname:short)%00%(creatordate:unix)%00%(subject)%00%(symref)", "refs/heads", "refs/tags", "refs/remotes"]).unwrap_or_default();
    let commits = git(root, &["log", "-n", "5000", "--format=%H%x00%ct%x00%s"]).unwrap_or_default();
    let one = |line: &str, commit: bool| {
        let mut parts = line.split('\0');
        let (rev, when, title) = (parts.next()?.to_string(), parts.next()?.parse().unwrap_or(0), parts.next().unwrap_or_default().to_string());
        Some(Past { name: if commit { rev.chars().take(8).collect() } else { rev.clone() }, rev, when, title })
    };
    // origin/HEAD is only another name for one that's in the list
    refs.lines().filter(|l| l.ends_with('\0')).filter_map(|l| one(l, false)).chain(commits.lines().filter_map(|l| one(l, true))).filter(|p| seen.insert(p.rev.clone())).collect()
}

// the commit the project is at
pub fn head(root: &Path) -> Option<String> { commit(root, "HEAD") }

fn commit(root: &Path, rev: &str) -> Option<String> {
    git(root, &["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{rev}^{{commit}}")]).map(|hash| hash.trim().to_string()).filter(|hash| !hash.is_empty())
}

// every file of the map that's not the same as in that commit
fn different(root: &Path, commit: &str, texts: &Texts) -> Changes {
    // autoRefreshIndex: or else git writes down in the project what it found out
    let list = git(root, &["-c", "diff.autoRefreshIndex=false", "diff", "--relative", "--name-status", "-z", "-M", "--no-ext-diff", "--end-of-options", commit, "--", "*.rs"]).unwrap_or_default();
    let mut pairs = names(&list);
    let new = git(root, &["ls-files", "-z", "--others", "--exclude-standard", "--", "*.rs"]).unwrap_or_default();
    pairs.extend(new.split('\0').filter(|path| !path.is_empty()).map(|path| (None, Some(path.to_string()))));
    let newer: HashSet<&String> = texts.iter().filter(|(path, text)| std::fs::read(root.join(path)).ok().as_deref() != Some(text.as_bytes())).map(|it| it.0).collect();
    pairs = as_on_the_map(pairs, &newer, texts);
    let paths: Vec<&str> = pairs.iter().filter_map(|p| p.0.as_deref()).collect();
    let mut old = contents(root, commit, &paths);
    let mut hidden = Vec::new();
    let files = pairs.into_iter().filter_map(|(before, now)| {
        let (before, text) = match before {
            Some(path) => match old.remove(&path) { Some(text) => (Some(path), text), None if newer.contains(&path) => (None, String::new()), None => return None },
            None => (None, String::new()),
        };
        if let Some(path) = now.as_ref().filter(|path| !texts.contains_key(*path)) { hidden.push(path.clone()); return None }
        // only saved again, or with other line ends
        if before == now && now.as_ref().is_some_and(|path| texts[path].lines().eq(text.lines())) { return None }
        Some(Changed { before, now, text })
    }).collect();
    Changes { files, hidden, ..Changes::default() }
}

// The files can be newer than the map: you saved, and nobody clicked yet. Git tells about the files, but the map is what you see
fn as_on_the_map(pairs: Vec<Pair>, newer: &HashSet<&String>, texts: &Texts) -> Vec<Pair> {
    if newer.is_empty() { return pairs }
    let is_newer = |path: &Option<String>| path.as_ref().is_some_and(|p| newer.contains(p));
    let mut out = Vec::new();
    for (before, now) in pairs {
        if !is_newer(&before) && !is_newer(&now) { out.push((before, now)); continue }
        if before == now { continue }
        // it got another name: each name on its own
        if before.as_ref().is_some_and(|p| !texts.contains_key(p)) { out.push((before, None)); }
        if now.is_some() && !is_newer(&now) { out.push((None, now)); }
    }
    out.extend(newer.iter().map(|path| (Some(path.to_string()), Some(path.to_string()))));
    out
}

type Pair = (Option<String>, Option<String>); // what a file was called, and what it's called now

// M, a file. R87, its old name, its new name
fn names(list: &str) -> Vec<Pair> {
    let mut words = list.split('\0').filter(|w| !w.is_empty()).map(String::from);
    let mut out = Vec::new();
    while let (Some(how), Some(path)) = (words.next(), words.next()) {
        out.push(match how.as_bytes().first() {
            Some(b'A') => (None, Some(path)),
            Some(b'D') => (Some(path), None),
            Some(b'R') => (Some(path), words.next()),
            Some(b'C') => (None, words.next()),
            _ => (Some(path.clone()), Some(path)),
        });
    }
    out
}

// what was in these files. One git for all of them: starting it 700 times takes seconds
pub fn contents(root: &Path, commit: &str, paths: &[&str]) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let paths: Vec<&str> = paths.iter().copied().filter(|p| !p.contains('\n')).collect();
    if paths.is_empty() { return found }
    let mut run = Command::new("git");
    run.arg("-C").arg(root).args(["cat-file", "--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let Ok(mut run) = run.spawn() else { return found };
    let ask: String = paths.iter().map(|path| format!("{commit}:./{path}\n")).collect();
    // on the side: git stops listening while nobody takes what it says
    let writer = run.stdin.take().map(|mut to| std::thread::spawn(move || { let _ = to.write_all(ask.as_bytes()); }));
    let mut said = Vec::new();
    if let Some(mut from) = run.stdout.take() { let _ = from.read_to_end(&mut said); }
    if let Some(writer) = writer { let _ = writer.join(); }
    let _ = run.wait();
    let mut rest = said.as_slice();
    for path in paths {
        // "<hash> blob 120", then 120 bytes and a new line. Or "<what we asked> missing"
        let Some(end) = rest.iter().position(|&b| b == b'\n') else { break };
        let head = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        if head.ends_with(" missing") || head.ends_with(" ambiguous") { continue }
        let Some(size) = head.rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()) else { break };
        let Some(text) = rest.get(..size) else { break };
        found.insert(path.to_string(), String::from_utf8_lossy(text).into_owned());
        rest = rest.get(size + 1..).unwrap_or_default();
    }
    found
}

// the last commits that wrote these lines (from 1) of this text, newest first: when (seconds since 1970) and what they said
pub fn story(root: &Path, file: &str, text: &str, first: usize, last: usize) -> Vec<(u64, String)> {
    let lines = format!("{first},{last}");
    let text = ask(root, &["blame", "--line-porcelain", "-w", "-M", "--contents", "-", "-L", &lines, "--", file], text).unwrap_or_default();
    let mut found: HashMap<&str, (u64, String)> = HashMap::new();
    let mut commit = "";
    for line in text.lines().filter(|l| !l.starts_with('\t')) { // a tab: the code itself
        match line.split_once(' ') {
            Some((hash, _)) if hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit()) => commit = hash,
            Some(("committer-time", time)) => found.entry(commit).or_default().0 = time.parse().unwrap_or(0),
            Some(("summary", said)) => found.entry(commit).or_default().1 = said.to_string(),
            _ => {}
        }
    }
    found.retain(|hash, _| hash.bytes().any(|b| b != b'0')); // only zeros: not committed yet
    let mut list: Vec<(u64, String)> = found.into_values().collect();
    list.sort_by(|a, b| b.cmp(a));
    list
}

// this one gets a line for each commit, also when the project is only a part of a bigger one
// it's there while git changes things
pub fn lock(root: &Path) -> Option<PathBuf> { git(root, &["rev-parse", "--git-path", "index.lock"]).map(|path| root.join(path.trim())) }

pub fn diary(root: &Path) -> Option<PathBuf> { git(root, &["rev-parse", "--git-path", "logs/HEAD"]).map(|path| root.join(path.trim())) }

fn git(root: &Path, args: &[&str]) -> Option<String> { ask(root, args, "") }

// `input`: what git reads
fn ask(root: &Path, args: &[&str], input: &str) -> Option<String> {
    let mut run = Command::new("git").arg("-C").arg(root).args(args).env("GIT_OPTIONAL_LOCKS", "0").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let to = run.stdin.take();
    // on the side: it can start to talk before it has read everything
    let done = std::thread::scope(|all| { all.spawn(move || to.map(|mut to| to.write_all(input.as_bytes()))); run.wait_with_output() }).ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_git_says() {
        let some = |t: &str| Some(t.to_string());
        assert_eq!(names("M\0a b.rs\0R087\0old.rs\0new.rs\0D\0gone.rs\0A\0ă.rs\0"), [(some("a b.rs"), some("a b.rs")), (some("old.rs"), some("new.rs")), (some("gone.rs"), None), (None, some("ă.rs"))]);
        assert!(names("").is_empty() && names("M\0").is_empty());
    }

    #[test]
    fn compares_with_a_copy() {
        let texts = |list: &[(&str, &str)]| -> Texts { list.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
        let now = Changes::from(Path::new("nowhere"), &texts(&[("a", "1"), ("b", "2"), ("c", "3"), ("d", "4")]), &texts(&[("a", "1"), ("b", "two"), ("moved", "3"), ("new", "5")]));
        let one = |before: Option<&str>, now: Option<&str>, text: &str| Changed { before: before.map(String::from), now: now.map(String::from), text: text.into() };
        assert_eq!(now.files, [one(Some("b"), Some("b"), "2"), one(Some("c"), Some("moved"), "3"), one(None, Some("new"), ""), one(Some("d"), None, "4")]);
    }

    // a real one, in a folder of its own
    #[test]
    fn asks_git() {
        let root = std::env::temp_dir().join(format!("strata-git-{}", std::process::id()));
        let shop = root.join("my shop");
        std::fs::create_dir_all(&shop).unwrap();
        let run = |args: &[&str]| git(&root, &[&["-c", "user.name=a", "-c", "user.email=a@example.com", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"], args].concat());
        let write = |name: &str, text: &str| std::fs::write(shop.join(name), text).unwrap();
        let read = |since: &Since| {
            let texts: Texts = std::fs::read_dir(&shop).unwrap().flatten().map(|f| (f.file_name().into_string().unwrap(), std::fs::read_to_string(f.path()).unwrap())).collect();
            let found = Changes::read(&shop, since, &texts);
            (found.since, found.files.into_iter().map(|f| (f.before.unwrap_or_default(), f.now.unwrap_or_default(), f.text)).collect::<Vec<_>>(), found.trouble)
        };
        let file = |before: &str, now: &str, text: &str| (before.to_string(), now.to_string(), text.to_string());
        if run(&["init", "-q", "-b", "main", "."]).is_none() { return } // no git on this computer
        assert_eq!(read(&Since::Commit).0, "(there’s no commit yet to compare with)");
        write("a.rs", "fn a() {}\n");
        write("ă b.rs", "fn b() {}\n");
        run(&["add", "."]);
        run(&["commit", "-qm", "one"]);
        assert_eq!(read(&Since::Commit), ("since the last commit".into(), vec![], String::new())); // the first one: nothing before it
        write("a.rs", "fn a() { b() }\n");
        write("c.rs", "fn c() {}\n");
        let now = vec![file("a.rs", "a.rs", "fn a() {}\n"), file("", "c.rs", "")];
        assert_eq!(read(&Since::Commit), ("since the last commit".into(), now.clone(), String::new()));
        assert!(!read(&Since::Main).2.is_empty()); // this is main
        run(&["checkout", "-qb", "more"]);
        run(&["add", "."]);
        run(&["commit", "-qm", "two"]);
        assert_eq!(read(&Since::Commit).0, "in the last commit: two");
        assert_eq!(read(&Since::Main), ("since main".into(), now.clone(), String::new()));
        std::fs::remove_file(shop.join("ă b.rs")).unwrap();
        assert_eq!(read(&Since::Commit).1, [file("ă b.rs", "", "fn b() {}\n")]);
        assert_eq!(read(&Since::At("HEAD~1".into(), "one".into())).1.len(), 3);
        assert_eq!(read(&Since::At("--help".into(), "x".into())).0, "since the last commit");
        assert_eq!(past(&shop).iter().map(|p| p.title.as_str()).collect::<Vec<_>>().len(), 4); // two branches, two commits

        // the map can be older than the files: what's on the map counts, and not what was saved after it
        let old: Texts = [("a.rs", "fn a() { b() }\n"), ("b.rs", "fn b() {}\n"), ("c.rs", "fn c() {}\n")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let files = || Changes::read(&shop, &Since::At("HEAD".into(), "now".into()), &old).files;
        write("b.rs", "fn b() {}\n");
        let before = files();
        assert_eq!(before.len(), 2, "{before:?}"); // b.rs is new, and the other one with b gone
        write("a.rs", "fn other() {}\n");
        write("late.rs", "fn late() {}\n");
        std::fs::remove_file(shop.join("c.rs")).unwrap();
        let after = files();
        assert_eq!(after.len(), 2, "{after:?}");
        assert!(after.iter().all(|f| before.contains(f)));
        assert_eq!(clean(&shop, &old), None);
        assert_eq!(story(&shop, "a.rs", "\n\nfn a() { b() }\n", 3, 3).iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), ["two"]);
        for name in ["b.rs", "late.rs"] { std::fs::remove_file(shop.join(name)).unwrap(); }

        // looking doesn't write anything, not even when a file was only saved again
        write("a.rs", "fn a() { b() }\n");
        let index = std::fs::read(root.join(".git/index")).unwrap();
        read(&Since::Commit);
        assert_eq!(std::fs::read(root.join(".git/index")).unwrap(), index);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
