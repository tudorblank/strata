use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use serde::Serialize;
use syn::spanned::Spanned;

use crate::changes::Changes;
use crate::files;
use crate::holds::Held;
use crate::links::{Links, Reader, Target};
use crate::notes::Notes;
use crate::outline::{self, At, Open};
use crate::uses::{How, Uses};

// everything the page needs
#[derive(Serialize)]
pub struct Map {
    name: String,
    about: String, // what Cargo.toml says it is
    since: String,
    files: Vec<File>,
    tiles: Vec<Tile>,
    folders: BTreeMap<String, String>, // name -> what it's for
    arrows: Vec<Arrow>,
    gone: Vec<Gone>,
    tours: Vec<Tour>,
    broken: Vec<Broken>,
    problems: Vec<String>, // for whoever keeps the notes
    left: Vec<String>, // what isn't on the map, and why
}

#[derive(Serialize)]
struct File {
    path: String,
    folder: String,
    name: String, // inside its folder
    note: String,
}

// one piece of code
#[derive(Serialize)]
struct Tile {
    file: usize,
    kind: &'static str,
    name: String,
    owner: Option<String>,
    of: Option<usize>, // that type's tile, if it's the project's
    block: Option<String>,
    test: bool,
    line: usize, // from 1, like editors
    note: String,
    code: Vec<String>,
    changed: Vec<usize>,
    removed: Vec<(usize, Vec<String>)>, // what used to be above this line
    members: Vec<Member>,
    links: Vec<Link>,
    open: bool, // can other folders use it
    public: bool, // does it say `pub`
    takes: &'static str, // "&self", "&mut self", "self", or nothing
    signature: String,
    gives: String,
    derives: Vec<String>,
    fails: Vec<(usize, usize, usize, u8)>, // line, from, to, see `Fail`
    holds: Vec<Hold>,
}

// member, the tile it holds, how (see `Hold`), many?, maybe none?
type Hold = (usize, usize, u8, bool, bool);

// line, from, to -> tile, its line, is it a call, which member of it, how it's used there (see `How`)
type Link = (usize, usize, usize, usize, usize, bool, Option<usize>, Option<u8>);

// all places are a line of the tile and a column in it
#[derive(Serialize)]
struct Member {
    kind: &'static str,
    name: String,
    ty: String,
    inside: Option<usize>,
    at: Option<(usize, usize)>,
    from: (usize, usize),
    to: (usize, usize),
    public: bool,
    takes: &'static str,
}

// one that isn't a name in the code
#[derive(Serialize)]
struct Arrow {
    from: usize,
    member: Option<usize>, // of `from`
    to: usize,
    why: String,
}

// a function or a type that was there before
#[derive(Serialize)]
struct Gone { kind: &'static str, name: String, owner: Option<String>, path: String, code: Vec<String> }

#[derive(Serialize)]
struct Tour { name: String, steps: Vec<Step> }

#[derive(Serialize)]
struct Step { place: Place, text: String }

// what a note can point at
#[derive(Serialize)]
enum Place { Folder(String), File(usize), Tile(usize), Member(usize, usize) }

// a folder that uses one it shouldn't
#[derive(Serialize)]
struct Broken { from: String, to: String, why: String }

impl Tile {
    // what `type Row = Line<Cell>;` is another name for: Line, not Cell
    fn other_name(&self) -> Option<usize> {
        self.links.iter().find(|&&(line, start, ..)| {
            let before: String = self.code.get(line).map(|l| l.chars().take(start).collect()).unwrap_or_default();
            before.split_once('=').is_some_and(|(_, after)| !after.contains(['<', '(', '[', '&', '*']))
        }).map(|link| link.3)
    }
}

pub fn build(root: &Path, reader: &mut Reader) -> Result<Map, String> {
    let files::Project { files: read, about, abouts, broken: unread, left, next } = files::find(root)?;
    // broken since the last map: you're typing. It was never readable? Then the rest still is
    if let Some((_, why)) = unread.iter().find(|(path, _)| reader.known.as_ref().is_some_and(|known| !known.contains(path))) { return Err(why.clone()) }
    reader.known = Some(unread.iter().map(|(path, _)| path.clone()).collect());
    let links = reader.read(root, &read)?;
    let changes = Changes::read(root);
    let notes = Notes::read(root);
    let name = root.file_name().unwrap_or_default().to_string_lossy().into_owned();

    let mut map = Map {
        name, about, since: changes.since.clone(), files: Vec::new(), tiles: Vec::new(),
        folders: BTreeMap::new(), arrows: Vec::new(), gone: Vec::new(), tours: Vec::new(), broken: Vec::new(), problems: Vec::new(),
        left: unread.into_iter().map(|(_, why)| format!("can't read {why}")).collect(),
    };
    let mut place: HashMap<(&str, usize), usize> = HashMap::new(); // file and line -> tile
    let mut named: HashMap<(&str, usize, usize), usize> = HashMap::new(); // file, line and byte -> member of that tile
    let mut cut = Vec::new(); // how many bytes of indentation each tile lost
    let mut traits = Vec::new();
    let mut types = Vec::new();
    let mut held = Vec::new();
    let shown = Shown::read(&read, &links);

    for file in &read {
        let path = file.path.as_str();
        let pieces = outline::read(&file.code, &file.text);
        if pieces.is_empty() || links.get(path).is_some_and(|l| l.off) { continue } // a mod.rs

        let (folder, short) = (file.folder.clone(), file.short.clone());
        let test_file = path.starts_with("tests/") || path.contains("/tests/") || path.ends_with("/tests.rs");
        let note = notes.texts.get(&format!("{folder}/{short}")).cloned().unwrap_or_else(|| file.about.clone());
        map.folders.entry(folder.clone()).or_insert_with(|| notes.texts.get(&folder).or(abouts.get(&folder)).cloned().unwrap_or_default());
        map.files.push(File { path: path.to_string(), folder, name: short, note });

        let lines: Vec<&str> = file.text.lines().collect();
        for piece in pieces {
            let id = map.tiles.len();
            let own = lines.get(piece.first..=piece.last).unwrap_or_default();
            let indent = own.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
            for line in piece.first..=piece.last { place.insert((path, line), id); }
            if let Some((line, byte)) = piece.of_trait { traits.push((id, path, line, byte)); }
            if let Some((line, byte)) = piece.of_type { types.push((id, path, line, byte)); }
            // the page counts in UTF-16, like every browser
            let on_page = |(line, byte): At| {
                let text = lines.get(line).copied().unwrap_or_default();
                (line - piece.first, text.get(indent.min(byte)..byte).map_or(0, |s| s.encode_utf16().count()))
            };
            let fails = piece.fails.iter().map(|f| { let (line, from) = on_page(f.at); (line, from, from + f.length, f.fail as u8) }).collect();
            let members = piece.members.into_iter().enumerate().map(|(number, m)| {
                held.extend(m.holds.into_iter().map(|h| (id, number, path, h)));
                let (line, byte) = m.at.unwrap_or(m.from); // no name: where it starts
                named.insert((path, line, byte), number);
                Member { kind: m.kind, name: m.name, ty: m.ty, inside: m.inside, at: m.at.map(on_page), from: on_page(m.from), to: on_page(m.to), public: m.open == Open::Yes, takes: m.takes }
            }).collect();
            cut.push((piece.first, indent));
            map.tiles.push(Tile {
                file: map.files.len() - 1,
                kind: piece.kind,
                name: piece.name,
                owner: piece.owner,
                of: None,
                block: piece.block,
                test: piece.test || test_file,
                line: piece.first + 1,
                note: String::new(),
                code: own.iter().map(|l| l.get(indent..).unwrap_or("").trim_end().to_string()).collect(),
                changed: (piece.first..=piece.last).filter(|&l| changes.has(path, l)).map(|l| l - piece.first).collect(),
                removed: changes.removed(path, piece.first, piece.last).map(|r| (r.at - piece.first, without(indent, &r.text))).collect(),
                members,
                links: Vec::new(),
                // a function of a type: where its type goes, it goes
                open: piece.open == Open::Yes && shown.outside(path, piece.first..=piece.last),
                public: piece.open == Open::Yes,
                takes: piece.signature.takes,
                signature: piece.signature.text,
                gives: piece.signature.gives,
                derives: piece.derives,
                fails,
                holds: Vec::new(),
            });
        }
    }

    for file in &read {
        let path = file.path.as_str();
        let Some(Links { list, changing, .. }) = links.get(path) else { continue };
        let uses = Uses::read(&file.code, &file.text);
        for link in list {
            let Some(&from) = place.get(&(path, link.line)) else { continue };
            // a tile, or a member of it
            let ends = link.targets.iter().filter_map(|Target { file, at: (line, byte) }| {
                let to = *place.get(&(file.as_str(), *line))?;
                // x.clone() leads to #[derive(Clone)]: nothing to see there
                if map.tiles[to].code.get(line - cut[to].0).is_some_and(|l| l.trim_start().starts_with("#[")) { return None }
                Some((to, *line, named.get(&(file.as_str(), *line, *byte)).copied()))
            });
            // `Self { total }` is a variable of this function too: the member is the one that leads somewhere
            let Some((to, line, member)) = ends.filter(|&(to, _, member)| to != from || member.is_some())
                .max_by_key(|&(to, _, member)| (member.is_some(), to != from)) else { continue };

            let how = member.map(|m| &map.tiles[to].members[m]).filter(|m| m.kind == "field" || m.kind == "variant").map(|m| {
                // can't tell: say so. Nothing can change a variant, only name it
                uses.how((link.line, link.from), &m.ty, changing).unwrap_or(if m.kind == "field" { How::MayChange } else { How::Read }) as u8
            });
            let (first, indent) = cut[from];
            let target_line = member.map_or(line - cut[to].0, |m| map.tiles[to].members[m].at.unwrap_or(map.tiles[to].members[m].from).0);
            let line = link.line - first;
            let Some(code) = map.tiles[from].code.get(line) else { continue };
            let column = |byte: usize| code.get(..byte.saturating_sub(indent)).map(|s| s.encode_utf16().count());
            let (Some(start), Some(end)) = (column(link.from), column(link.to)) else { continue };
            map.tiles[from].links.push((line, start, end, to, target_line, link.call, member, how));
        }
    }
    for tile in &mut map.tiles { tile.links.sort(); }

    let mut names: HashMap<(&str, usize, usize), &Target> = HashMap::new(); // where a name is -> what it means
    for (path, links) in &links {
        for l in &links.list { if let Some(target) = l.targets.first() { names.insert((path, l.line, l.from), target); } }
    }
    for (tile, member, path, Held { at: (line, byte), hold, many, maybe, any }) in held {
        let Some(target) = names.get(&(path, line, byte)) else { continue }; // a library's
        let Some(&to) = place.get(&(target.file.as_str(), target.at.0)) else { continue };
        // S::Number names a trait and Price<Euro> a label, but neither is in there
        let held = &map.tiles[to];
        if (held.kind == "trait" && !any) || (held.kind == "enum" && held.members.is_empty()) { continue }
        map.tiles[tile].holds.push((member, to, hold as u8, many, maybe));
    }

    // `impl App` can be in any file, and two types can have the same name
    for (tile, path, line, byte) in types {
        let mut of = names.get(&(path, line, byte)).and_then(|t| place.get(&(t.file.as_str(), t.at.0))).copied();
        // `type Row = Line<Cell>;` is only another name for Line. That one can have another name too
        for _ in 0..8 { if let Some(to) = of && map.tiles[to].kind == "type" { of = map.tiles[to].other_name(); } }
        map.tiles[tile].of = of.filter(|&to| matches!(map.tiles[to].kind, "struct" | "enum" | "union" | "trait"));
    }

    // a call through a trait can end up in any type that has it
    for (tile, path, line, byte) in traits {
        let list = links.get(path).map(|l| l.list.as_slice()).unwrap_or_default();
        let Some(target) = list.iter().find(|l| l.line == line && l.from == byte).and_then(|l| l.targets.first()) else { continue };
        let Some(&of) = place.get(&(target.file.as_str(), target.at.0)) else { continue };
        let member = map.tiles[of].members.iter().position(|m| m.name == map.tiles[tile].name);
        map.arrows.push(Arrow { from: of, member, to: tile, why: "implemented by".into() });
    }

    let off: Vec<&str> = read.iter().map(|f| f.path.as_str()).filter(|p| links.get(*p).is_some_and(|l| l.off)).collect();
    if !off.is_empty() { map.left.push(format!("switched off here, for another system or an extra feature: {}", off.join(", "))); }
    if !left.is_empty() { map.left.push(format!("nothing in the code leads to: {}", left.join(", "))); }

    for (name, folder) in next { map.left.push(format!("{name}, another package it uses. To see it too, open {folder}")); }

    map.find_gone(&changes, root);
    map.add_notes(&notes);
    Ok(map)
}

// what a folder shows to the others: what's in a `pub mod`, and what a `pub use` names
struct Shown<'a> {
    named: HashSet<(&'a str, usize)>, // file and line
    files: HashSet<&'a str>,
}

impl<'a> Shown<'a> {
    fn read(files: &'a [files::File], links: &'a HashMap<String, Links>) -> Self {
        let mut it = Self { named: HashSet::new(), files: HashSet::new() };
        let mut all = Vec::new(); // pub use shapes::*
        // is this the file where a folder starts? src/shop/mod.rs, src/lib.rs
        let door = |file: &files::File| file.inside.matches('/').count() == usize::from(file.inside.ends_with("/mod.rs"));
        for file in files.iter().filter(|f| door(f)) {
            let lines: Vec<&str> = file.text.lines().collect();
            for item in &file.code.items {
                let syn::Item::Use(one) = item else { continue };
                if outline::open(&one.vis) != Open::Yes { continue }
                let (from, to) = (outline::at(one.span().start(), &lines), outline::at(one.span().end(), &lines));
                for link in links.get(&file.path).into_iter().flat_map(|l| &l.list).filter(|l| (from..to).contains(&(l.line, l.from))) {
                    it.named.extend(link.targets.iter().map(|t| (t.file.as_str(), t.at.0)));
                }
                stars(&one.tree, None, &mut all);
            }
        }
        for file in files {
            // every `mod` line on the way up to the folder has to say pub
            let mut here = file;
            let mut open = true;
            while open && !door(here) {
                let stem = here.path.trim_end_matches("/mod.rs").trim_end_matches(".rs").rsplit('/').next().unwrap_or_default();
                open = here.open || all.iter().any(|name| name == stem);
                match here.parent.as_ref().and_then(|up| files.iter().find(|f| f.path == *up)) { Some(up) => here = up, None => break }
            }
            if open { it.files.insert(&file.path); }
        }
        it
    }

    fn outside(&self, path: &str, mut lines: std::ops::RangeInclusive<usize>) -> bool {
        self.files.contains(path) || lines.any(|line| self.named.contains(&(path, line)))
    }
}

fn stars(tree: &syn::UseTree, last: Option<String>, out: &mut Vec<String>) {
    match tree {
        syn::UseTree::Path(p) => stars(&p.tree, Some(p.ident.to_string()), out),
        syn::UseTree::Group(g) => for one in &g.items { stars(one, last.clone(), out); },
        syn::UseTree::Glob(_) => out.extend(last),
        _ => {}
    }
}

// the same lines, without the first `indent` spaces
fn without(indent: usize, lines: &[String]) -> Vec<String> {
    lines.iter().map(|l| l.get(indent.min(l.len() - l.trim_start().len())..).unwrap_or(l).to_string()).collect()
}

impl Map {
    // functions and types that are nowhere anymore. What only moved to another file isn't gone
    fn find_gone(&mut self, changes: &Changes, root: &Path) {
        let here: HashSet<(&str, &str, Option<&str>)> = self.tiles.iter().map(|t| (t.kind, t.name.as_str(), t.owner.as_deref())).collect();
        let mut gone = Vec::new();
        for (path, text) in changes.old_files(root) {
            let Ok(code) = syn::parse_file(&text) else { continue }; // it was broken then: nothing to compare
            let lines: Vec<String> = text.lines().map(String::from).collect();
            for piece in outline::read(&code, &text) {
                if here.contains(&(piece.kind, piece.name.as_str(), piece.owner.as_deref())) { continue }
                let own = lines.get(piece.first..=piece.last).unwrap_or_default();
                let indent = own.first().map_or(0, |l| l.len() - l.trim_start().len());
                gone.push(Gone { kind: piece.kind, name: piece.name, owner: piece.owner, path: path.to_string(), code: without(indent, own) });
            }
        }
        self.gone = gone;
    }

    fn add_notes(&mut self, notes: &Notes) {
        for (from, to, why) in &notes.arrows {
            match (self.find(from), self.find(to)) {
                (Some(from), Some(to)) => self.arrows.push(Arrow { from, member: None, to, why: why.clone() }),
                (None, _) => self.problems.push(format!("a note mentions {from}, which isn't in the code")),
                _ => self.problems.push(format!("a note mentions {to}, which isn't in the code")),
            }
        }
        for (what, words) in &notes.texts {
            match self.place(what) {
                Some(Place::Tile(tile)) => self.tiles[tile].note = words.clone(),
                Some(Place::Folder(_) | Place::File(_)) => {} // has it already
                Some(Place::Member(..)) => self.problems.push(format!("{what} is a member: a comment in the code is the better place")),
                None => self.problems.push(format!("a note describes {what}, which isn't there")),
            }
        }
        for (name, steps) in &notes.tours {
            let mut found = Vec::new();
            for (what, text) in steps {
                match self.place(what) {
                    Some(place) => found.push(Step { place, text: text.clone() }),
                    None => self.problems.push(format!("the tour “{name}” stops at {what}, which isn't there")),
                }
            }
            if !found.is_empty() { self.tours.push(Tour { name: name.clone(), steps: found }); }
        }
        self.check_rules(notes);
        if notes.texts.is_empty() { return }
        for folder in self.folders.keys().filter(|f| !notes.texts.contains_key(*f)) {
            self.problems.push(format!("the folder {folder} has no description"));
        }
        for file in self.files.iter().filter(|f| f.note.is_empty()) {
            self.problems.push(format!("{}/{} has no description", file.folder, file.name));
        }
    }

    // never utils -> app. `*` is every other folder
    fn check_rules(&mut self, notes: &Notes) {
        let arrows = self.folder_arrows();
        for (from, to, why) in &notes.rules {
            for name in [from, to] {
                if name != "*" && !self.folders.contains_key(name) { self.problems.push(format!("a rule mentions the folder {name}, which isn't there")); }
            }
            let fits = |rule: &str, folder: &str| rule == "*" || rule == folder;
            for (user, used) in &arrows {
                for name in used.keys().filter(|name| fits(from, user) && fits(to, name)) {
                    self.broken.push(Broken { from: user.clone(), to: name.clone(), why: why.clone() });
                }
            }
        }
    }

    // how often each folder uses another. Tests may use anything
    fn folder_arrows(&self) -> BTreeMap<String, BTreeMap<String, usize>> {
        let folder = |tile: &Tile| self.files[tile.file].folder.clone();
        let mut arrows: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for tile in self.tiles.iter().filter(|t| !t.test) {
            for link in &tile.links {
                let (from, to) = (folder(tile), folder(&self.tiles[link.3]));
                if from != to { *arrows.entry(from).or_default().entry(to).or_default() += 1; }
            }
        }
        arrows
    }

    // "shop", "shop/cart.rs", "Cart::add" or "Cart.total"
    fn place(&self, name: &str) -> Option<Place> {
        if self.folders.contains_key(name) { return Some(Place::Folder(name.into())) }
        if let Some(file) = self.files.iter().position(|f| format!("{}/{}", f.folder, f.name) == name) { return Some(Place::File(file)) }
        if let Some(tile) = self.find(name) { return Some(Place::Tile(tile)) }
        // a member, or a function of a trait
        let (owner, member) = name.rsplit_once('.').or_else(|| name.rsplit_once("::"))?;
        self.tiles.iter().enumerate().filter(|(_, t)| t.name == owner)
            .find_map(|(tile, t)| Some(Place::Member(tile, t.members.iter().position(|m| m.name == member)?)))
    }

    pub fn paths(&self) -> HashSet<String> { self.files.iter().map(|f| f.path.clone()).collect() }

    // "Cart::add" or "round_up"
    fn find(&self, name: &str) -> Option<usize> {
        self.tiles.iter().position(|t| match name.rsplit_once("::") {
            Some((owner, name)) => t.name == name && t.owner.as_deref() == Some(owner),
            None => t.name == name,
        })
    }

    pub fn json(&self) -> Result<String, String> { serde_json::to_string(self).map_err(|e| e.to_string()) }

    pub fn print(&self) {
        let mut text = String::new();
        let links: usize = self.tiles.iter().map(|t| t.links.len()).sum();
        let members: usize = self.tiles.iter().map(|t| t.members.len()).sum();
        let _ = writeln!(text, "{}: {} files, {} pieces, {members} members, {links} links\n", self.name, self.files.len(), self.tiles.len());
        for (from, to) in self.folder_arrows() {
            let list: Vec<String> = to.iter().map(|(name, times)| format!("{name} ({times})")).collect();
            let _ = writeln!(text, "{from:>10} -> {}", list.join(", "));
        }
        for Broken { from, to, why } in &self.broken { let _ = writeln!(text, "broken rule: {from} uses {to}. {why}"); }
        for left in &self.left { let _ = writeln!(text, "not on the map: {left}"); }
        for problem in &self.problems { let _ = writeln!(text, "note: {problem}"); }
        let _ = std::io::stdout().write_all(text.as_bytes()); // nobody listening: fine
    }
}
