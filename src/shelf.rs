use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::compare;
use crate::facts::Facts;
use crate::outline::Piece;

// The project's files, as Strata understands them now. A file that wasn't touched isn't read again.
// And one that's broken for a moment, because you're typing, stays as it was in that one place. The rest of it is new

#[derive(Default)]
pub struct Shelf { files: HashMap<String, Kept>, seen: HashSet<String> }

struct Kept { saved: String, facts: Arc<Facts>, late: Option<Arc<Late>> } // `saved`: exactly what's in the file

// a file with something in it that can't be read yet
#[derive(Clone, Debug, PartialEq)]
pub struct Late {
    pub why: String,
    pub line: usize, // of the file, from 1
    old: Vec<(usize, usize)>, // these lines are still the old ones, from 0. Nothing in between: something new belongs there
    shift: Vec<(usize, isize)>, // from this line on, it's so many lines further in the file
}

impl Late {
    // is something in these lines still old?
    pub fn has(&self, first: usize, last: usize) -> bool { self.old.iter().any(|&(from, to)| if from == to { first < from && from <= last } else { from <= last && first < to }) }
    // a line on the map -> in the file, and back
    pub fn saved(&self, line: usize) -> usize { line.saturating_add_signed(self.shift.iter().rev().find(|s| s.0 <= line).map_or(0, |s| s.1)) }
    pub fn shown(&self, line: usize) -> usize { self.shift.iter().rev().find(|s| s.0.saturating_add_signed(s.1) <= line).map_or(line, |s| line.saturating_add_signed(-s.1).max(s.0)) }
}

const PARTS: usize = 40; // changed places in a broken file. More, and the others wait too

impl Shelf {
    // `before`: how it was, if we never saw it whole. Err: it can't be read, and there's nothing older
    pub fn read(&mut self, path: &str, saved: String, before: impl FnOnce() -> Option<String>) -> Result<(Arc<Facts>, Option<Arc<Late>>), String> {
        self.seen.insert(path.to_string());
        if let Some(kept) = self.files.get(path).filter(|k| k.saved == saved) { return Ok((kept.facts.clone(), kept.late.clone())) }
        let (facts, late) = match Facts::read(saved.clone()) {
            Ok(facts) => (Arc::new(facts), None),
            Err((line, why)) => {
                let last = self.files.get(path).map(|k| k.facts.clone()).or_else(|| Facts::read(before()?).ok().map(Arc::new));
                let Some(last) = last else { return Err(format!("{path}, line {line}: {why}")) };
                let (facts, late) = mend(&last, &saved, line, why);
                (facts, Some(Arc::new(late)))
            }
        };
        self.files.insert(path.to_string(), Kept { saved, facts: facts.clone(), late: late.clone() });
        Ok((facts, late))
    }

    // the files that aren't part of the project anymore
    pub fn tidy(&mut self) {
        let seen = std::mem::take(&mut self.seen);
        self.files.retain(|path, _| seen.contains(path));
    }
}

// one changed place: these old lines became those new ones
struct Part { old: (usize, usize), new: (usize, usize), home: Option<usize> }

// The new text can't be read. What changed in one function goes in as a whole, or not at all: half of it could mean something else
fn mend(last: &Arc<Facts>, saved: &str, line: usize, why: String) -> (Arc<Facts>, Late) {
    let split = |text: &str| -> Vec<String> { text.split_inclusive('\n').map(String::from).collect() };
    let (old, new) = (split(&last.text), split(saved));
    let parts = parts(last, &old, &new);
    let mut homes: Vec<Option<usize>> = Vec::new(); // None: outside of everything, so each one is on its own
    let groups: Vec<usize> = parts.iter().map(|p| homes.iter().position(|h| h.is_some() && *h == p.home).unwrap_or_else(|| { homes.push(p.home); homes.len() - 1 })).collect();
    let mut good: HashSet<usize> = HashSet::new();
    let mut best = None;
    for group in 0..homes.len().min(PARTS) {
        good.insert(group);
        let take = |part: usize| good.contains(&groups[part]);
        match Facts::read(put(&old, &new, &parts, take).0) { Ok(facts) => best = Some(Arc::new(facts)), Err(_) => { good.remove(&group); } }
    }
    let (_, still, shift) = put(&old, &new, &parts, |part| good.contains(&groups[part]));
    // where the parser gives up can be far below the place where it went wrong
    let wrong: Vec<&Part> = parts.iter().zip(&groups).filter(|(_, g)| !good.contains(g)).map(|(p, _)| p).collect();
    let near = wrong.iter().any(|p| p.new.0 < line && line <= p.new.1.max(p.new.0 + 1));
    let line = if near { line } else { wrong.first().map_or(line, |p| p.new.0 + 1) };
    (best.unwrap_or_else(|| last.clone()), Late { why, line, old: still, shift })
}

fn parts(last: &Facts, old: &[String], new: &[String]) -> Vec<Part> {
    compare::moved(old, new).1.into_iter().map(|(from, to, first, end)| {
        // the smallest one it's in. Something new between two lines has to be in the middle of it
        let has = |p: &Piece| if from == to { p.first < from && from <= p.last } else { p.first <= from && to <= p.last + 1 };
        let home = last.pieces.iter().enumerate().filter(|(_, p)| has(p)).min_by_key(|(_, p)| p.last - p.first).map(|(n, _)| n);
        Part { old: (from, to), new: (first, end), home }
    }).collect()
}

type Lines = Vec<(usize, usize)>;

// the old text with only some of the new parts in it, which lines are still old, and how far its lines are from the file's
fn put(old: &[String], new: &[String], parts: &[Part], take: impl Fn(usize) -> bool) -> (String, Lines, Vec<(usize, isize)>) {
    let (mut text, mut still, mut shift) = (String::new(), Vec::new(), Vec::new());
    let (mut at, mut line) = (0, 0);
    let mut add = |lines: &[String], line: &mut usize| for l in lines {
        if !text.is_empty() && !text.ends_with('\n') { text.push('\n'); } // it was the last one, and had no end
        text.push_str(l);
        *line += 1;
    };
    for (number, part) in parts.iter().enumerate() {
        add(&old[at..part.old.0], &mut line);
        if take(number) { add(&new[part.new.0..part.new.1], &mut line); } else {
            let from = line;
            add(&old[part.old.0..part.old.1], &mut line);
            still.push((from, line));
            shift.push((line, part.new.1 as isize - line as isize));
        }
        at = part.old.1;
    }
    add(&old[at..], &mut line);
    (text, still, shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOP: &str = "struct Shop;\nimpl Shop {\n    fn open(&self) {\n        one();\n    }\n    fn close(&self) {\n        two();\n    }\n}\nfn last() {}\n";
    fn typed(shelf: &mut Shelf, text: &str) -> (Arc<Facts>, Option<Arc<Late>>) { shelf.read("a.rs", text.into(), || None).unwrap() }
    fn names(facts: &Facts) -> String { facts.pieces.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(" ") }

    #[test]
    fn everything_stays_while_you_type() {
        let mut shelf = Shelf::default();
        let all = names(&typed(&mut shelf, SHOP).0);
        assert!(all.contains("open") && all.contains("close") && all.contains("last"));
        // every way to break it that eats the rest of the file
        for broken in ["one(", "let a = \"", "/* ", "if a {", "}", "one()); }", "r#\"", "'", "match x { A => ", "ă(("] {
            let (facts, late) = typed(&mut shelf, &SHOP.replace("one();", broken));
            assert_eq!(names(&facts), all, "{broken}");
            assert_eq!(facts.text, SHOP, "{broken}");
            let late = late.unwrap();
            assert_eq!(late.line, 4, "{broken}");
            assert!(late.has(2, 4) && !late.has(5, 7) && !late.has(9, 9), "{broken}");
        }
        // and it's fine again
        let (facts, late) = typed(&mut shelf, &SHOP.replace("one();", "three();"));
        assert!(late.is_none() && facts.text.contains("three"));
    }

    #[test]
    fn the_rest_is_new_already() {
        let mut shelf = Shelf::default();
        typed(&mut shelf, SHOP);
        // two lines more in the broken one, and another one that's fine
        let text = SHOP.replace("one();", "one(\n        a\n        b").replace("fn last() {}", "fn last() { x(); }\nfn more() {}");
        let (facts, late) = typed(&mut shelf, &text);
        assert!(facts.text.contains("fn more() {}") && facts.text.contains("x();") && facts.text.contains("one();"));
        let late = late.unwrap();
        // `close` is two lines further in the file than on the map
        let line = |text: &str, what: &str| text.lines().position(|l| l.contains(what)).unwrap();
        for what in ["open", "close", "last", "more"] {
            let (map, file) = (line(&facts.text, what), line(&text, what));
            assert_eq!((late.saved(map), late.shown(file)), (file, map), "{what}");
        }
        // half a function that's new: there's nothing to show yet, but the rest is fine
        typed(&mut shelf, SHOP);
        let (facts, late) = typed(&mut shelf, &format!("{SHOP}fn new("));
        assert_eq!(facts.text, SHOP);
        assert_eq!(late.unwrap().line, 11);
    }

    #[test]
    fn half_a_function_doesnt_count() {
        let mut shelf = Shelf::default();
        typed(&mut shelf, "fn a() {\n    x();\n    y();\n    z();\n}\n");
        let (facts, _) = typed(&mut shelf, "fn a() {\n    new();\n    y();\n    z(;\n}\n");
        assert!(facts.text.contains("x();") && !facts.text.contains("new"));
    }

    #[test]
    fn never_seen_whole() {
        let mut shelf = Shelf::default();
        assert_eq!(shelf.read("a.rs", "fn (".into(), || None).err().unwrap(), "a.rs, line 1: a bracket or a quote is missing");
        assert!(shelf.read("a.rs", "fn (".into(), || Some("fn a() {}".into())).is_ok_and(|(facts, late)| facts.text == "fn a() {}" && late.is_some()));
        shelf.tidy();
        shelf.tidy();
        assert!(shelf.files.is_empty());
    }
}
