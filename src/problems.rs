use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use crate::data::{has_impl, Map};
use crate::places::within;

// What the compiler says about the code, and where that is on the map. It talks about lines of a file, as they were when it
// looked. So a mark only goes on a line that's still exactly the same: anything else would be a guess

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Level { Error, Warning }

// Most errors about borrowing are the same story: it starts, then something happens that can't, and it's still needed after that
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Moment { Start, Trouble, Needed }

// one place it talks about. The line counts from 1, like editors, and columns count letters from 0
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Spot {
    pub file: String, // inside the project, or else the whole path
    pub line: usize, pub from: usize, pub to: usize,
    pub text: String, // all of that line
    pub words: String, // what it says about it. Can be nothing
    pub main: bool,
    pub moment: Option<Moment>,
}

// more words, about nothing in particular. `code`: how the lines would be if you did what it says
#[derive(Clone, PartialEq, Debug)]
pub struct Hint { pub words: String, pub code: Vec<String> }

#[derive(Clone, PartialEq, Debug)]
pub struct Problem {
    pub key: String, // stays the same while the problem does
    pub level: Level,
    pub code: Option<String>, // E0502, or unused_variables
    pub what: String,
    pub spots: Vec<Spot>, // the main one first
    pub hints: Vec<Hint>,
    pub all: String, // exactly what you'd see in a terminal
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Checked {
    pub ran: bool, // did the compiler get to the code at all
    pub trouble: String, // why not
    pub list: Vec<Problem>,
    pub left: Vec<String>, // what it couldn't look at, and why that's not a mistake in the code
}

// one line of what cargo writes. `base`: what its paths begin at
enum Said { Problem(Problem), Left(String), Nothing }

#[derive(Default)]
pub struct Listener { seen: HashSet<(Level, String, Vec<Spot>)>, found: Checked, done: Option<bool> }

impl Listener {
    pub fn hear(&mut self, line: &str, root: &Path, base: &Path) {
        let Ok(said) = serde_json::from_str::<Value>(line) else { return }; // a build script can print too
        match said["reason"].as_str() {
            Some("compiler-message") => match read(&said["message"], root, base) {
                // the same file is in the library, and in its tests
                Said::Problem(it) => if self.seen.insert((it.level, it.what.clone(), it.spots.clone())) { self.found.list.push(it); },
                Said::Left(why) => if !self.found.left.contains(&why) { self.found.left.push(why); },
                Said::Nothing => {}
            },
            Some("build-finished") => self.done = said["success"].as_bool(),
            _ => {}
        }
    }

    // `cargo`: what it said itself. That only matters if the compiler had nothing to say
    pub fn end(self, cargo: &[String]) -> Checked {
        let mut it = self.found;
        it.ran = self.done == Some(true) || !it.list.is_empty() || !it.left.is_empty();
        if !it.ran { it.trouble = reason(cargo); }
        // several run at the same time, so they answer in any order
        let place = |p: &Problem| p.spots.first().map(|s| (s.file.clone(), s.line, s.from));
        it.list.sort_by(|a, b| a.level.cmp(&b.level).then_with(|| place(a).cmp(&place(b))).then_with(|| a.what.cmp(&b.what)));
        let mut times: HashMap<String, usize> = HashMap::new();
        for one in &mut it.list {
            let n = times.entry(one.key.clone()).or_default();
            *n += 1;
            if *n > 1 { one.key.push_str(&format!("\n{n}")); }
        }
        it
    }
}

// cargo couldn't even start: the sentence with the error in it, and what it's caused by
fn reason(said: &[String]) -> String {
    let from = said.iter().position(|l| l.starts_with("error")).unwrap_or(0);
    let words = said[from..].iter().map(|l| l.trim()).filter(|l| !l.is_empty()).take(12).collect::<Vec<_>>().join(" ");
    let words = words.strip_prefix("error: ").unwrap_or(&words);
    if words.is_empty() { "cargo check stopped, and didn’t say why".into() } else { words.chars().take(700).collect() }
}

fn read(said: &Value, root: &Path, base: &Path) -> Said {
    let level = match said["level"].as_str() { Some("warning") => Level::Warning, Some(l) if l.starts_with("error") => Level::Error, _ => return Said::Nothing };
    let what = said["message"].as_str().unwrap_or_default().trim().to_string();
    if what.starts_with("aborting due to") || what.ends_with("warning emitted") || what.ends_with("warnings emitted") { return Said::Nothing }
    let code = said["code"]["code"].as_str().map(String::from);
    let mut spots: Vec<Spot> = Vec::new();
    let mut add = |spot: Spot| {
        // it often says something about a line, and then points at a word in it without saying more
        match spots.iter_mut().find(|s| (&s.file, s.line) == (&spot.file, spot.line) && (s.words.is_empty() || spot.words.is_empty() || s.words == spot.words)) {
            Some(s) if !s.main && s.words.is_empty() => *s = spot,
            Some(_) if !spot.main => {}
            _ => spots.push(spot),
        }
    };
    let list = |value: &Value, name: &str| value[name].as_array().cloned().unwrap_or_default();
    let mut own = list(said, "spans");
    own.sort_by_key(|s| s["is_primary"] != true);
    for span in own { for spot in places(&span, "", root, base) { add(spot); } }
    let mut hints = Vec::new();
    for child in list(said, "children") {
        let words = child["message"].as_str().unwrap_or_default().trim().to_string();
        let spans = list(&child, "spans");
        let fixes: Vec<&Value> = spans.iter().filter(|s| s["suggested_replacement"].is_string()).collect();
        // where the rule comes from, like #[warn(unused)]: nobody needs that to understand it
        if words.is_empty() || words.starts_with("`#[") && words.contains("on by default") { continue }
        if fixes.is_empty() {
            for span in &spans { for spot in places(span, &words, root, base) { add(Spot { main: false, ..spot }); } }
            if spans.iter().any(|s| s["is_primary"] == true && s["label"].as_str().is_none_or(str::is_empty)) { continue } // it's on the map now
        }
        hints.push(Hint { words, code: fixed(&fixes) });
    }
    // an old Rust can't do this, and that's no mistake. Benchmarks often are like that
    if code.as_deref() == Some("E0554") { return Said::Left(format!("{} needs a nightly Rust, so nobody looked at it.", spots.first().map_or("Something", |s| &s.file))) }
    moments(code.as_deref().unwrap_or_default(), &mut spots);
    // not its line: you're working on that
    let key = [code.as_deref().unwrap_or_default(), &what, spots.first().map_or("", |s| &s.file)].join("\n");
    Said::Problem(Problem { key, level, code, what, spots, hints, all: said["rendered"].as_str().unwrap_or_default().trim_end().to_string() })
}

// Where it is. Something a macro wrote isn't in a file, so then it's where that macro is used. `else_`: what it says if that place has
// no words of its own
fn places(span: &Value, else_: &str, root: &Path, base: &Path) -> Vec<Spot> {
    let main = span["is_primary"] == true;
    let own = span["label"].as_str().unwrap_or_default();
    let mut words = if own.is_empty() && main { else_ } else { own }.trim().to_string();
    let (mut out, mut at) = (Vec::new(), span);
    for _ in 0..64 {
        let name = at["file_name"].as_str().unwrap_or_default();
        let full = base.join(name);
        let inside = within(root, &full).filter(|_| full.is_file());
        let next = &at["expansion"]["span"];
        // the last one is somewhere else? Then that's where it is
        // println!("{x}") is one line: the word in it says more
        let same = out.last().is_some_and(|s: &Spot| Some(&s.file) == inside.as_ref() && at["line_start"].as_u64() == Some(s.line as u64));
        if !same && (inside.is_some() || (next.is_null() && out.is_empty())) {
            let line = &at["text"][0];
            let column = |name: &str| (line[name].as_u64().unwrap_or(1) as usize).saturating_sub(1);
            let text = line["text"].as_str().unwrap_or_default().to_string();
            let (from, to) = (column("highlight_start"), column("highlight_end"));
            out.push(Spot { file: inside.unwrap_or_else(|| name.replace('\\', "/")), line: at["line_start"].as_u64().unwrap_or(1).max(1) as usize, from, to: to.max(from + 1), text, words: std::mem::take(&mut words), main: main && out.is_empty(), moment: None });
            if next.is_null() { break }
            words = "it’s used here".into();
        }
        if next.is_null() { break }
        at = next;
    }
    // a macro in a macro in a macro: where it's written, and where you used it
    if out.len() > 2 { out.drain(1..out.len() - 1); }
    out
}

// the lines, the way it wants them
fn fixed(fixes: &[&Value]) -> Vec<String> {
    let mut lines: Vec<(u64, String, Vec<(usize, usize, String)>)> = Vec::new();
    for fix in fixes {
        let (Some(first), Some(new)) = (fix["line_start"].as_u64(), fix["suggested_replacement"].as_str()) else { continue };
        if fix["line_end"].as_u64() != Some(first) { return Vec::new() } // over several lines: its own words show that better
        let line = &fix["text"][0];
        let column = |name: &str| (line[name].as_u64().unwrap_or(1) as usize).saturating_sub(1);
        let one = (column("highlight_start"), column("highlight_end"), new.to_string());
        match lines.iter_mut().find(|l| l.0 == first) { Some(l) => l.2.push(one), None => lines.push((first, line["text"].as_str().unwrap_or_default().to_string(), vec![one])) }
    }
    lines.sort_by_key(|l| l.0);
    lines.into_iter().flat_map(|(_, text, mut parts)| {
        parts.sort_by_key(|p| std::cmp::Reverse(p.0));
        let mut letters: Vec<char> = text.chars().collect();
        for (from, to, new) in parts { let (from, to) = (from.min(letters.len()), to.min(letters.len())); letters.splice(from..to.max(from), new.chars()); }
        letters.into_iter().collect::<String>().lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>()
    }).collect()
}

// Which place is which moment. The compiler only says that in words, and those can change: what we don't know stays without one
fn moments(code: &str, spots: &mut [Spot]) {
    use Moment::{Needed, Start, Trouble};
    let is = |list: &[&str]| list.contains(&code);
    // in E0597 and E0716 the main place is where the borrow starts
    let main = if is(&["E0499", "E0502", "E0503", "E0505", "E0506", "E0382"]) { Trouble } else if is(&["E0597", "E0716"]) { Start } else { return };
    for spot in spots.iter_mut() {
        let has = |words: &[&str]| words.iter().any(|w| spot.words.contains(w));
        spot.moment = if spot.main { Some(main) }
            else if has(&["later used", "later captured", "later stored", "later call", "used in later iteration", "might be used here"]) { Some(Needed) }
            else if has(&["dropped here while", "is freed at the end"]) { Some(Trouble) }
            else if code == "E0382" { has(&["value moved here", "value moved into"]).then_some(Start) }
            else if has(&["borrow occurs here", "is borrowed here", "borrow of"]) && !has(&["declared"]) { Some(Start) }
            else { None };
    }
    // half a story explains nothing
    let has = |m: Moment| spots.iter().any(|s| s.moment == Some(m));
    if !(has(Start) && has(Trouble)) { for spot in spots { spot.moment = None; } }
}

impl Problem {
    pub fn story(&self) -> Option<&'static str> {
        let has = |m| self.spots.iter().any(|s| s.moment == Some(m));
        match self.code.as_deref() {
            _ if !has(Moment::Start) => None,
            Some("E0382") => Some("It goes away at ○, so ✕ can’t use it anymore."),
            Some("E0597" | "E0716") if has(Moment::Needed) => Some("It’s borrowed at ○ and still needed at ●, but at ✕ it’s already gone."),
            Some("E0597" | "E0716") => Some("It’s borrowed at ○, but at ✕ it’s already gone."),
            _ if has(Moment::Needed) => Some("What’s borrowed at ○ is still needed at ●. So ✕ can’t happen in between."),
            _ => Some("What’s borrowed at ○ isn’t given back yet, so ✕ can’t happen."),
        }
    }
    // in the order you'd tell it: from the start of a borrow to its end, or else the main place first
    pub fn in_order(&self) -> Vec<usize> {
        let mut all: Vec<usize> = (0..self.spots.len()).collect();
        if self.spots.iter().any(|s| s.moment.is_some()) { all.sort_by_key(|&i| self.spots[i].moment.map_or(9, |m| m as usize)); }
        all
    }
    // the same, but what's about one line comes together
    pub fn in_rows(&self) -> Vec<Vec<usize>> {
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for n in self.in_order() {
            let place = |s: &Spot| (s.file.clone(), s.line);
            match rows.iter_mut().find(|r| place(&self.spots[r[0]]) == place(&self.spots[n])) { Some(row) => row.push(n), None => rows.push(vec![n]) }
        }
        rows
    }
    // "mismatched types" doesn't say much on its own
    pub fn short(&self) -> String {
        match self.spots.first() { Some(s) if !s.words.is_empty() && self.what.chars().count() < 26 => format!("{}: {}", self.what, s.words), _ => self.what.clone() }
    }
    // E0502 has a page of its own in the compiler. A name like unused_variables doesn't
    pub fn explained(&self) -> Option<&str> { self.code.as_deref().filter(|c| c.len() == 5 && c.starts_with('E') && c[1..].bytes().all(|b| b.is_ascii_digit())) }
}

// --- where that is on the map

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At {
    Line { tile: usize, line: usize, from: usize, to: usize }, // columns of the tile
    Tile(usize), // in there, but that isn't on the map yet: it's in the middle of being typed
    Block(usize), // the first line of the `impl` this tile is in
    File(usize), // outside of everything, like a `use`
    Changed(usize), // that line isn't in this file anymore, or not like that
    Away, // in another project, or in no file at all
}

// all the lines of each file that are on the map
pub struct Lines<'a> { map: &'a Map, files: HashMap<&'a str, (usize, Vec<usize>)>, moved: HashMap<usize, isize> }

impl<'a> Lines<'a> {
    pub fn new(map: &'a Map) -> Self {
        let mut tiles: Vec<Vec<usize>> = vec![Vec::new(); map.files.len()];
        for (n, tile) in map.tiles.iter().enumerate() { tiles[tile.file].push(n); }
        for list in &mut tiles { list.sort_by_key(|&t| map.tiles[t].line); }
        Self { map, files: map.files.iter().zip(tiles).enumerate().map(|(n, (f, tiles))| (f.path.as_str(), (n, tiles))).collect(), moved: HashMap::new() }
    }

    fn tile(&self, file: &str, line: usize) -> Option<(usize, usize)> {
        let tiles = &self.files.get(file)?.1;
        let last = tiles[..tiles.partition_point(|&t| self.map.tiles[t].line <= line)].last()?;
        let one = &self.map.tiles[*last];
        (line < one.line + one.code.len()).then(|| (*last, line - one.line))
    }
    // the same line, except for the spaces around it. None: we can't tell, that line isn't in a box
    fn same(&self, spot: &Spot, by: isize) -> Option<bool> {
        let (tile, line) = self.tile(&spot.file, spot.line.saturating_add_signed(by))?;
        Some(self.map.tiles[tile].code[line].trim() == spot.text.trim())
    }

    // All places of one problem in one file moved by the same number of lines: you typed something above them
    fn shift(&mut self, file: usize, spots: &[&Spot]) -> isize {
        let right = |by: isize| spots.iter().filter(|s| self.same(s, by) == Some(true)).count();
        let wrong = |by: isize| spots.iter().any(|s| self.same(s, by) == Some(false));
        let last = self.moved.get(&file).copied().unwrap_or(0);
        for by in [0, last] { if !wrong(by) { return by } }
        let mut best = (right(0), 0isize);
        for spot in spots.iter().filter(|s| !s.text.trim().is_empty()) {
            for &tile in &self.files[spot.file.as_str()].1 {
                let tile = &self.map.tiles[tile];
                for (n, _) in tile.code.iter().enumerate().filter(|(_, l)| l.trim() == spot.text.trim()) {
                    let by = (tile.line + n) as isize - spot.line as isize;
                    let all = right(by);
                    if all > best.0 || (all == best.0 && by.abs() < best.1.abs()) { best = (all, by); }
                }
            }
        }
        if best.0 > 0 { self.moved.insert(file, best.1); }
        best.1
    }

    pub fn place(&mut self, problem: &Problem) -> Vec<At> {
        let mut by: HashMap<&str, isize> = HashMap::new();
        for spot in &problem.spots {
            let Some(&(file, _)) = self.files.get(spot.file.as_str()) else { continue };
            if by.contains_key(spot.file.as_str()) { continue }
            let all: Vec<&Spot> = problem.spots.iter().filter(|s| s.file == spot.file).collect();
            by.insert(&spot.file, self.shift(file, &all));
        }
        problem.spots.iter().map(|spot| {
            let Some(&(file, ref tiles)) = self.files.get(spot.file.as_str()) else { return At::Away };
            let now = spot.line.saturating_add_signed(by.get(spot.file.as_str()).copied().unwrap_or(0));
            let late = self.map.files[file].late.is_some();
            // the box it starts in, and the one after it
            let next = tiles.partition_point(|&t| self.map.tiles[t].line <= now);
            if let Some((tile, line)) = self.tile(&spot.file, now) {
                let code = &self.map.tiles[tile].code[line];
                if code.trim() != spot.text.trim() { return if late && self.map.tiles[tile].late { At::Tile(tile) } else { At::Changed(file) } }
                let before = |s: &str| s.chars().take_while(|c| c.is_whitespace()).count();
                let (cut, long) = (before(&spot.text) - before(code).min(before(&spot.text)), code.chars().count());
                let from = spot.from.saturating_sub(cut).min(long);
                return At::Line { tile, line, from, to: spot.to.saturating_sub(cut).clamp(from + 1, long.max(from + 1)) }
            }
            if late && let Some(&tile) = next.checked_sub(1).and_then(|n| tiles.get(n)).filter(|&&t| self.map.tiles[t].late) { return At::Tile(tile) }
            match tiles.get(next) { Some(&tile) if has_impl(&spot.text) && self.map.tiles[tile].block.is_some() => At::Block(tile), _ => At::File(file) }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{tests::tile, File};
    use serde_json::json;

    fn span(file: &str, line: usize, text: &str, word: &str, label: &str, main: bool) -> Value {
        let from = text.find(word).unwrap_or(0) + 1;
        json!({ "file_name": file, "line_start": line, "line_end": line, "is_primary": main, "label": label, "expansion": null, "text": [{ "text": text, "highlight_start": from, "highlight_end": from + word.len() }] })
    }
    fn message(code: &str, what: &str, spans: Vec<Value>, children: Vec<Value>) -> String {
        json!({ "reason": "compiler-message", "message": { "level": "error", "code": { "code": code }, "message": what, "spans": spans, "children": children, "rendered": "error: all of it\n" } }).to_string()
    }
    fn hear(lines: &[String]) -> Checked {
        let mut it = Listener::default();
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        for line in lines { it.hear(line, here, here); }
        it.end(&[])
    }

    fn borrow() -> String {
        message("E0502", "cannot borrow `a` as mutable", vec![
            span("src/main.rs", 7, "    let b = &a;", "&a", "immutable borrow occurs here", false),
            span("src/main.rs", 8, "    a.push(1);", "a.push(1)", "mutable borrow occurs here", true),
            span("src/main.rs", 9, "    see(b);", "b", "immutable borrow later used here", false),
        ], vec![])
    }

    #[test]
    fn a_borrow_is_a_story() {
        // twice: in the library and in its tests
        let it = hear(&[borrow(), borrow(), "not json".into(), "{}".into()]);
        assert_eq!((it.ran, it.list.len()), (true, 1));
        let one = &it.list[0];
        assert!(one.spots[0].main && one.spots[0].line == 8);
        assert_eq!(one.in_order().iter().map(|&i| (one.spots[i].line, one.spots[i].moment)).collect::<Vec<_>>(), [(7, Some(Moment::Start)), (8, Some(Moment::Trouble)), (9, Some(Moment::Needed))]);
        assert!(one.story().is_some_and(|s| s.contains("still needed")) && one.explained() == Some("E0502"));
        // the compiler uses other words one day: then there's no drawing, and all the words are still there
        let odd = hear(&[borrow().replace("borrow occurs here", "it begins")]);
        assert!(odd.list[0].story().is_none() && odd.list[0].spots.iter().all(|s| s.moment.is_none() && !s.words.is_empty()));
    }

    #[test]
    fn places_in_other_files_come_with_it() {
        let note = json!({ "level": "note", "message": "method defined here", "spans": [span("src/data.rs", 8, "    fn add(item: Item) {}", "item", "", false), span("src/data.rs", 8, "    fn add(item: Item) {}", "add", "", true)], "children": [] });
        let fix = |word: &str, new: &str| { let mut s = span("src/main.rs", 3, "    add(x, y);", word, "", true); s["suggested_replacement"] = json!(new); s };
        let help = json!({ "level": "help", "message": "try this", "spans": [fix("x", "&x"), fix("y", "&y")], "children": [] });
        let it = hear(&[message("E0308", "mismatched types", vec![span("src/main.rs", 3, "    add(x, y);", "x", "expected `Item`", true)], vec![note, help])]);
        let one = &it.list[0];
        assert_eq!(one.spots.iter().map(|s| (s.file.as_str(), s.words.as_str(), s.main)).collect::<Vec<_>>(), [("src/main.rs", "expected `Item`", true), ("src/data.rs", "method defined here", false)]);
        assert_eq!(one.hints, [Hint { words: "try this".into(), code: vec!["add(&x, &y);".into()] }]);
    }

    #[test]
    fn what_a_macro_wrote_is_where_you_used_it() {
        let mut deep = span("/nowhere/std/macros.rs", 100, "  $x", "$x", "not a number", true);
        deep["expansion"] = json!({ "span": span("src/main.rs", 5, "    show!(a);", "show!(a)", "", false), "macro_decl_name": "show!" });
        let it = hear(&[message("E0277", "no", vec![deep], vec![])]);
        assert_eq!(it.list[0].spots.iter().map(|s| (s.file.as_str(), s.line, s.words.as_str(), s.main)).collect::<Vec<_>>(), [("src/main.rs", 5, "not a number", true)]);
    }

    #[test]
    fn a_benchmark_for_nightly_is_no_mistake() {
        let it = hear(&[message("E0554", "`#![feature]` may not be used on the stable release channel", vec![span("src/main.rs", 1, "#![feature(test)]", "#![feature(test)]", "", true)], vec![])]);
        assert!(it.ran && it.list.is_empty() && it.left.len() == 1);
    }

    #[test]
    fn cargo_says_why_it_cant_start() {
        let it = Listener::default().end(&["   Compiling".into(), "error: no matching package named `x` found".into(), "location searched: y".into()]);
        assert_eq!((it.ran, it.trouble.as_str()), (false, "no matching package named `x` found location searched: y"));
        assert!(!Listener::default().end(&[]).trouble.is_empty());
    }

    fn map(lines: &[(usize, &str, Option<&str>)]) -> Map {
        let mut map = Map { files: vec![File { path: "src/main.rs".into(), folder: "main".into(), name: "main.rs".into(), note: String::new(), late: None }], ..Map::default() };
        for &(line, code, block) in lines { let mut t = tile(code, block); t.line = line; map.tiles.push(t); }
        map
    }

    #[test]
    fn marks_go_where_the_same_line_is() {
        let one = hear(&[borrow()]).list.remove(0);
        let at = |map: &Map| Lines::new(map).place(&one);
        let line = |line, from, to| At::Line { tile: 0, line, from, to };
        // a method loses its indentation on the map, so columns move too
        assert_eq!(at(&map(&[(6, "fn a() {\n    let b = &a;\n    a.push(1);\n    see(b);\n}", None)])), [line(2, 4, 13), line(1, 12, 14), line(3, 8, 9)]);
        assert_eq!(at(&map(&[(7, "let b = &a;\na.push(1);\nsee(b);", None)])), [line(1, 0, 9), line(0, 8, 10), line(2, 4, 5)]);
        // you typed two lines above it, and then changed one of them
        assert_eq!(at(&map(&[(9, "let b = &a;\na.push(1);\nsee(b);", None)])), [line(1, 0, 9), line(0, 8, 10), line(2, 4, 5)]);
        assert_eq!(at(&map(&[(7, "let b = &a;\na.push(2);\nsee(b);", None)])), [At::Changed(0), line(0, 8, 10), line(2, 4, 5)]);
        assert_eq!(at(&map(&[])), [At::File(0); 3]);
        assert_eq!(at(&Map::default()), [At::Away; 3]);
    }

    #[test]
    fn the_first_line_of_an_impl_is_its_block() {
        let one = hear(&[message("E0046", "missing", vec![span("src/main.rs", 3, "impl A for B {", "impl A for B", "missing `x`", true)], vec![])]).list.remove(0);
        assert_eq!(Lines::new(&map(&[(1, "struct B;", None), (4, "fn y() {}", Some("impl A for B"))])).place(&one), [At::Block(1)]);
    }

    #[test]
    fn nothing_odd_stops_it() {
        for odd in ["{\"reason\":\"compiler-message\"}", "{\"reason\":\"compiler-message\",\"message\":{\"level\":\"error\",\"message\":\"\",\"spans\":[{}],\"children\":[{\"message\":\"x\",\"spans\":[{\"suggested_replacement\":\"é\",\"line_start\":1,\"line_end\":1,\"text\":[{\"text\":\"ă\",\"highlight_start\":9,\"highlight_end\":2}]}]}]}}", "[]", "null", "\""] {
            let it = hear(&[odd.into()]);
            for one in &it.list { Lines::new(&map(&[(1, "é", None)])).place(one); one.in_order(); }
        }
    }
}
