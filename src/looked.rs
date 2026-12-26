use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::changes::Texts;
use crate::compare::Uses;

// How the project was when you last looked at it. A copy of its Rust files, in Strata's own memory/: your project isn't
// touched, and it works without git too

const COMMITS: usize = 100; // of this many we remember which folder used which

#[derive(Clone, Serialize, Deserialize)]
pub struct Look { pub when: u64, pub files: Texts, pub uses: Uses }

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept { now: Option<Look>, before: Option<Look>, commits: Vec<(String, Uses)> }

#[derive(Default)]
pub struct Looked { file: Option<PathBuf>, kept: Kept }

impl Looked {
    // no file: it's only remembered until Strata closes
    pub fn open(file: Option<PathBuf>) -> Self {
        let kept = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
        Self { file, kept }
    }
    pub fn last(&self) -> Option<&Look> { self.kept.now.as_ref() }
    pub fn before(&self) -> Option<&Look> { self.kept.before.as_ref() }

    pub fn look(&mut self, files: &Texts, uses: &Uses) {
        let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs());
        self.kept.before = self.kept.now.replace(Look { when, files: files.clone(), uses: uses.clone() });
        self.save();
    }
    // that was too early: back to the time before
    pub fn undo(&mut self) { if let Some(before) = self.kept.before.take() { self.kept.now = Some(before); self.save(); } }

    // which folder used which at a commit, if Strata was there
    pub fn uses(&self, commit: &str) -> Option<&Uses> { self.kept.commits.iter().find(|c| c.0 == commit).map(|c| &c.1) }
    pub fn at(&mut self, commit: String, uses: &Uses) {
        if self.uses(&commit) == Some(uses) { return }
        self.kept.commits.retain(|c| c.0 != commit);
        self.kept.commits.push((commit, uses.clone()));
        let many = self.kept.commits.len().saturating_sub(COMMITS);
        self.kept.commits.drain(..many);
        self.save();
    }

    fn save(&self) {
        let (Some(file), Ok(text)) = (&self.file, serde_json::to_string(&self.kept)) else { return };
        if let Err(why) = crate::places::keep(file, &text) { eprintln!("can't remember what you looked at: {why}"); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_two_times() {
        let files = |text: &str| Texts::from([("a.rs".to_string(), text.to_string())]);
        let mut it = Looked::open(None);
        assert!(it.last().is_none());
        it.look(&files("1"), &Uses::new());
        it.look(&files("2"), &Uses::new());
        assert_eq!(it.last().unwrap().files, files("2"));
        it.undo();
        it.undo(); // nothing before that
        assert_eq!(it.last().unwrap().files, files("1"));
        for n in 0..COMMITS + 5 { it.at(n.to_string(), &Uses::new()); }
        assert!(it.uses("4").is_none() && it.uses("5").is_some());
    }
}
