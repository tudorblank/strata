use std::collections::HashSet;

use indexmap::{IndexMap, IndexSet};

use crate::ask::{Ask, Data, Key, Mode};
use crate::code::{kind_color, member_color};
use crate::data::{By, How, Kind, Later, OWN};
use crate::doc::{draw_row, flow, Row, Span};
use crate::fonts::Font;
use crate::graph::{Owner, Step, Via};
use crate::layout::{Id, What};
use crate::paint::{color, rect, Color, Painter, Point as Dot, Rect, Side};
use crate::order::Order;
use crate::panel::{Panel, NEW, SHARED};
use crate::ui::{button, Act, Point, Scroll, Slide, Zones, ACCENT, BRIGHT, DARK, EDGE, FAINT, HOVER, TEXT};
use crate::view::{End, Line, View, COLORS, IN};

// Next to the map: how one thing leads to another, as a straight strip you read from top to bottom.
// What's above calls what's below, always. Between two cards is the line of code that does it.
// A step to the right means: there are several, in the order they're written

const ROOM: usize = 32; // about this many cards. The rest opens when you ask for it

// something that comes next: a card, and what's written between the two
#[derive(Clone)]
struct Next { key: Key, at: Option<Id>, lines: Vec<Row>, why: String, dash: bool, page: Option<Page> }
impl Next { fn new(key: Key, at: Option<Id>) -> Self { Self { key, at, lines: Vec::new(), why: String::new(), dash: false, page: None } } }

// a change to read. `rest`: how many lines of it aren't shown
#[derive(Clone)]
struct Page { tile: usize, words: String, code: Vec<(Color, String)>, rest: usize, read: bool, foot: String }
const PAGE: usize = 14; // lines
const HIGH: f64 = 17.0; // one of them

struct Node { it: Next, next: Vec<usize>, chips: Vec<Id>, more: usize, again: bool }

struct Card { it: Next, chips: Vec<Id>, more: usize, again: bool, indent: usize, parent: Option<usize>, up: bool, chosen: bool, place: Rect, label: f64, lines: Vec<Vec<(f64, Span)>>, chip_places: Vec<Rect>, body: Vec<(Color, String)>, code: f64, foot: f64 }

#[derive(Default)]
pub struct Strip {
    pub open: bool,
    title: String,
    about: String, // which question this is: the same one again keeps its place
    cards: Vec<Card>,
    pub slide: Slide,
    wide: f64,
    jump: bool, // to the chosen card, once we know where it is
    aim: Option<usize>, // the same, to this one
    pub focus: Option<usize>,
    kept: Option<(String, f64, Option<usize>)>, // the last one that was closed: where you were in it
    pub on: HashSet<usize>, // the way between a card and where it all starts
}

pub const HEADER: f64 = 44.0;

// A tree of what comes next, the nearest ones first, until there's enough. A function that's there already isn't opened twice
fn grow(start: Next, next: &dyn Fn(&Key) -> Vec<Next>, opened: &[Key], small: &dyn Fn(&Key) -> bool) -> Vec<Node> {
    let mut seen: HashSet<Key> = HashSet::from([start.key]);
    let node = |it: Next, again: bool| Node { it, next: Vec::new(), chips: Vec::new(), more: 0, again };
    let mut tree = vec![node(start, false)];
    let mut queue = vec![0];
    let mut at = 0;
    while let Some(&number) = queue.get(at) {
        at += 1;
        let key = tree[number].it.key;
        let (chips, list): (Vec<Next>, Vec<Next>) = next(&key).into_iter().partition(|n| small(&n.key));
        tree[number].chips = chips.into_iter().filter_map(|c| c.at).collect();
        // a straight way on is never cut
        if number != 0 && list.len() > 1 && tree.len() + list.len() > ROOM && !opened.contains(&key) { tree[number].more = list.len(); continue }
        for one in list {
            let again = !seen.insert(one.key);
            tree.push(node(one, again));
            let child = tree.len() - 1;
            tree[number].next.push(child);
            if !again && tree.len() < 400 { queue.push(child); }
        }
    }
    tree
}

// a tree -> cards. What leads here is written the other way around: the callers first
fn flat(tree: Vec<Node>, up: bool) -> Vec<Card> {
    let mut nodes: Vec<Option<Node>> = tree.into_iter().map(Some).collect();
    let mut cards: Vec<Card> = Vec::new();
    let mut todo = vec![(0, 0, None)];
    while let Some((number, indent, parent)) = todo.pop() {
        let Some(node) = nodes.get_mut(number).and_then(Option::take) else { continue };
        // one way on: straight down. Several: a step to the right
        let next = indent + usize::from(node.next.len() > 1);
        todo.extend(node.next.iter().rev().map(|&n| (n, next, Some(cards.len()))));
        cards.push(Card { more: node.more, again: node.again, indent, parent, up, ..Card::new(node.it, node.chips) });
    }
    if up {
        let last = cards.len() - 1;
        cards.reverse();
        for card in &mut cards { card.parent = card.parent.map(|p| last - p); }
    }
    cards
}

// --- what comes next, for every kind of question

// something about a step: "if", and then the code
fn said(word: &str, what: &str, act: Act) -> Row {
    let spans = [(word, Font::Ui, 12.0, color(0xD8B98A)), (what, Font::Code, 11.5, color(0xC9C9C9))];
    let spans = spans.into_iter().filter(|s| !s.0.is_empty()).map(|(text, font, size, ink)| crate::doc::span(format!("{text} "), font, size, ink)).collect();
    Row { tip: format!("{word} {what}").trim().to_string(), ..Row::new(spans, "", act) }
}

struct Finder<'a> { view: &'a View, panel: &'a Panel<'a>, mode: &'a Mode }

impl Finder<'_> {
    fn step(&self, step: Step) -> Next { Next::new(Key::Step(step), self.view.step_box(step)) }

    // everything between two steps, for every place where the first one does it. Closed: only what matters most
    fn rows(&self, from: Step, to: Step, places: &[Via], code: &dyn Fn(usize, usize) -> Vec<Row>) -> Vec<Row> {
        let key = Key::Between(from, to);
        let open = self.mode.opened.contains(&key);
        let mut rows = Vec::new();
        for (n, via) in places[..if open { places.len() } else { places.len().min(1) }].iter().enumerate() {
            let (tile, Some(link)) = (via.tile, via.link) else { continue };
            if places.len() > 1 && open { rows.push(Row { spans: vec![crate::doc::span(format!("place {} of {}", n + 1, places.len()), Font::UiBold, 11.5, FAINT)], ..said("", "", Act::None) }); }
            rows.extend(self.needs(via, tile, link, key, open));
            let l = &self.view.world.map.tiles[tile].links[link];
            let mut lines = code(tile, link);
            if let Some(last) = lines.last_mut() {
                let words = [if l.waits { "waits" } else { "" }, if l.fails { "can fail" } else { "" }];
                let words: Vec<&str> = words.into_iter().filter(|w| !w.is_empty()).collect();
                if !words.is_empty() { last.small = format!("{}   {}", words.join(", "), last.small); }
            }
            rows.extend(lines);
        }
        if open { rows.push(Row { spans: vec![crate::doc::span("show less", Font::Ui, 12.0, ACCENT)], ..said("", "", Act::Unfold(key)) }); }
        if !open && places.len() > 1 {
            let n = places.len() - 1;
            rows.push(said(&format!("also in {n} other place{}", if n == 1 { "" } else { "s" }), "", Act::Unfold(key)));
        }
        rows
    }

    // What has to be true before this is used, one row for each. On a way you can say no to one
    fn needs(&self, via: &Via, tile: usize, link: usize, key: Key, open: bool) -> Vec<Row> {
        let map = &self.view.world.map;
        let (own, l) = (&map.tiles[tile], &map.tiles[tile].links[link]);
        let list = via.needs(map);
        let way = self.mode.ask == Ask::Way;
        let refuse = way.then(|| self.view.plan.tiles[tile]).flatten().map(|id| self.view.plan.key(id));
        // the closest ones say the most
        let skip = if open || list.len() <= 3 { 0 } else { list.len() - 2 };
        let mut rows = Vec::new();
        if skip > 0 {
            let all: Vec<String> = list[..skip].iter().map(|w| format!("{} {}", w.word, w.what).trim().to_string()).collect();
            rows.push(Row { tip: all.join("\n"), ..said(&format!("{skip} more:"), &all.join(", "), Act::Unfold(key)) });
        }
        for w in &list[skip..] {
            let mut row = said(w.word, &w.what, Act::Go { tile, line: Some(w.line), member: None });
            let later = w.later.map(|n| &map.laters[n]);
            if let Some(later) = later.filter(|n| n.runs.is_empty()) {
                let words = if later.library.is_empty() { "can’t see where it runs".into() } else { format!("runs {}", later.library) };
                row.spans.push(crate::doc::span(words.clone(), Font::Ui, 12.0, FAINT));
                row.tip = format!("{}: {words}", row.tip);
            }
            if let Some(key) = refuse {
                let mut mode = self.mode.clone();
                mode.not.push((key.to_string(), own.sign(w)));
                mode.all = None;
                (row.small, row.act) = ("not this way".into(), Act::Look(mode));
            }
            rows.push(row);
            if let Some(later) = later { rows.extend(self.runner(later, if w.word.starts_with("in an async") { "waited for by" } else { "run by" })); }
        }
        if way {
            let stops = via.stops(map);
            if !stops.is_empty() {
                let lines: IndexSet<usize> = stops.iter().map(|s| s.0.line).collect();
                let numbers: Vec<String> = lines.iter().take(8).map(|n| (own.line + n).to_string()).collect();
                let sure = lines.iter().filter(|&&n| stops.iter().any(|s| s.0.line == n && s.1)).count();
                let words = format!("can stop before that, in line{}", if lines.len() == 1 { "" } else { "s" });
                let mut row = said(&words, &format!("{}{}", numbers.join(", "), if lines.len() > 8 { ", …" } else { "" }), Act::Unfold(key));
                row.tip = format!("a ?, a crash or a missing place in a list. It always comes past {sure} of these {}, the rest only sometimes", lines.len());
                rows.push(row);
                if open {
                    let marks: Vec<(usize, usize, usize)> = stops.iter().map(|s| (s.0.line, s.0.from, s.0.to.saturating_sub(s.0.from))).collect();
                    rows.extend(self.panel.lines(tile, &lines.into_iter().collect::<Vec<_>>(), &|_| false, &marks));
                }
            }
        }
        let how = match l.by { By::Await => "waits for it", By::Try => "makes another error of it", By::Call => "" };
        if !how.is_empty() { rows.push(said(how, "", Act::None)); }
        // only begun, or only named: who goes on with it
        if let Some(later) = l.later.map(|n| &map.laters[n]) {
            let (word, lost) = if l.call { ("waited for by", "doesn’t wait for it here, and can’t see who does") } else { ("run by", "can’t see where it runs") };
            if !later.runs.is_empty() { rows.extend(self.runner(later, word)); }
            else if !later.library.is_empty() { rows.push(said(&format!("{}runs {}", if l.call { "doesn’t wait for it here: " } else { "" }, later.library), "", Act::None)); }
            else { rows.push(said(lost, "", Act::None)); }
        }
        rows
    }

    // who runs a closure in the end
    fn runner(&self, later: &Later, word: &str) -> Option<Row> {
        let map = &self.view.world.map;
        let &(tile, line) = later.runs.iter().find(|r| !map.tiles[r.0].test).or(later.runs.first())?;
        let more = later.runs.len() - 1;
        let place = |&(tile, line): &(usize, usize)| format!("{} {}, line {}", map.full(tile), map.place(tile), map.tiles[tile].line + line);
        let mut row = said(word, &map.full(tile), Act::Go { tile, line: Some(line), member: None });
        if more > 0 { row.spans.push(crate::doc::span(format!("and {more} more"), Font::Ui, 12.0, FAINT)); }
        (row.small, row.point) = ((map.tiles[tile].line + line).to_string(), Point::Tile(tile, None));
        row.tip = later.runs.iter().take(12).map(place).collect::<Vec<_>>().join("\n");
        Some(row)
    }

    // the line of `from` that gets to it and what it needs, or the note that says why
    fn between(&self, from: Step, to: Step, link: Option<usize>, one: Next) -> Next { self.through(from, to, Via { tile: from.tile, link, run: None }, one) }
    fn through(&self, from: Step, to: Step, via: Via, one: Next) -> Next {
        let map = &self.view.world.map;
        let Some(link) = via.link else {
            let why = map.arrows.iter().find(|a| a.from == from.tile && a.to == to.tile).map(|a| a.why.replace("implemented by", "one of the types that have it")).unwrap_or_default();
            return Next { why, ..one };
        };
        let code = |tile: usize, link: usize| self.panel.line_between(tile, to.tile, map.tiles[tile].links[link].line, None, false);
        let Some((line, many)) = via.run else {
            let places: Vec<Via> = if map.tiles[from.tile].links[link].call { self.view.world.graph.places(map, from, to, &self.view.refused(self.mode), link) } else { vec![link] }.into_iter().map(|l| Via { link: Some(l), ..via }).collect();
            return Next { lines: self.rows(from, to, &places, &code), ..one };
        };
        // it runs something that's written in another function
        let mut lines = self.panel.lines(from.tile, &[line], &|_| false, &[]);
        let own = &map.tiles[via.tile];
        let mut row = said(if own.links[link].call { "that runs a closure from" } else { "that runs what it got from" }, &map.full(via.tile), Act::Go { tile: via.tile, line: Some(own.links[link].line), member: None });
        if many > 1 { row.spans.push(crate::doc::span(format!("one of {many}"), Font::Ui, 12.0, FAINT)); }
        if let (Some(closure), Some(id)) = (own.closure(&own.links[link]).filter(|_| own.links[link].call), self.view.plan.tiles[via.tile]) {
            let mut mode = self.mode.clone();
            mode.not.push((self.view.plan.key(id).to_string(), own.sign(&own.whens[closure])));
            mode.all = None;
            (row.small, row.act) = ("not this way".into(), Act::Look(mode));
        }
        lines.push(row);
        lines.extend(self.rows(from, to, &[via], &code));
        Next { lines, dash: true, ..one }
    }
    fn callers(&self, of: Step) -> Vec<Next> { self.view.world.graph.before(of).filter(|(s, _)| self.view.seen(s.tile)).map(|(s, line)| self.between(s, of, line, self.step(s))).collect() }
    fn callees(&self, of: Step) -> Vec<Next> { self.view.world.graph.after(of).filter(|(s, _)| self.view.seen(s.tile)).map(|(s, line)| self.between(of, s, line, self.step(s))).collect() }

    // for what your change can affect: whoever passes it on needs it too
    fn needers(&self, of: Step) -> Vec<Next> {
        let passed = self.view.world.graph.named(&self.view.world.map, of).filter(|(s, _)| self.view.seen(s.tile)).map(|(s, link)| {
            let mut one = Next { dash: true, ..self.between(s, of, Some(link), self.step(s)) };
            one.lines.insert(0, said("only passes it on", "", Act::None));
            one
        });
        let mut all = self.callers(of);
        for one in passed { if !all.iter().any(|a| a.key == one.key) { all.push(one); } }
        all
    }

    // who uses a member or a type: the lines where they do
    fn users(&self, id: Id, changing: bool) -> Vec<Next> {
        let Some((tile, member)) = self.view.what(id) else { return Vec::new() };
        let ends = self.view.world.graph.ends(&self.view.world.map, (tile, member), changing);
        let not = self.view.refused(self.mode);
        ends.into_iter().filter(|s| self.view.seen(s.tile)).filter_map(|s| {
            let link = self.view.use_of(s.tile, (tile, member), changing, &not)?;
            let lines = self.rows(s, Step { tile, member }, &[Via { tile: s.tile, link: Some(link), run: None }], &|own, link| self.panel.line_between(own, tile, self.view.world.map.tiles[own].links[link].line, member, changing));
            Some(Next { lines, ..self.step(s) })
        }).collect()
    }

    // a function that changes nothing and hardly calls anything: a name is enough
    fn small(&self, step: Step, deep: usize) -> bool {
        let tile = &self.view.world.map.tiles[step.tile];
        if step.member.is_some() || tile.kind != Kind::Fn || tile.takes == "&mut self" { return false }
        let next: Vec<Step> = self.view.world.graph.after(step).map(|n| n.0).collect();
        next.len() + deep <= 2 && next.iter().all(|&n| n == step || (deep < 2 && self.small(n, deep + 1)))
    }

    // one card per type, with the members that hold it
    fn holding(&self, list: Vec<(usize, String, &Owner)>) -> Vec<Next> {
        let mut found: IndexMap<usize, (Vec<String>, String, bool)> = IndexMap::new();
        for (id, name, o) in list {
            if let Some((names, ..)) = found.get_mut(&id) { if !names.contains(&name) { names.push(name); } continue }
            let words: Vec<&str> = [SHARED.get(o.how as usize).copied().unwrap_or_default(), if o.many { "many" } else { "" }, if o.maybe { "or none" } else { "" }].into_iter().filter(|w| !w.is_empty()).collect();
            found.insert(id, (vec![name], words.join(", "), o.how != OWN));
        }
        found.into_iter().map(|(id, (names, words, dash))| {
            let more = if names.len() > 3 { format!(" and {} more", names.len() - 3) } else { String::new() };
            let why = format!("{}{more}{}", names[..names.len().min(3)].join(", "), if words.is_empty() { String::new() } else { format!("  ({words})") });
            Next { why, dash, ..Next::new(Key::Type(id), self.view.plan.tiles[id]) }
        }).collect()
    }
    fn held(&self, tile: usize) -> Vec<Next> {
        let own = &self.view.world.map.tiles[tile];
        let list: Vec<(usize, String, Owner)> = own.holds.iter().filter(|h| self.view.seen(h.to))
            .map(|h| (h.to, own.members[own.members[h.member].inside.unwrap_or(h.member)].name.clone(), Owner { who: h.to, member: h.member, how: h.how, many: h.many, maybe: h.maybe })).collect();
        self.holding(list.iter().map(|(id, name, o)| (*id, name.clone(), o)).collect())
    }
    fn holders(&self, tile: usize) -> Vec<Next> {
        self.holding(self.view.world.graph.owners[tile].iter().filter(|o| self.view.seen(o.who)).map(|o| (o.who, self.view.world.map.tiles[o.who].members[o.member].name.clone(), o)).collect())
    }

    // -> its title, and the cards. `None`: this question has no strip
    fn cards(&self, data: &Data) -> Option<(String, Vec<Card>)> {
        let (view, mode, opened) = (self.view, self.mode, &self.mode.opened);
        let never = |_: &Key| false;
        let join = |above: Option<Vec<Node>>, below: Option<Vec<Node>>, start: Next| {
            let mut cards = above.map_or(Vec::new(), |tree| flat(tree, true));
            cards.pop();
            let at = cards.len();
            let rest = below.unwrap_or_else(|| vec![Node { it: start, next: Vec::new(), chips: Vec::new(), more: 0, again: false }]);
            for mut card in flat(rest, false) { card.chosen = card.parent.is_none(); card.parent = card.parent.map(|p| p + at); cards.push(card); }
            cards
        };
        let id = view.selected;
        let name = id.map(|id| self.panel.name(id)).unwrap_or_default();
        match (mode.ask, data) {
            (Ask::Down, _) => {
                let start = Next::new(Key::Step(view.start_of(id?)?), id);
                let next = |key: &Key| if let Key::Step(s) = key { self.callees(*s) } else { Vec::new() };
                Some((format!("What {name} sets off, in order"), join(None, Some(grow(start.clone(), &next, opened, &|k| matches!(k, Key::Step(s) if self.small(*s, 0)))), start)))
            }
            (Ask::Up, _) => {
                let id = id?;
                let start = Next::new(view.start_of(id).map_or(Key::Start, Key::Step), Some(id));
                let next = |key: &Key| match key { Key::Step(s) => self.callers(*s), _ => self.users(id, mode.changing) };
                Some((format!("What {} {name}", if mode.changing { "can change" } else { "leads to" }), join(Some(grow(start.clone(), &next, opened, &never)), None, start)))
            }
            (Ask::Holds, _) => {
                let (tile, _) = view.what(id?)?;
                let start = Next::new(Key::Type(tile), id);
                let of = |key: &Key, list: &dyn Fn(usize) -> Vec<Next>| if let Key::Type(t) = key { list(*t) } else { Vec::new() };
                let above = grow(start.clone(), &|k| of(k, &|t| self.holders(t)), opened, &never);
                let below = grow(start.clone(), &|k| of(k, &|t| self.held(t)), opened, &never);
                Some((format!("Who has a {name}, and what’s in it"), join(Some(above), Some(below), start)))
            }
            (Ask::Impact, Data::Impact { changed, .. }) => {
                let start = Next::new(Key::Start, None);
                let next = |key: &Key| match key {
                    Key::Step(s) if s.member.is_some() || view.world.map.tiles[s.tile].kind == Kind::Fn => self.needers(*s),
                    Key::Step(s) => view.plan.tiles[s.tile].map_or(Vec::new(), |id| self.users(id, false)),
                    _ => changed.iter().filter(|&&t| view.seen(t)).map(|&t| self.step(Step::of(t))).collect(),
                };
                Some(("What your change can affect".into(), join(Some(grow(start.clone(), &next, opened, &never)), None, start)))
            }
            (Ask::Way, Data::Way { a, b, found: Some(found), .. }) => {
                let (way, not) = (&found.way, view.refused(mode));
                let to = if view.start_of(*b).is_some() { None } else { Some(*b) };
                let next = |key: &Key| {
                    let Key::Step(s) = key else { return Vec::new() };
                    let Some(i) = way.iter().position(|w| w == s) else { return Vec::new() };
                    if let Some(&after) = way.get(i + 1) { return view.world.graph.via(&view.world.map, *s, after, &not, found.later).map(|via| self.through(*s, after, via, self.step(after))).into_iter().collect() }
                    to.map(|to| vec![Next { lines: self.users(to, mode.changing).into_iter().find(|u| u.key == *key).map(|u| u.lines).unwrap_or_default(), ..Next::new(Key::End, Some(to)) }]).unwrap_or_default()
                };
                let start = self.step(*way.first()?);
                Some((format!("From {} to {}", self.panel.name(*a), self.panel.name(*b)), join(None, Some(grow(start.clone(), &next, &[], &never)), start)))
            }
            (Ask::Read, Data::Read(order)) => Some((format!("Changed {}", view.world.map.since), self.pages(order))),
            _ => None,
        }
    }

    // your change, one piece after the other
    fn pages(&self, order: &Order) -> Vec<Card> {
        let (view, map) = (self.view, &self.view.world.map);
        let many = order.parts.len() + usize::from(!order.alone.is_empty());
        let mut cards = Vec::new();
        let mut put = |tile: usize, why: String| {
            let Some(turn) = &map.tiles[tile].turn else { return };
            let key = Key::Type(tile);
            let mut code = if turn.how == How::New { map.tiles[tile].code.iter().map(|l| (NEW, l.clone())).collect() } else { Panel::differs(&map.tiles[tile]) };
            let rest = if code.len() <= PAGE + 3 || self.mode.opened.contains(&key) { 0 } else { code.len() - PAGE };
            code.truncate(code.len() - rest);
            // who may not know about it yet
            let mut calm: Vec<usize> = if turn.how == How::New { Vec::new() } else { view.world.graph.users[tile].iter().map(|u| u.who).filter(|&t| t != tile && view.seen(t) && !map.tiles[t].fresh()).collect::<IndexSet<_>>().into_iter().collect() };
            let foot = match calm.len() { 0 => String::new(), 1 => "1 uses it and didn’t change:".into(), n => format!("{n} use it and didn’t change:") };
            calm.truncate(6);
            let page = Page { tile, words: turn.words(map.tiles[tile].kind), code, rest, read: view.is_read(tile), foot };
            cards.push(Card::new(Next { why, page: Some(page), ..Next::new(key, view.plan.tiles[tile]) }, calm.into_iter().filter_map(|t| view.plan.tiles[t]).collect()));
        };
        for (n, part) in order.parts.iter().enumerate() {
            for (i, stop) in part.iter().enumerate() {
                let names: Vec<String> = stop.above.iter().take(2).map(|&t| map.full(t)).collect();
                let more = stop.above.len().saturating_sub(2);
                let why = format!("{}{}", names.join(if more > 0 { ", " } else { " and " }), if more > 0 { format!(" and {more} more") } else { String::new() });
                put(stop.tile, match (i, names.is_empty()) {
                    (0, _) if many > 1 => format!("Part {} of {many}: {} that have to do with each other", n + 1, part.len()),
                    (_, true) => String::new(),
                    (_, false) if self.mode.turned => format!("used by this one: {why}"),
                    _ => format!("used by {why}"),
                });
            }
        }
        for (i, &tile) in order.alone.iter().enumerate() { put(tile, if i == 0 && many > 1 { format!("Part {many} of {many}: on their own") } else { String::new() }); }
        cards
    }
}

impl Strip {
    pub fn show(&mut self, view: &View, panel: &Panel, mode: Option<&Mode>, data: &Data) {
        let found = mode.and_then(|mode| Finder { view, panel, mode }.cards(data).map(|c| (mode, c)));
        let Some((mode, (title, cards))) = found else {
            if self.open { self.kept = Some((std::mem::take(&mut self.about), self.slide.at, self.focus)); }
            (self.open, self.focus) = (false, None);
            self.cards.clear();
            return
        };
        let about = format!("{:?} {title} {} {} {}", mode.ask, mode.changing, mode.to, mode.turned);
        let same = self.open && about == self.about;
        let reads = mode.ask == Ask::Read;
        let mut focus = self.focus.filter(|_| same && reads);
        if !same {
            // back in the one you came from: where you were
            let kept = self.kept.take().filter(|k| k.0 == about);
            self.jump = kept.is_none();
            (self.slide.at, focus) = kept.map_or((0.0, None), |k| (k.1, k.2.filter(|_| reads)));
        }
        (self.title, self.about, self.wide, self.focus) = (title, about, 0.0, focus.filter(|&f| f < cards.len()));
        self.cards = cards;
        self.open = true;
        self.on.clear();
    }

    fn arrange(&mut self, p: &mut Painter, view: &View, panel: &Panel, wide: f64, shown: f64) {
        self.wide = wide;
        let mut y = 6.0;
        for (i, card) in self.cards.iter_mut().enumerate() {
            let left = 22.0 + 22.0 * card.indent.min(9) as f64;
            let w = (wide - 20.0 - left).max(120.0);
            card.label = if !card.lines_between() { 0.0 } else if card.it.lines.is_empty() { 28.0 } else { card.it.lines.len() as f64 * 21.5 + 6.0 };
            if card.label == 0.0 { if i > 0 { y += 18.0; } } else if !card.up { y += card.label; }
            let mut h = if card.again { 28.0 } else { 38.0 };
            card.lines.clear();
            card.chip_places.clear();
            if let Some(id) = card.it.at {
                let b = &view.plan.boxes[id];
                let tile = &view.world.map.tiles[b.tile];
                let words = if let Some(page) = &card.it.page { page.words.clone() } else if card.again { String::new() } else if b.what == What::Member { tile.members[b.number].ty.clone() } else { tile.sentence() };
                if !words.is_empty() {
                    let mut lines = flow(p, &[crate::doc::span(words, Font::Ui, 12.5, color(0xB4B4B4))], w - 26.0);
                    if lines.len() > 2 { lines.truncate(2); if let Some((_, last)) = lines.last_mut().and_then(|l| l.last_mut()) { last.text = last.text.trim_end().to_string() + "…"; } }
                    h += 3.0 + lines.len() as f64 * 17.5;
                    card.lines = lines;
                }
                if !card.chips.is_empty() && card.it.page.is_none() {
                    let (mut x, mut row) = (0.0, h - 9.0 + 5.0);
                    for &chip in &card.chips {
                        let wide = p.wide(Font::Code, 11.5, &panel.name(chip)).min(w - 26.0);
                        if x > 0.0 && x + wide > w - 26.0 { x = 0.0; row += 20.25; }
                        card.chip_places.push(rect(x + 13.0, row, wide, 17.25));
                        x += wide + 10.0;
                    }
                    h = row + 17.25 + 10.0;
                }
                if card.more > 0 { h += 28.0; }
            }
            if let Some(page) = &card.it.page {
                card.code = h - 4.0;
                let letters = ((w - 26.0) / p.wide(Font::Code, 12.0, "M").max(1.0)) as usize;
                card.body = page.code.iter().flat_map(|(ink, line)| broken(line, letters).into_iter().map(|part| (*ink, part))).collect();
                h += card.body.len() as f64 * HIGH + if page.rest > 0 { 28.0 } else { 4.0 } + 4.0;
                if !page.foot.is_empty() { h += 20.0; }
                let mut x = 0.0;
                card.foot = h - 12.0;
                for &chip in &card.chips {
                    let wide = p.wide(Font::Code, 11.5, &panel.name(chip)).min(w - 26.0);
                    if x > 0.0 && x + wide > w - 26.0 { x = 0.0; h += 20.25; }
                    card.chip_places.push(rect(x + 13.0, h - 2.0, wide, 17.25));
                    x += wide + 10.0;
                }
                if !card.chips.is_empty() { h += 26.0; }
            }
            card.place = rect(left, y, w, h);
            y += h;
            if card.up { y += card.label; }
        }
        self.slide.set(y + 40.0, shown);
        // your change: go on where you stopped
        if self.jump && self.cards.first().is_some_and(|c| c.it.page.is_some()) {
            self.jump = false;
            if self.cards.iter().any(|c| c.it.page.as_ref().is_some_and(|p| p.read)) && let Some(next) = self.unread(0) { self.look_at(next); }
        }
        // what leads here ends at the chosen one: start at the bottom
        if std::mem::take(&mut self.jump) && self.cards.first().is_some_and(|c| !c.chosen) && let Some(card) = self.cards.iter().find(|c| c.chosen) {
            self.slide.at = card.place.bottom() - shown + 40.0;
            self.slide.by(0.0);
        }
    }

    pub fn draw(&mut self, p: &mut Painter, zones: &mut Zones, view: &View, panel: &Panel, frame: Rect) {
        zones.block(p, frame);
        p.fill(frame, 0.0, DARK);
        p.fill(rect(frame.right() - 1.0, frame.y, 1.0, frame.h), 0.0, EDGE);
        let title = p.cut(Font::UiBold, 14.0, frame.w - 80.0, &self.title);
        p.text(frame.x + 22.0, frame.y + HEADER / 2.0, Font::UiBold, 14.0, BRIGHT, &title);
        button(p, zones, frame.right() - 40.0, frame.y + HEADER / 2.0, "×", 9.0, TEXT, None, Act::Mode(None), "Back to normal (Esc)");
        let body = self.body(frame);
        if (self.wide - body.w).abs() > 0.5 { self.arrange(p, view, panel, body.w, body.h); }
        self.slide.set(self.slide.high, body.h);
        if let Some(card) = self.aim.take().and_then(|c| self.cards.get(c)) { self.slide.at = card.place.y - card.label - 60.0; self.slide.by(0.0); }
        let shift = (body.x, body.y - self.slide.at);
        p.inside(body, |p| {
            let old = std::mem::replace(&mut p.shift, shift);
            // the arrows, behind the cards
            for on in [false, true] { for i in 0..self.cards.len() { if self.on.contains(&i) == on { self.wire(p, i, on); } } }
            let (top, bottom) = (self.slide.at, self.slide.at + body.h);
            for (i, card) in self.cards.iter().enumerate() {
                if card.place.bottom() + card.label < top || card.place.y - card.label > bottom { continue }
                self.draw_card(p, zones, view, panel, i, card);
            }
            p.shift = old;
            self.slide.draw(p, zones, body, Scroll::Strip);
        });
    }
    pub fn body(&self, frame: Rect) -> Rect { rect(frame.x, frame.y + HEADER, frame.w - 1.0, frame.h - HEADER) }

    fn draw_card(&self, p: &mut Painter, zones: &mut Zones, view: &View, panel: &Panel, i: usize, card: &Card) {
        let r = card.place;
        // what's written between this one and the next
        let y = if card.up { r.bottom() + 3.0 } else { r.y - card.label + 3.0 };
        let x = r.x + 34.0;
        if card.it.lines.is_empty() && !card.it.why.is_empty() { p.text(x + 4.0, y + 11.0, Font::Ui, 12.0, crate::ui::DIM, &card.it.why); }
        for (n, row) in card.it.lines.iter().enumerate() { draw_row(p, zones, &Row { inner: false, ..row.clone() }, rect(x - 4.0, y + n as f64 * 21.5, r.right() - x + 4.0, 21.5)); }

        let hot = zones.add(p, r, if card.it.at.is_some() { Act::Card(i) } else { Act::None }, Point::Card(i), "");
        let over = hot || self.focus == Some(i);
        let faint = |c: Color| if card.again { c.part(0.7) } else { c };
        p.fill(r, 7.0, color(if over { 0x232323 } else { 0x1C1C1C }));
        let edge = if card.chosen { BRIGHT } else if over { color(0x8C8C8C) } else { color(0x333333) };
        p.edge(r, 7.0, faint(edge));
        let Some(id) = card.it.at else { p.text(r.x + 13.0, r.y + 19.0, Font::Ui, 12.5, color(0xB4B4B4), "What you changed"); return };
        let b = &view.plan.boxes[id];
        let tile = &view.world.map.tiles[b.tile];
        let member = (b.what == What::Member).then(|| &tile.members[b.number]);
        let middle = r.y + if card.again { r.h / 2.0 } else { 19.0 };
        let place = if card.again { "see above or below".into() } else { view.world.map.place(b.tile) };
        let changes = member.map_or(tile.takes, |m| m.takes) == "&mut self" && !card.again;
        let small = p.cut(Font::Ui, 11.5, r.w * 0.5, &place);
        let small_wide = p.wide(Font::Ui, 11.5, &small);
        p.squeezed(r.right() - 13.0, middle, Side::Right, Font::Ui, 11.5, small_wide, faint(FAINT), &small);
        let name = p.cut(Font::CodeMedium, 13.5, r.w - 26.0 - small_wide - 8.0 - if changes { 15.0 } else { 0.0 }, &panel.name(id));
        let end = r.x + 13.0 + p.text(r.x + 13.0, middle, Font::CodeMedium, 13.5, faint(COLORS[member.map_or(kind_color(tile.kind), member_color)]), &name);
        if changes { p.dot(end + 11.5, middle, 3.5, IN); }
        if let Some(page) = &card.it.page {
            for (n, (ink, line)) in card.body.iter().enumerate() {
                p.text(r.x + 13.0, r.y + card.code + (n as f64 + 0.5) * HIGH, Font::Code, 12.0, if page.read { ink.part(0.6) } else { *ink }, line);
            }
            if page.rest > 0 {
                let words = format!("{} more lines", page.rest);
                let c = rect(r.x + 7.0, r.y + card.code + card.body.len() as f64 * HIGH + 3.0, p.wide(Font::Ui, 12.0, &words) + 12.0, 22.0);
                if zones.add(p, c, Act::Unfold(card.it.key), Point::Card(i), "") { p.fill(c, 5.0, HOVER); }
                p.text(c.x + 6.0, c.y + 11.0, Font::Ui, 12.0, ACCENT, &words);
            }
            if !page.foot.is_empty() { p.text(r.x + 13.0, r.y + card.foot, Font::Ui, 12.0, crate::ui::DIM, &page.foot); }
            // the circle, in front of the card
            let c = rect(r.x - 21.0, middle - 10.0, 20.0, 20.0);
            if zones.add(p, c, Act::Read(page.tile), Point::None, if page.read { "Not read after all" } else { "I’ve read this (Space)" }) { p.fill(c, 10.0, HOVER); }
            crate::doc::circle(p, r.x - 11.0, middle, 5.0, page.read);
        }
        crate::doc::write(p, &card.lines, r.x + 13.0, r.y + 32.0, 17.5);
        for (&chip, place) in card.chips.iter().zip(&card.chip_places) {
            let c = rect(r.x + place.x, r.y + place.y, place.w, place.h);
            let hot = zones.add(p, c, Act::Box(Some(chip)), Point::Chip(chip), "");
            let ink = COLORS[kind_color(view.world.map.tiles[view.plan.boxes[chip].tile].kind)].part(if hot { 1.0 } else { 0.8 });
            p.squeezed(c.x, c.y + c.h / 2.0, Side::Left, Font::Code, 11.5, c.w, ink, &panel.name(chip));
            if hot { p.fill(rect(c.x, c.bottom() - 2.0, c.w, 1.0), 0.0, ink); }
        }
        if card.more > 0 {
            let words = format!("{} more {}", card.more, if card.up { "above" } else { "below" });
            let c = rect(r.x + 7.0, r.bottom() - 31.0, p.wide(Font::Ui, 12.0, &words) + 12.0, 22.0);
            if zones.add(p, c, Act::Unfold(card.it.key), Point::Card(i), "") { p.fill(c, 5.0, HOVER); }
            p.text(c.x + 6.0, c.y + 11.0, Font::Ui, 12.0, ACCENT, &words);
        }
    }

    fn wire(&self, p: &mut Painter, i: usize, on: bool) {
        let card = &self.cards[i];
        let Some(up) = card.parent.and_then(|n| self.cards.get(n)) else { return };
        let (child, parent) = (card.place, up.place);
        let (ink, thick) = if on { (ACCENT, 2.0) } else { (color(0x6E6E6E), 1.4) };
        let (middle, x) = (child.y + 20.0f64.min(child.h / 2.0), parent.x + 13.0);
        let beside = child.x > parent.x;
        let round = |cx: f64, cy: f64, turn: f64| -> Vec<Dot> { (0..=6).map(|n| { let a = turn + f64::from(n) / 6.0 * std::f64::consts::FRAC_PI_2; (cx + a.cos() * 8.0, cy + a.sin() * 8.0) }).collect() };
        let (path, tip, angle) = if card.up {
            let mut path = vec![(x, child.bottom())];
            if beside { path = vec![(child.x, middle)]; path.extend(round(x + 8.0, middle + 8.0, std::f64::consts::PI).into_iter().rev()); }
            path.push((x, parent.y - 7.0));
            (path, (x, parent.y - 1.0), std::f64::consts::FRAC_PI_2)
        } else if beside {
            let mut path = vec![(x, parent.bottom())];
            path.extend(round(x + 8.0, middle - 8.0, std::f64::consts::FRAC_PI_2).into_iter().rev());
            path.push((child.x - 7.0, middle));
            (path, (child.x - 1.0, middle), 0.0)
        } else { (vec![(x, parent.bottom()), (x, child.y - 7.0)], (x, child.y - 1.0), std::f64::consts::FRAC_PI_2) };
        p.path(&path, thick, ink, (card.it.dash).then_some((5.0, 4.0)));
        p.tip(tip, angle, 9.0, ink);
    }

    pub fn card(&self, i: usize) -> Option<Id> { self.cards.get(i)?.it.at }
    // where a card is in the window: its right side, and its top
    pub fn beside(&self, i: usize, frame: Rect) -> Dot { let body = self.body(frame); self.cards.get(i).map_or((0.0, 0.0), |c| (body.x + c.place.right(), body.y + c.place.y - self.slide.at)) }

    // lights up the way between a card and where it all starts, and gives it as lines for the map
    pub fn light(&mut self, card: Option<usize>) -> Vec<Line> {
        self.on.clear();
        let mut at = card;
        while let Some(i) = at && i < self.cards.len() && self.on.insert(i) { at = self.cards[i].parent; }
        let mut on: Vec<usize> = self.on.iter().copied().collect();
        on.sort_unstable();
        on.into_iter().filter_map(|i| {
            let (a, b) = (&self.cards[i], &self.cards[self.cards[i].parent?]);
            let (from, to) = (End::Box(a.it.at?), End::Box(b.it.at?));
            Some(if a.up { Line { from, to, out: false, step: 0, dash: false } } else { Line { from: to, to: from, out: true, step: 0, dash: false } })
        }).collect()
    }

    // a change to read: which tile
    pub fn page(&self, card: usize) -> Option<usize> { self.cards.get(card)?.it.page.as_ref().map(|p| p.tile) }
    // it doesn't show all of its lines, and you haven't read it
    pub fn hides(&self, card: usize) -> Option<Key> { self.cards.get(card).filter(|c| c.it.page.as_ref().is_some_and(|p| p.rest > 0 && !p.read)).map(|c| c.it.key) }
    // the first one from here that isn't read, or the first of all
    pub fn unread(&self, from: usize) -> Option<usize> {
        let open = |i: &usize| self.cards[*i].it.page.as_ref().is_some_and(|p| !p.read);
        (from..self.cards.len()).find(open).or_else(|| (0..self.cards.len()).find(open))
    }
    pub fn look_at(&mut self, card: usize) { (self.focus, self.aim) = (Some(card), Some(card)); }

    // the card above or below. Gives back which one that is
    pub fn step(&mut self, down: bool) -> Option<usize> {
        let last = self.cards.len().checked_sub(1)?;
        let start = self.focus.or(self.cards.iter().position(|c| c.chosen)).unwrap_or(0);
        let next = if down { (start + 1).min(last) } else { start.saturating_sub(1) };
        self.focus = Some(next);
        let place = self.cards[next].place;
        self.slide.show(place.y - 8.0, place.bottom() + 8.0);
        Some(next)
    }
    // everything it says, for the checks
    #[cfg(feature = "check")]
    pub fn words(&self, view: &View, panel: &Panel) -> Vec<String> {
        let mut out = vec![self.title.clone(), "×".into()];
        for card in &self.cards {
            let mut label: Vec<String> = card.it.lines.iter().map(|r| r.spans.iter().map(|s| s.text.as_str()).collect::<String>() + &r.small).collect();
            if card.it.lines.is_empty() && !card.it.why.is_empty() { label.push(card.it.why.clone()); }
            let mut own = Vec::new();
            match card.it.at {
                None => own.push("What you changed".to_string()),
                Some(id) => {
                    let b = &view.plan.boxes[id];
                    let tile = &view.world.map.tiles[b.tile];
                    own.push(panel.name(id) + &if card.again { "see above or below".into() } else { view.world.map.place(b.tile) });
                    if let Some(page) = &card.it.page { own.push(if page.read { "●" } else { "○" }.into()); own.push(page.words.clone()); own.extend(page.code.iter().map(|l| l.1.clone())); if page.rest > 0 { own.push(format!("{} more lines", page.rest)); } if !page.foot.is_empty() { own.push(page.foot.clone()); } }
                    let words = if card.again || card.it.page.is_some() { String::new() } else if b.what == What::Member { tile.members[b.number].ty.clone() } else { tile.sentence() };
                    if !words.is_empty() { own.push(words); }
                    own.extend(card.chips.iter().map(|&c| panel.name(c)));
                    if card.more > 0 { own.push(format!("{} more {}", card.more, if card.up { "above" } else { "below" })); }
                }
            }
            if card.up { out.extend(own); out.extend(label); } else { out.extend(label); out.extend(own); }
        }
        out
    }
}

// a line of code that's too long: the rest goes below it, a bit to the right. What you read has to be all there
fn broken(line: &str, letters: usize) -> Vec<String> {
    let line: Vec<char> = line.chars().collect();
    let space = line.iter().skip(1).take_while(|c| c.is_whitespace()).count() + 5;
    let space = if space * 2 > letters { 2 } else { space };
    let (first, room) = (letters.max(8), letters.saturating_sub(space).max(4));
    let mut out = vec![line.iter().take(first).collect::<String>()];
    let rest = line.get(first..).unwrap_or_default();
    out.extend(rest.chunks(room).take(40).map(|part| " ".repeat(space) + &part.iter().collect::<String>()));
    if rest.len() > room * 40 && let Some(last) = out.last_mut() { last.push('…'); }
    out
}

impl Card {
    fn new(it: Next, chips: Vec<Id>) -> Self { Self { it, chips, more: 0, again: false, indent: 0, parent: None, up: false, chosen: false, place: Rect::default(), label: 0.0, lines: Vec::new(), chip_places: Vec::new(), body: Vec::new(), code: 0.0, foot: 0.0 } }
    fn lines_between(&self) -> bool { !self.it.lines.is_empty() || !self.it.why.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_lines_go_on_below() {
        assert_eq!(broken("+ let a = 1;", 20), ["+ let a = 1;"]);
        assert_eq!(broken("+ let abcdef = ghijkl;", 14), ["+ let abcdef =", "       ghijkl;"].map(|l: &str| l.to_string()));
        for wide in 0..30 { assert_eq!(broken("+       fn ă() { b(c, d, e) }", wide).iter().flat_map(|l| l.chars()).filter(|c| !c.is_whitespace()).count(), 16); }
        assert_eq!(broken("", 9), [""]);
    }
}
