use std::collections::{HashMap, HashSet};

use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};

use crate::data::{Kind, Map, Tile};
use crate::paint::{rect, Rect};

// where everything is on the map. One unit is one pixel at 100%

pub const FONT: f64 = 13.0;
pub const LINE: f64 = 18.0;
pub const PAD: f64 = 12.0;
pub const TOP: f64 = PAD * 0.7; // above the first line of code
const COUNT: f64 = 44.0; // room on the right of a member, for how often it's used

pub type Id = usize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum What { #[default] Folder, File, Type, Block, Tile, Member }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Section { Members, Functions }
impl Section { pub fn word(self) -> &'static str { match self { Section::Members => "members", Section::Functions => "functions" } } }

// anything that's drawn: folders > files > types > impl blocks > tiles > members
#[derive(Default, Clone)]
pub struct Box {
    pub what: What,
    pub name: String,
    pub note: String,
    pub x: f64, pub y: f64, pub w: f64, pub h: f64,
    pub k: f64, // how much bigger everything in this folder is drawn
    pub header: f64,
    pub parent: Option<Id>,
    pub children: Vec<Id>,
    pub members: Vec<Id>, // of a tile
    pub tile: usize, // for a tile and a member
    pub number: usize, // which member
    pub file: usize,
    pub section: Option<Section>,
    pub row: bool, // a member with a line of its own
    pub fresh: bool,
    pub off: bool, // all of it is switched off here
    pub opens: Option<f64>, // from this zoom on you see what's inside
    pub own: bool, // you moved something in here, so what's in it stays where you put it
    home: String, // what the memory calls it
    legible: f64, // from this zoom on you can read its name
    columns: Vec<Vec<Id>>,
    shift: (f64, f64),
}

pub struct FolderArrow { pub from: String, pub to: String, pub times: usize }

#[derive(Default)]
pub struct Plan {
    pub boxes: Vec<Box>,
    pub folders: Vec<Id>,
    pub arrows: Vec<FolderArrow>,
    pub inside: Vec<(Id, Id, usize)>, // files of one folder that use each other
    pub w: f64, pub h: f64,
    pub tiles: Vec<Option<Id>>, // tile -> its box. A hidden test has none
    keys: Vec<String>,
    named: HashMap<String, Id>,
}

// which column everything was in the last time. You remember where things are, so they stay
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Memory {
    #[serde(default)] columns: HashMap<String, HashMap<String, usize>>,
    #[serde(default)] levels: HashMap<String, usize>,
    #[serde(default)] pub own: HashMap<String, Own>, // where you put things yourself: a box, and what's in it. "": the whole map
    #[serde(skip)] held: HashMap<String, String>, // what was just moved. The others make room for it
}

// what's in a box, in the units of that box
#[derive(Default, Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Own { header: f64, spots: HashMap<String, Spot> }
#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Spot { x: f64, y: f64, w: f64, h: f64, k: f64 }

impl Memory {
    // it comes from a file, and anything can be in a file
    pub fn check(&mut self) { check(&mut self.own); }
}
pub fn check(all: &mut HashMap<String, Own>) {
    for own in all.values_mut() {
        own.spots.retain(|_, s| [s.x, s.y, s.w, s.h].iter().all(|n| n.abs() < 1e8) && s.k > 1e-3 && s.k < 1e4);
        if !(0.0..1e5).contains(&own.header) { own.header = 0.0; }
    }
}

// how far what's in it stays from its left side, and from each other
fn pad(what: What) -> f64 { match what { What::Folder => 60.0, What::File => 26.0, What::Type => 16.0, _ => 10.0 } }
pub fn gap(what: What) -> f64 { match what { What::Folder => 130.0, What::File => 24.0, What::Type => 16.0, _ => 10.0 } }

impl Plan {
    pub fn new(map: &Map, char_width: f64, tests: bool, memory: &mut Memory) -> Self {
        let mut it = Self { tiles: vec![None; map.tiles.len()], ..Default::default() };
        let mut files: Vec<Vec<usize>> = vec![Vec::new(); map.files.len()];
        for (id, tile) in map.tiles.iter().enumerate() { if !tile.test || tests { files[tile.file].push(id); } }

        let mut folders: IndexMap<&str, Id> = IndexMap::new();
        for (number, tiles) in files.iter().enumerate().filter(|(_, tiles)| !tiles.is_empty()) {
            let file = &map.files[number];
            let children = it.groups(map, tiles, char_width, memory, &file.path);
            let id = it.add(Box { what: What::File, name: file.name.clone(), note: file.note.clone(), file: number, children, ..Default::default() });
            it.pack(id, 1.35, memory, file.path.clone(), 0.0, 0.0);
            let folder = match folders.get(file.folder.as_str()) {
                Some(&folder) => folder,
                None => {
                    let note = map.folders.get(&file.folder).cloned().unwrap_or_default();
                    let folder = it.add(Box { what: What::Folder, name: file.folder.clone(), note, ..Default::default() });
                    folders.insert(&file.folder, folder);
                    folder
                }
            };
            it.boxes[folder].children.push(id);
        }
        it.folders = folders.values().copied().collect();
        for id in it.folders.clone() { let key = format!("{}/", it.boxes[id].name); it.pack(id, 1.45, memory, key, 0.0, 0.0); }

        it.arrows = folder_arrows(map, tests);
        let start = map.tiles.iter().find(|t| t.kind == Kind::Fn && t.name == "main" && t.owner.is_none()).map(|t| map.files[t.file].folder.as_str());
        it.place_folders(start, memory);
        for id in it.folders.clone() { let (x, y) = (it.boxes[id].x, it.boxes[id].y); it.place(map, id, x, y, None, char_width); }
        it.inside = it.file_arrows(map);
        it.name_all(map);
        memory.held.clear();
        it
    }

    fn add(&mut self, one: Box) -> Id { self.boxes.push(one); self.boxes.len() - 1 }

    // a type and its functions belong together
    fn groups(&mut self, map: &Map, tiles: &[usize], char_width: f64, memory: &mut Memory, path: &str) -> Vec<Id> {
        let mut children = Vec::new();
        type Blocks = IndexMap<(Section, String), Id>;
        let mut types: HashMap<&str, (Id, Blocks)> = HashMap::new();
        for &id in tiles {
            let tile = &map.tiles[id];
            let (w, h) = tile_size(tile, char_width);
            let own = self.add(Box { what: What::Tile, name: tile.name.clone(), tile: id, w, h, ..Default::default() });
            let Some(owner) = &tile.owner else { children.push(own); continue };
            let (group, blocks) = types.entry(owner).or_insert_with(|| {
                self.boxes.push(Box { what: What::Type, name: owner.clone(), ..Default::default() });
                children.push(self.boxes.len() - 1);
                (self.boxes.len() - 1, IndexMap::new())
            });
            if tile.block.is_none() && tile.kind == Kind::Impl { self.boxes[*group].children.push(own); continue }
            // what it's made of, and what it can do: never in one box
            let section = if tile.block.is_none() && tile.kind.is_type() { Section::Members } else { Section::Functions };
            let name = tile.block.clone().unwrap_or_else(|| if section == Section::Members { format!("{} {}", tile.kind.word(), tile.name) } else { format!("impl {owner}") });
            let block = *blocks.entry((section, name.clone())).or_insert_with(|| {
                self.boxes.push(Box { what: What::Block, section: Some(section), name, ..Default::default() });
                let block = self.boxes.len() - 1;
                self.boxes[*group].children.push(block);
                block
            });
            self.boxes[block].children.push(own);
        }
        let mut blocks: HashMap<Id, Vec<Id>> = types.into_values().map(|(id, blocks)| (id, blocks.into_values().collect())).collect();
        children.into_iter().map(|child| {
            if self.boxes[child].what != What::Type { return child }
            // nothing but itself: no sections needed
            if let [only] = self.boxes[child].children[..] {
                if self.boxes[only].what == What::Tile { return only }
                if self.boxes[only].section == Some(Section::Members) && let Some(&first) = self.boxes[only].children.first() { return first }
            }
            let key = format!("{path}/{}", self.boxes[child].name);
            for block in blocks.remove(&child).unwrap_or_default() {
                let one = &self.boxes[block];
                let least = (one.section.map_or(0, |s| s.word().len()) + letters(&one.name) + 3) as f64 * char_width;
                let key = format!("{key}/{}", one.name);
                self.pack(block, 1.2, memory, key, 28.0, least);
            }
            self.pack(child, 1.3, memory, key, 0.0, 0.0);
            child
        }).collect()
    }

    // Top to bottom, then the next column, in the order it's written. Picks the column height that comes closest to the
    // wanted shape without wasting space. Been here before? Then everything keeps its column, unless that got really ugly
    fn pack(&mut self, id: Id, shape: f64, memory: &mut Memory, key: String, header: f64, least: f64) {
        let list = self.boxes[id].children.clone();
        if list.is_empty() { return }
        let (gap, pad) = (gap(self.boxes[id].what), pad(self.boxes[id].what));
        let names = self.numbered(&list);
        self.boxes[id].home.clone_from(&key);
        if memory.own.contains_key(&key) { return self.keep_own(id, &list, &names, memory, &key, header, least) }
        // on the whole map a folder is a card, so there its shape matters more
        let care = if self.boxes[id].what == What::Folder { 1.2 } else { 0.6 };
        let high: Vec<f64> = list.iter().map(|&c| self.boxes[c].h).collect();
        let tallest = high.iter().copied().fold(0.0, f64::max);
        let total: f64 = high.iter().map(|h| h + gap).sum();
        // a split says for every child in which column it is
        let mut best: Option<Stack> = None;
        for i in 0..=40 {
            let limit = tallest + (total - tallest) * (i as f64 / 40.0).powi(2);
            let mut split = vec![Vec::new()];
            let mut y = 0.0;
            for (n, h) in high.iter().enumerate() {
                if y > 0.0 && y + h > limit + 0.01 { split.push(Vec::new()); y = 0.0; }
                if let Some(last) = split.last_mut() { last.push(n); }
                y += h + gap;
            }
            let tried = self.stack(&list, split, gap, shape, care);
            if best.as_ref().is_none_or(|b| tried.cost < b.cost) { best = Some(tried); }
        }
        let Some(mut best) = best else { return };
        if let Some(before) = memory.columns.get(&key) {
            let mut split: Vec<Vec<usize>> = Vec::new();
            let mut column = 0; // something new goes below what's written above it
            for (n, name) in names.iter().enumerate() {
                column = before.get(name).copied().unwrap_or(column).min(list.len());
                if split.len() <= column { split.resize(column + 1, Vec::new()); }
                split[column].push(n);
            }
            split.retain(|c| !c.is_empty());
            let same = self.stack(&list, split, gap, shape, care);
            if same.cost < best.cost * 1.35 { best = same; }
        }
        memory.columns.insert(key, best.split.iter().enumerate().flat_map(|(number, column)| column.iter().map(move |&n| (n, number))).map(|(n, number)| (names[n].clone(), number)).collect());

        let header = if header > 0.0 { header } else { (0.075 * (best.w * best.high).sqrt()).clamp(40.0, 150.0) };
        for &(n, x, y) in &best.spots { let child = &mut self.boxes[list[n]]; child.x = x + pad; child.y = y + header; }
        let columns: Vec<Vec<Id>> = best.split.iter().map(|c| c.iter().map(|&n| list[n]).collect()).collect();
        let one = &mut self.boxes[id];
        one.header = header;
        one.w = best.w + pad * 2.0;
        one.h = best.high + header + pad;
        one.columns = columns.clone();
        for column in columns {
            let w = self.widest(&column);
            for child in column { self.widen(child, w); }
        }
        self.widen(id, best.w.max(least) + pad * 2.0);
    }

    // You moved something in here: then everything in it stays where it is. What's new goes below what's written above it.
    // Something grew? Then the others make room
    #[allow(clippy::too_many_arguments)]
    fn keep_own(&mut self, id: Id, list: &[Id], names: &[String], memory: &mut Memory, key: &str, header: f64, least: f64) {
        let (gap, pad) = (gap(self.boxes[id].what), pad(self.boxes[id].what));
        let held = memory.held.get(key).and_then(|name| names.iter().position(|n| n == name));
        let Some(own) = memory.own.get_mut(key) else { return };
        if own.header <= 0.0 { own.header = if header > 0.0 { header } else { 40.0 }; }
        let known: Vec<Option<Spot>> = names.iter().map(|n| own.spots.get(n).copied()).collect();
        for (&child, spot) in list.iter().zip(&known) { if let Some(s) = spot { self.widen(child, s.w); } }
        let all: Vec<(Option<(f64, f64)>, f64, f64)> = list.iter().zip(&known).map(|(&c, s)| (s.map(|s| (s.x, s.y)), self.boxes[c].w, self.boxes[c].h)).collect();
        let spots = settle(&all, held, gap, (pad, own.header));
        for ((&child, name), r) in list.iter().zip(names).zip(&spots) {
            let one = &mut self.boxes[child];
            (one.x, one.y) = (r.x, r.y);
            own.spots.insert(name.clone(), Spot { x: r.x, y: r.y, w: r.w, h: r.h, k: 1.0 });
        }
        let one = &mut self.boxes[id];
        (one.own, one.header) = (true, own.header);
        one.w = spots.iter().map(Rect::right).fold(0.0, f64::max) + pad;
        one.h = spots.iter().map(Rect::bottom).fold(0.0, f64::max) + pad;
        self.widen(id, least + pad * 2.0);
    }

    // You put this box there. Writes it down, and where everything around it is: only what's in the way moves.
    // It never leaves the box it's in, because that's where its code is. That box grows along
    pub fn put(&self, id: Id, to: (f64, f64), memory: &mut Memory) {
        memory.held.clear();
        let (mut id, mut to) = (id, to);
        loop {
            let up = self.boxes[id].parent;
            let (list, key, x, y, k, edge) = match up {
                Some(up) => { let b = &self.boxes[up]; (&b.children, b.home.clone(), b.x, b.y, b.k, (pad(b.what), b.header / b.k)) }
                None => (&self.folders, String::new(), 0.0, 0.0, 1.0, (f64::MIN, f64::MIN)),
            };
            let own = memory.own.entry(key.clone()).or_default();
            own.header = edge.1.max(0.0);
            let (goal_x, goal_y) = ((to.0 - x) / k, (to.1 - y) / k);
            // over its left side, or its top: then it grows that way
            let (more_x, more_y) = ((edge.0 - goal_x).max(0.0), (edge.1 - goal_y).max(0.0));
            for (&child, name) in list.iter().zip(self.numbered(list)) {
                let b = &self.boxes[child];
                let (bx, by) = if child == id { (goal_x, goal_y) } else { ((b.x - x) / k, (b.y - y) / k) };
                if child == id { memory.held.insert(key.clone(), name.clone()); }
                own.spots.insert(name, Spot { x: bx + more_x, y: by + more_y, w: b.w / k, h: b.h / k, k: if up.is_some() { 1.0 } else { b.k } });
            }
            let Some(up) = up else { return };
            (id, to) = (up, (x - more_x * k, y - more_y * k));
        }
    }
    // back to how Strata puts it
    pub fn let_go(&self, id: Id, memory: &mut Memory) {
        memory.held.clear();
        let mut todo = vec![id];
        while let Some(id) = todo.pop() { memory.own.remove(&self.boxes[id].home); todo.extend(&self.boxes[id].children); }
    }

    fn widest(&self, column: &[Id]) -> f64 { column.iter().map(|&c| self.boxes[c].w).fold(0.0, f64::max) }

    // As wide as its column, and what's in it along with it: no holes next to a narrow one. A small file doesn't become
    // a huge empty one: it stops at one and a half times its size
    fn widen(&mut self, id: Id, mut w: f64) {
        let one = &mut self.boxes[id];
        if one.what == What::File { w = w.min(one.w * 1.5); }
        let more = w - one.w;
        if more < 0.5 { return }
        one.w = w;
        let columns = one.columns.clone();
        let widths: Vec<f64> = columns.iter().map(|c| self.widest(c)).collect();
        let all: f64 = widths.iter().sum();
        let mut moved = 0.0;
        for (column, wide) in columns.iter().zip(widths) {
            let part = more * wide / all;
            for &child in column { self.boxes[child].x += moved; self.widen(child, wide + part); }
            moved += part;
        }
    }

    // the columns next to each other. `cost`: how much room it takes, and how odd its shape is
    fn stack(&self, list: &[Id], split: Vec<Vec<usize>>, gap: f64, shape: f64, care: f64) -> Stack {
        let mut spots = Vec::with_capacity(list.len());
        let (mut x, mut high) = (0.0, 0.0f64);
        for column in &split {
            let (mut y, mut wide) = (0.0, 0.0f64);
            for &n in column { let one = &self.boxes[list[n]]; spots.push((n, x, y)); y += one.h + gap; wide = wide.max(one.w); }
            high = high.max(y - gap);
            x += wide + gap;
        }
        let w = x - gap;
        Stack { cost: w * high * (1.0 + care * (w / high / shape).ln().abs()), split, spots, w, high }
    }

    // a name for each, to find it again next time. Twice the same name: the second one gets a number
    fn numbered(&self, list: &[Id]) -> Vec<String> {
        let mut times: HashMap<String, usize> = HashMap::new();
        list.iter().map(|&id| {
            let one = &self.boxes[id];
            let what = match one.what { What::Folder => "folder", What::File => "file", What::Type => "type", What::Block => "block", What::Tile => "tile", What::Member => "member" };
            let name = format!("{what} {} {}", one.section.map_or("", Section::word), one.name);
            let n = times.entry(name.clone()).or_default();
            *n += 1;
            if *n > 1 { format!("{name} {}", *n - 1) } else { name }
        }).collect()
    }

    // which files of a folder use each other
    fn file_arrows(&self, map: &Map) -> Vec<(Id, Id, usize)> {
        let mut found: IndexMap<Id, IndexMap<Id, usize>> = IndexMap::new();
        let file = |tile: usize| self.tiles[tile].map(|id| self.file_of(id));
        for (id, tile) in map.tiles.iter().enumerate() {
            for link in &tile.links {
                let (Some(a), Some(b)) = (file(id), file(link.to)) else { continue };
                if a == b || self.boxes[a].parent != self.boxes[b].parent { continue }
                *found.entry(a).or_default().entry(b).or_default() += 1;
            }
        }
        found.into_iter().flat_map(|(from, list)| list.into_iter().map(move |(to, times)| (from, to, times))).collect()
    }

    pub fn file_of(&self, mut id: Id) -> Id {
        while self.boxes[id].what != What::File && let Some(up) = self.boxes[id].parent { id = up; }
        id
    }

    // who uses others goes above who is used, so the map reads from top to bottom
    fn place_folders(&mut self, start: Option<&str>, memory: &mut Memory) {
        let names: Vec<String> = self.folders.iter().map(|&f| self.boxes[f].name.clone()).collect();
        // how many steps from where the program starts
        let mut steps: IndexMap<&str, i64> = start.map(|s| (s, 0)).into_iter().collect();
        let mut at = 0;
        while let Some((&name, &step)) = steps.get_index(at) {
            at += 1;
            for a in self.arrows.iter().filter(|a| a.from == name) { steps.entry(&a.to).or_insert(step + 1); }
        }
        let step = |name: &str| steps.get(name).copied().unwrap_or(0);
        // two that use each other: the one closer to the start goes above. The same? Then the one that uses more
        let above = |a: &FolderArrow, b: &FolderArrow| (step(&a.from) - step(&a.to)).cmp(&0).then(b.times.cmp(&a.times)).then(a.from.cmp(&a.to)).is_gt();
        let two: HashMap<(&str, &str), &FolderArrow> = self.arrows.iter().map(|a| ((a.from.as_str(), a.to.as_str()), a)).collect();
        let known: Vec<&FolderArrow> = self.arrows.iter().filter(|a| !two.get(&(a.to.as_str(), a.from.as_str())).is_some_and(|b| above(a, b))).collect();
        let strong = untangled(&known, &names);

        let mut row = vec![0; names.len()];
        for _ in 0..names.len() {
            let mut moved = false;
            for &(from, to) in &strong {
                if row[to] <= row[from] && row[from] + 1 < names.len() { row[to] = row[from] + 1; moved = true; }
            }
            if !moved { break }
        }
        for (name, row) in names.iter().zip(&mut row) { *row = *memory.levels.entry(name.clone()).or_insert(*row); } // where it was
        let mut rows: std::collections::BTreeMap<usize, Vec<Id>> = Default::default();
        for (&folder, &row) in self.folders.iter().zip(&row) { rows.entry(row).or_default().push(folder); }
        // a very long row makes everything tiny: it goes on below
        let most = ((names.len() as f64 * 2.0).sqrt().ceil() as usize).max(6);
        let used: Vec<Vec<Id>> = rows.into_values().flat_map(|list| {
            let size = list.len().div_ceil(list.len().div_ceil(most));
            list.chunks(size).map(<[Id]>::to_vec).collect::<Vec<_>>()
        }).collect();
        if used.is_empty() { return }

        // A small folder still needs room for its name. It doesn't just get a bigger box: what's in it grows along, so a box
        // always fits its contents. Bigger boxes make the map bigger, so a few rounds. It never settles? Then they get less
        let own: Vec<(Id, f64, f64)> = self.folders.iter().map(|&f| (f, self.boxes[f].w, self.boxes[f].h)).collect();
        let wide = |boxes: &[Box], list: &[Id], gap: f64| list.iter().map(|&f| boxes[f].w + gap).sum::<f64>() - gap;
        let high = |boxes: &[Box], list: &[Id]| list.iter().map(|&f| boxes[f].h).fold(0.0, f64::max);
        let widest = |boxes: &[Box], gap: f64| used.iter().map(|list| wide(boxes, list, gap)).fold(0.0, f64::max);
        let (mut gap, mut part, mut settled) = (0.0, 1.0, false);
        while !settled && part > 0.05 {
            for &(f, w, h) in &own { self.boxes[f].w = w; self.boxes[f].h = h; }
            gap = 0.0;
            let mut before = 0.0;
            for _ in 0..14 {
                let width = widest(&self.boxes, gap);
                let height = used.iter().map(|list| high(&self.boxes, list) + gap).sum::<f64>() - gap;
                let screen = width.max(height * 1.4);
                settled = screen < before * 1.02;
                before = screen;
                gap = screen * 0.034 * part;
                for &(f, w, h) in &own {
                    let least = (screen * 0.15 * part, screen * 0.072 * part);
                    let (a, b) = (least.0 / w, least.1 / h);
                    let k = a.max(b).min(1.6 * a.min(b)).max(1.0); // a very long one doesn't have to be as wide as the others
                    let one = &mut self.boxes[f];
                    one.k = k;
                    one.w = (w * k).max(least.0 * 0.7);
                    one.h = (h * k).max(least.1 * 0.7);
                }
                if settled { break }
            }
            part *= 0.85;
        }
        // you put them somewhere yourself? Then only the new ones go where there's room
        let mine = memory.own.get("").cloned();
        if let Some(mine) = &mine {
            for &(f, w, h) in &own {
                let one = &mut self.boxes[f];
                if let Some(s) = mine.spots.get(&format!("folder  {}", one.name)) { (one.k, one.w, one.h) = (s.k, (w * s.k).max(s.w), (h * s.k).max(s.h)); }
            }
        }
        for &(f, w, h) in own.iter().filter(|o| !self.boxes[o.0].own).collect::<Vec<_>>() { let one = &mut self.boxes[f]; one.shift = ((one.w - w * one.k) / 2.0, (one.h - h * one.k) / 2.0); }
        let width = widest(&self.boxes, gap);
        let mut y = 0.0;
        for list in &used {
            let mut x = (width - wide(&self.boxes, list, gap)) / 2.0;
            let tall = high(&self.boxes, list);
            for &f in list { let one = &mut self.boxes[f]; one.x = x; one.y = y + (tall - one.h) / 2.0; x += one.w + gap; }
            y += tall + gap;
        }
        (self.w, self.h) = (width, y - gap);
        let Some(mut mine) = mine else { return };
        let list = self.folders.clone();
        let names = self.numbered(&list);
        let all: Vec<(Option<(f64, f64)>, f64, f64)> = list.iter().zip(&names).map(|(&f, n)| (mine.spots.get(n).map(|s| (s.x, s.y)), self.boxes[f].w, self.boxes[f].h)).collect();
        let held = memory.held.get("").and_then(|name| names.iter().position(|n| n == name));
        let spots = settle(&all, held, gap * 0.5, (f64::MIN, f64::MIN));
        // the map starts at 0, 0
        let (left, top) = (spots.iter().map(|r| r.x).fold(f64::MAX, f64::min), spots.iter().map(|r| r.y).fold(f64::MAX, f64::min));
        for ((&f, name), r) in list.iter().zip(names).zip(&spots) {
            let one = &mut self.boxes[f];
            (one.x, one.y) = (r.x - left, r.y - top);
            mine.spots.insert(name, Spot { x: one.x, y: one.y, w: one.w, h: one.h, k: one.k });
        }
        (self.w, self.h) = (spots.iter().map(Rect::right).fold(0.0, f64::max) - left, spots.iter().map(Rect::bottom).fold(0.0, f64::max) - top);
        memory.own.insert(String::new(), mine);
    }

    // from "inside its parent" to "on the map"
    fn place(&mut self, map: &Map, id: Id, x: f64, y: f64, parent: Option<Id>, char_width: f64) {
        let k = parent.map(|p| self.boxes[p].k);
        let one = &mut self.boxes[id];
        (one.x, one.y, one.parent) = (x, y, parent);
        if let Some(k) = k { one.k = k; one.w *= k; one.h *= k; }
        one.header *= one.k;
        let long = letters(&one.name) as f64;
        if one.what == What::Tile {
            self.tiles[one.tile] = Some(id);
            one.fresh = map.tiles[one.tile].fresh();
            one.off = map.tiles[one.tile].off;
            one.legible = (5.0 / (0.75 * one.h)).max((long * 3.05 + 6.0) / one.w);
            let one = one.clone();
            let members = member_boxes(&one, id, &map.tiles[one.tile], char_width);
            let first = self.boxes.len();
            self.boxes.extend(members);
            self.boxes[id].members = (first..self.boxes.len()).collect();
            return;
        }
        let (k, shift, children) = (one.k, one.shift, one.children.clone());
        for &child in &children {
            let (cx, cy) = (self.boxes[child].x, self.boxes[child].y);
            self.place(map, child, x + shift.0 + cx * k, y + shift.1 + cy * k, Some(id), char_width);
        }
        // it opens when you can read the names of most of what's inside, not at a fixed size
        let mut names: Vec<f64> = children.iter().flat_map(|&c| if self.boxes[c].what == What::Block { self.boxes[c].children.clone() } else { vec![c] }).map(|c| self.boxes[c].legible).collect();
        names.sort_by(f64::total_cmp);
        let fresh = children.iter().any(|&c| self.boxes[c].fresh);
        let off = !children.is_empty() && children.iter().all(|&c| self.boxes[c].off);
        let one = &mut self.boxes[id];
        one.fresh = fresh;
        one.off = off;
        one.legible = (10.0 / one.h).max((long * 4.2 + 20.0) / one.w);
        let usual = if one.what == What::File { 262.0 } else { 106.0 } / (one.w * one.h).sqrt();
        let most = names.get((names.len() as f64 * 0.6) as usize).copied().unwrap_or(0.0);
        one.opens = Some((usual * 1.5).min((usual * 0.75).max(most)));
    }

    // --- what a box is called, so we find it again in the next map

    fn name_all(&mut self, map: &Map) {
        let mut keys = vec![String::new(); self.boxes.len()];
        let mut todo: Vec<Id> = self.folders.iter().rev().copied().collect();
        while let Some(id) = todo.pop() {
            let one = &self.boxes[id];
            let up = one.parent.map(|p| keys[p].as_str()).unwrap_or_default();
            let key = match one.what {
                What::Member => {
                    let tile = &map.tiles[one.tile];
                    let inside = tile.members[one.number].inside.map(|i| format!("{}.", tile.members[i].name)).unwrap_or_default();
                    format!("{up}.{inside}{}", one.name)
                }
                What::Tile => { let tile = &map.tiles[one.tile]; format!("{}/{}/{}", map.files[tile.file].path, tile.block.as_deref().unwrap_or_default(), map.full(one.tile)) }
                What::File => map.files[one.file].path.clone(),
                _ if one.parent.is_some() => format!("{up}/{}", one.name),
                _ => one.name.clone(),
            };
            self.named.entry(key.clone()).or_insert(id);
            keys[id] = key;
            todo.extend(one.children.iter().chain(&one.members).rev());
        }
        self.keys = keys;
    }

    pub fn key(&self, id: Id) -> &str { self.keys.get(id).map_or("", String::as_str) }
    pub fn find(&self, key: &str) -> Option<Id> { self.named.get(key).copied() }

    // --- small questions

    pub fn is_tile(&self, id: Id) -> bool { self.boxes[id].what == What::Tile }
    pub fn is_member(&self, id: Id) -> bool { self.boxes[id].what == What::Member }
    pub fn member(&self, tile: usize, number: usize) -> Option<Id> { self.boxes[self.tiles[tile]?].members.get(number).copied() }

    // every box you can go to, from top to bottom
    pub fn in_order(&self) -> Vec<Id> {
        let (mut found, mut todo) = (Vec::new(), self.folders.iter().rev().copied().collect::<Vec<_>>());
        while let Some(id) = todo.pop() { found.push(id); let b = &self.boxes[id]; todo.extend(b.children.iter().chain(&b.members).rev()); }
        found
    }

    // it and everything above it
    pub fn up(&self, id: Id) -> impl Iterator<Item = Id> { std::iter::successors(Some(id), |&id| self.boxes[id].parent) }

    // every tile in it
    pub fn all(&self, id: Id) -> Vec<Id> {
        let (mut found, mut todo) = (Vec::new(), vec![id]);
        while let Some(id) = todo.pop() { if self.is_tile(id) { found.push(id); } else { todo.extend(self.boxes[id].children.iter().rev()); } }
        found
    }

    pub fn y_of(&self, tile: Id, line: f64) -> f64 { let one = &self.boxes[tile]; one.y + (TOP + line * LINE) * one.k }
}

// Nobody on top of somebody else. `first` keeps its place, the others do too if they can. If not, they go to the closest free
// spot, and rather down than aside: that keeps columns columns. No place yet? Then below the one before it
fn settle(all: &[(Option<(f64, f64)>, f64, f64)], first: Option<usize>, gap: f64, least: (f64, f64)) -> Vec<Rect> {
    let mut out = vec![Rect::default(); all.len()];
    let mut order: Vec<usize> = (0..all.len()).collect();
    let place = |n: usize| all[n].0.unwrap_or((f64::MAX, f64::MAX));
    order.sort_by(|&a, &b| (Some(b) == first).cmp(&(Some(a) == first)).then(place(a).1.total_cmp(&place(b).1)).then(place(a).0.total_cmp(&place(b).0)).then(a.cmp(&b)));
    let mut done: Vec<Rect> = Vec::with_capacity(all.len());
    // you can put them closer together than Strata does
    let near = gap * 0.4 - 0.01;
    for n in order {
        let (spot, w, h) = all[n];
        let above = || n.checked_sub(1).map_or((least.0.max(0.0), least.1.max(0.0)), |up| (out[up].x, out[up].bottom() + gap));
        let (x, y) = spot.unwrap_or_else(above);
        let mut r = rect(x.max(least.0), y.max(least.1), w, h);
        let free = |r: &Rect| !done.iter().any(|o| r.x < o.right() + near && o.x < r.right() + near && r.y < o.bottom() + near && o.y < r.bottom() + near);
        if !free(&r) {
            let mut tries: Vec<(f64, Rect)> = done.iter().flat_map(|o| [(r.x, o.bottom() + gap), (r.x, o.y - h - gap), (o.right() + gap, r.y), (o.x - w - gap, r.y)])
                .filter(|t| t.0 >= least.0 && t.1 >= least.1)
                .map(|(x, y)| ((x - r.x).abs() * 2.0 + (y - r.y).max((r.y - y) * 1.5), rect(x, y, w, h))).collect();
            tries.sort_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, better)) = tries.into_iter().find(|t| free(&t.1)) { r = better; }
        }
        done.push(r);
        out[n] = r;
    }
    out
}

struct Stack { split: Vec<Vec<usize>>, spots: Vec<(usize, f64, f64)>, w: f64, high: f64, cost: f64 }

pub fn letters(text: &str) -> usize { text.chars().count() }

fn tile_size(tile: &Tile, char_width: f64) -> (f64, f64) {
    let longest = tile.code.iter().map(|l| letters(l)).max().unwrap_or(0) as f64;
    ((longest * char_width + PAD * 2.0).max(110.0) + if tile.members.is_empty() { 0.0 } else { COUNT }, tile.code.len() as f64 * LINE + TOP * 2.0)
}

// a member gets the whole row, unless it shares its line with others: struct Id(u32), Pan { by: f32 }
fn member_boxes(up: &Box, parent: Id, tile: &Tile, char_width: f64) -> Vec<Box> {
    let own = tile.own_line();
    tile.members.iter().enumerate().map(|(number, m)| {
        let shares = m.inside.is_some() || m.from.0 == own || tile.members.iter().enumerate().any(|(o, other)| o != number && other.inside.is_none() && other.from.0 <= m.to.0 && other.to.0 >= m.from.0);
        let (row, one) = (!shares, m.from.0 == m.to.0);
        Box {
            what: What::Member, name: m.name.clone(), tile: up.tile, number, row, parent: Some(parent), k: up.k,
            x: up.x + if row || !one { 0.0 } else { (PAD + m.from.1 as f64 * char_width - 3.0) * up.k },
            w: if row || !one { up.w } else { (m.to.1.saturating_sub(m.from.1) as f64 * char_width + 6.0) * up.k },
            y: up.y + (TOP + m.from.0 as f64 * LINE) * up.k,
            h: (m.to.0 - m.from.0 + 1) as f64 * LINE * up.k,
            ..Default::default()
        }
    }).collect()
}

// how often each folder uses another
fn folder_arrows(map: &Map, tests: bool) -> Vec<FolderArrow> {
    let mut count: IndexMap<(&str, &str), usize> = IndexMap::new();
    let folder = |tile: &Tile| map.files[tile.file].folder.as_str();
    for a in &map.tiles {
        for b in a.links.iter().map(|l| &map.tiles[l.to]) {
            if (!tests && (a.test || b.test)) || folder(a) == folder(b) { continue }
            *count.entry((folder(a), folder(b))).or_default() += 1;
        }
    }
    count.into_iter().map(|((from, to), times)| FolderArrow { from: from.into(), to: to.into(), times }).collect()
}

// a uses b, b uses c, c uses a: nobody is on top. The arrows used most decide who goes above who. One that would close
// the circle doesn't count, and neither does one that only makes a taller tower of folders that all use each other
fn untangled(arrows: &[&FolderArrow], names: &[String]) -> Vec<(usize, usize)> {
    let at: HashMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let known: Vec<(usize, usize, usize)> = arrows.iter().filter_map(|a| Some((*at.get(a.from.as_str())?, *at.get(a.to.as_str())?, a.times))).collect();
    let mut next = vec![Vec::new(); names.len()];
    for &(from, to, _) in &known { next[from].push(to); }
    let all: Vec<HashSet<usize>> = (0..names.len()).map(|n| reach(n, &next)).collect();
    let circle = |a: &(usize, usize, usize)| all[a.1].contains(&a.0);

    let (mut next, mut before) = (vec![Vec::new(); names.len()], vec![Vec::new(); names.len()]);
    let mut kept = Vec::new();
    let mut add = |(from, to): (usize, usize), next: &mut Vec<Vec<usize>>, before: &mut Vec<Vec<usize>>| { next[from].push(to); before[to].push(from); kept.push((from, to)); };
    for a in known.iter().filter(|a| !circle(a)) { add((a.0, a.1), &mut next, &mut before); }
    let mut seen = HashMap::new();
    let deepest = (0..names.len()).map(|n| deep(n, &next, &mut seen)).max().unwrap_or(0);
    let most = (((names.len() as f64 * 1.5).sqrt().ceil() as usize).saturating_sub(1)).max(deepest);
    let mut rest: Vec<_> = known.iter().filter(|a| circle(a)).collect();
    rest.sort_by_key(|a| std::cmp::Reverse(a.2));
    for &&(from, to, _) in &rest {
        if reach(to, &next).contains(&from) || deep(from, &before, &mut HashMap::new()) + 1 + deep(to, &next, &mut HashMap::new()) > most { continue }
        add((from, to), &mut next, &mut before);
    }
    kept
}

fn reach(from: usize, next: &[Vec<usize>]) -> HashSet<usize> {
    let mut seen: IndexSet<usize> = IndexSet::from([from]);
    let mut at = 0;
    while let Some(&here) = seen.get_index(at) { at += 1; seen.extend(next[here].iter().copied()); }
    seen.into_iter().collect()
}

// how many are below it, or above it. There are no circles in these ways
fn deep(from: usize, ways: &[Vec<usize>], seen: &mut HashMap<usize, usize>) -> usize {
    if let Some(&known) = seen.get(&from) { return known }
    let most = ways[from].iter().map(|&n| 1 + deep(n, ways, seen)).max().unwrap_or(0);
    seen.insert(from, most);
    most
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(all: &[Rect]) -> bool { all.iter().enumerate().all(|(i, a)| all[i + 1..].iter().all(|b| { let both = a.both(b); both.w <= 0.0 || both.h <= 0.0 })) }

    #[test]
    fn the_others_make_room() {
        let column = |n: usize| (Some((10.0, 40.0 + n as f64 * 60.0)), 100.0, 50.0);
        // the last one is put on top of the second one
        let all = [column(0), column(1), column(2), (Some((12.0, 95.0)), 100.0, 50.0)];
        let out = settle(&all, Some(3), 10.0, (10.0, 40.0));
        assert_eq!((out[3].x, out[3].y), (12.0, 95.0));
        assert_eq!((out[0].x, out[0].y), (10.0, 40.0));
        assert!(out[1].y > out[3].y && out[2].y > out[1].y, "{out:?}");
        assert!(apart(&out) && out.iter().all(|r| r.x >= 10.0 && r.y >= 40.0));
    }

    #[test]
    fn nothing_moves_without_a_reason() {
        let all: Vec<_> = (0..40).map(|n| (Some((10.0 + (n % 5) as f64 * 110.0, 40.0 + (n / 5) as f64 * 60.0)), 100.0, 50.0)).collect();
        let out = settle(&all, None, 10.0, (10.0, 40.0));
        assert!(out.iter().zip(&all).all(|(r, a)| Some((r.x, r.y)) == a.0));
        // new ones find a place, also when there's no old one at all
        let new = vec![(None, 100.0, 50.0); 30];
        assert!(apart(&settle(&new, None, 10.0, (10.0, 40.0))) && apart(&settle(&new, None, 10.0, (f64::MIN, f64::MIN))));
        // everything on one spot
        let heap = vec![(Some((0.0, 0.0)), 100.0, 50.0); 60];
        assert!(apart(&settle(&heap, Some(7), 10.0, (10.0, 40.0))));
    }

    #[test]
    fn a_strange_file_does_no_harm() {
        let mut memory: Memory = serde_json::from_str(r#"{"own":{"a":{"header":-4,"spots":{"x":{"x":1e300,"k":1},"y":{"x":5,"y":6,"w":7,"h":8,"k":1},"z":{"k":0}}}}}"#).unwrap();
        memory.check();
        assert_eq!(memory.own["a"].spots.keys().collect::<Vec<_>>(), ["y"]);
        assert_eq!(memory.own["a"].header, 0.0);
    }
}
