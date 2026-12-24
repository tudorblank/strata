use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::process::Command;

// what's different from the last commit. Lines count from 0
#[derive(Default)]
pub struct Changes {
    pub since: String, // in words, for the page
    before: String,    // the commit we compare with
    files: BTreeMap<String, Change>,
    new_files: HashSet<String>,
    deleted: Vec<String>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Change {
    pub old_path: String,
    pub lines: HashSet<usize>, // new or different
    pub removed: Vec<Removed>,
}

// what was there before: right above line `at`. `replaced`: something else came in its place
#[derive(Default, Debug, PartialEq)]
pub struct Removed { pub at: usize, pub replaced: bool, pub text: Vec<String> }

impl Changes {
    // since the last commit. Nothing? Then what the last commit changed. No git: nothing changed
    pub fn read(root: &Path) -> Self {
        let mut now = Self { since: "since the last commit".into(), before: "HEAD".into(), ..Default::default() };
        (now.files, now.deleted) = diff(root, &["HEAD"]);
        if let Some(new) = git(root, &["ls-files", "--others", "--exclude-standard"]) {
            now.new_files = new.lines().filter(|f| f.ends_with(".rs")).map(String::from).collect();
        }
        if !now.files.is_empty() || !now.new_files.is_empty() || !now.deleted.is_empty() { return now }

        let title = git(root, &["log", "-1", "--format=%s"]).unwrap_or_default();
        let (files, deleted) = diff(root, &["HEAD~1", "HEAD"]);
        Self { since: format!("in the last commit: {}", title.trim()), before: "HEAD~1".into(), files, deleted, new_files: HashSet::new() }
    }

    pub fn has(&self, file: &str, line: usize) -> bool {
        self.new_files.contains(file) || self.files.get(file).is_some_and(|f| f.lines.contains(&line))
    }

    // what's gone from inside these lines
    pub fn removed(&self, file: &str, first: usize, last: usize) -> impl Iterator<Item = &Removed> {
        self.files.get(file).into_iter().flat_map(|f| &f.removed)
            .filter(move |r| if r.replaced { r.at >= first && r.at <= last } else { r.at > first && r.at <= last })
    }

    // every file that's different or deleted, as it was before: its old path, and its text
    pub fn old_files<'a>(&'a self, root: &'a Path) -> impl Iterator<Item = (&'a str, String)> {
        let changed = self.files.values().filter(|f| !f.removed.is_empty()).map(|f| f.old_path.as_str());
        changed.chain(self.deleted.iter().map(String::as_str))
            .filter_map(move |path| Some((path, git(root, &["show", &format!("{}:./{path}", self.before)])?)))
    }
}

// the last commits that wrote these lines (from 1), newest first: when (seconds since 1970) and what they said
pub fn story(root: &Path, file: &str, first: usize, last: usize) -> Vec<(u64, String)> {
    let lines = format!("{first},{last}");
    let text = git(root, &["blame", "--line-porcelain", "-w", "-M", "-L", &lines, "--", file]).unwrap_or_default();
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

fn diff(root: &Path, between: &[&str]) -> (BTreeMap<String, Change>, Vec<String>) {
    let mut args = vec!["-c", "core.quotepath=off", "diff", "--relative", "--unified=0", "-M", "--no-color", "--no-ext-diff", "--src-prefix=a/", "--dst-prefix=b/"];
    args.extend(between);
    args.extend(["--", "*.rs"]);
    git(root, &args).map(|text| parse(&text)).unwrap_or_default()
}

fn parse(text: &str) -> (BTreeMap<String, Change>, Vec<String>) {
    let (mut files, mut deleted) = (BTreeMap::<String, Change>::new(), Vec::new());
    let (mut old, mut now) = (String::new(), None::<String>);
    let (mut minus, mut plus) = (0, 0); // how many lines of this part are still to come
    for line in text.lines() {
        // inside a part first: a removed line can look like anything, even like `--- a/file`
        if minus > 0 && let Some(gone) = line.strip_prefix('-') {
            minus -= 1;
            if let Some(part) = now.as_ref().and_then(|f| files.get_mut(f)).and_then(|f| f.removed.last_mut()) { part.text.push(gone.trim_end().to_string()); }
        } else if plus > 0 && line.starts_with('+') {
            plus -= 1;
        } else if let Some(path) = line.strip_prefix("--- ") {
            old = path.strip_prefix("a/").unwrap_or_default().trim_end().to_string();
        } else if let Some(path) = line.strip_prefix("+++ ") {
            now = path.strip_prefix("b/").map(|p| p.trim_end().to_string());
            match &now {
                Some(path) => files.entry(path.clone()).or_default().old_path = old.clone(),
                None => deleted.push(old.clone()),
            }
        } else if let Some(rest) = line.strip_prefix("@@ ") {
            // @@ -12,3 +14,2 @@: three lines went away, and two came, from line 14
            let part = |sign: char| -> Option<(usize, usize)> {
                let numbers = rest.split_whitespace().find_map(|p| p.strip_prefix(sign))?;
                let (start, count) = numbers.split_once(',').unwrap_or((numbers, "1"));
                Some((start.parse().ok()?, count.parse().ok()?))
            };
            let (Some((_, gone)), Some((start, came))) = (part('-'), part('+')) else { continue };
            (minus, plus) = (gone, came);
            let Some(file) = now.as_ref().and_then(|f| files.get_mut(f)) else { continue };
            // nothing came: `start` is the line above
            let at = if came == 0 { start } else { start.saturating_sub(1) };
            file.lines.extend(at..at + came);
            if gone > 0 { file.removed.push(Removed { at, replaced: came > 0, text: Vec::new() }); }
        }
    }
    (files, deleted)
}

fn git(root: &Path, args: &[&str]) -> Option<String> {
    let run = Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
    run.status.success().then(|| String::from_utf8_lossy(&run.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_changed() {
        let text = "--- a/src/b.rs\n+++ b/src/a.rs\n@@ -1 +1,2 @@ fn x\n-old\n+new\n+++ b/not a file\n@@ -9,2 +10,0 @@\n--- a/not a file\n-  gone\n--- a/src/dead.rs\n+++ /dev/null\n@@ -1,3 +0,0 @@\n-a\n-b\n-c\n";
        let (files, deleted) = parse(text);
        assert_eq!(files.keys().collect::<Vec<_>>(), ["src/a.rs"]);
        assert_eq!(files["src/a.rs"], Change {
            old_path: "src/b.rs".into(),
            lines: HashSet::from([0, 1]),
            removed: vec![
                Removed { at: 0, replaced: true, text: vec!["old".into()] },
                Removed { at: 10, replaced: false, text: vec!["-- a/not a file".into(), "  gone".into()] },
            ],
        });
        assert_eq!(deleted, ["src/dead.rs"]);
    }
}
