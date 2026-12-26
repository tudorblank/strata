use std::collections::{HashMap, HashSet};

use indexmap::{IndexMap, IndexSet};

use crate::data::{has_impl, has_word, By, Halt, Kind, Link, Map, When, MAKE};

// who can lead to what. Only follows what the code says: what a library calls back is missing, unless a note tells us

// a function: its tile, or the tile of a trait and the number of one of its functions
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Step { pub tile: usize, pub member: Option<usize> }

impl Step {
    pub fn of(tile: usize) -> Self { Self { tile, member: None } }
}

pub struct User { pub who: usize, pub line: usize, pub member: Option<usize>, pub how: Option<u8>, pub call: bool, pub by: By }
pub struct Owner { pub who: usize, pub member: usize, pub how: u8, pub many: bool, pub maybe: bool }

pub type Steps = IndexMap<Step, usize>; // -> how many steps away
type Ways = IndexMap<Step, IndexMap<Step, Option<usize>>>; // -> where it can go, and which link of its tile does it
pub type Not = HashMap<usize, HashSet<String>>; // tile -> the conditions you don't want on your way, see Tile::sign

pub struct Graph {
    next: Ways,
    before: Ways,
    later: IndexMap<Step, IndexMap<Step, Vec<Via>>>, // what a function runs that someone else gave it
    later_back: IndexMap<Step, IndexSet<Step>>,
    pub users: Vec<Vec<User>>,
    pub owners: Vec<Vec<Owner>>,
    pub sneaky: IndexMap<usize, String>, // function -> the member it can change with only `&self`
}

pub struct Between { pub on: Steps, pub way: Vec<Step>, pub later: bool } // `later`: only by way of a closure that was handed over

// What leads from one step to the next. `tile`: the one with the link. Usually where it starts, but a closure can be written
// elsewhere: then `run` is the line that runs it, and how many different ones that line can run. No link: a note, or a type that has the trait
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Via { pub tile: usize, pub link: Option<usize>, pub run: Option<(usize, usize)> }

impl Via {
    // what has to be true for it. In a closure that someone else runs, only what's in that closure
    pub fn needs<'a>(&self, map: &'a Map) -> Vec<&'a When> {
        let tile = &map.tiles[self.tile];
        let Some(link) = self.link.map(|l| &tile.links[l]) else { return Vec::new() };
        let all = tile.needs(link);
        let skip = if self.run.is_some() { all.iter().rposition(|w| w.is_later()).map_or(0, |at| at + 1) } else { 0 };
        all[skip..].to_vec()
    }
    // and what can stop it on its way there
    pub fn stops<'a>(&self, map: &'a Map) -> Vec<(&'a Halt, bool)> {
        let tile = &map.tiles[self.tile];
        let Some(link) = self.link.map(|l| &tile.links[l]) else { return Vec::new() };
        let mut all = tile.stops(link);
        if self.run.is_some() { let own = tile.closure(link); all.retain(|(h, _)| tile.closure_of(h.when) == own); }
        all
    }
}
pub type What = (usize, Option<usize>); // a tile, or one member of it

impl Graph {
    pub fn new(map: &Map) -> Self {
        let mut users: Vec<Vec<User>> = map.tiles.iter().map(|_| Vec::new()).collect();
        let mut owners: Vec<Vec<Owner>> = map.tiles.iter().map(|_| Vec::new()).collect();
        for (who, tile) in map.tiles.iter().enumerate() {
            for l in &tile.links { users[l.to].push(User { who, line: l.line, member: l.member, how: l.how, call: l.call, by: l.by }); }
            for h in &tile.holds { if h.to != who { owners[h.to].push(Owner { who, member: h.member, how: h.how, many: h.many, maybe: h.maybe }); } }
        }
        let mut it = Self { next: IndexMap::new(), before: IndexMap::new(), later: IndexMap::new(), later_back: IndexMap::new(), users, owners, sneaky: sneaky(map) };

        let mut arrows: Vec<Vec<usize>> = map.tiles.iter().map(|_| Vec::new()).collect();
        for (i, a) in map.arrows.iter().enumerate() { arrows[a.from].push(i); }
        let mut todo: Vec<Step> = (0..map.tiles.len()).map(Step::of).collect();
        let mut at = 0;
        while let Some(&step) = todo.get(at) {
            at += 1;
            if it.next.contains_key(&step) { continue }
            let calls = calls(map, &arrows[step.tile], step);
            for (&to, &line) in &calls {
                it.before.entry(to).or_default().insert(step, line);
                if !it.next.contains_key(&to) { todo.push(to); }
            }
            it.next.insert(step, calls);
        }
        it.hand_over(map);
        it
    }

    // a closure someone else runs leads from there to what's in it
    fn hand_over(&mut self, map: &Map) {
        let mut found: Vec<(usize, usize, usize)> = Vec::new(); // tile, link, and which of the map's `laters`
        for (id, tile) in map.tiles.iter().enumerate() {
            for (i, l) in tile.links.iter().enumerate() {
                let later = if l.call { tile.closure(l).and_then(|w| tile.whens[w].later) } else { l.later };
                if let Some(later) = later { found.push((id, i, later)); }
            }
        }
        let mut many: HashMap<(usize, usize), usize> = HashMap::new(); // how many different ones a line can run
        for later in &map.laters { for &run in &later.runs { *many.entry(run).or_default() += 1; } }
        for (tile, link, later) in found {
            let l = &map.tiles[tile].links[link];
            let to = Step { tile: l.to, member: l.member.filter(|_| map.tiles[l.to].kind == Kind::Trait) };
            for &(runner, line) in &map.laters[later].runs {
                let own = &map.tiles[runner];
                let member = own.members.iter().position(|m| m.kind == Kind::Fn && line >= m.from.0 && line <= m.to.0).filter(|_| own.kind == Kind::Trait);
                let from = Step { tile: runner, member };
                if runner == tile || from == to || (own.kind != Kind::Fn && member.is_none()) { continue }
                self.later.entry(from).or_default().entry(to).or_default().push(Via { tile, link: Some(link), run: Some((line, many.get(&(runner, line)).copied().unwrap_or(1))) });
                self.later_back.entry(to).or_default().insert(from);
            }
        }
    }

    // who gives this function something to run: the pieces of code they're in
    pub fn givers(&self, step: Step) -> Vec<(usize, usize)> {
        let mut found: IndexMap<usize, usize> = IndexMap::new();
        for via in self.later.get(&step).into_iter().flat_map(|l| l.values().flatten()) { if let Some(link) = via.link { found.entry(via.tile).or_insert(link); } }
        found.into_iter().collect()
    }

    // who runs this one because it was handed over, by itself or in a closure: the function, and its line
    pub fn runners(&self, step: Step) -> Vec<(Step, usize)> {
        let list = self.later_back.get(&step).into_iter().flatten();
        list.filter_map(|&from| Some((from, self.later.get(&from)?.get(&step)?.iter().find_map(|v| v.run)?.0))).collect()
    }

    // the same as `link`. `later`: a closure that was handed over is fine too
    pub fn via(&self, map: &Map, from: Step, to: Step, not: &Not, later: bool) -> Option<Via> {
        if let Some(link) = self.link(map, from, to, not) { return Some(Via { tile: from.tile, link, run: None }) }
        if !later { return None }
        self.later.get(&from)?.get(&to)?.iter().find(|v| {
            let tile = &map.tiles[v.tile];
            not.get(&v.tile).is_none_or(|signs| v.link.is_none_or(|l| !tile.needs(&tile.links[l]).iter().any(|w| signs.contains(&tile.sign(w)))))
        }).copied()
    }

    // Every place where it's called, the one that needs the least first
    pub fn places(&self, map: &Map, from: Step, to: Step, not: &Not, first: usize) -> Vec<usize> {
        let tile = &map.tiles[from.tile];
        let part = from.member.map(|m| &tile.members[m]);
        let none = HashSet::new();
        let signs = not.get(&from.tile).unwrap_or(&none);
        let mut seen = HashSet::from([tile.links.get(first).map(|l| l.line)]);
        let rest = tile.links.iter().enumerate().filter(|(_, l)| l.call && l.to == to.tile && (to.member.is_none() || l.member == to.member) && part.is_none_or(|p| l.line >= p.from.0 && l.line <= p.to.0));
        let rest = rest.filter(|(_, l)| !tile.needs(l).iter().any(|w| signs.contains(&tile.sign(w)))).filter(|(_, l)| seen.insert(Some(l.line))).map(|(i, _)| i);
        std::iter::once(first).chain(rest.collect::<Vec<_>>()).collect()
    }

    pub fn after(&self, step: Step) -> impl Iterator<Item = (Step, Option<usize>)> { self.next.get(&step).into_iter().flatten().map(|(a, b)| (*a, *b)) }
    pub fn before(&self, step: Step) -> impl Iterator<Item = (Step, Option<usize>)> { self.before.get(&step).into_iter().flatten().map(|(a, b)| (*a, *b)) }

    // How you get from one to the other, without what you said no to. None: you can't. Some(None): a note, or a type that has the trait
    pub fn link(&self, map: &Map, from: Step, to: Step, not: &Not) -> Option<Option<usize>> {
        let usual = *self.next.get(&from)?.get(&to)?;
        let (Some(signs), Some(_)) = (not.get(&from.tile), usual) else { return Some(usual) };
        let tile = &map.tiles[from.tile];
        let part = from.member.map(|m| &tile.members[m]);
        let fits = |l: &Link| l.call && l.to == to.tile && (to.member.is_none() || l.member == to.member) && part.is_none_or(|p| l.line >= p.from.0 && l.line <= p.to.0);
        allowed(map, from.tile, signs, fits).map(Some)
    }

    // who only names this function, to pass it on or to keep it: list.map(parse). Whether it ever runs, the code doesn't say
    pub fn named(&self, map: &Map, step: Step) -> impl Iterator<Item = (Step, usize)> {
        let mut seen = HashSet::new();
        self.users[step.tile].iter().filter(move |u| !u.call && u.member == step.member && u.who != step.tile && seen.insert(u.who)).filter_map(move |u| {
            Some((Step::of(u.who), map.tiles[u.who].links.iter().position(|l| !l.call && l.to == step.tile && l.member == step.member && l.line == u.line)?))
        })
    }

    // everything you get to from here
    pub fn walk(&self, starts: &[Step], back: bool, allow: impl Fn(usize) -> bool) -> Steps {
        let ways = if back { &self.before } else { &self.next };
        spread(starts, allow, |step, out| out.extend(ways.get(&step).into_iter().flat_map(|w| w.keys())))
    }

    // everything that needs it: whoever calls it, and whoever passes it on
    pub fn needs(&self, map: &Map, starts: &[Step], allow: impl Fn(usize) -> bool) -> Steps {
        spread(starts, allow, |step, out| { out.extend(self.before(step).map(|b| b.0)); out.extend(self.named(map, step).map(|n| n.0)); })
    }

    // the functions that use something. `changing`: only the ones that can change it
    pub fn users_of(&self, tile: usize, member: Option<usize>, changing: bool) -> Vec<Step> {
        let list = self.users[tile].iter().filter(|u| (member.is_none() || u.member == member) && (!changing || matches!(u.how, Some(crate::data::CHANGE | crate::data::MAY))) && u.who != tile);
        list.map(|u| Step::of(u.who)).collect::<IndexSet<_>>().into_iter().collect()
    }

    // where a way to this can end: the function itself, or whoever uses the type or the member
    pub fn ends(&self, map: &Map, (tile, member): What, changing: bool) -> Vec<Step> {
        let kind = member.map_or(map.tiles[tile].kind, |m| map.tiles[tile].members[m].kind);
        if kind == Kind::Fn { return vec![Step { tile, member }] }
        self.users_of(tile, member, changing)
    }

    // every step that's on some way from one to the other, and one of the shortest ways
    pub fn between(&self, map: &Map, from: Step, ends: &[Step], not: &Not, later: bool, allow: impl Fn(usize) -> bool) -> Option<Between> {
        let on_from = |step: Step| self.after(step).map(|n| n.0).chain(self.later.get(&step).filter(|_| later).into_iter().flat_map(|l| l.keys().copied()));
        let back_from = |step: Step| self.before(step).map(|n| n.0).chain(self.later_back.get(&step).filter(|_| later).into_iter().flatten().copied());
        let down = spread(&[from], &allow, |step, out| out.extend(on_from(step).filter(|&to| self.via(map, step, to, not, later).is_some())));
        let up = spread(ends, &allow, |step, out| out.extend(back_from(step).filter(|&of| self.via(map, of, step, not, later).is_some())));
        let on: Steps = down.into_iter().filter(|(step, _)| up.contains_key(step)).collect();
        if !on.contains_key(&from) { return None }
        // of all the shortest ones, the one that needs the least. The closest to the end are first in `up`
        let mut best: HashMap<Step, (usize, Option<Step>)> = HashMap::new();
        for (&step, &far) in &up {
            if far == 0 { best.insert(step, (0, None)); continue }
            let next = on_from(step).filter(|to| up.get(to) == Some(&(far - 1))).filter_map(|to| {
                let via = self.via(map, step, to, not, later)?;
                Some((best.get(&to)?.0 + via.needs(map).len(), Some(to)))
            });
            if let Some(found) = next.min_by_key(|n| n.0) { best.insert(step, found); }
        }
        let mut way = vec![from];
        while let Some(next) = way.last().and_then(|here| best.get(here)).and_then(|b| b.1) { way.push(next); }
        Some(Between { on, way, later })
    }

    // what nothing uses, what only tests use, and how many of those we leave out because a macro says their name.
    // A hint: a library can use it
    pub fn unused(&self, map: &Map) -> (Vec<What>, Vec<What>, usize) {
        let pointed: HashSet<usize> = map.arrows.iter().map(|a| a.to).collect();
        let in_macros = words_in_macros(map);
        let (mut none, mut only_tests, mut maybe) = (Vec::new(), Vec::new(), 0);
        let mut judge = |what: What, users: Vec<usize>| {
            let (tile, member) = (&map.tiles[what.0], what.1.map(|m| &map.tiles[what.0].members[m]));
            if tile.off || member.is_some_and(|m| m.off) || !users.iter().all(|&u| map.tiles[u].test) { return }
            if in_macros.contains(member.map_or(tile.name.as_str(), |m| m.name.as_str())) { maybe += 1; return }
            if users.is_empty() { none.push(what); } else { only_tests.push(what); }
        };
        for (id, tile) in map.tiles.iter().enumerate().filter(|(_, t)| !t.test) {
            let start = tile.kind == Kind::Fn && tile.name == "main" && tile.owner.is_none();
            let head = tile.block.as_deref().or_else(|| tile.code.iter().find(|l| has_impl(l)).map(String::as_str)).unwrap_or_default();
            if !start && !pointed.contains(&id) && !head.contains(" for ") && !matches!(tile.kind, Kind::Impl | Kind::Macro) {
                // its own functions don't count: they'd go with it
                judge((id, None), self.users[id].iter().map(|u| u.who).filter(|&u| u != id && !(tile.kind.is_type() && map.tiles[u].of == Some(id))).collect());
            }
            for (number, member) in tile.members.iter().enumerate() {
                if member.at.is_none() || member.name.starts_with('_') || !matches!(member.kind, Kind::Field | Kind::Variant) { continue }
                judge((id, Some(number)), self.users[id].iter().filter(|u| u.member == Some(number)).map(|u| u.who).collect());
            }
        }
        (none, only_tests, maybe)
    }

    // a member that can change without `&mut`
    pub fn alive(&self, map: &Map, (tile, member): (usize, usize)) -> bool {
        let t = &map.tiles[tile];
        has_inner(&t.members[member].ty) || t.holds.iter().filter(|h| h.member == member).any(|h| self.sneaky.keys().any(|&f| map.tiles[f].of == Some(h.to)))
    }

    // does anything make this variant, and does anything look for it?
    pub fn made(&self, map: &Map, (tile, member): (usize, usize)) -> String {
        let users: Vec<&User> = self.users[tile].iter().filter(|u| u.member == Some(member)).collect();
        let real: Vec<&&User> = users.iter().filter(|u| !map.tiles[u.who].test).collect();
        let makes = real.iter().filter(|u| u.how == Some(MAKE)).count();
        if makes > 0 { return format!("made {makes}×, checked {}×", real.len() - makes) }
        if users.iter().any(|u| u.how == Some(MAKE)) { "only tests make it".into() } else { "nothing makes it".into() }
    }
}

// the link that needs the least, and nothing you said no to
pub fn allowed(map: &Map, tile: usize, signs: &HashSet<String>, fits: impl Fn(&Link) -> bool) -> Option<usize> {
    let tile = &map.tiles[tile];
    let some = tile.links.iter().enumerate().filter(|(_, l)| fits(l) && !tile.needs(l).iter().any(|w| signs.contains(&tile.sign(w))));
    some.min_by_key(|(_, l)| tile.needs(l).len()).map(|(i, _)| i)
}

fn spread(starts: &[Step], allow: impl Fn(usize) -> bool, next: impl Fn(Step, &mut Vec<Step>)) -> Steps {
    let mut found: Steps = starts.iter().filter(|s| allow(s.tile)).map(|&s| (s, 0)).collect();
    let (mut at, mut list) = (0, Vec::new());
    while let Some((&step, &far)) = found.get_index(at) {
        at += 1;
        next(step, &mut list);
        for to in list.drain(..) { if allow(to.tile) { found.entry(to).or_insert(far + 1); } }
    }
    found
}

// Every name a macro_rules! of the project writes. What those lead to is only known where the macro is used
fn words_in_macros(map: &Map) -> HashSet<&str> {
    let mut found = HashSet::new();
    for tile in &map.tiles {
        let from = tile.code.iter().position(|l| l.trim_start().starts_with("macro_rules!"));
        for line in tile.code.iter().skip(from.unwrap_or(usize::MAX)).filter(|l| !l.trim_start().starts_with("//")) {
            found.extend(line.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()));
        }
    }
    found
}

// can this change while everyone only has a `&` of it? A Cell or a Mutex can, and so can a type with one of those in it
const INNER: [&str; 10] = ["RefCell", "Cell", "UnsafeCell", "SyncUnsafeCell", "Mutex", "RwLock", "OnceCell", "OnceLock", "LazyCell", "LazyLock"];
fn has_inner(ty: &str) -> bool {
    let atomic = ty.match_indices("Atomic").any(|(at, _)| !ty[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') && ty[at + 6..].starts_with(|c: char| c.is_ascii_uppercase()));
    atomic || INNER.iter().any(|word| has_word(ty, word))
}

// what can run after this one. For one function of a trait: its own code, and the types that have it
fn calls(map: &Map, arrows: &[usize], step: Step) -> IndexMap<Step, Option<usize>> {
    let tile = &map.tiles[step.tile];
    let part = step.member.map(|m| &tile.members[m]);
    let mut found: IndexMap<Step, Option<usize>> = IndexMap::new();
    // called in more than one place? Then the one that needs the least says when it runs
    let mut add = |to: Step, link: Option<usize>| if to != step {
        let needs = |l: usize| tile.needs(&tile.links[l]).len();
        let best = found.entry(to).or_insert(link);
        if let (Some(old), Some(new)) = (*best, link) && needs(new) < needs(old) { *best = link; }
    };
    for (i, l) in tile.calls() {
        if part.is_some_and(|p| l.line < p.from.0 || l.line > p.to.0) { continue }
        add(Step { tile: l.to, member: l.member.filter(|_| map.tiles[l.to].kind == Kind::Trait) }, Some(i));
    }
    for a in arrows.iter().map(|&i| &map.arrows[i]) {
        if if a.implements() { part.is_some() && a.member == step.member } else { part.is_none() } { add(Step::of(a.to), None); }
    }
    found
}

// `&self` promises to only look. But a Cell or a Mutex can change behind that: it doesn't need `&mut`
fn sneaky(map: &Map) -> IndexMap<usize, String> {
    let inner = |tile: usize, member: usize| { let m = &map.tiles[tile].members[member]; m.kind == Kind::Field && has_inner(&m.ty) };
    let mut found: IndexMap<usize, String> = IndexMap::new();
    let looks: Vec<usize> = (0..map.tiles.len()).filter(|&id| map.tiles[id].kind == Kind::Fn && map.tiles[id].takes == "&self").collect();
    for &id in &looks {
        let tile = &map.tiles[id];
        let member = tile.links.iter().find_map(|l| l.member.filter(|&m| tile.of == Some(l.to) && inner(l.to, m)).map(|m| &map.tiles[l.to].members[m].name));
        if let Some(name) = member { found.insert(id, format!("{}.{name}", tile.owner.as_deref().unwrap_or_default())); }
    }
    // and whoever calls such a function on the same type
    loop {
        let before = found.len();
        for &id in &looks {
            let tile = &map.tiles[id];
            if found.contains_key(&id) || tile.of.is_none() { continue }
            let through = tile.links.iter().find(|l| l.call && map.tiles[l.to].of == tile.of && found.contains_key(&l.to)).and_then(|l| found.get(&l.to)).cloned();
            if let Some(name) = through { found.insert(id, name); }
        }
        if found.len() == before { return found }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{tests::tile, Member};

    fn link(to: usize, call: bool, done: usize) -> Link { Link { line: 0, start: 0, end: 1, to, target: 0, member: None, how: None, call, by: By::Call, when: None, later: None, waits: false, fails: false, done: (0, done) } }

    // a: run(parse()), list.map(show). m is a macro that says `log`
    fn map() -> Map {
        let named = |name: &str, code: &str| crate::data::Tile { name: name.into(), ..tile(code, None) };
        let mut a = named("main", "fn main() {}");
        a.links = vec![link(1, true, 9), link(2, true, 5), link(3, false, 3)];
        let mut off = named("windows", "fn windows() {}");
        off.off = true;
        let mut m = named("m", "// says nothing about lost\nmacro_rules! m { () => { log() } }");
        m.kind = Kind::Macro;
        Map { tiles: vec![a, named("run", ""), named("parse", ""), named("show", ""), named("log", ""), named("lost", ""), off, m], ..Map::default() }
    }

    #[test]
    fn follows_calls_in_order() {
        let (map, step) = (map(), Step::of);
        let graph = Graph::new(&map);
        assert_eq!(graph.after(step(0)).map(|s| s.0.tile).collect::<Vec<_>>(), [2, 1]); // parse, then run
        assert_eq!(graph.before(step(3)).count(), 0); // only passed on
        assert_eq!(graph.named(&map, step(3)).map(|s| s.0.tile).collect::<Vec<_>>(), [0]);
        assert_eq!(graph.needs(&map, &[step(3)], |_| true).len(), 2);
        assert!(graph.between(&map, step(0), &[step(3)], &Not::new(), true, |_| true).is_none());
    }

    #[test]
    fn finds_the_way_that_needs_the_least() {
        // main gets to `log` through run (if a, for each b) or parse (if c)
        let mut map = map();
        let when = |word, what: &str, up| When { word, what: what.into(), line: 0, up, group: None, later: None };
        map.tiles[0].whens = vec![when("if", "a", None), when("for each", "b", Some(0)), when("if", "c", None)];
        map.tiles[0].links = vec![Link { when: Some(1), ..link(1, true, 1) }, Link { when: Some(2), ..link(2, true, 2) }];
        (map.tiles[1].links, map.tiles[2].links) = (vec![link(4, true, 1)], vec![link(4, true, 1)]);
        let graph = Graph::new(&map);
        let sign = |n: usize| map.tiles[0].sign(&map.tiles[0].whens[n]);
        let way = |not: &[usize]| graph.between(&map, Step::of(0), &[Step::of(4)], &Not::from([(0, not.iter().map(|&n| sign(n)).collect())]), false, |_| true).map(|f| f.way.iter().map(|s| s.tile).collect::<Vec<_>>());
        assert_eq!(way(&[]), Some(vec![0, 2, 4]));
        assert_eq!(way(&[2]), Some(vec![0, 1, 4]));
        assert_eq!(way(&[2, 0]), None); // `for each b` is inside `if a`
        assert_eq!(map.tiles[0].needs(&map.tiles[0].links[0]).iter().map(|w| w.what.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn goes_through_a_closure_that_was_handed_over() {
        // main gives run a closure that calls parse. run calls it in its line 0
        let mut map = map();
        map.tiles[0].whens = vec![When { word: "in a closure given to", what: "run".into(), line: 0, up: None, group: None, later: Some(0) }];
        map.tiles[0].links = vec![link(1, true, 1), Link { when: Some(0), ..link(2, true, 2) }];
        (map.tiles[1].links, map.tiles[2].links) = (Vec::new(), Vec::new());
        map.laters = vec![crate::data::Later { runs: vec![(1, 0)], library: String::new() }];
        let graph = Graph::new(&map);
        let way = |later| graph.between(&map, Step::of(1), &[Step::of(2)], &Not::new(), later, |_| true).map(|f| f.way.len());
        assert_eq!((way(false), way(true)), (None, Some(2)));
        assert_eq!(graph.via(&map, Step::of(1), Step::of(2), &Not::new(), true), Some(Via { tile: 0, link: Some(1), run: Some((0, 1)) }));
        assert_eq!(graph.givers(Step::of(1)), [(0, 1)]);
        assert_eq!(graph.runners(Step::of(2)), [(Step::of(1), 0)]);
    }

    #[test]
    fn knows_what_nothing_uses() {
        let map = map();
        assert_eq!(Graph::new(&map).unused(&map), (vec![(5, None)], Vec::new(), 1)); // a macro may use `log`, and windows is off
    }

    #[test]
    fn knows_what_changes_on_the_inside() {
        let mut map = map();
        map.tiles[1].members = ["Mutex<u8>", "Arc<AtomicU64>", "u8", "Atomic", "MutexGuard<u8>"].map(|ty| Member { kind: Kind::Field, name: "x".into(), ty: ty.into(), inside: None, at: None, from: (0, 0), to: (0, 0), off: false, takes: "" }).to_vec();
        let graph = Graph::new(&map);
        assert_eq!([0, 1, 2, 3, 4].map(|m| graph.alive(&map, (1, m))), [true, true, false, false, false]);
    }
}
