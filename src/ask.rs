use std::collections::{HashMap, HashSet};

use indexmap::{IndexMap, IndexSet};

use crate::data::{By, Kind, CHANGE, CRASH, MAY, OWN, READ};
use crate::graph::{allowed, Between, Not, Step, Steps, What};
use crate::layout::{Id, What as Box_};
use crate::order::{order, Order};
use crate::paint::{color, Color};
use crate::view::{Camera, End, Line, View, FRESH, GONE, IN, OUT, WHITE};
use crate::world::World;

// what you can ask about the selected thing, and what lights up as the answer

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask {
    Down,   // everything the selected function can set off
    Up,     // everything that can lead to it
    Holds,  // what a type is made of, all the way down, and who has it
    Way,    // from one thing to another
    Impact, // what your change can affect
    Read,   // your change, one piece after the other
    Text,   // the code with these words
    Crash, Unused, OnlyTests, Both,
    Arrow,  // the lines behind an arrow
    Problem, // one thing the compiler says. `text`: which one
}

#[derive(Clone, PartialEq, Debug)]
pub struct Mode {
    pub ask: Ask,
    pub changing: bool, // only what can change it
    pub from: String, pub to: String, // see Plan::key
    pub all: Option<bool>, // light up every way, or only the shortest
    pub text: String,
    pub opened: Vec<Key>, // the cards that show more
    pub not: Vec<(String, String)>, // "not this way": which function, and which condition in it
    pub turned: bool, // what's used comes before who uses it
}

impl Mode {
    pub fn new(ask: Ask) -> Self { Self { ask, changing: false, from: String::new(), to: String::new(), all: None, text: String::new(), opened: Vec::new(), not: Vec::new(), turned: false } }
    pub fn between(ask: Ask, from: &str, to: &str) -> Self { Self { from: from.into(), to: to.into(), ..Self::new(ask) } }
    pub fn changing(self, changing: bool) -> Self { Self { changing, ..self } }
}

// a card of the strip
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key { Step(Step), Type(usize), Start, End, Between(Step, Step) } // the last one: what's written between two

pub type Words = Vec<(usize, Vec<(usize, usize, usize)>)>; // tile -> line, column, how long

pub enum Data {
    None,
    Steps { steps: Steps, starts: Vec<Step>, direct: bool, changed: Vec<Id> },
    Holds { inside: usize, above: usize },
    Way { a: Id, b: Id, found: Option<Between>, all: bool, back: bool, can_change: bool },
    Impact { changed: Vec<usize>, steps: Steps, tests: Vec<usize> },
    Read(Order),
    Text(Words),
    Crash(Vec<usize>),
    List(Vec<What>, usize), // and how many it leaves out, because a macro says their name
    Pairs(Vec<(usize, usize)>), // arrows of the plan
    Arrow { a: Id, b: Id, found: Vec<(usize, Vec<usize>)> },
    Problem(usize), // of the view's `problems`
}

const DIM: Color = color(0x696969);

impl View {
    pub fn seen(&self, tile: usize) -> bool { self.plan.tiles[tile].is_some() }
    pub fn light(&mut self, tile: usize, step: usize, side: Color) { if self.seen(tile) { self.lit.entry(tile).or_insert((step, side)); } }
    pub fn step_box(&self, step: Step) -> Option<Id> { match step.member { None => self.plan.tiles[step.tile], Some(m) => self.plan.member(step.tile, m) } }

    // the selected thing as a tile, or a member of one
    pub fn what(&self, id: Id) -> Option<What> {
        let b = &self.plan.boxes[id];
        match b.what { Box_::Tile => Some((b.tile, None)), Box_::Member => Some((b.tile, Some(b.number))), _ => None }
    }
    pub fn kind(&self, (tile, member): What) -> Kind { let t = &self.world.map.tiles[tile]; member.map_or(t.kind, |m| t.members[m].kind) }
    // it as something that runs
    pub fn start_of(&self, id: Id) -> Option<Step> { self.what(id).filter(|&w| self.kind(w) == Kind::Fn).map(|(tile, member)| Step { tile, member }) }
    // it as something a way can lead to
    pub fn ends_of(&self, id: Id, changing: bool) -> Option<Vec<Step>> { self.what(id).map(|w| self.world.graph.ends(&self.world.map, w, changing && w.1.is_some())) }
    // what you said "not this way" to
    pub fn refused(&self, mode: &Mode) -> Not {
        let mut not = Not::new();
        for (key, sign) in &mode.not { if let Some((tile, _)) = self.plan.find(key).and_then(|id| self.what(id)) { not.entry(tile).or_default().insert(sign.clone()); } }
        not
    }
    // where this function uses a type or a member: the place that changes it, and else the one that needs the least
    pub fn use_of(&self, user: usize, (tile, member): What, changing: bool, not: &Not) -> Option<usize> {
        let none = HashSet::new();
        let signs = not.get(&user).unwrap_or(&none);
        let fits = |l: &crate::data::Link| l.to == tile && (member.is_none() || l.member == member);
        let strong = allowed(&self.world.map, user, signs, |l| fits(l) && l.changes());
        if changing { strong } else { strong.or_else(|| allowed(&self.world.map, user, signs, fits)) }
    }
    fn end(&self, step: Step) -> End { End::Box(self.step_box(step).unwrap_or(0)) }

    // --- one step away

    // every use of a member that you can see: tile -> line and how, of each
    pub fn uses_of(&self, tile: usize, member: usize) -> IndexMap<usize, Vec<(usize, u8)>> {
        let mut found: IndexMap<usize, Vec<(usize, u8)>> = IndexMap::new();
        for u in self.world.graph.users[tile].iter().filter(|u| u.member == Some(member) && self.seen(u.who)) { found.entry(u.who).or_default().push((u.line, u.how.unwrap_or(READ))); }
        found
    }

    pub fn light_member(&mut self, id: Id) {
        let Some((tile, Some(member))) = self.what(id) else { return };
        self.light(tile, 0, DIM);
        for (user, list) in self.uses_of(tile, member) {
            if user == tile { continue }
            self.light(user, 1, IN);
            // solid: something is changed or made there. Dashed: only read
            let strong = list.iter().filter(|u| u.1 != READ).map(|u| u.0).min();
            let line = strong.or(list.iter().map(|u| u.0).min()).unwrap_or(0);
            let Some(from) = self.plan.tiles[user] else { continue };
            self.lines.push(Line { from: End::Line(from, line), to: End::Box(id), out: false, step: 0, dash: strong.is_none() });
        }
    }

    pub fn light_tile(&mut self, tile: usize, links: &Near) {
        self.light(tile, 0, DIM);
        let world = self.world.clone();
        let mut add = |from: usize, to: usize, out: bool| {
            self.light(if out { to } else { from }, 1, if out { OUT } else { IN });
            let (Some(a), Some(b)) = (self.plan.tiles[from], self.plan.tiles[to]) else { return };
            // from the first line that uses it
            let line = world.map.tiles[from].links.iter().find(|l| l.to == to).map(|l| l.line);
            self.lines.push(Line { from: line.map_or(End::Box(a), |l| End::Line(a, l)), to: End::Box(b), out, step: 0, dash: false });
        };
        for &to in links.calls.iter().chain(&links.waits).chain(&links.errors).chain(&links.impls).chain(links.notes.iter().map(|n| &n.0)).chain(&links.uses) { add(tile, to, true); }
        for &from in links.called_by.iter().chain(&links.waited_by).chain(&links.errors_by).chain(&links.used_by) { add(from, tile, false); }
    }

    // all of these, with every arrow between them
    // `passed`: also a dashed line from who only passes one on
    fn light_steps(&mut self, steps: &Steps, out: bool, passed: bool) {
        for (step, &far) in steps { self.light(step.tile, far, if far == 0 { WHITE } else if out { OUT } else { IN }); }
        let world = self.world.clone();
        for (&step, &far) in steps {
            let line = |tile: usize, link: usize| world.map.tiles[tile].links[link].line;
            for (to, link) in world.graph.after(step) {
                let (Some(&other), Some(tile)) = (steps.get(&to), self.plan.tiles[step.tile]) else { continue };
                self.lines.push(Line { from: link.map_or(self.end(step), |l| End::Line(tile, line(step.tile, l))), to: self.end(to), out, step: far.min(other), dash: false });
            }
            if !passed { continue }
            for (from, link) in world.graph.named(&world.map, step) {
                let (Some(&other), Some(tile)) = (steps.get(&from), self.plan.tiles[from.tile]) else { continue };
                self.lines.push(Line { from: End::Line(tile, line(from.tile, link)), to: self.end(step), out, step: far.min(other), dash: true });
            }
        }
    }

    // --- the questions. None: it's about something that's gone

    pub fn ask(&mut self, mode: &Mode) -> Option<Data> {
        match mode.ask {
            Ask::Holds => self.ask_holds(),
            Ask::Down => self.ask_down(),
            Ask::Up => self.ask_up(mode.changing),
            Ask::Way => self.ask_way(mode),
            Ask::Impact => self.ask_impact(),
            Ask::Read => self.ask_read(mode.turned),
            Ask::Problem => self.ask_problem(&mode.text),
            Ask::Text => {
                let found = self.in_code(&mode.text);
                if found.is_empty() { return None }
                for (tile, hits) in &found { self.light(*tile, 1, color(0xDBDBDB)); self.found.insert(*tile, hits.clone()); }
                Some(Data::Text(found))
            }
            Ask::Both => {
                let plan = self.plan.clone();
                let back = |a: usize| plan.arrows.iter().position(|b| b.from == plan.arrows[a].to && b.to == plan.arrows[a].from);
                let pairs: Vec<(usize, usize)> = (0..plan.arrows.len()).filter(|&a| plan.arrows[a].from < plan.arrows[a].to).filter_map(|a| Some((a, back(a)?))).collect();
                self.pairs = Some(pairs.iter().flat_map(|p| [p.0, p.1]).collect());
                Some(Data::Pairs(pairs))
            }
            Ask::Crash => {
                let world = self.world.clone();
                let list: Vec<usize> = (0..world.map.tiles.len()).filter(|&t| self.seen(t) && !world.map.tiles[t].test && !world.map.tiles[t].fails.is_empty()).collect();
                for &tile in &list { self.light(tile, 1, if world.map.tiles[tile].fails.iter().any(|f| f.kind == CRASH) { GONE } else { color(0x5E5E5E) }); }
                Some(Data::Crash(list))
            }
            Ask::Unused | Ask::OnlyTests => {
                let (none, only, maybe) = self.world.graph.unused(&self.world.map);
                let list: Vec<What> = if mode.ask == Ask::Unused { none } else { only }.into_iter().filter(|w| self.seen(w.0)).collect();
                for w in &list { self.light(w.0, 1, color(0xDBDBDB)); }
                Some(Data::List(list, maybe))
            }
            Ask::Arrow => self.ask_arrow(mode),
        }
    }

    fn ask_holds(&mut self) -> Option<Data> {
        let (tile, _) = self.selected.and_then(|id| self.what(id)).filter(|w| w.1.is_none() && self.kind(*w) != Kind::Fn)?;
        self.light(tile, 0, WHITE);
        let world = self.world.clone();
        let mut walk = |out: bool| {
            let mut found: IndexMap<usize, usize> = IndexMap::from([(tile, 0)]);
            let mut at = 0;
            while let Some((&id, &far)) = found.get_index(at) {
                at += 1;
                let next: Vec<(usize, u8)> = if out { world.map.tiles[id].holds.iter().map(|h| (h.to, h.how)).collect() } else { world.graph.owners[id].iter().map(|o| (o.who, o.how)).collect() };
                for (to, how) in next {
                    let (Some(a), Some(b)) = (self.plan.tiles[id], self.plan.tiles[to]) else { continue };
                    let (from, end) = if out { (a, b) } else { (b, a) };
                    self.lines.push(Line { from: End::Box(from), to: End::Box(end), out, step: 0, dash: how != OWN });
                    if !found.contains_key(&to) { found.insert(to, far + 1); self.light(to, far + 1, if out { OUT } else { IN }); }
                }
            }
            found.len() - 1
        };
        let (inside, above) = (walk(true), walk(false));
        Some(Data::Holds { inside, above })
    }

    fn ask_down(&mut self) -> Option<Data> {
        let start = self.start_of(self.selected?)?;
        let world = self.world.clone();
        let steps = world.graph.walk(&[start], false, |t| self.seen(t));
        self.light_steps(&steps, true, false);
        // the answer to "what does this end up changing?"
        let mut changed: IndexMap<Id, usize> = IndexMap::new();
        for step in steps.keys() {
            for l in world.map.tiles[step.tile].links.iter().filter(|l| l.changes()) {
                if let Some(id) = l.member.and_then(|m| self.plan.member(l.to, m)) { *changed.entry(id).or_default() += 1; }
            }
        }
        changed.sort_by(|_, a, _, b| b.cmp(a));
        Some(Data::Steps { steps, starts: Vec::new(), direct: false, changed: changed.into_keys().collect() })
    }

    fn ask_up(&mut self, changing: bool) -> Option<Data> {
        let id = self.selected?;
        let ends = self.ends_of(id, changing)?;
        let world = self.world.clone();
        let steps = world.graph.walk(&ends, true, |t| self.seen(t));
        self.light_steps(&steps, false, false);
        let direct = self.start_of(id).is_none();
        if direct { // a type or a member: the arrows end there
            self.light(self.what(id)?.0, 0, WHITE);
            let lines: Vec<Line> = ends.iter().filter(|s| self.seen(s.tile)).map(|&step| Line { from: self.end(step), to: End::Box(id), out: false, step: 0, dash: false }).collect();
            self.lines.extend(lines);
        }
        let mut starts: Vec<Step> = steps.keys().copied().filter(|&s| !world.graph.before(s).any(|(b, _)| self.seen(b.tile))).collect();
        starts.sort_by_key(|s| { let t = &world.map.tiles[s.tile]; !(t.name == "main" && t.owner.is_none()) }); // the program itself first
        Some(Data::Steps { steps, starts, direct, changed: Vec::new() })
    }

    fn ask_way(&mut self, mode: &Mode) -> Option<Data> {
        let (a, b) = (self.plan.find(&mode.from)?, self.plan.find(&mode.to)?);
        let (start, mut ends) = (self.start_of(a)?, self.ends_of(b, mode.changing)?);
        let world = self.world.clone();
        let (what, not) = (self.what(b)?, self.refused(mode));
        if self.start_of(b).is_none() { ends.retain(|s| self.use_of(s.tile, what, mode.changing && what.1.is_some(), &not).is_some()); }
        let way = |later| world.graph.between(&world.map, start, &ends, &not, later, |t| self.seen(t));
        let found = way(false).or_else(|| way(true));
        let can_change = what.1.is_some() && self.kind(what) == Kind::Field && self.ends_of(b, true).is_some_and(|e| !e.is_empty());
        let Some(found) = found else {
            let back = self.start_of(b).is_some_and(|from| world.graph.between(&world.map, from, &self.ends_of(a, false).unwrap_or_default(), &Not::new(), false, |t| self.seen(t)).is_some());
            for id in [a, b] { if let Some((tile, _)) = self.what(id) { self.light(tile, 0, WHITE); } }
            return Some(Data::Way { a, b, found: None, all: false, back, can_change });
        };
        let all = mode.all.unwrap_or(found.on.len() <= 14);
        if all { self.light_steps(&found.on, true, false); } else { self.light_steps(&found.way.iter().enumerate().map(|(i, &s)| (s, i)).collect(), true, false); }
        if found.later {
            // what runs a closure that's written somewhere else
            for pair in found.way.windows(2) {
                let Some(via) = world.graph.via(&world.map, pair[0], pair[1], &not, true) else { continue };
                let (Some((line, _)), Some(tile)) = (via.run, self.plan.tiles[pair[0].tile]) else { continue };
                self.lines.push(Line { from: End::Line(tile, line), to: self.end(pair[1]), out: true, step: 0, dash: true });
            }
        }
        for line in &mut self.lines { line.step = 0; } // all of it matters the same
        if self.start_of(b).is_none() {
            self.light(what.0, found.way.len(), WHITE);
            let last: Vec<Step> = if all { ends.iter().copied().filter(|e| found.on.contains_key(e)).collect() } else { found.way.last().copied().into_iter().collect() };
            for step in last { self.lines.push(Line { from: self.end(step), to: End::Box(b), out: true, step: 0, dash: false }); }
        }
        Some(Data::Way { a, b, found: Some(found), all, back: false, can_change })
    }

    fn ask_impact(&mut self) -> Option<Data> {
        let world = self.world.clone();
        let tiles = &world.map.tiles;
        let changed: Vec<usize> = (0..tiles.len()).filter(|&t| tiles[t].fresh() && !tiles[t].test).collect();
        if changed.is_empty() { return None }
        let starts: IndexSet<Step> = changed.iter().flat_map(|&t| if tiles[t].kind == Kind::Fn { vec![Step::of(t)] } else { world.graph.users_of(t, None, false) }).collect();
        let starts: Vec<Step> = starts.into_iter().collect();
        let mut steps = world.graph.needs(&world.map, &starts, |t| !tiles[t].test);
        for &tile in &changed { self.light(tile, 0, FRESH); }
        steps.retain(|s, _| self.seen(s.tile));
        self.light_steps(&steps, false, true);
        steps.retain(|s, _| !changed.contains(&s.tile));
        Some(Data::Impact { tests: tests_of(&world, &starts), changed, steps })
    }

    // everything that changed and matters, in the order to read it
    pub fn changed(&self) -> Vec<usize> { (0..self.world.map.tiles.len()).filter(|&t| self.seen(t) && self.world.map.tiles[t].fresh()).collect() }
    fn ask_read(&mut self, turned: bool) -> Option<Data> {
        let map = &self.world.map;
        let changed = self.changed();
        if changed.is_empty() { return None }
        let mut arrows: HashMap<usize, Vec<usize>> = HashMap::new(); // `impl Animal for Dog`, and your notes
        for arrow in &map.arrows { arrows.entry(arrow.from).or_default().push(arrow.to); }
        let next = |t: usize| map.tiles[t].links.iter().map(|l| l.to).chain(arrows.get(&t).into_iter().flatten().copied()).collect();
        let home = |t: usize| map.tiles[t].of.or(map.tiles[t].kind.is_type().then_some(t));
        let found = order(&changed, next, home, turned);
        for tile in changed { let ink = if self.is_read(tile) { FRESH.part(0.35) } else { FRESH }; self.light(tile, 0, ink); }
        Some(Data::Read(found))
    }

    fn ask_arrow(&mut self, mode: &Mode) -> Option<Data> {
        let (a, b) = (self.plan.find(&mode.from)?, self.plan.find(&mode.to)?);
        let plan = self.plan.clone();
        // the end of an arrow as something with a key: a line of code stands for its function
        let is = |end: End, key: &str| plan.key(match end { End::Box(id) | End::Line(id, _) => id }) == key;
        self.chosen_arrow = self.drawn_between(|from, to| is(from, &mode.from) && is(to, &mode.to)).or(Some((End::Box(a), End::Box(b))));
        let (from, to) = (self.tiles_in(a), self.tiles_in(b));
        let to: HashSet<usize> = to.into_iter().collect();
        let member = self.what(b).and_then(|w| w.1);
        let found = from.into_iter().map(|t| (t, self.world.map.tiles[t].links.iter().filter(|l| to.contains(&l.to) && (member.is_none() || l.member == member)).map(|l| l.line).collect::<Vec<_>>())).filter(|f| !f.1.is_empty()).collect();
        Some(Data::Arrow { a, b, found })
    }

    pub fn tiles_in(&self, id: Id) -> Vec<usize> {
        match self.what(id) { Some((tile, _)) => vec![tile], None => self.plan.all(id).into_iter().map(|t| self.plan.boxes[t].tile).collect() }
    }

    // every piece of code with these words in it, and where
    pub fn in_code(&self, text: &str) -> Words {
        let small: Vec<char> = text.chars().map(lower).collect();
        if small.is_empty() { return Vec::new() }
        let mut found = Vec::new();
        for (id, tile) in self.world.map.tiles.iter().enumerate().filter(|(id, _)| self.seen(*id)) {
            let mut hits = Vec::new();
            for (n, line) in tile.code.iter().enumerate().filter(|(_, l)| l.len() >= small.len()) {
                let line: Vec<char> = line.chars().map(lower).collect();
                let mut at = 0;
                while at + small.len() <= line.len() { if line[at..].starts_with(&small) { hits.push((n, at, small.len())); at += small.len(); } else { at += 1; } }
            }
            if !hits.is_empty() { found.push((id, hits)); }
        }
        found
    }

    // where everything that's lit is
    pub fn aim_lit(&self) -> Option<Camera> {
        let boxes: Vec<Id> = self.lit.keys().filter_map(|&t| self.plan.tiles[t]).collect();
        (!boxes.is_empty()).then(|| self.aim_all(&boxes))
    }
}

// one letter stays one letter, so columns still fit
fn lower(c: char) -> char { let mut all = c.to_lowercase(); match (all.next(), all.next()) { (Some(c), None) => c, _ => c } }

// the tests that get to any of these functions
pub fn tests_of(world: &World, steps: &[Step]) -> Vec<usize> {
    let all: IndexSet<usize> = world.graph.needs(&world.map, steps, |_| true).keys().map(|s| s.tile).collect();
    all.into_iter().filter(|&t| world.map.tiles[t].test && world.map.tiles[t].is_test()).collect()
}

// what's one step away from a tile
#[derive(Default)]
pub struct Near {
    pub calls: Vec<usize>,
    pub called_by: Vec<usize>,
    pub waits: Vec<usize>, // .await
    pub waited_by: Vec<usize>,
    pub errors: Vec<usize>, // what a ? goes through
    pub errors_by: Vec<usize>,
    pub members: IndexMap<usize, IndexSet<Id>>, // which members it touches, per type
    pub through: Vec<(Id, Vec<usize>)>, // it's a trait's function: whoever calls that one can end up here
    pub uses: Vec<usize>,
    pub used_by: Vec<usize>,
    pub impls: Vec<usize>,
    pub noted_by: Vec<(usize, String)>,
    pub notes: Vec<(usize, String)>,
    pub tests: Vec<usize>,
}

impl Near {
    // does something run after it, or before it?
    pub fn after(&self) -> bool { !(self.calls.is_empty() && self.waits.is_empty() && self.errors.is_empty()) }
    pub fn before(&self) -> bool { !(self.called_by.is_empty() && self.waited_by.is_empty() && self.errors_by.is_empty()) }

    pub fn of(view: &View, id: usize) -> Self {
        let (map, graph) = (&view.world.map, &view.world.graph);
        let unique = |list: &mut dyn Iterator<Item = usize>| -> Vec<usize> { list.filter(|&t| t != id && view.seen(t)).collect::<IndexSet<_>>().into_iter().collect() };
        let (tile, users) = (&map.tiles[id], &graph.users[id]);
        let runs = |by: By| unique(&mut tile.calls().into_iter().filter(|(_, l)| l.by == by).map(|(_, l)| l.to));
        let run_by = |by: By| unique(&mut users.iter().filter(|u| u.call && u.by == by).map(|u| u.who));
        let (calls, called_by) = (runs(By::Call), run_by(By::Call));
        let mut members: IndexMap<usize, IndexSet<Id>> = IndexMap::new();
        for l in tile.links.iter().filter(|l| l.to != id) {
            if let Some(member) = l.member.and_then(|m| view.plan.member(l.to, m)) { members.entry(l.to).or_default().insert(member); }
        }
        let noted = |list: &mut dyn Iterator<Item = (usize, String)>| list.filter(|n| view.seen(n.0)).collect();
        Self {
            uses: unique(&mut tile.links.iter().filter(|l| !l.call).map(|l| l.to)).into_iter().filter(|t| !calls.contains(t)).collect(),
            used_by: unique(&mut users.iter().filter(|u| !u.call).map(|u| u.who)).into_iter().filter(|t| !called_by.contains(t)).collect(),
            through: map.arrows.iter().filter(|a| a.to == id && a.implements()).filter_map(|a| {
                let list = unique(&mut graph.users[a.from].iter().filter(|u| u.call && u.member == a.member).map(|u| u.who));
                Some((view.plan.member(a.from, a.member?)?, list))
            }).filter(|t| !t.1.is_empty()).collect(),
            impls: unique(&mut map.arrows.iter().filter(|a| a.from == id && a.implements()).map(|a| a.to)),
            noted_by: noted(&mut map.arrows.iter().filter(|a| a.to == id && !a.implements()).map(|a| (a.from, a.why.clone()))),
            notes: noted(&mut map.arrows.iter().filter(|a| a.from == id && !a.implements()).map(|a| (a.to, a.why.clone()))),
            tests: tests_of(&view.world, &graph.ends(map, (id, None), false)),
            waits: runs(By::Await), waited_by: run_by(By::Await), errors: runs(By::Try), errors_by: run_by(By::Try),
            calls, called_by, members,
        }
    }
}

pub fn is_change(how: u8) -> bool { matches!(how, CHANGE | MAY) }
