use std::collections::HashMap;

use indexmap::{IndexMap, IndexSet};

use crate::changes::Since;
use crate::ask::{is_change, Ask, Data, Mode, Near, Words};
use crate::code::{kind_color, member_color, FN, MEMBER};
use crate::data::{BORROW, CHANGE, count, CRASH, has_word, How, INDEX, Kind, LEND, Link, MAKE, MAY, PASS, Path, Place, READ, Tile, When};
use crate::doc::{code_title, dim, head, plain, span, text, title, Item, Row, Span, Tool};
use crate::fonts::Font;
use crate::graph::Step;
use crate::intro::Part;
use crate::layout::{Id, What};
use crate::problems::{At, Checked, Level, Moment, Problem};
use crate::sticky::Note;
use crate::ui::{Act, Leaf, Point, BRIGHT, DIM, FAINT, TEXT};
use crate::view::{View, COLORS, FRESH, GONE, IN};

// the right side: what's selected, and everything one step away from it

pub struct Panel<'a> { pub view: &'a View, pub tests: bool, pub pinned: &'a dyn Fn(usize) -> bool, pub places: Vec<(Id, Option<usize>)>, pub page: Option<(usize, usize)>, pub leaf: Leaf, pub checked: &'a Checked, pub checking: bool, pub explained: &'a HashMap<String, Option<Vec<Part>>>, pub notes: &'a [Note], pub pending: bool, pub file: String }

// how a type's functions are grouped, in this order
const GROUPS: [(&str, &str); 6] = [("new", "Makes one"), ("&mut self", "Can change it"), ("inside", "Could change something inside, even with &self"), ("&self", "Only looks at it"), ("self", "Uses it up"), ("", "Without one")];
pub const SHARED: [&str; 5] = ["", "shared", "only looks", "can change it", "doesn’t keep it"];

const LONG: usize = 8; // lines: an introduction that's worth a place in the list
const SHORT: usize = 9; // that many you see at once
type Keys = &'static [(&'static str, &'static str)];
const KEYS: [(&str, Keys); 4] = [
    ("Looking around", &[("Wheel", "zoom"), ("Drag", "move the map"), ("Click", "select it"), ("Click it again", "go there"), ("Rest on a name", "peek at its code"), ("Click an arrow", "the lines behind it"), ("/", "search"), ("F", "the whole map"), ("T", "the tests too"), ("Esc", "let go"), ("Backspace", "back"), ("Shift Backspace", "forward")]),
    ("About what you selected", &[("U", "what leads here"), ("D", "what it sets off"), ("W", "a way to something"), ("P", "keep it open"), ("E", "open in your editor"), ("C", "read your change"), ("R", "I’ve read this one"), ("F8", "the next problem"), ("Shift F8", "the one before")]),
    ("Make it yours", &[("N", "a note, at the mouse"), ("M", "move boxes, or stop"), ("Shift Drag", "move a box"), ("Ctrl Z", "undo that"), ("Ctrl Shift Z", "or not after all"), ("Ctrl S", "save your notes and boxes")]),
    ("Projects", &[("F5", "read all of it again"), ("Ctrl O", "open a folder"), ("Ctrl T", "a new tab"), ("Ctrl Tab", "the next tab"), ("Ctrl W", "close this one")]),
];
// These start closed. What you open or close yourself stays that way
const CLOSED: [&str; 16] = ["Commits that wrote it", "Tests that reach it", "Traits it has", "And in other places", "Also used by", "Constants and names", "Written by a macro", "Gives up here, and says so", "Switched off here", "Not on the map", "Notes to fix", "The map", "Only moved or renamed", "Only comments or layout", "Open to other folders", "Arrows that are gone"];
pub fn starts_open(name: &str) -> bool { !CLOSED.contains(&name) }

type Items = Vec<Item>;
pub type Marks<'a> = &'a dyn Fn(&Link) -> bool;
const NO_MARKS: Marks = &|_| false;

fn wide(words: impl Into<String>, act: Act) -> Item { Item::Wide { text: words.into(), act, on: false, tip: "" } }
fn back() -> Item { Item::Wide { text: "Back to normal".into(), act: Act::Mode(None), on: true, tip: "Esc" } }
fn fold(words: impl Into<String>, small: String, inner: Items) -> Item { Item::Fold { row: Row::new(vec![plain(words)], small, Act::None), inner, open: 0 } }
// what's between ` looks like code
fn with_code(text: &str) -> Vec<Span> { text.split('`').enumerate().filter(|(_, s)| !s.is_empty()).map(|(i, s)| if i % 2 == 1 { span(s, Font::Code, 12.0, BRIGHT) } else { plain(s) }).collect() }
// the marks of a borrow, the way they look on the map
fn marked(words: &str, bad: crate::paint::Color) -> Vec<Span> {
    words.split_inclusive(['○', '✕', '●']).flat_map(|part| {
        let at = part.find(['○', '✕', '●']).unwrap_or(part.len());
        let (before, mark) = part.split_at(at);
        [plain(before), match mark { "✕" => span(mark, Font::Ui, 17.0, bad), _ => span(mark, Font::Ui, 13.0, BRIGHT) }]
    }).filter(|s| !s.text.is_empty()).collect()
}
fn note(words: impl Into<String>) -> Item { text(vec![dim(words)]) }
fn say(words: impl Into<String>) -> Item { text(vec![plain(words)]) }

// a long list starts short, and the rest is only made when you ask for it
fn long<T>(list: Vec<T>, most: usize, mut make: impl FnMut(T) -> Items) -> Items {
    let short = list.len() <= most + 2;
    let mut list = list.into_iter();
    if short { return list.flat_map(make).collect() }
    let mut items: Items = list.by_ref().take(most).flat_map(&mut make).collect();
    let many = list.len();
    items.push(Item::More(format!("{many} more"), list.flat_map(make).collect()));
    items
}

impl Panel<'_> {
    fn tile_of(&self, id: usize) -> &Tile { &self.view.world.map.tiles[id] }
    pub fn name(&self, id: Id) -> String {
        let (map, b) = (&self.view.world.map, &self.view.plan.boxes[id]);
        match b.what { What::Tile => map.full(b.tile), What::Member => map.member(b.tile, b.number), _ => b.name.clone() }
    }

    pub fn show(&self, near: Option<&Near>, mode: Option<&Mode>, data: &Data) -> Items {
        let selected = self.view.selected;
        match self.leaf {
            Leaf::Here => {}
            Leaf::Project => return self.intro(),
            Leaf::Problems => return self.problems(),
            Leaf::Changes => return self.compared(),
            Leaf::Notes => return self.mine(),
            Leaf::Help => return Self::help(),
        }
        if let Some(mode) = mode { return self.answer(mode, data) }
        let Some(id) = selected else { return self.intro() };
        let mut items = match (self.view.what(id), near) {
            (Some((tile, Some(member))), _) => self.member(id, tile, member),
            (Some((tile, None)), Some(near)) => self.tile(tile, near),
            _ => self.area(id),
        };
        // what you did to it yourself
        let mut own = self.wrong_in(id);
        let key = self.view.plan.key(id);
        let notes: Vec<usize> = (0..self.notes.len()).filter(|&n| self.notes[n].on.first().is_some_and(|k| k == key)).collect();
        if !notes.is_empty() { own.push(head("Your notes", Some(notes.len()), DIM)); own.extend(notes.into_iter().map(|n| self.my_note(n, false))); }
        if self.view.plan.boxes[id].own { items.insert(items.iter().position(|i| matches!(i, Item::Head { .. })).unwrap_or(items.len()), wide("Put its boxes back in Strata’s order", Act::LetGo(id))); }
        let at = items.iter().position(|i| matches!(i, Item::Head { .. })).unwrap_or(items.len());
        items.splice(at..at, own);
        items
    }

    fn my_note(&self, number: usize, place: bool) -> Item {
        let note = &self.notes[number];
        let spot = note.spot(&self.view.plan, number);
        let small = if !place { String::new() } else if spot.lost { "its code is gone, or hidden".into() } else { spot.on.map_or(String::new(), |id| self.name(id)) };
        Item::Row(Row { tip: note.text.clone(), ..Row::new(vec![span("■  ", Font::Ui, 13.0, note.paper()), plain(note.first())], small, Act::NoteGo(number)) })
    }

    fn mine(&self) -> Items {
        let mut items = vec![title("Your notes"), wide("New note", Act::NewNote)];
        items.push(note("N puts one where the mouse is. It sticks to the box below it. Drag it anywhere, and click it to write."));
        if !self.notes.is_empty() {
            items.push(head("On the map", Some(self.notes.len()), DIM));
            items.extend(long((0..self.notes.len()).collect(), 60, |n| vec![self.my_note(n, true)]));
        }
        items.push(head("Your Strata project", None, DIM));
        items.push(if self.pending { text(vec![span("●  ", Font::Ui, 13.0, BRIGHT), plain("There’s something you haven’t saved yet.")]) } else { text(vec![plain("Everything is saved.")]) });
        items.push(note("In it are your notes and the boxes you moved. It’s back the next time you open this code. What you kept open and what you’ve read saves itself."));
        if !self.file.is_empty() { items.push(Item::Text { spans: vec![dim("It’s in "), dim(&self.file), dim(". Copy that file to keep it safe. Nothing is written in the project itself.")], above: 8.0, note: false, tip: String::new() }); }
        if self.pending { items.push(wide("Save (Ctrl S)", Act::Save)); }
        items
    }

    fn help() -> Items {
        let mut items = vec![title("Help"), note("Arrows go from who uses something to what it uses. Zoom in until you can read the code, and click any colored name to go to it."), Item::Legend];
        for (name, keys) in KEYS { items.push(head(name, None, DIM)); items.push(Item::Keys(keys)); }
        items
    }

    // --- the special views

    fn answer(&self, mode: &Mode, data: &Data) -> Items {
        let selected = self.view.selected;
        match data {
            Data::None => Vec::new(),
            Data::Steps { .. } | Data::Holds { .. } if selected.is_none() => Vec::new(),
            Data::Steps { steps, starts, direct, changed } => self.steps(selected.unwrap_or(0), mode, steps, starts, *direct, changed),
            Data::Holds { inside, above } => {
                let id = selected.unwrap_or(0);
                let above = if *above > 0 { format!("{} above it", count(*above, "type")) } else { "and nothing keeps one".into() };
                let mut items = vec![code_title(self.name(id)), say(format!("{} inside it, {above}", count(*inside, "type"))), back(),
                    note("A solid line owns it: when the one above goes, this goes too. A dashed one shares it or only borrows it.")];
                items.extend(self.sections(id).into_iter().take(1 + self.tile_of(self.view.plan.boxes[id].tile).members.len()));
                items
            }
            Data::Way { a, b, found, all, back: other, can_change } => {
                let w = self.view.what(*b).unwrap_or((0, None));
                let ink = w.1.map_or(COLORS[kind_color(self.view.kind(w))], |m| COLORS[member_color(&self.tile_of(w.0).members[m])]);
                let mut items = vec![code_title(self.name(*a)), text(vec![plain("to "), span(self.name(*b), Font::Code, 13.0, ink)]), back()];
                if *can_change { items.push(wide(if mode.changing { "Show every way to it" } else { "Only ways that change it" }, Act::Look(mode.clone().changing(!mode.changing)))); }
                let Some(found) = found else {
                    items.push(say(if mode.changing { "No calls lead from there to something that changes it." } else if mode.not.is_empty() { "No calls lead there." } else { "No other way that calls lead to." }));
                    items.extend(self.refused(mode));
                    if *other { items.push(wide("There is one the other way around", Act::Look(Mode::between(Ask::Way, &mode.to, &mode.from)))); }
                    items.push(note("There can still be a way: a library that calls back, or a closure Strata lost on its way. If you know one, a note can add it: A::b -> C::d = why."));
                    return items;
                };
                let steps = found.way.len() - usize::from(w.1.is_none() && self.view.kind(w) == Kind::Fn);
                let map = &self.view.world.map;
                let not = self.view.refused(mode);
                let whens: Vec<&When> = found.way.windows(2).filter_map(|w| {
                    let via = self.view.world.graph.via(map, w[0], w[1], &not, found.later)?;
                    Some(via.needs(map))
                }).flatten().collect();
                let needs = whens.iter().filter(|w| w.decides()).count();
                items.push(say(format!("The shortest way: {}{}", count(steps, "step"), if needs > 0 { format!(", if {} true", if needs == 1 { "1 thing is".into() } else { format!("{needs} things are") }) } else { String::new() })));
                if !whens.is_empty() { items.push(note("What each step needs is above it. Click one to look for a way without it.")); }
                if found.later { items.push(note("Calls alone don’t lead there. This way goes through a closure or a function that’s handed over: dashed in the strip.")); }
                items.extend(self.refused(mode));
                if found.on.len() > found.way.len() {
                    items.push(wide(if *all { "Only light up the shortest".into() } else { format!("Light up every way ({} functions)", found.on.len()) }, Act::Look(Mode { all: Some(!all), ..mode.clone() })));
                    items.push(head("On some way", Some(found.on.len()), DIM));
                    let mut on: Vec<(Step, usize)> = found.on.iter().map(|(s, n)| (*s, *n)).collect();
                    on.sort_by_key(|s| s.1);
                    items.extend(long(on, 40, |(step, far)| { let mut row = self.step(step); row.lead = far.to_string(); vec![Item::Row(row)] }));
                }
                items
            }
            Data::Impact { changed, steps, tests } => {
                let mut items = vec![title("What your change can affect"), note(format!("Changed {}, and everything that leads to it.", self.view.world.map.since)), back(), head("Changed", Some(changed.len()), FRESH)];
                items.extend(self.rows(changed, 12));
                items.push(say(if steps.is_empty() { "Nothing else depends on it.".into() } else { format!("{} can feel it.", count(steps.len(), "function")) }));
                items.extend(self.test_list(tests, Some("No test gets to it.")));
                items
            }
            Data::Read(order) => {
                let all: Vec<usize> = order.tiles().collect();
                let read = all.iter().filter(|&&t| self.view.is_read(t)).count();
                let mut items = vec![title("Read your change"), note(format!("Changed {}.", self.view.world.map.since)), say(if read == all.len() { "You’ve read all of it.".into() } else { format!("{read} of {} read", all.len()) }), back()];
                items.push(note(if mode.turned { "What’s used comes first, then who uses it. What has to do with each other stays together." } else { "Who uses something comes first, then what it uses. What has to do with each other stays together." }));
                if order.round { items.push(note("Some of these use each other in a circle. Nobody is first there.")); }
                items.push(wide(if mode.turned { "Start with who uses it" } else { "Start with what’s used" }, Act::Look(Mode { turned: !mode.turned, opened: Vec::new(), ..mode.clone() })));
                items.push(head("How it goes", None, DIM));
                items.push(Item::Keys(&[("Space", "read it, on to the next"), ("R", "not read after all"), ("↓ ↑", "only look")]));
                items.push(note("The circle is for you. It means you understand this code, and it opens again when the code changes. Space shows the lines that are hidden first."));
                items.extend(self.hidden());
                items.extend(self.calm());
                items.extend(self.paths());
                items.extend(self.gone());
                items
            }
            Data::Text(found) => {
                let mut items = vec![title(format!("“{}”", mode.text)), note(format!("{} in {} of code", count(found.iter().map(|f| f.1.len()).sum(), "time"), count(found.len(), "piece"))), back()];
                items.extend(long(found.iter().collect(), 30, |(tile, hits)| self.with_lines(*tile, &hits.iter().map(|h| h.0).collect::<Vec<_>>(), NO_MARKS, hits)));
                items
            }
            Data::Crash(list) => {
                let mut items = vec![title("Where it can crash"), back()];
                for (name, kind, about) in [("Stops the program", CRASH, "If it ever gets there: unwrap, expect, panic! and assert!. In a constant it only stops the compiler."), ("Stops if there’s no such place", INDEX, "list[i] with an i that’s too big."), ("Gives the problem to its caller", PASS, "The ? sign. Nothing crashes here.")] {
                    let some: Words = list.iter().map(|&t| (t, self.fails(t, kind))).filter(|f| !f.1.is_empty()).collect();
                    if some.is_empty() { continue }
                    items.push(head(name, Some(some.iter().map(|f| f.1.len()).sum()), if kind == CRASH { GONE } else { DIM }));
                    items.push(note(about));
                    items.extend(long(some, 14, |(tile, at)| self.with_lines(tile, &at.iter().map(|h| h.0).collect::<Vec<_>>(), NO_MARKS, &at)));
                }
                items
            }
            Data::Problem(number) => self.problem(*number),
            Data::Pairs(pairs) => {
                let mut items = vec![title("Folders that use each other"), note("Neither can be understood, or used, without the other. Click one to see why."), back()];
                for &(a, b) in pairs {
                    let arrow = &self.view.plan.arrows[a];
                    items.push(head(format!("{} and {}", arrow.from, arrow.to), None, DIM));
                    for n in [a, b] { let arrow = &self.view.plan.arrows[n]; items.push(self.arrow_row(&arrow.from, &arrow.to, arrow.times)); }
                }
                items
            }
            Data::List(list, maybe) => {
                let mut items = vec![title(if mode.ask == Ask::Unused { "Nothing uses these" } else { "Only tests use these" }), note("A hint, not a verdict: a library can still use them, and what you just wrote may be waiting for its first use."), back()];
                if mode.ask == Ask::OnlyTests { items.push(note("Benchmarks, examples and build.rs count as tests here.")); }
                if *maybe > 0 { items.push(note(format!("Left out: {} with a name that’s also in a macro of this project. That macro may use them.", count(*maybe, "piece")))); }
                items.extend(long(list.clone(), 60, |(tile, member)| match member.and_then(|m| self.view.plan.member(tile, m)) {
                    None => vec![self.row(tile, None)],
                    Some(id) => vec![Item::Row(self.member_row(id, self.name(id)))],
                }));
                items
            }
            Data::Arrow { a, b, found } => {
                let words = format!("{} → {}", self.name(*a), self.name(*b));
                let (from, to) = (&self.view.plan.boxes[*a], &self.view.plan.boxes[*b]);
                let mut items = vec![if from.what == What::Folder { title(words) } else { code_title(words) }, note(format!("{} in {} of code", count(found.iter().map(|f| f.1.len()).sum(), "time"), count(found.len(), "piece")))];
                if let Some(rule) = self.view.world.map.broken.iter().find(|r| r.from == from.name && r.to == to.name) { items.push(text(vec![span(format!("This breaks a rule. {}", rule.why), Font::Ui, 13.0, GONE)])); }
                items.push(back());
                let inside: std::collections::HashSet<usize> = self.view.tiles_in(*b).into_iter().collect();
                let member = self.view.what(*b).and_then(|w| w.1);
                items.extend(long(found.iter().collect(), 25, |(tile, lines)| self.with_lines(*tile, lines, &|l| inside.contains(&l.to) && (member.is_none() || l.member == member), &[])));
                items
            }
        }
    }

    // what you said no to, and how to take that back
    fn refused(&self, mode: &Mode) -> Items {
        if mode.not.is_empty() { return Vec::new() }
        let mut items = vec![head("Not this way", Some(mode.not.len()), DIM)];
        items.extend(mode.not.iter().enumerate().map(|(i, (_, sign))| {
            let mut without = mode.clone();
            without.not.remove(i);
            let words = sign.split('\n').next().unwrap_or_default().trim();
            Item::Row(Row { tip: words.into(), ..Row::new(vec![span(words, Font::Code, 12.0, FAINT)], "allow it again", Act::Look(without)) })
        }));
        items
    }

    // everything that leads here, or that this one sets off
    fn steps(&self, id: Id, mode: &Mode, steps: &crate::graph::Steps, starts: &[Step], direct: bool, changed: &[Id]) -> Items {
        let up = mode.ask == Ask::Up;
        let total = steps.values().filter(|&&n| direct || n > 0).count();
        let what = if mode.changing { "can change it" } else if up { "can lead here" } else { "it can set off" };
        let mut items = vec![code_title(self.name(id)), say(format!("Everything {}{what}: {}", if up { "that " } else { "" }, count(total, "function"))), back()];
        if let Some((tile, Some(member))) = self.view.what(id) && up && self.view.kind((tile, Some(member))) == Kind::Field && self.view.uses[tile][member].1 > 0 {
            items.push(wide(if mode.changing { "Show everything that uses it" } else { "Only what can change it" }, Act::Look(Mode::new(Ask::Up).changing(!mode.changing))));
        }
        if total == 0 { items.push(note(if !up { "It calls nothing in the project." } else if mode.changing { "Nothing in the project changes it." } else if self.view.start_of(id).is_some() { "Nothing in the project calls it by its name." } else { "Nothing in the project uses it." })); }
        // stored or passed on: who runs it then, the code doesn't say
        if up && let Some(step) = self.view.start_of(id) {
            let named: Vec<(Step, usize)> = self.view.world.graph.named(&self.view.world.map, step).filter(|(s, _)| self.view.seen(s.tile)).collect();
            if !named.is_empty() {
                items.push(head("Passed on by", Some(named.len()), DIM));
                items.push(note("These name it without calling it. It runs later, or never."));
                items.extend(long(named, 6, |(s, link)| self.with_lines(s.tile, &[self.tile_of(s.tile).links[link].line], &|l| l.to == step.tile && l.member == step.member, &[])));
            }
        }
        if up && let Some(step) = self.view.start_of(id) {
            let runners: Vec<(Step, usize)> = self.view.world.graph.runners(step).into_iter().filter(|(s, _)| self.view.seen(s.tile)).collect();
            if !runners.is_empty() {
                items.push(head("Runs it when it’s handed over", Some(runners.len()), DIM));
                items.push(note("By itself, or in a closure. These aren’t counted above."));
                items.extend(long(runners, 6, |(s, line)| self.with_lines(s.tile, &[line], NO_MARKS, &[])));
            }
        }
        if !starts.is_empty() && total > 0 {
            items.push(head("It can start at", Some(starts.len()), DIM));
            items.extend(long(starts.to_vec(), 6, |s| vec![Item::Row(self.step(s))]));
        }
        // code it runs that's written somewhere else
        if !up && let Some(step) = self.view.start_of(id) {
            let givers: Vec<(usize, usize)> = self.view.world.graph.givers(step).into_iter().filter(|g| self.view.seen(g.0)).collect();
            if !givers.is_empty() {
                items.push(head("It also runs what these give it", Some(givers.len()), DIM));
                items.push(note("Closures and functions they hand over. What’s in those isn’t counted above."));
                items.extend(long(givers, 6, |(tile, link)| vec![{ let mut row = self.row(tile, None); if let Item::Row(r) = &mut row { r.act = Act::Go { tile, line: Some(self.tile_of(tile).links[link].line), member: None }; } row }]));
            }
        }
        if !changed.is_empty() {
            items.push(head("It can end up changing", Some(changed.len()), COLORS[MEMBER]));
            let from = self.view.plan.key(id);
            items.extend(long(changed.to_vec(), 8, |m| {
                let mut row = self.member_row(m, self.name(m));
                row.act = Act::Mode(Some(Mode::between(Ask::Way, from, self.view.plan.key(m)).changing(true)));
                vec![Item::Row(row)]
            }));
        }
        items.push(note("It’s what can happen, not what always happens. What a library calls back isn’t in here, only in the notes."));
        items
    }

    fn test_list(&self, tests: &[usize], none: Option<&str>) -> Items {
        if tests.is_empty() { return none.map_or(Vec::new(), |none| vec![head("Tests that reach it", Some(0), DIM), note(none)]) }
        let mut items = vec![head("Tests that reach it", Some(tests.len()), DIM)];
        items.extend(self.rows(tests, 5));
        items
    }

    fn arrow_row(&self, from: &str, to: &str, times: usize) -> Item { Item::Row(Row::new(vec![plain(format!("{from} → {to}"))], count(times, "time"), Act::Mode(Some(Mode::between(Ask::Arrow, from, to))))) }

    fn fails(&self, tile: usize, kind: u8) -> Vec<(usize, usize, usize)> { self.tile_of(tile).fails.iter().filter(|f| f.kind == kind).map(|f| (f.line, f.from, f.to.saturating_sub(f.from))).collect() }

    // --- rows

    fn row(&self, tile: usize, small: Option<String>) -> Item { Item::Row(self.tile_row(tile, small)) }
    fn tile_row(&self, id: usize, small: Option<String>) -> Row {
        let (map, tile) = (&self.view.world.map, self.tile_of(id));
        let mut row = Row::new(vec![span(map.full(id), Font::Code, 12.0, COLORS[kind_color(tile.kind)])], small.unwrap_or_else(|| map.place(id)), Act::Go { tile: id, line: None, member: None });
        row.fresh = tile.fresh().then(|| self.view.is_read(id));
        row.point = Point::Tile(id, None);
        row
    }
    fn rows(&self, tiles: &[usize], most: usize) -> Items { long(tiles.to_vec(), most, |t| vec![self.row(t, None)]) }

    fn list(&self, name: &str, tiles: &[usize], small: impl Fn(&Tile) -> Option<String>) -> Items {
        if tiles.is_empty() { return Vec::new() }
        let mut items = vec![head(name, Some(tiles.len()), DIM)];
        items.extend(tiles.iter().map(|&t| self.row(t, small(self.tile_of(t)))));
        items
    }

    // a step of a way: a function, or one function of a trait
    fn step(&self, step: Step) -> Row {
        let Some(id) = step.member.and_then(|m| self.view.plan.member(step.tile, m)) else { return self.tile_row(step.tile, None) };
        Row { small: "any of its types".into(), ..self.member_row(id, self.name(id)) }
    }

    // a member: its name, its type, how often it's used
    fn member_row(&self, id: Id, name: String) -> Row {
        let b = &self.view.plan.boxes[id];
        let member = &self.tile_of(b.tile).members[b.number];
        let mut spans = vec![span(name, Font::Code, 12.0, COLORS[member_color(member)])];
        if !member.ty.is_empty() { spans.push(span(format!(": {}", member.ty), Font::Code, 12.0, FAINT)); }
        let uses = self.view.uses[b.tile][b.number].0;
        let small = if member.off { "off here".into() } else if member.kind == Kind::Variant { self.view.world.graph.made(&self.view.world.map, (b.tile, b.number)) } else if uses > 0 { format!("{uses}×") } else if member.at.is_some() { "unused".into() } else { String::new() };
        let mut row = Row::new(spans, small, Act::Go { tile: b.tile, line: Some(member.from.0), member: Some(b.number) });
        (row.inner, row.point, row.tip) = (member.inside.is_some(), Point::Tile(b.tile, Some(b.number)), member.ty.clone());
        row
    }

    fn with_lines(&self, tile: usize, lines: &[usize], marks: Marks, places: &[(usize, usize, usize)]) -> Items {
        let mut items = vec![self.row(tile, None)];
        items.extend(self.lines(tile, lines, marks, places).into_iter().map(Item::Row));
        items
    }

    // some lines of a function. `marks`: which links in them to mark. Or `places`: line, column, length
    pub fn lines(&self, id: usize, lines: &[usize], marks: Marks, places: &[(usize, usize, usize)]) -> Vec<Row> {
        let tile = self.tile_of(id);
        let unique: IndexSet<usize> = lines.iter().copied().filter(|&l| l < tile.code.len()).collect();
        unique.into_iter().map(|line| {
            let parts = &self.view.world.parts(id)[line];
            let here: Vec<(usize, usize)> = places.iter().filter(|p| p.0 == line).map(|p| (p.1, p.1 + p.2)).collect();
            let link = |l: Option<usize>| l.map(|l| &tile.links[l]);
            // a long line starts a bit before the use, so you always see it
            let hit = here.first().map(|h| h.0).or(parts.iter().find(|p| link(p.link).is_some_and(marks)).map(|p| p.at)).unwrap_or(0);
            let indent = tile.code[line].chars().take_while(|c| c.is_whitespace()).count();
            let start = if hit > indent + 24 { hit - 16 } else { indent };
            let mut spans: Vec<Span> = Vec::new();
            if start > indent { spans.push(span("…", Font::Code, 11.5, COLORS[3])); }
            for part in parts {
                let letters: Vec<char> = part.text.chars().collect();
                let end = part.at + letters.len();
                // cut where a marked place starts and ends
                let mut cuts: Vec<usize> = [start, end].into_iter().chain(here.iter().flat_map(|h| [h.0, h.1])).filter(|&c| c > part.at && c <= end).collect();
                cuts.sort_unstable();
                cuts.dedup();
                let mut from = part.at;
                for to in cuts {
                    let link = link(part.link);
                    let marked = link.is_some_and(marks) || here.iter().any(|h| from >= h.0 && from < h.1);
                    if from >= start {
                        let strong = marked && link.is_some_and(Link::changes);
                        spans.push(Span { back: marked.then(|| if strong { IN.part(0.33) } else { COLORS[MEMBER].part(0.2) }), ..span(letters[from - part.at..to - part.at].iter().collect::<String>(), Font::Code, 11.5, COLORS[part.color]) });
                    }
                    from = to;
                }
            }
            if spans.is_empty() { spans.push(span("", Font::Code, 11.5, COLORS[0])); }
            let mut row = Row::new(spans, (tile.line + line).to_string(), Act::Go { tile: id, line: Some(line), member: None });
            (row.inner, row.point, row.tip) = (true, Point::Tile(id, None), tile.code[line].trim().to_string());
            row
        }).collect()
    }

    // --- the usual ones

    // what a type is made of, then what it can do
    fn sections(&self, id: Id) -> Items {
        let mut items = Vec::new();
        let tiles: Vec<usize> = self.view.tiles_in(id);
        for &t in tiles.iter().filter(|&&t| !self.tile_of(t).members.is_empty()) {
            let tile = self.tile_of(t);
            items.push(head(if tile.kind == Kind::Trait { "What each one has to have" } else { "Members" }, Some(tile.members.iter().filter(|m| m.inside.is_none()).count()), COLORS[MEMBER]));
            items.extend((0..tile.members.len()).filter_map(|m| self.view.plan.member(t, m)).map(|m| Item::Row(self.member_row(m, self.view.plan.boxes[m].name.clone()))));
        }
        // like `const` in C++: does it only look, or can it change the thing?
        let main = tiles.iter().copied().find(|&t| self.tile_of(t).kind.is_type()).map(|t| self.tile_of(t));
        for (key, name) in GROUPS {
            let list: Vec<usize> = tiles.iter().copied().filter(|&t| self.tile_of(t).kind == Kind::Fn && self.grouped(t, main) == key).collect();
            if list.is_empty() { continue }
            items.push(head(name, Some(list.len()), COLORS[FN]));
            items.extend(list.into_iter().map(|t| {
                let tile = self.tile_of(t);
                let own = tile.gives.is_empty() || tile.gives == "Self" || main.is_some_and(|m| m.name == tile.gives);
                self.row(t, Some(tile.of_trait().unwrap_or_else(|| if own { String::new() } else { format!("→ {}", tile.gives) })))
            }));
        }
        let rest: Vec<usize> = tiles.into_iter().filter(|&t| matches!(self.tile_of(t).kind, Kind::Const | Kind::Static | Kind::Type)).collect();
        items.extend(self.list("Constants and names", &rest, |_| None));
        let macros: Vec<usize> = self.view.tiles_in(id).into_iter().filter(|&t| self.tile_of(t).kind == Kind::Macro).collect();
        if !macros.is_empty() { items.extend(self.list("Written by a macro", &macros, |_| None)); items.push(note("Only the macro knows which functions these are.")); }
        items
    }

    fn grouped(&self, id: usize, main: Option<&Tile>) -> &str {
        let tile = self.tile_of(id);
        if self.view.world.graph.sneaky.contains_key(&id) { return "inside" }
        if !tile.takes.is_empty() { return &tile.takes }
        if has_word(&tile.gives, "Self") || main.is_some_and(|m| has_word(&tile.gives, &m.name)) { "new" } else { "" }
    }

    // who has one, and how
    fn owned(&self, id: usize) -> Items {
        let owners = &self.view.world.graph.owners[id];
        let borrows = |how: u8| how == BORROW || how == LEND;
        [("Held by", false), ("Borrowed by", true)].into_iter().flat_map(|(name, borrowed)| {
            let part: Vec<_> = owners.iter().filter(|o| borrows(o.how) == borrowed).filter_map(|o| Some((o, self.view.plan.member(o.who, o.member)?))).collect();
            if part.is_empty() { return Vec::new() }
            let mut items = vec![head(name, Some(part.len()), DIM)];
            items.extend(long(part, 8, |(o, member)| {
                let words: Vec<&str> = [SHARED.get(o.how as usize).copied().unwrap_or_default(), if o.many { "many" } else { "" }].into_iter().filter(|w| !w.is_empty()).collect();
                vec![Item::Row(Row { small: words.join(", "), ..self.member_row(member, self.name(member)) })]
            }));
            items
        }).collect()
    }

    // which traits it has: from the project, from a library, and from #[derive]
    fn traits(&self, id: usize) -> Items {
        let map = &self.view.world.map;
        let mut blocks: IndexMap<String, Vec<usize>> = IndexMap::new();
        for (t, tile) in map.tiles.iter().enumerate().filter(|(_, t)| t.of == Some(id)) { if let Some(name) = tile.of_trait() { blocks.entry(name).or_default().push(t); } }
        let derives = &self.tile_of(id).derives;
        if blocks.is_empty() && derives.is_empty() { return Vec::new() }
        let mut items = vec![head("Traits it has", Some(blocks.len() + derives.len()), DIM)];
        for (name, tiles) in blocks {
            let own = map.arrows.iter().find(|a| a.implements() && tiles.contains(&a.to)).map(|a| a.from).filter(|&t| self.view.seen(t));
            items.push(own.map_or_else(|| Item::Row(Row::new(vec![plain(name)], "from a library", Act::None)), |t| self.row(t, None)));
        }
        if !derives.is_empty() { items.push(note(format!("derived: {}", derives.join(", ")))); }
        items
    }

    // `impl App` can be in any file, and a type can have another name: `type Row = Line<Cell>`. What it gets there, file by file
    fn elsewhere(&self, id: usize) -> Items {
        let (map, tile) = (&self.view.world.map, self.tile_of(id));
        let mut files: IndexMap<usize, Vec<usize>> = IndexMap::new();
        for (t, one) in map.tiles.iter().enumerate() {
            if one.of != Some(id) || (one.file == tile.file && one.owner.as_ref() == Some(&tile.name)) || !self.view.seen(t) || one.kind != Kind::Fn { continue }
            files.entry(one.file).or_default().push(t);
        }
        if files.is_empty() { return Vec::new() }
        let mut items = vec![head("And in other places", Some(files.values().map(Vec::len).sum()), COLORS[FN])];
        items.extend(long(files.into_iter().collect(), 12, |(file, list)| {
            let row = Row::new(vec![plain(format!("{}/{}", map.files[file].folder, map.files[file].name))], count(list.len(), "function"), Act::None);
            let inner = list.into_iter().map(|t| Item::Row(Row { inner: true, ..self.tile_row(t, Some(self.tile_of(t).of_trait().unwrap_or_default())) })).collect();
            vec![Item::Fold { row, inner, open: 0 }]
        }));
        items
    }

    // for a trait: the types that have it, and where those are made. That's how you add one
    fn havers(&self, id: usize) -> Items {
        let map = &self.view.world.map;
        let parts: Vec<usize> = map.arrows.iter().filter(|a| a.from == id && a.implements()).map(|a| a.to).collect();
        let types: IndexSet<usize> = parts.iter().filter_map(|&p| self.tile_of(p).of).filter(|&t| self.view.seen(t)).collect();
        if types.is_empty() { return self.list("Implemented by", &parts.into_iter().filter(|&p| self.view.seen(p)).collect::<Vec<_>>(), |_| None) }
        let makes = |t: usize| { let tile = self.tile_of(t); tile.kind == Kind::Fn && tile.takes.is_empty() && tile.of.is_some_and(|of| types.contains(&of) && self.grouped(t, Some(self.tile_of(of))) == "new") };
        let makers: std::collections::HashSet<usize> = (0..map.tiles.len()).filter(|&t| makes(t)).collect();
        let made: Vec<(usize, Vec<usize>)> = (0..map.tiles.len()).filter(|&t| self.view.seen(t) && !self.tile_of(t).test && !makers.contains(&t))
            .map(|t| (t, self.tile_of(t).links.iter().filter(|l| l.call && makers.contains(&l.to)).map(|l| l.line).collect::<Vec<_>>())).filter(|m| !m.1.is_empty()).collect();
        let mut items = self.list("Types that have it", &types.iter().copied().collect::<Vec<_>>(), |_| None);
        if !made.is_empty() {
            items.push(head("Where they’re made", None, DIM));
            items.extend(long(made, 6, |(t, lines)| self.with_lines(t, &lines, &|l| makers.contains(&l.to), &[])));
        }
        items
    }

    // where a function can stop halfway
    fn stops(&self, id: usize) -> Items {
        [("Can crash here", CRASH), ("Gives up here, and says so", PASS)].into_iter().flat_map(|(name, kind)| {
            let list = self.fails(id, kind);
            if list.is_empty() { return Vec::new() }
            let mut items = vec![head(name, Some(list.len()), if kind == CRASH { GONE } else { DIM })];
            let lines: IndexSet<usize> = list.iter().map(|f| f.0).collect();
            items.extend(long(lines.into_iter().collect(), 6, |line| self.lines(id, &[line], NO_MARKS, &list).into_iter().map(Item::Row).collect()));
            items
        }).collect()
    }

    fn link_to(&self, id: Id, name: &str, small: String) -> Item { Item::Row(Row { fresh: self.view.plan.boxes[id].fresh.then(|| !self.view.unread.contains(&id)), ..Row::new(vec![plain(name)], small, Act::Box(Some(id))) }) }

    fn intro(&self) -> Items {
        let (map, plan) = (&self.view.world.map, &self.view.plan);
        let mut items = vec![title(&map.name)];
        // the README below often starts with the same words
        let readme = map.pages.iter().find(|p| p.folder.is_none()).and_then(|p| p.parts.iter().find(|p| !matches!(p, Part::Title(_)))).map(Part::text).unwrap_or_default();
        let same: String = map.about.chars().take(40).collect();
        if !map.about.is_empty() && (!self.places.is_empty() || !readme.starts_with(&same)) { items.push(say(&map.about)); }
        if !map.broken.is_empty() {
            items.push(head("Broken rules", Some(map.broken.len()), GONE));
            for r in &map.broken {
                items.push(self.arrow_row(&r.from, &r.to, plan.arrows.iter().find(|a| a.from == r.from && a.to == r.to).map_or(0, |a| a.times)));
                items.push(Item::Text { spans: vec![dim(&r.why)], above: 0.0, note: false, tip: String::new() });
            }
        }
        if !self.places.is_empty() { // to pick up where you stopped
            items.push(head("Where you were", None, DIM));
            items.extend(long(self.places.clone(), 5, |(id, line)| {
                if self.view.plan.is_member(id) { return vec![Item::Row(self.member_row(id, self.name(id)))] }
                let tile = plan.boxes[id].tile;
                match line { Some(line) if self.tile_of(tile).code.get(line).is_some_and(|l| !l.trim().is_empty()) => self.with_lines(tile, &[line], NO_MARKS, &[]), _ => vec![self.row(tile, None)] }
            }));
        }
        let begin = self.begin();
        if !begin.is_empty() { items.push(head("Start here", None, DIM)); items.extend(begin); }
        items.push(head("Folders", Some(plan.folders.len()), DIM));
        items.extend(long(plan.folders.clone(), 12, |f| vec![self.link_to(f, &plan.boxes[f].name, count(plan.boxes[f].children.len(), "file"))]));
        if !map.tours.is_empty() {
            items.push(head("Tours", Some(map.tours.len()), DIM));
            items.extend(map.tours.iter().enumerate().map(|(i, t)| Item::Row(Row::new(vec![plain(&t.name)], count(t.steps.len(), "stop"), Act::Tour(i)))));
        }
        items.push(head("Find problems", None, DIM));
        for (words, ask) in [("Where it can crash", Ask::Crash), ("What nothing uses", Ask::Unused), ("What only tests use", Ask::OnlyTests), ("Folders that use each other", Ask::Both)] { items.push(Item::Row(Row::new(vec![plain(words)], "", Act::Mode(Some(Mode::new(ask)))))); }
        if !map.problems.is_empty() { items.push(head("Notes to fix", Some(map.problems.len()), DIM)); items.extend(map.problems.iter().map(note)); }
        items.extend(self.switched_off());
        if !map.left.is_empty() {
            items.push(head("Not on the map", None, DIM));
            items.extend(long(map.left.iter().collect(), 4, |words| {
                let short = if words.chars().count() > 260 { words.chars().take(260).chain(" …".chars()).collect() } else { words.clone() };
                vec![Item::Text { spans: vec![dim(short)], above: 8.0, note: false, tip: words.clone() }]
            }));
        }
        items.push(head("The map", None, DIM));
        items.push(note("Everything stays in its place when the code changes. After a while that leaves holes. Tidy up starts over, also with the boxes you moved."));
        items.push(wide("Tidy up the map", Act::Tidy));
        items
    }

    // Where you could begin. Not what's important: nobody can know that
    fn begin(&self) -> Items {
        let (map, view) = (&self.view.world.map, self.view);
        let mut items = Vec::new();
        if let Some(readme) = map.pages.iter().position(|p| p.folder.is_none()) { items.extend(self.words(readme)); }
        let begin = &map.begin;
        let row = |t: usize| self.row(t, Some(map.place(t)));
        // they're all called `main`, so by their file
        let main = |t: usize| { let file = &map.files[self.tile_of(t).file]; Item::Row(Row { tip: file.note.clone(), point: Point::Tile(t, None), ..Row::new(vec![plain(file.path.rsplit('/').next().unwrap_or_default())], &file.folder, Act::Go { tile: t, line: None, member: None }) }) };
        if !begin.programs.is_empty() {
            items.push(Item::Text { spans: vec![dim(if begin.programs.len() == 1 { "The program starts in" } else { "The programs start in" })], above: 12.0, note: false, tip: String::new() });
            items.extend(long(begin.programs.clone(), 4, |t| vec![main(t)]));
        }
        let mut more = Vec::new();
        for (name, list) in &begin.gives {
            let rows: Items = list.iter().filter_map(|place| Some(match place {
                Place::Tile(t) => row(*t),
                Place::Folder(f) => self.link_to(view.plan.folders.iter().copied().find(|&b| view.plan.boxes[b].name == *f)?, f, "folder".into()),
                Place::File(f) => self.link_to(view.plan.folders.iter().flat_map(|&b| &view.plan.boxes[b].children).copied().find(|&b| view.plan.boxes[b].file == *f)?, &map.files[*f].name, "file".into()),
                Place::Member(..) => return None,
            })).collect();
            if !rows.is_empty() { more.push(fold(format!("What {name} gives to other projects"), rows.len().to_string(), rows)); }
        }
        // there's a program? Then its libraries aren't the first thing you want to know
        if !begin.programs.is_empty() && more.len() > 2 { more = vec![fold("What its libraries give to others", more.len().to_string(), more)]; }
        if !begin.examples.is_empty() { more.push(fold("Examples", begin.examples.len().to_string(), begin.examples.iter().map(|&t| main(t)).collect())); }
        // the longest ones first
        let mut pages: Vec<usize> = (0..map.pages.len()).filter(|&n| map.pages[n].folder.as_ref().is_some_and(|f| view.plan.folders.iter().any(|&b| view.plan.boxes[b].name == *f)) && map.pages[n].lines >= LONG).collect();
        pages.sort_by_key(|&n| std::cmp::Reverse(map.pages[n].lines));
        if !pages.is_empty() {
            let rows = pages.iter().map(|&n| { let page = &map.pages[n]; Item::Row(Row { tip: page.path.clone(), ..Row::new(vec![plain(page.folder.as_ref().filter(|_| page.home).unwrap_or(&page.path))], count(page.lines, "line"), Act::Page(n, 0)) }) }).collect();
            more.push(fold("What the code says about itself", pages.len().to_string(), rows));
        }
        let holders = |t: usize| view.world.graph.owners[t].iter().map(|o| o.who).filter(|&w| view.seen(w) && !self.tile_of(w).test).collect::<IndexSet<_>>().len();
        let mut held: Vec<(usize, usize)> = (0..map.tiles.len()).filter(|&t| self.tile_of(t).kind.is_type() && !self.tile_of(t).test && view.seen(t)).map(|t| (holders(t), t)).filter(|h| h.0 > 2).collect();
        held.sort_by_key(|h| std::cmp::Reverse(h.0));
        held.truncate(8);
        if !held.is_empty() { let rows: Items = held.iter().map(|&(n, t)| self.row(t, Some(format!("in {n} types")))).collect(); more.push(fold("Types that are inside many others", rows.len().to_string(), rows)); }
        if !more.is_empty() && !items.is_empty() { items.push(Item::Text { spans: vec![dim("More to look at")], above: 12.0, note: false, tip: String::new() }); }
        items.extend(more);
        items
    }

    // What the project says about itself. Only how it starts, unless you came for it
    fn words(&self, number: usize) -> Items {
        let page = &self.view.world.map.pages[number];
        let came = self.page.filter(|p| p.0 == number).map(|p| p.1);
        let mut items: Items = Vec::new();
        let (mut shown, mut rest, mut left, mut titles) = (0, Vec::new(), 0, 0); // titles: how many it ends with
        let all = page.parts.iter().map(Part::lines).sum::<usize>() <= SHORT + 6;
        for (n, part) in page.parts.iter().enumerate() {
            if n == 0 && came.is_none() && matches!(part, Part::Title(_)) { continue } // that's its name
            let item = Self::part(part);
            if came == Some(n) { items.push(Item::Here); }
            if all || came.is_some() || shown == 0 || (rest.is_empty() && shown + part.lines() <= SHORT) { shown += part.lines(); items.push(item); titles = if matches!(part, Part::Title(_)) { titles + 1 } else { 0 }; } else { left += part.lines(); rest.push(item); }
        }
        // a title without its text says nothing
        while !rest.is_empty() && items.len() > 1 && titles > 0 { rest.splice(0..0, items.pop()); (left, titles) = (left + 1, titles - 1); }
        if !rest.is_empty() { items.push(Item::More(format!("About {left} more lines of {}", page.path.rsplit('/').next().unwrap_or(&page.path)), rest)); }
        items
    }

    fn part(part: &Part) -> Item {
        match part {
            Part::Title(text) => Item::Text { spans: vec![span(text.replace('`', ""), Font::UiBold, 13.0, BRIGHT)], above: 16.0, note: false, tip: String::new() },
            Part::Text(text) => Item::Text { spans: with_code(text), above: 8.0, note: false, tip: String::new() },
            Part::Point(text) => Item::Text { spans: std::iter::once(dim("•  ")).chain(with_code(text)).collect(), above: 4.0, note: false, tip: String::new() },
            Part::Code(lines) => Item::Code(lines.iter().map(|l| (TEXT, l.clone())).collect()),
        }
    }

    // --- what the compiler says

    fn problems(&self) -> Items {
        let (checked, all) = (self.checked, &self.view.problems);
        let mut items = vec![title("Problems")];
        if !checked.trouble.is_empty() {
            items.push(say("The compiler can’t look at this code. Cargo says:"));
            items.push(text(vec![span(&checked.trouble, Font::Ui, 13.0, GONE)]));
        } else if checked.ran && all.is_empty() { items.push(say("The compiler has nothing to say about this code.")); }
        if self.checking { items.push(note(if checked.ran { "It’s looking again…" } else { "The compiler is looking at this code. The first time it also needs everything the code uses, and that can take minutes." })); }
        for (level, name, color) in [(Level::Error, "Errors", GONE), (Level::Warning, "Warnings", crate::marks::WARN)] {
            let list: Vec<usize> = (0..all.len()).filter(|&n| all[n].problem.level == level).collect();
            if list.is_empty() { continue }
            items.push(head(name, Some(list.len()), color));
            let mut last = None;
            items.extend(long(list, 60, |n| {
                let file = all[n].problem.spots.first().map_or("", |s| s.file.as_str());
                let new = last != Some(file);
                last = Some(file);
                let above = new.then(|| Item::Text { spans: vec![dim(if file.is_empty() { "no file" } else { file })], above: 10.0, note: false, tip: String::new() });
                above.into_iter().chain([self.problem_row(n)]).collect()
            }));
        }
        if !checked.left.is_empty() { items.push(head("Not looked at", None, DIM)); items.extend(checked.left.iter().map(note)); }
        // it gives up on a package with mistakes, and on everything that uses it
        if all.iter().any(|f| f.problem.level == Level::Error) { items.push(note("There can be more behind these: some code is only looked at when these are gone.")); }
        if checked.ran { items.push(note("The compiler looks again each time you save. F8 goes to the next one.")); }
        items
    }

    fn problem_row(&self, number: usize) -> Item {
        let found = &self.view.problems[number];
        let one = &found.problem;
        // you changed that line, so maybe it's solved
        let old = matches!(found.at.first(), Some(At::Changed(_)));
        let words = with_code(&one.short()).into_iter().map(|s| if old { Span { ink: FAINT, ..s } } else { s }).collect();
        let point = match found.at.first() { Some(&(At::Line { tile, .. } | At::Tile(tile))) if self.view.seen(tile) => Point::Tile(tile, None), _ => Point::None };
        Item::Row(Row { lead: one.spots.first().map_or(String::new(), |s| s.line.to_string()), tip: one.short().replace('`', ""), point, ..Row::new(words, if old { "changed since" } else { "" }, Self::to_problem(one)) })
    }
    fn to_problem(one: &Problem) -> Act { Act::Mode(Some(Mode { text: one.key.clone(), ..Mode::new(Ask::Problem) })) }

    // of the box you selected
    fn wrong_in(&self, id: Id) -> Items {
        let list = self.view.problems_in(id);
        let Some(&first) = list.first() else { return Vec::new() };
        let mut items = vec![head("What the compiler says", Some(list.len()), crate::marks::ink(self.view.problems[first].problem.level))];
        items.extend(long(list, 8, |n| vec![self.problem_row(n)]));
        items
    }

    // everything it's about, in the order you'd tell it
    fn problem(&self, number: usize) -> Items {
        let found = &self.view.problems[number];
        let one = &found.problem;
        let bad = crate::marks::ink(one.level);
        let kind = if one.level == Level::Error { "Error" } else { "Warning" };
        let mut items = vec![Item::Title(with_code(&one.what).into_iter().map(|s| Span { font: if s.font == Font::Code { Font::CodeBold } else { Font::UiBold }, size: 15.0, ink: BRIGHT, ..s }).collect(), Act::None),
            text(vec![span(one.code.as_ref().map_or(kind.into(), |c| format!("{kind} {c}")), Font::Ui, 13.0, bad)]), back()];
        if let Some(story) = one.story() { items.push(text(marked(story, bad))); }
        if one.spots.iter().any(|s| !s.file.is_empty()) { items.push(head("What it’s about", None, DIM)); }
        let mut last = None;
        for row in one.in_rows() {
            let n = row[0];
            let (spot, at) = (&one.spots[n], found.at[n]);
            match at {
                At::Line { tile, line, .. } => {
                    if last.replace(tile) != Some(tile) { items.push(self.row(tile, Some(self.view.world.map.place(tile)))); }
                    items.extend(self.lines(tile, &[line], NO_MARKS, &row.iter().filter_map(|&n| match found.at[n] { At::Line { line, from, to, .. } => Some((line, from, to - from)), _ => None }).collect::<Vec<_>>()).into_iter().map(Item::Row));
                }
                _ => {
                    last = None;
                    let small = format!("{}:{}", spot.file, spot.line);
                    items.push(Item::Row(match at { At::Tile(tile) => Row { small, ..self.tile_row(tile, None) }, _ => Row { tip: small.clone(), ..Row::new(vec![dim(&small)], if matches!(at, At::Changed(_)) { "changed since" } else { "" }, self.view.box_of(at).map_or(Act::None, |id| Act::Box(Some(id)))) } }));
                    if !spot.text.trim().is_empty() { items.push(Item::Text { spans: vec![span(spot.text.trim(), Font::Code, 11.5, TEXT)], above: 0.0, note: false, tip: String::new() }); }
                }
            }
            for spot in row.iter().map(|&n| &one.spots[n]) {
                let words = if spot.words.is_empty() && spot.main { "here" } else { &spot.words };
                if words.is_empty() { continue }
                let mark = match spot.moment { Some(Moment::Start) => "○ ", Some(Moment::Trouble) => "✕ ", Some(Moment::Needed) => "● ", None => "" };
                items.push(Item::Text { spans: marked(mark, bad).into_iter().chain(with_code(words).into_iter().map(|s| Span { ink: if spot.main { bad } else { DIM }, ..s })).collect(), above: 0.0, note: false, tip: String::new() });
            }
        }
        if !one.hints.is_empty() {
            items.push(head("What it adds", None, DIM));
            for hint in &one.hints {
                items.push(Item::Text { spans: with_code(&hint.words), above: 8.0, note: false, tip: String::new() });
                if !hint.code.is_empty() { items.push(Item::Code(hint.code.iter().map(|l| (NEW, l.clone())).collect())); }
            }
        }
        items.push(head("More", None, DIM));
        if let Some(&At::Line { tile, line, .. }) = found.at.first() { items.push(self.place(tile, line)); }
        items.push(fold("Exactly what the compiler says", String::new(), vec![Item::Code(one.all.lines().map(|l| (TEXT, l.to_string())).collect())]));
        if let Some(code) = one.explained() && let Some(Some(parts)) = self.explained.get(code) && !parts.is_empty() { items.push(fold(format!("The long story of {code}"), String::new(), parts.iter().map(Self::part).collect())); }
        if self.view.problems.len() > 1 { items.push(wide(format!("The next problem ({} of {})", number + 1, self.view.problems.len()), Act::Problem(true))); }
        items
    }

    // what doesn't count on this system, or without an extra feature
    fn switched_off(&self) -> Items {
        let map = &self.view.world.map;
        let mut found: IndexMap<&str, (Vec<usize>, &[String])> = IndexMap::new();
        for (why, files) in &map.off { found.entry(why).or_default().1 = files; }
        for t in (0..map.tiles.len()).filter(|&t| self.view.seen(t)) {
            let tile = self.tile_of(t);
            if tile.off { found.entry(&tile.why).or_default().0.push(t); }
            for (_, _, why) in &tile.gray { let list = &mut found.entry(why).or_default().0; if list.last() != Some(&t) { list.push(t); } }
        }
        if found.is_empty() { return Vec::new() }
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_by_key(|(_, (tiles, files))| std::cmp::Reverse(tiles.len() + files.len()));
        let mut items = vec![head("Switched off here", None, DIM), note("Gray on the map. A whole file that’s switched off isn’t on it.")];
        items.extend(long(found, 6, |(why, (tiles, files))| {
            let small = [(tiles.len(), "piece"), (files.len(), "file")].iter().filter(|n| n.0 > 0).map(|n| count(n.0, n.1)).collect::<Vec<_>>().join(", ");
            let mut inner = long(tiles, 12, |t| vec![self.row(t, (!self.tile_of(t).off).then(|| "some lines".into()))]);
            inner.extend(long(files.iter().collect(), 12, |f| vec![note(f)]));
            vec![fold(if why.is_empty() { "for another system or an extra feature".into() } else { why.to_string() }, small, inner)]
        }));
        items
    }

    // what's different, and from what
    fn compared(&self) -> Items {
        let (map, choices) = (&self.view.world.map, &self.view.world.map.choices);
        let changed = self.view.changed();
        let read = changed.iter().filter(|&&t| self.view.is_read(t)).count();
        let mut items = vec![title("What changed"), say(format!("Changed {}", map.since)), note(if read > 0 { format!("{read} of {} read", changed.len()) } else { count(changed.len(), "piece") })];
        let mut list = Vec::new();
        if choices.git { list.push(("Last commit".to_string(), "What you changed since then. Nothing? Then what that one changed", Act::Since(Since::Commit), choices.since == Since::Commit)); }
        if let Some(name) = &choices.main { list.push((name.clone(), "Everything since this branch left it", Act::Since(Since::Main), choices.since == Since::Main)); }
        if choices.looked.is_some() { list.push(("Last look".into(), "Since you said you’ve seen it all. Works without git too", Act::Since(Since::Looked), choices.since == Since::Looked)); }
        if choices.git {
            let own = if let Since::At(_, name) = &choices.since { Some(name.clone()) } else { None };
            list.push((own.clone().unwrap_or("Another commit…".into()), "Any commit, branch or tag", Act::Past, own.is_some()));
        }
        if !list.is_empty() { items.push(Item::Choices(list)); }
        if !choices.trouble.is_empty() { items.push(note(&choices.trouble)); }
        if choices.since == Since::Looked && let Some(when) = choices.looked { items.push(note(format!("That was {}.", moment(when)))); }

        if changed.is_empty() { items.push(note("Nothing inside a function or a type.")); }
        else {
            items.push(wide("Read it, one after the other", Act::Mode(Some(Mode::new(Ask::Read)))));
            if changed.iter().any(|&t| !self.tile_of(t).test) { items.push(wide("What can this affect?", Act::Mode(Some(Mode::new(Ask::Impact))))); }
        }
        items.extend(self.hidden());
        let hidden = (0..map.tiles.len()).filter(|&t| !self.view.seen(t) && self.tile_of(t).fresh()).count();
        if hidden > 0 { items.push(note(format!("{} in the tests changed too. T shows them.", count(hidden, "piece")))); }
        if choices.since == Since::Looked {
            if !changed.is_empty() || !map.gone.is_empty() { items.push(Item::Wide { text: "I’ve seen it all".into(), act: Act::Looked(true), on: false, tip: "From now on, only what changes after this" }); }
            if let Some(when) = choices.undo { items.push(Item::Row(Row::new(vec![dim("That was too early: go back to")], moment(when), Act::Looked(false)))); }
        }
        for how in How::ALL.into_iter().filter(|h| !h.quiet()) {
            let some: Vec<usize> = changed.iter().copied().filter(|&t| self.tile_of(t).turn.as_ref().is_some_and(|t| t.how == how)).collect();
            if some.is_empty() { continue }
            items.push(head(how.of_many(), Some(some.len()), FRESH));
            items.extend(long(some, 8, |t| vec![self.row(t, self.tile_of(t).turn.as_ref().filter(|t| !t.also.is_empty()).map(|t| t.also.join(", ")))]));
        }
        items.extend(self.calm());
        items.extend(self.paths());
        items.extend(self.gone());
        items
    }

    fn hidden(&self) -> Items {
        let files = &self.view.world.map.choices.hidden;
        if files.is_empty() { return Vec::new() }
        let more = files.len().saturating_sub(6);
        let words = files.iter().take(6).map(String::as_str).collect::<Vec<_>>().join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() };
        vec![Item::Text { spans: vec![dim(format!("Changed too, but not on the map, because it’s broken or nothing leads to it: {words}"))], above: 8.0, note: false, tip: files.join(", ") }]
    }

    // what still does the same
    fn calm(&self) -> Items {
        let tiles = 0..self.view.world.map.tiles.len();
        [How::Moved, How::Looks].into_iter().flat_map(|how| {
            let some: Vec<usize> = tiles.clone().filter(|&t| self.view.seen(t) && self.tile_of(t).turn.as_ref().is_some_and(|t| t.how == how)).collect();
            if some.is_empty() { return Vec::new() }
            let small = |t: usize| self.tile_of(t).turn.as_ref().filter(|t| !t.also.is_empty()).map(|t| t.also.join(", "));
            let mut items = vec![head(how.of_many(), Some(some.len()), DIM)];
            items.extend(long(some, 40, |t| vec![self.row(t, small(t))]));
            items
        }).collect()
    }

    // folders that use another one now
    fn paths(&self) -> Items {
        let plan = &self.view.plan;
        let all: Vec<&Path> = self.view.world.map.paths.iter().filter(|p| [&p.from, &p.to].iter().all(|n| !p.here || plan.folders.iter().any(|&f| plan.boxes[f].name == **n))).collect();
        let mut items = Vec::new();
        let (new, old): (Vec<&Path>, Vec<&Path>) = all.into_iter().partition(|p| p.here);
        if !new.is_empty() {
            let sure = new.iter().all(|p| p.sure);
            items.push(head(if sure { "New arrows between folders" } else { "Arrows that are only in new lines" }, Some(new.len()), DIM));
            if !sure { items.push(note("Strata wasn’t open at the old version, so it can’t say if these arrows were there before, in lines that are gone.")); }
            items.extend(long(new, 6, |p| vec![self.arrow_row(&p.from, &p.to, p.times)]));
        }
        if !old.is_empty() {
            items.push(head("Arrows that are gone", Some(old.len()), DIM));
            items.extend(long(old, 6, |p| vec![Item::Row(Row { gone: true, ..Row::new(vec![dim(format!("{} → {}", p.from, p.to))], count(p.times, "time"), Act::None) })]));
        }
        items
    }

    fn gone(&self) -> Items {
        let map = &self.view.world.map;
        if map.gone.is_empty() { return Vec::new() }
        let mut items = vec![head("Gone", Some(map.gone.len()), DIM)];
        items.extend(long(map.gone.iter().collect(), 12, |g| {
            let name = match &g.owner { Some(owner) if *owner != g.name => format!("{owner}::{}", g.name), _ => g.name.clone() };
            let row = Row { gone: true, ..Row::new(vec![span(name, Font::Code, 12.0, COLORS[kind_color(g.kind)])], g.path.rsplit('/').next().unwrap_or_default(), Act::None) };
            let mut inner = vec![Item::Code(g.code.iter().map(|l| (OLD, l.clone())).collect())];
            if let Some((tile, much)) = g.like { inner.insert(0, note(format!("Maybe this one, with another name: {much} % the same."))); inner.insert(1, self.row(tile, None)); }
            vec![Item::Fold { row, inner, open: 0 }]
        }));
        items
    }

    // a folder, a file, or a type that's defined somewhere else
    fn area(&self, id: Id) -> Items {
        let (map, plan) = (&self.view.world.map, &self.view.plan);
        let b = &plan.boxes[id];
        if b.what == What::Type {
            let all = self.view.tiles_in(id);
            if let Some(&main) = all.iter().find(|&&t| self.tile_of(t).kind.is_type()) { return self.tile(main, &Near::of(self.view, main)) }
            let mut items = vec![code_title(&b.name), note("These are the functions it gets in this file.")];
            match all.iter().find_map(|&t| self.tile_of(t).of).filter(|&t| self.view.seen(t)) { Some(home) => items.extend(self.list("The type itself", &[home], |_| None)), None => items.push(note("The type itself isn’t defined in this project.")) }
            items.extend(self.sections(id));
            return items;
        }
        let mut items = vec![title(&b.name)];
        let pages = &map.pages;
        let page = if b.what == What::Folder { pages.iter().position(|p| p.home && p.folder.as_ref() == Some(&b.name)) } else if b.what == What::File { pages.iter().position(|p| p.file == Some(b.file)) } else { None };
        let words = page.map_or(Vec::new(), |n| self.words(n));
        // it's the first sentence of that? Then once is enough
        let first = page.and_then(|n| pages[n].parts.iter().find(|p| !matches!(p, Part::Title(_)))).map(Part::text).unwrap_or_default();
        if !b.note.is_empty() && !first.starts_with(b.note.trim_end_matches(" …")) { items.push(say(&b.note)); }
        items.extend(words);
        if b.what != What::Folder {
            if b.what == What::File { items.push(note(&map.files[b.file].path)); }
            items.extend(self.list("Inside", &self.view.tiles_in(id), |t| Some(format!("line {}", t.line))));
            return items;
        }
        // a file with only a text has no place on the map
        for (n, page) in pages.iter().enumerate().filter(|(_, p)| !p.home && p.file.is_none() && p.folder.as_ref() == Some(&b.name)) {
            items.push(head(page.path.rsplit('/').next().unwrap_or_default(), None, DIM));
            items.extend(self.words(n));
        }
        for (name, uses) in [("Uses", true), ("Used by", false)] {
            let mut list: Vec<(&str, usize)> = plan.arrows.iter().filter(|a| if uses { &a.from } else { &a.to } == &b.name).map(|a| (if uses { a.to.as_str() } else { a.from.as_str() }, a.times)).collect();
            if list.is_empty() { continue }
            list.sort_by_key(|a| std::cmp::Reverse(a.1));
            items.push(head(name, None, DIM));
            items.extend(list.into_iter().filter_map(|(other, times)| Some(self.link_to(plan.folders.iter().copied().find(|&f| plan.boxes[f].name == other)?, other, count(times, "time")))));
        }
        let mut open: Vec<usize> = (0..map.tiles.len()).filter(|&t| { let tile = self.tile_of(t); self.view.seen(t) && tile.open && !tile.test && map.files[tile.file].folder == b.name && tile.owner.as_ref().is_none_or(|o| *o == tile.name) && tile.kind != Kind::Impl }).collect();
        if !open.is_empty() {
            items.push(head("Open to other folders", Some(open.len()), DIM));
            open.sort_by_key(|&t| !self.tile_of(t).kind.is_type());
            items.extend(long(open, 10, |t| vec![self.row(t, Some(self.tile_of(t).kind.about().split(':').next().unwrap_or_default().into()))]));
        }
        items.push(head("Files", Some(b.children.len()), DIM));
        items.extend(b.children.iter().map(|&f| self.link_to(f, &plan.boxes[f].name, count(self.view.tiles_in(f).len(), "piece"))));
        items
    }

    // the types a function uses, each with the members it touches
    fn touched(&self, near: &Near) -> Items {
        let types: IndexSet<usize> = near.uses.iter().copied().chain(near.members.keys().copied().filter(|&t| self.tile_of(t).kind != Kind::Trait)).collect();
        let mut items = vec![head("Uses", Some(types.len()), DIM)];
        for t in types {
            items.push(self.row(t, None));
            for &m in near.members.get(&t).into_iter().flatten() {
                let member = &self.tile_of(t).members[self.view.plan.boxes[m].number];
                let name = member.inside.map(|i| format!("{}.", self.tile_of(t).members[i].name)).unwrap_or_default() + &member.name;
                items.push(Item::Row(Row { inner: true, small: String::new(), ..self.member_row(m, name) }));
            }
        }
        items
    }

    fn place(&self, id: usize, line: usize) -> Item {
        let tile = self.tile_of(id);
        Item::Place { text: format!("{}:{}", self.view.world.map.files[tile.file].path, tile.line + line), open: Act::Open(id, line), copied: false }
    }

    // what was there before, and what's there now
    fn diff(&self, tile: &Tile) -> Items {
        let Some(turn) = &tile.turn else { return Vec::new() };
        let mut items = vec![head(format!("Changed {}", self.view.world.map.since), None, if turn.how.quiet() { DIM } else { FRESH })];
        let words = turn.words(tile.kind);
        items.push(note(if turn.how == How::New && turn.also.is_empty() { "All of it is new.".into() } else { format!("{}{}.", words.chars().next().unwrap_or_default().to_uppercase(), words.chars().skip(1).collect::<String>()) }));
        if turn.how != How::New { let lines = Self::differs(tile); if !lines.is_empty() { items.push(Item::Code(lines)); } }
        items
    }
    pub fn differs(tile: &Tile) -> Vec<(crate::paint::Color, String)> {
        let lines: std::collections::BTreeSet<usize> = tile.changed.iter().copied().chain(tile.removed.iter().map(|r| r.0)).collect();
        let (mut out, mut last) = (Vec::new(), None);
        for n in lines {
            if last.is_some_and(|l| l + 1 < n) { out.push((DIM, "  ⋯".to_string())); }
            for (_, gone) in tile.removed.iter().filter(|r| r.0 == n) { out.extend(gone.iter().map(|l| (OLD, format!("− {l}")))); }
            if tile.changed.contains(&n) { out.push((NEW, format!("+ {}", tile.code[n]))); }
            last = Some(n);
        }
        out
    }

    // which commits wrote it: often the only place that says why
    pub fn story(list: &[(u64, String)]) -> Items {
        if list.is_empty() { return Vec::new() }
        let mut items = vec![head("Commits that wrote it", Some(list.len()), DIM)];
        items.extend(long(list.iter().collect(), 5, |(when, words)| vec![Item::Row(Row { tip: words.clone(), ..Row::new(vec![plain(words)], ago(*when), Act::None) })]));
        items
    }

    // where a member is used: first by its own type's functions, then by everyone else
    fn member(&self, id: Id, t: usize, number: usize) -> Items {
        let (tile, view) = (self.tile_of(t), self.view);
        let member = &tile.members[number];
        let (first, last) = (member.from.0, member.to.0);
        let field = member.kind == Kind::Field;
        // the comment above it, but not the one above the whole type
        let top = tile.code.iter().position(|l| l.contains(&tile.name)).unwrap_or(0);
        let mut above = first;
        while above > 0 && above > top && tile.code[above - 1].trim_start().starts_with("//") { above -= 1; }
        let behind: String = tile.code[last].chars().skip(member.to.1).collect();
        let comment = tile.code[above..first].iter().map(String::as_str).chain([behind.as_str()]).map(|l| l.split_once("//").map_or("", |(_, l)| { let l = l.strip_prefix(['/', '!']).unwrap_or(l); l.strip_prefix(' ').unwrap_or(l) })).collect::<Vec<_>>().join(" ");
        let (total, changes) = view.uses[t][number];

        let mut items = vec![
            Item::Title(vec![span(view.world.map.before_member(t, number), Font::CodeBold, 15.0, COLORS[crate::code::TYPE]), span(&member.name, Font::Code, 15.0, COLORS[member_color(member)])], Act::Go { tile: t, line: None, member: None }),
            note(format!("{}{}", if member.kind == Kind::Fn { "function every type with this trait has" } else { member.kind.about() }, if member.ty.is_empty() { String::new() } else { format!(", {}", member.ty) })),
            self.place(t, first),
        ];
        if !comment.trim().is_empty() { items.push(say(comment.trim())); }
        if total > 0 {
            let mut tools = Vec::new();
            if field && changes > 0 { tools.push(Tool { text: "What can change it", tip: "Everything that can end up here", act: Act::Mode(Some(Mode::new(Ask::Up).changing(true))), key: "" }); }
            tools.push(Tool { text: if member.kind == Kind::Fn { "What leads here" } else { "What can use it" }, tip: "Everything that can end up here", act: Act::Mode(Some(Mode::new(Ask::Up))), key: "U" });
            tools.push(Tool { text: "A way here from…", tip: "Pick a function", act: Act::WayFrom(id), key: "" });
            if member.kind == Kind::Fn { tools.push(Tool { text: "What it sets off", tip: "Everything that can happen after it", act: Act::Mode(Some(Mode::new(Ask::Down))), key: "D" }); }
            items.push(Item::Tools(tools));
            if field { items.push(note(if changes > 0 { "A solid arrow changes or makes it, a dashed one only reads." } else { if view.world.graph.alive(&view.world.map, (t, number)) { "Its type can change on the inside, without &mut. Strata sees nobody do that here." } else { "Nothing changes it once it’s made." } })); }
        }
        if member.at.is_none() { items.push(note(format!("It has no name. Only uses like “.{}” are listed, not the ones by position: see who uses {}.", member.name, tile.name))); }
        if member.off || tile.off { items.push(note(off(&tile.why))); }
        else if member.at.is_some() && total == 0 { items.push(note(if self.tests { "Nothing uses it." } else { "Nothing uses it, except maybe tests. Press T to see them." })); }
        let inner: Vec<Id> = (0..tile.members.len()).filter(|&m| tile.members[m].inside == Some(number)).filter_map(|m| view.plan.member(t, m)).collect();
        if !inner.is_empty() {
            items.push(head("Members", Some(inner.len()), COLORS[MEMBER]));
            items.extend(inner.into_iter().map(|m| Item::Row(self.member_row(m, view.plan.boxes[m].name.clone()))));
        }
        let within = |l: &&Link| l.member.is_none() && l.line >= first && l.line <= last && (l.line > first || l.start >= member.from.1) && (l.line < last || l.end <= member.to.1);
        let types: IndexSet<usize> = tile.links.iter().filter(within).map(|l| l.to).filter(|&t| view.seen(t)).collect();
        items.extend(self.list(if field { "Its type" } else { "Types in it" }, &types.into_iter().collect::<Vec<_>>(), |_| None));
        let impls: Vec<usize> = view.world.map.arrows.iter().filter(|a| a.from == t && a.member == Some(number) && a.implements()).map(|a| a.to).filter(|&t| view.seen(t)).collect();
        items.extend(self.list("Implemented by", &impls, |_| None));

        // its own type first
        let own = |user: usize| user == t || self.tile_of(user).of == Some(t);
        let mut all: Vec<(usize, Vec<(usize, u8)>)> = view.uses_of(t, number).into_iter().collect();
        all.sort_by_key(|u| !own(u.0));
        let groups: &[(&str, Option<u8>, crate::paint::Color)] = match member.kind {
            Kind::Field => &[("Changed by", Some(CHANGE), IN), ("Can be changed by", Some(MAY), IN), ("Made by", Some(MAKE), DIM), ("Read by", Some(READ), DIM)],
            Kind::Variant => &[("Made by", Some(MAKE), IN), ("Checked by", Some(READ), DIM)],
            _ => &[("Used by", None, DIM)],
        };
        for &(name, how, ink) in groups {
            let list: Vec<(usize, Vec<usize>)> = all.iter().map(|(user, uses)| { let mut lines: Vec<usize> = uses.iter().filter(|u| how.is_none_or(|h| u.1 == h)).map(|u| u.0).collect(); lines.sort_unstable(); (*user, lines) }).filter(|u| !u.1.is_empty()).collect();
            if list.is_empty() { continue }
            items.push(head(name, Some(list.iter().map(|u| u.1.len()).sum()), ink));
            items.extend(long(list, 12, |(user, lines)| {
                let mut rows = vec![self.row(user, own(user).then(|| "itself".into()))];
                rows.extend(self.lines(user, &lines, &|l| l.to == t && l.member == Some(number) && how.is_none_or(|h| l.how == Some(h)), &[]).into_iter().map(Item::Row));
                rows
            }));
        }
        items
    }

    fn tile(&self, id: usize, near: &Near) -> Items {
        let (view, tile) = (self.view, self.tile_of(id));
        let Some(own_box) = view.plan.tiles[id] else { return Vec::new() };
        let (is_fn, is_type) = (tile.kind == Kind::Fn, tile.kind.is_type());
        let used = near.before() || !near.used_by.is_empty() || !near.through.is_empty() || !near.noted_by.is_empty();
        // its first paragraph. The rest is in the code
        let comment = tile.comment().into_iter().take_while(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
        let owner = tile.owner.as_deref().unwrap_or_default();
        // what it is, in one line
        let kind = match (view.world.graph.sneaky.get(&id), tile.takes) {
            (Some(inside), _) => format!("takes &self, but {inside} can change without &mut"),
            (_, "&self") if is_fn => format!("only looks at its {owner}"),
            (_, "&mut self") if is_fn => format!("can change its {owner}"),
            (_, "self") if is_fn => format!("uses up its {}", if owner.is_empty() { "value" } else { owner }),
            _ => tile.kind.about().into(),
        };
        // self: Pin<&mut Self>
        let own = tile.signature.split_once("self: ").filter(|(before, _)| before.ends_with(['(', ' '])).map(|(_, rest)| rest.split([',', ')']).next().unwrap_or_default().trim());
        let kind = match own { Some(own) => format!("{kind} (self: {own})"), None => kind };
        let open = if is_fn || tile.test { None } else if tile.open { Some("open to every folder".into()) } else { Some(format!("only inside {}", view.world.map.files[tile.file].folder)) };
        let about: Vec<String> = [Some(kind), tile.of_trait().map(|t| format!("from {t}")), open].into_iter().flatten().collect();

        let mut items = vec![code_title(view.world.map.full(id)), note(about.join(", ")), self.place(id, 0)];
        if tile.late && let Some(late) = &view.world.map.files[tile.file].late { items.push(Item::Text { spans: vec![span(format!("This can’t be read yet. Line {}: {}. So it’s still how it was before.", late.line, late.why), Font::Ui, 13.0, GONE)], above: 8.0, note: false, tip: String::new() }); }
        if !comment.is_empty() { items.push(say(comment)); }
        if !tile.note.is_empty() { items.push(Item::Text { spans: vec![plain(&tile.note)], above: 8.0, note: true, tip: String::new() }); }
        if tile.off { items.push(note(off(&tile.why))); }
        if !tile.gray.is_empty() { items.push(note(format!("Some of its lines are switched off here: {}.", tile.gray.iter().map(|g| g.2.as_str()).collect::<IndexSet<_>>().into_iter().collect::<Vec<_>>().join("; ")))); }
        if tile.derives.iter().any(|d| d == "Copy") { items.push(note("Copy: whoever gets one gets their own.")); }

        let holders: IndexSet<usize> = view.world.graph.owners[id].iter().map(|o| o.who).filter(|&t| view.seen(t)).collect();
        let mode = |ask| Act::Mode(Some(Mode::new(ask)));
        let mut tools = Vec::new();
        if is_type && tile.kind != Kind::Trait && (!tile.holds.is_empty() || !holders.is_empty()) { tools.push(Tool { text: "What it holds", tip: "What’s inside it, and who has one", act: mode(Ask::Holds), key: "D" }); }
        if used { tools.push(Tool { text: if is_fn { "What leads here" } else { "What can use it" }, tip: "Everything that can end up here", act: mode(Ask::Up), key: "U" }); }
        if is_fn && (near.after() || !near.notes.is_empty()) { tools.push(Tool { text: "What it sets off", tip: "Everything that can happen after it", act: mode(Ask::Down), key: "D" }); }
        if used { tools.push(Tool { text: "A way here from…", tip: "Pick a function", act: Act::WayFrom(own_box), key: "" }); }
        if is_fn && near.after() { tools.push(Tool { text: "A way to…", tip: "Pick a function, a type or a member", act: Act::WayTo(own_box), key: "W" }); }
        tools.push(Tool { text: if (self.pinned)(id) { "Close it on the side" } else { "Keep it open" }, tip: "Next to the map, while you go on", act: Act::Pin(id), key: "P" });
        if tile.fresh() { tools.push(Tool { text: if self.view.is_read(id) { "Not read after all" } else { "I’ve read this" }, tip: "The circle next to its name. It opens again when the code changes", act: Act::Read(id), key: "R" }); }
        items.push(Item::Tools(tools));

        items.extend(self.diff(tile));
        if is_type {
            items.extend(self.owned(id));
            if tile.kind != Kind::Trait { items.extend(self.traits(id)); }
            // the whole type: its members and all its functions in this file
            let whole = view.plan.up(own_box).find(|&b| view.plan.boxes[b].what == What::Type).unwrap_or(own_box);
            items.extend(self.sections(whole));
            items.extend(self.elsewhere(id));
            if tile.kind == Kind::Trait { items.extend(self.havers(id)); }
        }
        items.extend(self.stops(id));
        items.extend(self.list("Calls", &near.calls, |_| None));
        items.extend(self.list("Waits for, with .await", &near.waits, |_| None));
        items.extend(self.list("Makes another error, with ?", &near.errors, |_| None));
        for (t, why) in &near.notes { items.push(head(why, None, DIM)); items.push(self.row(*t, None)); }
        items.extend(if !near.members.is_empty() && tile.members.is_empty() { self.touched(near) } else { self.list("Uses", &near.uses, |_| None) });
        items.extend(self.list("Called by", &near.called_by, |_| None));
        items.extend(self.list("Waited for by, with .await", &near.waited_by, |_| None));
        items.extend(self.list("Called with a ? in", &near.errors_by, |_| None));
        for (t, why) in &near.noted_by { items.push(head(why, None, DIM)); items.push(self.row(*t, Some("comes from here".into()))); }
        for (member, tiles) in &near.through { items.extend(self.list(&format!("Called through {}", self.name(*member)), tiles, |_| None)); }
        if is_type {
            let others: Vec<usize> = near.used_by.iter().copied().filter(|&t| t != id && self.tile_of(t).of != Some(id) && !holders.contains(&t)).collect();
            items.extend(self.list("Also used by", &others, |_| None));
        } else { items.extend(self.list(if is_fn { "Passed on by" } else { "Used by" }, &near.used_by, |_| None)); }
        if !tile.test && is_fn { items.extend(self.test_list(&near.tests, None)); }
        items
    }
}

fn off(why: &str) -> String { format!("Switched off here{} So who uses it, and what it uses, isn’t known.", if why.is_empty() { ", for another system or an extra feature.".into() } else { format!(": {why}.") }) }

const OLD: crate::paint::Color = crate::paint::color(0xE39A9A);
pub const NEW: crate::paint::Color = crate::paint::color(0xA9CDA0);

// just now, 5 minutes ago, 3 hours ago
fn moment(when: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
    match now.saturating_sub(when) / 60 { 0 => "just now".into(), m @ 1..60 => format!("{} ago", count(m as usize, "minute")), m @ 60..1440 => format!("{} ago", count(m as usize / 60, "hour")), _ => ago(when) }
}
pub fn ago(when: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs());
    let days = now.saturating_sub(when) / 86400;
    let round = |by: f64| (days as f64 / by).round() as usize;
    match days { 0 => "today".into(), 1..45 => format!("{} ago", count(days as usize, "day")), 45..700 => format!("{} ago", count(round(30.0), "month")), _ => format!("{} ago", count(round(365.0), "year")) }
}

// lines that say where one step gets to the next
impl Panel<'_> {
    pub fn line_between(&self, from: usize, to: usize, line: usize, member: Option<usize>, changing: bool) -> Vec<Row> {
        self.lines(from, &[line], &|l| l.to == to && (member.is_none() || l.member == member) && (!changing || l.how.is_some_and(is_change)), &[])
    }
}
