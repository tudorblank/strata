use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use crate::changes::Texts;
use crate::data::{Arrow, Begin, Broken, By, File, Halt, Hold, Kind, Later, Link, Map, Member, Page, Place, Stop, Tile, Tour, When, IMPLEMENTS, MAKE};
use crate::facts::Share;
use crate::files;
use crate::given;
use crate::holds::Held;
use crate::intro;
use crate::links::{Links, Reader, Target, Word};
use crate::notes::Notes;
use crate::outline::{At, Open};
use crate::shelf::Shelf;
use crate::uses::How;
use crate::when;

// puts everything together: the code, where its names lead, git and your notes

// what `type Row = Line<Cell>;` is another name for: Line, not Cell
fn other_name(tile: &Tile) -> Option<usize> {
    tile.links.iter().find(|link| {
        let before: String = tile.code.get(link.line).map(|l| l.chars().take(link.start).collect()).unwrap_or_default();
        before.split_once('=').is_some_and(|(_, after)| !after.contains(['<', '(', '[', '&', '*']))
    }).map(|link| link.to)
}

// and the text of every file, exactly as it's on the map. What's changed isn't in here yet: see compare.rs
pub fn build(root: &Path, shelf: &mut Shelf, reader: &mut Reader) -> Result<(Map, Texts), String> {
    let files::Project { files: read, about, readme, abouts, broken: unread, left, next, setup } = files::find(root, shelf)?;
    let links = reader.read(root, &read, setup)?;
    let notes = Notes::read(root);
    let name = root.file_name().unwrap_or_default().to_string_lossy().into_owned();

    let mut map = Map {
        name, about, since: String::new(), files: Vec::new(), tiles: Vec::new(),
        folders: BTreeMap::new(), arrows: Vec::new(), gone: Vec::new(), paths: Vec::new(), choices: Default::default(), tours: Vec::new(), broken: Vec::new(), problems: Vec::new(), laters: Vec::new(),
        left: unread.into_iter().map(|(_, why)| format!("can't read {why}")).collect(), off: off_files(&read, links), pages: Vec::new(), begin: Begin::default(),
    };
    let mut place: HashMap<(&str, usize), usize> = HashMap::new(); // file and line -> tile
    let mut named: HashMap<(&str, usize, usize), usize> = HashMap::new(); // file, line and byte -> member of that tile
    let mut functions: HashMap<(&str, At), usize> = HashMap::new(); // file and name -> tile
    let mut cut = Vec::new(); // how many bytes of indentation each tile lost
    let mut traits = Vec::new();
    let mut types = Vec::new();
    let mut held = Vec::new();
    let shown = Shown::read(&read, links);

    for file in &read {
        let path = file.path.as_str();
        let (facts, pieces) = (&file.facts, file.facts.pieces.clone());
        if pieces.is_empty() || links.get(path).is_some_and(|l| l.off) { continue } // a mod.rs

        let (folder, short) = (file.folder.clone(), file.short.clone());
        let test_file = path.starts_with("tests/") || path.contains("/tests/") || path.ends_with("/tests.rs") || file.side;
        let note = notes.texts.get(&format!("{folder}/{short}")).cloned().unwrap_or_else(|| file.about.clone());
        map.folders.entry(folder.clone()).or_insert_with(|| notes.texts.get(&folder).or(abouts.get(&folder)).cloned().unwrap_or_default());
        map.files.push(File { path: path.to_string(), folder, name: short, note, late: file.late.clone() });

        let lines: Vec<&str> = facts.text.lines().collect();
        for piece in pieces {
            let id = map.tiles.len();
            let own = lines.get(piece.first..=piece.last).unwrap_or_default();
            let indent = own.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
            for line in piece.first..=piece.last { place.insert((path, line), id); }
            if let Some((line, byte)) = piece.of_trait { traits.push((id, path, line, byte)); }
            if let Some((line, byte)) = piece.of_type { types.push((id, path, line, byte)); }
            let in_tile = |(line, byte): At| {
                let text = lines.get(line).copied().unwrap_or_default();
                (line - piece.first, text.get(indent.min(byte)..byte).map_or(0, |s| s.chars().count()))
            };
            // rust-analyzer only knows the names that count here. It doesn't know what a macro makes of its own function either
            let off = |name: At| facts.text.contains("cfg") && links.get(path).is_some_and(|l| !l.here.contains(&name));
            let known = matches!(piece.kind, Kind::Impl | Kind::Macro | Kind::Type) || piece.name == "_" || own.iter().any(|l| l.trim_start().starts_with("#[proc_macro"));
            let fails = piece.fails.iter().map(|f| { let (line, from) = in_tile(f.at); Halt { line, from, to: from + f.length, kind: f.fail as u8, when: None } }).collect();
            let members = piece.members.into_iter().enumerate().map(|(number, m)| {
                held.extend(m.holds.into_iter().map(|h| (id, number, path, h)));
                let (line, byte) = m.at.unwrap_or(m.from); // no name: where it starts
                named.insert((path, line, byte), number);
                Member { kind: m.kind, name: m.name, ty: m.ty, inside: m.inside, at: m.at.map(in_tile), from: in_tile(m.from), to: in_tile(m.to), off: m.at.is_some_and(off), takes: m.takes }
            }).collect();
            if piece.kind == Kind::Fn { functions.insert((path, piece.at), id); }
            cut.push((piece.first, indent));
            // switched off as a whole, or only some lines of it
            let around = links.get(path).into_iter().flat_map(|l| &l.gray).filter(|g| g.0 <= piece.at.0 && g.1 >= piece.last).max_by_key(|g| g.0);
            let gray = links.get(path).into_iter().flat_map(|l| &l.gray).filter(|g| around.is_none() && g.0 <= piece.last && g.1 >= piece.first).map(|g| (g.0.max(piece.first) - piece.first, g.1.min(piece.last) - piece.first, g.2.clone())).collect();
            map.tiles.push(Tile {
                file: map.files.len() - 1,
                kind: piece.kind,
                name: piece.name,
                owner: piece.owner,
                of: None,
                block: piece.block,
                test: piece.test || test_file,
                off: around.is_some() || (!known && off(piece.at)),
                why: around.map(|g| g.2.clone()).unwrap_or_default(),
                gray,
                line: piece.first + 1,
                late: file.late.as_ref().is_some_and(|l| l.has(piece.first, piece.last)),
                note: String::new(),
                code: own.iter().map(|l| l.get(indent..).unwrap_or("").trim_end().to_string()).collect(),
                changed: Vec::new(),
                removed: Vec::new(),
                turn: None,
                members,
                links: Vec::new(),
                whens: Vec::new(),
                // a function of a type: where its type goes, it goes
                open: piece.open == Open::Yes && shown.outside(path, piece.first..=piece.last),
                takes: piece.signature.takes,
                signature: piece.signature.text,
                gives: piece.signature.gives,
                derives: piece.derives,
                fails,
                holds: Vec::new(),
            });
        }
    }

    let moves: Vec<&given::Moves> = read.iter().map(|f| &f.facts.moves).collect();
    let mut leads: HashMap<(usize, At), given::Thing> = HashMap::new(); // a name -> what it means
    let mut later: Vec<(Late, (usize, At))> = Vec::new(); // doesn't run where it's written, and where that is
    for (number, file) in read.iter().enumerate() {
        let path = file.path.as_str();
        let Some(Links { list, changing, .. }) = links.get(path) else { continue };
        let facts = &file.facts;
        let lines: Vec<&str> = facts.text.lines().collect();
        let (uses, calls) = (&facts.uses, &facts.calls);
        let mut parts: BTreeMap<usize, Vec<&when::Place>> = BTreeMap::new(); // tile -> what doesn't always run in it
        for part in &facts.whens { if let Some(&tile) = place.get(&(path, part.from.0)) { parts.entry(tile).or_default().push(part); } }
        for (&tile, list) in &mut parts {
            list.sort_by_key(|p| (p.from, std::cmp::Reverse(p.to))); // whoever is around it comes first
            let mut open: Vec<usize> = Vec::new();
            for (i, p) in list.iter().enumerate() {
                while open.last().is_some_and(|&o| list[o].to <= p.from) { open.pop(); }
                map.tiles[tile].whens.push(When { word: p.word, what: p.what.clone(), line: p.at.0.saturating_sub(cut[tile].0), up: open.last().copied(), later: None, group: p.group });
                open.push(i);
                if map.tiles[tile].whens[i].is_later() { later.push((Late::When(tile, i), (number, p.at))); }
            }
            // what's around each place where it can stop. A `?` is "if this fails" itself
            let (first, indent) = cut[tile];
            for f in &mut map.tiles[tile].fails {
                let line = lines.get(first + f.line).copied().unwrap_or_default();
                let name = (first + f.line, line.char_indices().nth(line.get(..indent).map_or(0, |s| s.chars().count()) + f.from).map_or(line.len(), |c| c.0));
                f.when = list.iter().rposition(|p| p.from <= name && name < p.to && p.word != "if this fails");
            }
        }
        for link in list {
            let Some(&from) = place.get(&(path, link.line)) else { continue };
            // a tile, or a member of it
            let ends: Vec<(usize, usize, Option<usize>)> = link.targets.iter().filter_map(|Target { file, at: (line, byte) }| {
                let to = *place.get(&(file.as_str(), *line))?;
                // x.clone() leads to #[derive(Clone)]: nothing to see there
                if map.tiles[to].code.get(line - cut[to].0).is_some_and(|l| l.trim_start().starts_with("#[")) { return None }
                let member = named.get(&(file.as_str(), *line, *byte)).copied();
                // #[tokio::main] puts its own calls where the last line is: an `.await` there also "leads to" them
                let name = member.map_or(&map.tiles[to].name, |m| &map.tiles[to].members[m].name);
                let fits = match link.word { Word::Await => name == "poll" || name == "into_future", Word::Try => name == "from" || member.is_some_and(|m| map.tiles[to].members[m].kind == Kind::Variant), _ => true };
                fits.then_some((to, *line, member))
            }).collect();
            // `Self { total }` is a variable of this function too: the member is the one that leads somewhere
            if let Some(&(to, _, member)) = ends.iter().max_by_key(|e| (e.2.is_some(), e.0 != from)) && matches!(link.word, Word::Name | Word::Function) { leads.insert((number, (link.line, link.from)), (to, member)); }
            let Some((to, line, member)) = ends.into_iter().filter(|&(to, _, member)| to != from || member.is_some())
                .max_by_key(|&(to, _, member)| (member.is_some(), to != from)) else { continue };

            let (by, runs) = match link.word { Word::Await => (By::Await, true), Word::Try => (By::Try, true), Word::Operator => (By::Call, true), _ => (By::Call, false) };
            // `?` can also end in a variant, when a macro writes the `from`: #[from]
            let is_fn = member.map_or(map.tiles[to].kind, |m| map.tiles[to].members[m].kind) == Kind::Fn;
            let made = by == By::Try && member.is_some_and(|m| map.tiles[to].members[m].kind == Kind::Variant);
            let how = if made { Some(MAKE) } else { member.map(|m| &map.tiles[to].members[m]).filter(|m| matches!(m.kind, Kind::Field | Kind::Variant)).map(|m| {
                // can't tell: say so. Nothing can change a variant, only name it
                uses.how((link.line, link.from), &m.ty, changing, &lines).unwrap_or(if m.kind == Kind::Field { How::MayChange } else { How::Read }) as u8
            }) };
            let (first, indent) = cut[from];
            let target_line = member.map_or(line - cut[to].0, |m| map.tiles[to].members[m].at.unwrap_or(map.tiles[to].members[m].from).0);
            let line = link.line - first;
            let Some(code) = map.tiles[from].code.get(line) else { continue };
            let column = |byte: usize| code.get(..byte.saturating_sub(indent)).map(|s| s.chars().count());
            let (Some(start), Some(end)) = (column(link.from), column(link.to)) else { continue };
            let name = (link.line, link.from);
            let called = calls.get(&name).filter(|_| link.word == Word::Function);
            let when = parts.get(&from).and_then(|list| list.iter().rposition(|p| p.from <= name && name < p.to));
            let done = called.or(uses.ends.get(&name)).copied().unwrap_or((link.line, link.to));
            // as letters, like all places in a tile
            let done = (done.0.saturating_sub(first), lines.get(done.0).and_then(|l| l.get(indent.min(done.1)..done.1)).map_or(done.1, |s| s.chars().count()));
            let call = called.is_some() || (runs && (by == By::Call || is_fn));
            if is_fn && link.word == Word::Function && if call { !moves[number].waits.contains(&name) } else { moves[number].named.contains(&name) } { later.push((Late::Link(from, line, start), (number, name))); }
            map.tiles[from].links.push(Link { line, start, end, to, target: target_line, member, how, by, when, later: None,
                waits: call && moves[number].waits.contains(&name), fails: call && moves[number].fails.contains(&name), call, done });
        }
    }
    for tile in &mut map.tiles { tile.links.sort(); }

    let mut names: HashMap<(&str, usize, usize), &Target> = HashMap::new(); // where a name is -> what it means
    for (path, links) in links {
        for l in &links.list { if let Some(target) = l.targets.first() { names.insert((path, l.line, l.from), target); } }
    }
    for (tile, member, path, Held { at: (line, byte), hold, many, maybe, any }) in held {
        let Some(target) = names.get(&(path, line, byte)) else { continue }; // a library's
        let Some(&to) = place.get(&(target.file.as_str(), target.at.0)) else { continue };
        // S::Number names a trait and Price<Euro> a label, but neither is in there
        let held = &map.tiles[to];
        if (held.kind == Kind::Trait && !any) || (held.kind == Kind::Enum && held.members.is_empty()) { continue }
        map.tiles[tile].holds.push(Hold { member, to, how: hold as u8, many, maybe });
    }

    // `impl App` can be in any file, and two types can have the same name
    for (tile, path, line, byte) in types {
        let mut of = names.get(&(path, line, byte)).and_then(|t| place.get(&(t.file.as_str(), t.at.0))).copied();
        // `type Row = Line<Cell>;` is only another name for Line. That one can have another name too
        for _ in 0..8 { if let Some(to) = of && map.tiles[to].kind == Kind::Type { of = other_name(&map.tiles[to]); } }
        map.tiles[tile].of = of.filter(|&to| map.tiles[to].kind.is_type());
    }

    // a call through a trait can end up in any type that has it
    for (tile, path, line, byte) in traits {
        let list = links.get(path).map(|l| l.list.as_slice()).unwrap_or_default();
        let Some(target) = list.iter().find(|l| l.line == line && l.from == byte).and_then(|l| l.targets.first()) else { continue };
        let Some(&of) = place.get(&(target.file.as_str(), target.at.0)) else { continue };
        let member = map.tiles[of].members.iter().position(|m| m.name == map.tiles[tile].name);
        map.arrows.push(Arrow { from: of, member, to: tile, why: IMPLEMENTS.into() });
    }

    add_later(&mut map, later, &moves, &Known { read: &read, links, leads, named: &named, functions: &functions }, &place, &cut);

    if !left.is_empty() { map.left.push(format!("nothing in the code leads to: {}", left.join(", "))); }

    for (name, folder) in next { map.left.push(format!("{name}, another package it uses. To see it too, open {folder}")); }

    add_pages(&mut map, &read, &readme);
    add_begin(&mut map, &read, links, &place);
    add_notes(&mut map, &notes);
    let texts = read.into_iter().map(|f| (f.path, f.facts.text.clone())).collect();
    Ok((map.checked(), texts))
}

// files that don't count here, together with the others that have the same reason. That's on the `mod` line that leads there,
// or further up
fn off_files(read: &[files::File], links: &HashMap<String, Links>) -> Vec<(String, Vec<String>)> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for file in read.iter().filter(|f| links.get(&f.path).is_some_and(|l| l.off)) {
        let (mut here, mut why) = (file, String::new());
        for _ in 0..100 { // a hundred folders deep
            let Some(up) = here.parent.as_ref().and_then(|p| read.iter().find(|f| f.path == *p)) else { break };
            let name = here.path.trim_end_matches("/mod.rs").trim_end_matches(".rs").rsplit('/').next().unwrap_or_default();
            let lines: Vec<&str> = up.facts.text.lines().collect();
            let leads = |line: &str| line.split_once("mod ").is_some_and(|(_, rest)| rest.trim_start().trim_start_matches("r#").strip_prefix(name).is_some_and(|r| r.trim_start().starts_with(';')));
            if let Some(gray) = links.get(&up.path).and_then(|l| l.gray.iter().find(|g| lines.get(g.0..=g.1).is_some_and(|l| l.iter().any(|l| leads(l))))) { why = gray.2.clone(); break }
            here = up;
        }
        found.entry(why).or_default().push(file.path.clone());
    }
    let mut list: Vec<(String, Vec<String>)> = found.into_iter().collect();
    list.sort_by_key(|(_, files)| std::cmp::Reverse(files.len()));
    list
}

// the project's own introductions. A mod.rs with only a text isn't on the map, but its text is about its folder
fn add_pages(map: &mut Map, read: &[files::File], readme: &str) {
    let parts = intro::read(readme);
    if !parts.is_empty() { map.pages.push(Page { folder: None, file: None, home: true, path: "README.md".into(), lines: readme.lines().count(), parts }); }
    for file in read {
        let parts = intro::read(&file.intro);
        let folder = file.home.clone().unwrap_or_else(|| file.folder.clone());
        if parts.is_empty() || !map.folders.contains_key(&folder) { continue }
        map.pages.push(Page { folder: Some(folder), file: map.files.iter().position(|f| f.path == file.path), home: file.home.is_some(), path: file.path.clone(), lines: file.intro.trim().lines().count(), parts });
    }
}

// where you could begin: the programs. There are none? Then what the library gives to others, and its examples
fn add_begin(map: &mut Map, read: &[files::File], links: &HashMap<String, Links>, place: &HashMap<(&str, usize), usize>) {
    let mains = |kind: files::Start| -> Vec<usize> {
        let starts: HashSet<&str> = read.iter().filter(|f| f.start == Some(kind)).map(|f| f.path.as_str()).collect();
        (0..map.tiles.len()).filter(|&t| { let tile = &map.tiles[t]; tile.kind == Kind::Fn && tile.name == "main" && tile.owner.is_none() && !tile.off && starts.contains(map.files[tile.file].path.as_str()) }).collect()
    };
    // one that only helps the tests isn't what the project is for
    let helps = |path: &str| path.split('/').any(|name| name.starts_with("test") || name.starts_with("bench") || name.contains("-test"));
    let mut begin = Begin { programs: mains(files::Start::Program), examples: mains(files::Start::Example), gives: Vec::new() };
    begin.programs.retain(|&t| !helps(&map.files[map.tiles[t].file].path));
    let inside: HashMap<&str, usize> = map.files.iter().enumerate().map(|(i, f)| (f.path.as_str(), i)).collect();
    for file in read.iter().filter(|f| f.start == Some(files::Start::Library) && !helps(&f.path)) {
        let mut gives: Vec<Place> = Vec::new();
        for share in &file.facts.shares {
            match share {
                Share::Use { from, to, public: true, .. } => {
                    let names = links.get(&file.path).into_iter().flat_map(|l| &l.list).filter(|l| (*from..*to).contains(&(l.line, l.from)));
                    gives.extend(names.flat_map(|l| &l.targets).filter_map(|t| place.get(&(t.file.as_str(), t.at.0))).map(|&t| Place::Tile(t)));
                }
                // pub mod shop; is a whole folder, or a file
                Share::Mod(name) => {
                    let Some(there) = read.iter().find(|f| f.parent.as_ref() == Some(&file.path) && (f.path.ends_with(&format!("/{name}.rs")) || f.path.ends_with(&format!("/{name}/mod.rs")))) else { continue };
                    match (&there.home, inside.get(there.path.as_str())) { (Some(folder), _) if map.folders.contains_key(folder) => gives.push(Place::Folder(folder.clone())), (_, Some(&f)) => gives.push(Place::File(f)), _ => {} }
                }
                Share::Use { .. } => {}
            }
        }
        let direct = |t: usize| { let tile = &map.tiles[t]; tile.open && !tile.test && !tile.off && tile.kind != Kind::Impl && tile.owner.as_ref().is_none_or(|o| *o == tile.name) && map.files[tile.file].path == file.path };
        gives.extend((0..map.tiles.len()).filter(|&t| direct(t)).map(Place::Tile));
        let mut seen = HashSet::new();
        gives.retain(|p| match p { Place::Tile(t) => seen.insert(format!("{t}")), Place::Folder(f) => seen.insert(format!("/{f}")), Place::File(f) => seen.insert(format!("#{f}")), Place::Member(..) => false });
        if !gives.is_empty() { begin.gives.push((file.home.clone().unwrap_or_else(|| file.folder.clone()), gives)); }
    }
    map.begin = begin;
}

// something that doesn't run where it's written
enum Late { When(usize, usize), Link(usize, usize, usize) }

struct Known<'a> {
    read: &'a [files::File],
    links: &'a HashMap<String, Links>,
    leads: HashMap<(usize, At), given::Thing>,
    named: &'a HashMap<(&'a str, usize, usize), usize>,
    functions: &'a HashMap<(&'a str, At), usize>,
}
struct Names<'a> { known: &'a Known<'a>, map: &'a Map, place: &'a HashMap<(&'a str, usize), usize>, same: HashMap<given::Thing, Vec<given::Thing>> }

impl given::Names for Names<'_> {
    fn leads(&self, spot: (usize, At)) -> Option<given::Thing> { self.known.leads.get(&spot).copied() }
    fn outside(&self, (file, at): (usize, At)) -> Option<String> {
        let file = &self.known.read[file];
        let name = file.facts.text.lines().nth(at.0)?.get(at.1..)?.split(|c: char| !c.is_alphanumeric() && c != '_').next()?;
        Some(given::library(self.known.links.get(&file.path)?.outside.get(&at)?, name))
    }
    fn function(&self, (file, at): (usize, At)) -> Option<given::Thing> {
        let path = self.known.read[file].path.as_str();
        if let Some(&tile) = self.known.functions.get(&(path, at)) { return Some((tile, None)) }
        let member = *self.known.named.get(&(path, at.0, at.1))?;
        Some((*self.place.get(&(path, at.0))?, Some(member))).filter(|&t| given::Names::is_function(self, t))
    }
    fn is_function(&self, (tile, member): given::Thing) -> bool { member.map_or(self.map.tiles[tile].kind, |m| self.map.tiles[tile].members[m].kind) == Kind::Fn }
    fn has_self(&self, (tile, member): given::Thing) -> bool { !member.map_or(self.map.tiles[tile].takes, |m| self.map.tiles[tile].members[m].takes).is_empty() }
    fn part(&self, (tile, member): given::Thing, number: usize) -> Option<given::Thing> {
        let list = &self.map.tiles[tile].members;
        Some((tile, Some(list.iter().enumerate().filter(|(_, m)| m.kind == Kind::Field && m.inside == member).nth(number)?.0)))
    }
    fn owner(&self, (tile, _): given::Thing) -> Option<given::Thing> { self.map.tiles[tile].of.map(|t| (t, None)) }
    fn same(&self, thing: given::Thing) -> Vec<given::Thing> { self.same.get(&thing).cloned().unwrap_or_default() }
}

// closures, `async` blocks and functions that are only named: who runs them
fn add_later(map: &mut Map, later: Vec<(Late, (usize, At))>, moves: &[&given::Moves], known: &Known, place: &HashMap<(&str, usize), usize>, cut: &[(usize, usize)]) {
    let mut found = Vec::new();
    {
        let mut same: HashMap<given::Thing, Vec<given::Thing>> = HashMap::new();
        for a in map.arrows.iter().filter(|a| a.implements()) { same.entry((a.from, a.member)).or_default().push((a.to, None)); }
        let names = Names { known, map, place, same };
        let slow: HashSet<given::Thing> = moves.iter().enumerate().flat_map(|(file, m)| m.slow.iter().map(move |&at| (file, at))).filter_map(|spot| given::Names::function(&names, spot)).collect();
        let mut ways = given::Ways::new(moves, &names);
        for (what, spot) in later {
            let waits = match what {
                Late::When(tile, i) => map.tiles[tile].whens[i].word.starts_with("in an async"),
                Late::Link(tile, line, start) => {
                    let Some(l) = map.tiles[tile].links.iter().find(|l| (l.line, l.start) == (line, start)) else { continue };
                    if l.call && !slow.contains(&(l.to, l.member)) { continue }
                    l.call
                }
            };
            if matches!(what, Late::When(tile, i) if map.tiles[tile].whens[i].word.starts_with("in the function")) { continue }
            let fate = ways.follow(spot);
            let mut runs: Vec<(usize, usize)> = if waits { &fate.waits } else { &fate.runs }.iter().filter_map(|(file, at)| {
                let tile = *place.get(&(known.read[*file].path.as_str(), at.0))?;
                Some((tile, at.0.checked_sub(cut[tile].0)?))
            }).collect();
            runs.sort_unstable();
            runs.dedup();
            found.push((what, Later { runs, library: fate.library.join(", or ") }));
        }
    }
    for (what, later) in found {
        let id = Some(map.laters.len());
        map.laters.push(later);
        match what {
            Late::When(tile, i) => map.tiles[tile].whens[i].later = id,
            Late::Link(tile, line, start) => for l in map.tiles[tile].links.iter_mut().filter(|l| (l.line, l.start) == (line, start)) { l.later = id; },
        }
    }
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
            for share in &file.facts.shares {
                let Share::Use { from, to, stars, .. } = share else { continue };
                for link in links.get(&file.path).into_iter().flat_map(|l| &l.list).filter(|l| (*from..*to).contains(&(l.line, l.from))) {
                    it.named.extend(link.targets.iter().map(|t| (t.file.as_str(), t.at.0)));
                }
                all.extend(stars.iter().cloned());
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

fn add_notes(map: &mut Map, notes: &Notes) {
    for (from, to, why) in &notes.arrows {
        match (find(map, from), find(map, to)) {
            (Some(from), Some(to)) => map.arrows.push(Arrow { from, member: None, to, why: why.clone() }),
            (None, _) => map.problems.push(format!("a note mentions {from}, which isn't in the code")),
            _ => map.problems.push(format!("a note mentions {to}, which isn't in the code")),
        }
    }
    for (what, words) in &notes.texts {
        match place(map, what) {
            Some(Place::Tile(tile)) => map.tiles[tile].note = words.clone(),
            Some(Place::Folder(_) | Place::File(_)) => {} // has it already
            Some(Place::Member(..)) => map.problems.push(format!("{what} is a member: a comment in the code is the better place")),
            None => map.problems.push(format!("a note describes {what}, which isn't there")),
        }
    }
    for (name, steps) in &notes.tours {
        let mut found = Vec::new();
        for (what, text) in steps {
            match place(map, what) {
                Some(place) => found.push(Stop { place, text: text.clone() }),
                None => map.problems.push(format!("the tour “{name}” stops at {what}, which isn't there")),
            }
        }
        if !found.is_empty() { map.tours.push(Tour { name: name.clone(), steps: found }); }
    }
    check_rules(map, notes);
    if notes.texts.is_empty() { return }
    for folder in map.folders.keys().filter(|f| !notes.texts.contains_key(*f)) {
        map.problems.push(format!("the folder {folder} has no description"));
    }
    for file in map.files.iter().filter(|f| f.note.is_empty()) {
        map.problems.push(format!("{}/{} has no description", file.folder, file.name));
    }
}

// never utils -> app. `*` is every other folder
fn check_rules(map: &mut Map, notes: &Notes) {
    let arrows = folder_arrows(map);
    for (from, to, why) in &notes.rules {
        for name in [from, to] {
            if name != "*" && !map.folders.contains_key(name) { map.problems.push(format!("a rule mentions the folder {name}, which isn't there")); }
        }
        let fits = |rule: &str, folder: &str| rule == "*" || rule == folder;
        for (user, used) in &arrows {
            for name in used.keys().filter(|name| fits(from, user) && fits(to, name)) {
                map.broken.push(Broken { from: user.clone(), to: name.clone(), why: why.clone() });
            }
        }
    }
}

// how often each folder uses another. Tests may use anything
fn folder_arrows(map: &Map) -> BTreeMap<String, BTreeMap<String, usize>> {
    let folder = |tile: &Tile| map.files[tile.file].folder.clone();
    let mut arrows: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for tile in map.tiles.iter().filter(|t| !t.test) {
        for link in &tile.links {
            let (from, to) = (folder(tile), folder(&map.tiles[link.to]));
            if from != to { *arrows.entry(from).or_default().entry(to).or_default() += 1; }
        }
    }
    arrows
}

// "shop", "shop/cart.rs", "Cart::add" or "Cart.total"
fn place(map: &Map, name: &str) -> Option<Place> {
    if map.folders.contains_key(name) { return Some(Place::Folder(name.into())) }
    if let Some(file) = map.files.iter().position(|f| format!("{}/{}", f.folder, f.name) == name) { return Some(Place::File(file)) }
    if let Some(tile) = find(map, name) { return Some(Place::Tile(tile)) }
    // a member, or a function of a trait
    let (owner, member) = name.rsplit_once('.').or_else(|| name.rsplit_once("::"))?;
    map.tiles.iter().enumerate().filter(|(_, t)| t.name == owner)
        .find_map(|(tile, t)| Some(Place::Member(tile, t.members.iter().position(|m| m.name == member)?)))
}

// "Cart::add" or "round_up"
fn find(map: &Map, name: &str) -> Option<usize> {
    map.tiles.iter().position(|t| match name.rsplit_once("::") {
        Some((owner, name)) => t.name == name && t.owner.as_deref() == Some(owner),
        None => t.name == name,
    })
}

pub fn print(map: &Map) {
    let mut text = String::new();
    let links: usize = map.tiles.iter().map(|t| t.links.len()).sum();
    let members: usize = map.tiles.iter().map(|t| t.members.len()).sum();
    let _ = writeln!(text, "{}: {} files, {} pieces, {members} members, {links} links\n", map.name, map.files.len(), map.tiles.len());
    for (from, to) in folder_arrows(map) {
        let list: Vec<String> = to.iter().map(|(name, times)| format!("{name} ({times})")).collect();
        let _ = writeln!(text, "{from:>10} -> {}", list.join(", "));
    }
    for Broken { from, to, why } in &map.broken { let _ = writeln!(text, "broken rule: {from} uses {to}. {why}"); }
    for left in &map.left { let _ = writeln!(text, "not on the map: {left}"); }
    for problem in &map.problems { let _ = writeln!(text, "note: {problem}"); }
    let _ = std::io::stdout().write_all(text.as_bytes()); // nobody listening: fine
}
