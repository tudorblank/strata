use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::changes::{Past, Since};
use crate::ask::{Ask, Data, Mode, Near};
use crate::data::Place;
use crate::doc::{dim, flow, key_cap, sections, write, Doc, Item};
use crate::fonts::Font;
use crate::intro::Part;
use crate::layout::{check, Id, Memory, Own, Plan, What};
use crate::paint::{color, rect, Painter, Rect};
use crate::panel::{starts_open, Panel};
use crate::problems::{Checked, Level};
use crate::small::{draw_peek, draw_tour, Found, Peek, Pick, Pins, Search};
use crate::sticky::{draw, tall, Note, Writing, FAR, LEAST, MOST_WIDE, WIDE};
use crate::strip::Strip;
use crate::ui::{button, Act, Edge, Leaf, Point, Scroll, Zone, Zones, ACCENT, DARK, DIM, EDGE, PANEL, TEXT};
use crate::reader::News;
use crate::view::{Camera, Hit, View, GONE};
use crate::world::World;

// everything the window knows, and what it does with a click, a key, or a newer map

pub const HEADER: f64 = 40.0;
const PANEL_WIDE: f64 = 360.0;
const LEAVES: f64 = 40.0; // the pages of the side bar, on top of it
const STEPS: usize = 60; // that many times you can undo

// what only the computer can do
#[derive(Clone, PartialEq, Debug)]
pub enum Wish {
    Open { file: String, line: usize },
    Story { file: String, first: usize, last: usize },
    Copy(String),
    Since(Since),
    Looked(bool),
    Past, // which commits there are
    Explain(String), // the compiler's page about an error
    Again, // read the project once more
    Paste,
    Whole, // the whole screen, or a window again
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press { Char(char), Escape, Enter, Backspace, Delete, Left, Right, Up, Down, Home, End, PageUp, PageDown, Tab, F5, F8, F11 }
#[derive(Clone, Copy, Default, Debug)]
pub struct Held { pub ctrl: bool, pub shift: bool, pub alt: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cursor { Arrow, Hand, Grab, Grabbing, Text, Size(Edge) }

#[derive(Clone)]
struct Here { camera: Camera, key: Option<String>, mode: Option<Mode> }

struct Walk { name: String, at: usize, was: Here }

// a button that's down
enum Down { Map { x: f64, y: f64, moved: bool, camera: Camera, left: bool }, Zone(Zone), Bar(Scroll, f64), Box { id: Id, x: f64, y: f64, grab: (f64, f64), moved: bool }, Note { note: usize, x: f64, y: f64, grab: (f64, f64), moved: bool }, Size { note: usize, edge: Edge, from: [f64; 4], high: f64, off: (f64, f64), x: f64, y: f64, moved: bool } }

// how your boxes and notes were
#[derive(Clone, PartialEq)]
struct Step { tests: bool, own: HashMap<String, Own>, notes: Vec<Note> }

// what we remember about a project for the next time
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept { code: Memory, tests: Memory, places: Vec<(String, Option<usize>)>, pins: Vec<String>, since: Since, read: Vec<u64>, notes: Vec<Note>, folds: HashMap<String, bool>, #[serde(skip_serializing_if = "Option::is_none")] draft: Option<Made> }

// Your Strata project: everything you made yourself. It's only in the file for good when you save. Until then it's
// in there as a draft, so a crash never costs you a note
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Made { code: HashMap<String, Own>, tests: HashMap<String, Own>, notes: Vec<Note> }
const SLOW: f64 = 500.0; // catching up takes longer than this: then it says so
const BIGGEST: f64 = 1.25; // a note, however close you are
const READ: usize = 20_000; // changes you've read. The oldest are forgotten

type Lines = (String, usize, usize); // a file, the first line and the last
type Story = Vec<(u64, String)>; // commits: when, and what they say

pub struct App {
    pub view: View,
    pub ready: bool,
    pub mode: Option<Mode>,
    pub doc: Doc,
    pub strip: Strip,
    pub search: Search,
    pins: Pins,
    walk: Option<Walk>,
    home: Option<Camera>, // where we were before the question
    history: Vec<Here>,
    ahead: Vec<Here>, // where we came back from
    pub tests: bool,
    kept: Kept,
    file: Option<PathBuf>, // where that goes
    dirty: Option<f64>, // since when it isn't in the file
    saved: Made, // how you saved it the last time
    pub pending: bool, // you made something since then
    back: bool, // that was already so when you opened it
    state: (String, bool), // at the top, and is it bad
    pub reading: bool,
    pub changed: bool, // you don't look at it, and the files are newer than the map
    updating: Option<f64>, // since when
    waiting: Option<Box<World>>, // it's newer, but you're in the middle of something
    pub trouble: Option<String>, // why it couldn't be read the last time
    checked: Checked, // what the compiler said the last time
    checking: Option<f64>, // it's looking again, since then
    explained: HashMap<String, Option<Vec<Part>>>, // none: we asked
    stories: HashMap<Lines, Option<Story>>,
    telling: Option<Lines>, // whose commits are at the end of the panel
    peek: Option<(Peek, f64, f64)>,
    due: Option<(f64, Peek, f64, f64)>, // shown when you rest there long enough
    pub zones: Zones,
    mouse: Option<(f64, f64)>,
    down: Option<Down>,
    pub wishes: Vec<Wish>,
    w: f64, h: f64,
    now: f64,
    last: Option<(Option<Id>, Option<Ask>, Option<(usize, usize)>, Leaf)>, // what the panel shows
    page: Option<(usize, usize)>, // an introduction that's completely open, and the piece we came for
    pub caret: Rect,
    leaf: Leaf,
    moving: bool, // dragging takes a box, not the map
    pub held: Held,
    writing: Option<Writing>,
    clicked: Option<(f64, f64)>, // in that note
    placed: HashMap<usize, Rect>, // where the notes are on the map, now
    hang: Option<(usize, f64)>, // you drag the top of that note, so its bottom has to stay there
    steps: Vec<Step>,
    undone: Vec<Step>,
    until: Option<f64>, // what it says at the top goes away then
}

impl App {
    pub fn new(char_width: f64, file: Option<PathBuf>) -> Self {
        let mut kept = file.as_ref().map(|f| Self::load(f)).unwrap_or_default();
        let saved = Made { code: kept.code.own.clone(), tests: kept.tests.own.clone(), notes: kept.notes.clone() };
        // you didn't save it, and didn't throw it away either
        let back = kept.draft.take().filter(|d| *d != saved).map(|d| (kept.code.own, kept.tests.own, kept.notes) = (d.code, d.tests, d.notes)).is_some();
        let mut view = View::new(char_width);
        view.read = kept.read.iter().copied().collect();
        Self {
            view, ready: false, mode: None, doc: Doc::default(), strip: Strip::default(), search: Search::default(), pins: Pins::new(kept.pins.clone()), walk: None, home: None,
            history: Vec::new(), ahead: Vec::new(), tests: false, kept, file, dirty: None, saved, pending: back, back, state: ("Reading the code…".into(), false), reading: true, changed: false, updating: None, waiting: None, trouble: None, checked: Checked::default(), checking: None, explained: HashMap::new(), stories: HashMap::new(), telling: None, peek: None, due: None, zones: Zones::default(),
            mouse: None, down: None, wishes: Vec::new(), w: 1000.0, h: 700.0, now: 0.0, last: None, page: None, caret: Rect::default(),
            leaf: Leaf::Here, moving: false, held: Held::default(), writing: None, clicked: None, placed: HashMap::new(), hang: None, steps: Vec::new(), undone: Vec::new(), until: None,
        }
    }

    fn load(file: &std::path::Path) -> Kept {
        let Ok(text) = std::fs::read_to_string(file) else { return Kept::default() };
        let mut kept: Kept = match serde_json::from_str(&text) {
            Ok(kept) => kept,
            // your notes could be in there: it isn't thrown away
            Err(_) => { let _ = std::fs::copy(file, file.with_extension("broken.json")); return Kept::default() }
        };
        kept.code.check();
        kept.tests.check();
        if let Some(draft) = &mut kept.draft { check(&mut draft.code); check(&mut draft.tests); }
        for note in kept.notes.iter_mut().chain(kept.draft.iter_mut().flat_map(|d| &mut d.notes)) { note.repair(); }
        kept
    }

    pub fn since(&self) -> Since { self.kept.since.clone() }
    pub fn say(&mut self, words: String, bad: bool) { (self.state, self.until) = ((words, bad), None); }
    fn say_short(&mut self, words: &str) { self.say(words.into(), false); self.until = Some(self.now + 1800.0); }
    // what whoever reads the project has to say
    pub fn news(&mut self, news: News) {
        match news {
            News::Reading(words) => { self.reading = true; self.say(words, false); }
            News::Updating => { self.updating.get_or_insert(self.now); }
            News::Sure => self.updating = None,
            News::Problem(why) => { (self.reading, self.changed, self.updating, self.trouble) = (false, false, None, Some(why)); if !self.ready { self.say(String::new(), false); } }
            News::Checking => { self.checking.get_or_insert(self.now); if self.ready { self.light(); } }
            News::Checked(found) => self.checked(*found),
            News::Explained(code, text) => { self.explained.insert(code, Some(crate::intro::read(&text))); if self.ready { self.light(); } }
            News::Changed(yes) => self.changed = yes,
            // same code, compared with something else. You asked for that
            News::Compared(world) => { if !self.reading { self.say(String::new(), false); } self.waiting = Some(world); self.catch_up(); }
            News::Past(list) => self.past(list),
            News::Story(key, list) => self.told(key, list),
            News::Ready(world) => {
                if std::mem::take(&mut self.reading) { self.say(String::new(), false); }
                (self.changed, self.updating, self.trouble) = (false, None, None);
                self.waiting = Some(world);
                self.catch_up();
                if std::mem::take(&mut self.back) { self.say_short("What you didn’t save the last time is still here"); self.until = Some(self.now + 7000.0); }
            }
        }
    }

    // The compiler is done. The one you're looking at can be gone now: that's good news
    fn checked(&mut self, found: Checked) {
        self.checking = None;
        self.checked = found;
        if !self.ready { return }
        let was = self.mode.as_ref().filter(|m| m.ask == Ask::Problem).map(|m| m.text.clone());
        self.view.set_problems(&self.checked);
        if self.view.hover.problem.is_some() || self.view.hover.badge.is_some() { self.view.hover = Hit::default(); self.hide(); }
        self.light();
        if was.is_some() && self.mode.is_none() && self.checked.ran { self.say_short("The compiler doesn’t say that anymore"); }
    }
    #[cfg(feature = "check")]
    pub fn checking(&self) -> bool { self.checking.is_some() }
    #[cfg(feature = "check")]
    pub fn heard(&self) -> bool { self.checked != Checked::default() }
    #[cfg(feature = "check")]
    pub fn say_problems(&self) -> String {
        let mut out = format!("ran: {}. {}{} left out\n", self.checked.ran, self.checked.trouble, self.checked.left.len());
        for found in &self.view.problems {
            out += &format!("{:?} {} {}\n", found.problem.level, found.problem.code.as_deref().unwrap_or("-"), found.problem.what);
            for (spot, at) in found.problem.spots.iter().zip(&found.at) {
                let place = match *at {
                    crate::problems::At::Line { tile, line, from, to } => format!("{} «{}»", self.view.world.map.full(tile), self.view.world.map.tiles[tile].code[line].chars().skip(from).take(to - from).collect::<String>()),
                    other => format!("{other:?}"),
                };
                out += &format!("    {}:{} {:?} {place}: {}\n", spot.file, spot.line, spot.moment, spot.words);
                let part = |text: &str, from: usize, to: usize| text.chars().skip(from).take(to - from).collect::<String>().trim_end().to_string();
                if let crate::problems::At::Line { tile, line, from, to } = *at && part(&spot.text, spot.from, spot.to) != part(&self.view.world.map.tiles[tile].code[line], from, to) { out += "    NOT THE SAME LETTERS\n"; }
            }
        }
        out
    }

    // The newest map, but not while you drag something or fly somewhere. It can wait for that
    fn catch_up(&mut self) {
        if self.ready && (self.busy() || self.view.flies()) { return }
        if let Some(world) = self.waiting.take() { self.arrange(Some(*world)); }
    }

    pub fn title(&self) -> String { if self.ready { format!("{}{} – Strata", if self.pending { "● " } else { "" }, self.view.world.map.name) } else { "Strata".into() } }

    // --- where everything goes

    fn sides(&self) -> (f64, f64, f64) { // strip, pins, panel
        let (w, pinned) = (self.w, self.ready && !self.pins.shown(&self.view).is_empty());
        let panel = PANEL_WIDE.min(w * 0.45);
        match (self.strip.open, pinned) {
            (true, true) if w > 1500.0 => (520.0f64.min(w * 0.34), 380.0f64.min(w * 0.24), panel),
            (true, _) => (620.0f64.min(w * 0.46).min(w - panel - 60.0).max(0.0), 0.0, panel),
            (false, true) => (0.0, 460.0f64.min(w * 0.32).min(w - panel - 60.0).max(0.0), panel),
            _ => (0.0, 0.0, panel),
        }
    }
    pub fn map_frame(&self) -> Rect { let (strip, pins, panel) = self.sides(); rect(strip, HEADER, self.w - strip - pins - panel, self.h - HEADER) }
    fn doc_frame(&self) -> Rect { let r = self.panel_frame(); rect(r.x, r.y + LEAVES, r.w, (r.h - LEAVES).max(1.0)) }
    fn panel_frame(&self) -> Rect { let (.., panel) = self.sides(); rect(self.w - panel, HEADER, panel, self.h - HEADER) }
    fn pins_frame(&self) -> Rect { let (_, pins, panel) = self.sides(); rect(self.w - panel - pins, HEADER, pins, self.h - HEADER) }
    fn strip_frame(&self) -> Rect { rect(0.0, HEADER, self.sides().0, self.h - HEADER) }

    fn fit(&mut self) { let map = self.map_frame(); if (map.w, map.h) != (self.view.w, self.view.h) { self.view.resize(map.w, map.h); } }
    pub fn resize(&mut self, w: f64, h: f64) {
        if (w, h) == (self.w, self.h) { return }
        // you saw the whole map? Then you still do
        let whole = self.sees_all();
        (self.w, self.h) = (w, h);
        self.fit();
        if whole { self.view.camera = self.view.aim(None); }
    }
    fn sees_all(&self) -> bool { self.view.selected.is_none() && (self.view.camera.zoom / self.view.fit - 1.0).abs() < 0.01 }

    pub fn panel<'a>(&'a self, pinned: &'a dyn Fn(usize) -> bool) -> Panel<'a> { Panel { page: self.page, leaf: self.leaf(), checked: &self.checked, checking: self.checking.is_some(), explained: &self.explained, notes: &self.kept.notes, pending: self.pending, file: self.file.as_ref().map_or(String::new(), |f| f.display().to_string()), places: Vec::new(), view: &self.view, tests: self.tests, pinned } }

    // the page you see. Nothing selected, and nothing asked? Then it's about the project
    fn leaf(&self) -> Leaf { if self.leaf == Leaf::Here && self.view.selected.is_none() && self.mode.is_none() { Leaf::Project } else { self.leaf } }

    // --- choosing

    pub fn select(&mut self, id: Option<Id>, line: Option<usize>) {
        (self.view.selected, self.view.target, self.mode, self.page, self.leaf) = (id, line, None, None, Leaf::Here);
        if let Some(id) = id.filter(|&id| self.view.what(id).is_some()) {
            let key = self.view.plan.key(id).to_string();
            self.kept.places.retain(|p| p.0 != key);
            self.kept.places.insert(0, (key, line));
            self.kept.places.truncate(8);
            self.keep();
        }
        self.light();
    }
    fn keep(&mut self) { self.dirty.get_or_insert(self.now); }

    // lights up what's connected to the selected thing, or what `mode` asks for
    fn light(&mut self) {
        let view = &mut self.view;
        view.find_unread();
        view.about = None;
        view.lit.clear(); view.lines.clear(); view.found.clear(); view.trail.clear(); view.spread.clear();
        (view.chosen_arrow, view.pairs, view.quiet) = (None, None, self.mode.is_some());
        let mut near = None;
        if self.mode.as_ref().is_none_or(|m| m.ask == Ask::Arrow) && let Some((tile, member)) = view.selected.and_then(|id| view.what(id)) {
            if member.is_some() { if let Some(id) = view.selected { view.light_member(id); } } else { let n = Near::of(view, tile); view.light_tile(tile, &n); near = Some(n); }
        }
        let mut data = Data::None;
        if let Some(mode) = &self.mode {
            match view.ask(mode) { Some(answer) => data = answer, None => { self.mode = None; return self.light() } } // it's about something that's gone
        }
        self.mark(None);

        let mut strip = std::mem::take(&mut self.strip);
        strip.show(&self.view, &self.panel(&|_| false), self.mode.as_ref(), &data);
        self.strip = strip;
        self.fit();

        if self.view.lit.len() > 1 || self.mode.is_some() {
            let plan = self.view.plan.clone();
            for (&tile, &(step, _)) in &self.view.lit {
                if step == 0 && self.mode.is_none() { continue }
                for up in plan.tiles[tile].into_iter().flat_map(|id| plan.up(id)).skip(1) { *self.view.spread.entry(up).or_default() += 1; }
            }
        }

        let shown = self.pins.shown(&self.view);
        let places = self.kept.places.iter().filter_map(|p| Some((self.view.plan.find(&p.0)?, p.1))).filter(|p| self.view.what(p.0).is_some()).collect();
        let been = !self.kept.places.is_empty() && self.page.is_none();
        let items = if self.ready { Panel { places, ..self.panel(&|t| shown.contains(&t)) }.show(near.as_ref(), self.mode.as_ref(), &data) } else { Vec::new() };
        let items = sections(items, &|name| self.kept.folds.get(name).copied().unwrap_or(starts_open(name) && !(been && name == "Start here")));
        let last = Some((self.view.selected, self.mode.as_ref().map(|m| m.ask), self.page, self.leaf()));
        self.doc.set(items, self.last == last); // the same thing again: don't jump to the top
        self.last = last;
        self.tell();
    }

    // which commits wrote the selected thing. Git needs a moment
    fn tell(&mut self) {
        self.telling = None;
        if let Some(code) = self.view.about.and_then(|n| self.view.problems[n].problem.explained()).map(String::from) && !self.explained.contains_key(&code) {
            self.explained.insert(code.clone(), None);
            self.wishes.push(Wish::Explain(code));
        }
        if self.mode.is_some() || self.leaf() != Leaf::Here { return }
        let view = &self.view;
        let Some(id) = view.selected else { return };
        let tile = match view.plan.boxes[id].what {
            What::Tile => view.plan.boxes[id].tile,
            What::Type => match view.tiles_in(id).into_iter().find(|&t| view.world.map.tiles[t].kind.is_type()) { Some(main) => main, None => return },
            _ => return,
        };
        let tile = &view.world.map.tiles[tile];
        let key = (view.world.map.files[tile.file].path.clone(), tile.line, tile.line + tile.code.len() - 1);
        self.telling = Some(key.clone());
        match self.stories.get(&key) {
            Some(Some(list)) => { let rows = self.fold_story(list); self.doc.items.extend(rows); self.doc.changed(); }
            Some(None) => {}
            None => { self.wishes.push(Wish::Story { file: key.0.clone(), first: key.1, last: key.2 }); self.stories.insert(key, None); }
        }
    }
    fn fold_story(&self, list: &Story) -> Vec<Item> { sections(Panel::story(list), &|name| self.kept.folds.get(name).copied().unwrap_or(starts_open(name))) }
    pub fn told(&mut self, key: Lines, list: Story) {
        if self.telling.as_ref() == Some(&key) && self.stories.get(&key).is_some_and(Option::is_none) { let rows = self.fold_story(&list); self.doc.items.extend(rows); self.doc.changed(); }
        self.stories.insert(key, Some(list));
    }

    // marks every use of one thing in the code
    fn mark(&mut self, what: Option<(usize, Option<usize>)>) { self.view.marks = what.or_else(|| self.view.selected.and_then(|id| self.view.what(id)).filter(|w| w.1.is_some())); }
    fn point(&mut self, tile: Option<(usize, Option<usize>)>) {
        self.view.hover = Hit { at: tile.and_then(|t| self.view.plan.tiles.get(t.0).copied().flatten()).map(|id| self.view.visible_box(id)), ..Default::default() };
        self.mark(tile.filter(|t| t.1.is_some()));
    }

    // --- going places

    fn here(&self) -> Here { Here { camera: self.view.camera, key: self.view.selected.map(|id| self.view.plan.key(id).to_string()), mode: self.mode.clone() } }
    fn remember(&mut self) {
        self.history.push(self.here());
        if self.history.len() > 200 { self.history.remove(0); }
        self.ahead.clear();
    }
    fn hide(&mut self) { (self.peek, self.due) = (None, None); }

    pub fn go(&mut self, tile: usize, line: Option<usize>, member: Option<usize>) {
        if tile >= self.view.plan.tiles.len() { return }
        if self.view.plan.tiles[tile].is_none() && !self.tests { self.switch_tests(); } // it was hidden
        let Some(id) = self.view.plan.tiles[tile] else { return };
        self.remember();
        self.hide();
        match member.and_then(|m| self.view.plan.member(tile, m)) { Some(member) => self.select(Some(member), None), None => self.select(Some(id), line) }
        // a long one: make sure the line we came for is on screen
        let mut to = self.view.aim(self.view.selected);
        if let Some(line) = line {
            let b = &self.view.plan.boxes[id];
            let (y, half) = (b.y + line as f64 * crate::layout::LINE * b.k, self.view.h / 2.0 / to.zoom);
            if (y - to.y).abs() > half - 60.0 { to.y = y; }
        }
        self.view.fly(to, self.now);
    }

    pub fn go_box(&mut self, id: Option<Id>) {
        if let Some(id) = id && id >= self.view.plan.boxes.len() { return }
        if let Some((tile, Some(member))) = id.and_then(|id| self.view.what(id)) { let line = self.view.world.map.tiles[tile].members[member].from.0; return self.go(tile, Some(line), Some(member)) }
        self.remember();
        self.hide();
        self.select(id, None);
        self.view.fly(self.view.aim(id), self.now);
    }

    // goes to what it's about, and opens the whole text there
    fn read_page(&mut self, number: usize, part: usize) {
        let world = self.view.world.clone();
        let Some(page) = world.map.pages.get(number) else { return };
        let plan = &self.view.plan;
        let folder = page.folder.as_ref().and_then(|name| plan.folders.iter().copied().find(|&f| plan.boxes[f].name == *name));
        let file = page.file.filter(|_| !page.home).and_then(|file| folder.and_then(|f| plan.boxes[f].children.iter().copied().find(|&c| plan.boxes[c].file == file)));
        if folder.is_none() && page.folder.is_some() { return } // hidden with the tests
        self.go_box(file.or(folder));
        self.page = Some((number, part));
        self.light();
    }

    // another way to look, that Back can undo
    pub fn set_mode(&mut self, next: Option<Mode>) {
        let Some(next) = next else {
            let Some(mode) = &self.mode else { return };
            let stay = mode.ask == Ask::Arrow;
            self.remember();
            self.hide();
            self.mode = None;
            self.light();
            if let Some(home) = self.home && !stay { self.view.fly(home, self.now); }
            return;
        };
        self.remember();
        self.hide();
        if self.mode.is_none() { self.home = Some(self.view.camera); }
        self.leaf = Leaf::Here;
        if next.ask == Ask::Problem && !self.tests && self.view.problem(&next.text).is_some_and(|n| self.view.hidden(n)) { self.switch_tests(); }
        self.mode = Some(next);
        self.light();
        let to = match self.mode.as_ref().map(|m| m.ask) { None | Some(Ask::Arrow) => return, Some(Ask::Both) => Some(self.view.aim(None)), Some(Ask::Problem) => self.view.aim_problem(), _ => self.view.aim_lit() };
        if let Some(to) = to { self.view.fly(to, self.now); }
    }

    // from the one you're looking at, or from the first one
    fn next_problem(&mut self, on: bool) {
        let many = self.view.problems.len();
        if many == 0 { return self.say_short(if self.checking.is_some() { "The compiler is still looking" } else if self.checked.ran { "The compiler has nothing to say" } else { "The compiler didn’t look at this code" }) }
        let next = match self.view.about { Some(now) => (now + if on { 1 } else { many - 1 }) % many, None => if on { 0 } else { many - 1 } };
        self.look_at(next);
    }
    fn look_at(&mut self, problem: usize) { let text = self.view.problems[problem].problem.key.clone(); self.set_mode(Some(Mode { text, ..Mode::new(Ask::Problem) })); }

    fn travel(&mut self, back: bool) {
        let Some(to) = (if back { self.history.pop() } else { self.ahead.pop() }) else { return };
        let here = self.here();
        if back { self.ahead.push(here); } else { self.history.push(here); }
        self.restore(to);
    }
    fn restore(&mut self, was: Here) {
        self.hide();
        self.select(was.key.and_then(|k| self.view.plan.find(&k)), None);
        if was.mode.is_some() { self.mode = was.mode; self.light(); }
        self.view.fly(was.camera, self.now);
    }

    fn ask_way(&mut self, id: Id, from: bool) {
        let name = self.panel(&|_| false).name(id);
        let hint = if from { format!("Find a way to {name}, from which function?") } else { format!("Find a way from {name} to…") };
        self.start_search(hint, Some(if from { Pick::From(id) } else { Pick::To(id) }));
    }

    // --- the tour

    fn stop_at(&mut self) {
        let Some((name, at)) = self.walk.as_ref().map(|w| (w.name.clone(), w.at)) else { return };
        let world = self.view.world.clone();
        let Some(stop) = world.map.tours.iter().find(|t| t.name == name).and_then(|t| t.steps.get(at)) else { return };
        let plan = &self.view.plan;
        let id = match &stop.place {
            Place::Folder(name) => plan.folders.iter().copied().find(|&f| plan.boxes[f].name == *name),
            Place::File(file) => plan.folders.iter().flat_map(|&f| &plan.boxes[f].children).copied().find(|&f| plan.boxes[f].file == *file),
            Place::Tile(tile) => plan.tiles[*tile],
            Place::Member(tile, member) => plan.member(*tile, *member),
        };
        self.view.below = 170.0;
        self.hide();
        self.select(id, None);
        self.view.fly(self.view.aim(id), self.now);
    }
    fn walk_on(&mut self, on: bool) {
        let Some(walk) = &mut self.walk else { return };
        let last = self.view.world.map.tours.iter().find(|t| t.name == walk.name).map_or(0, |t| t.steps.len()).saturating_sub(1);
        if on && walk.at >= last { return self.end_walk(false) }
        walk.at = if on { walk.at + 1 } else { walk.at.saturating_sub(1) };
        self.stop_at();
    }
    // `back`: to where you were before it. Or else you stay here
    fn end_walk(&mut self, back: bool) {
        self.view.below = 0.0;
        if let Some(walk) = self.walk.take() && back { self.restore(walk.was); }
    }

    // --- a click

    pub fn act(&mut self, act: Act) {
        match act {
            Act::None | Act::Drag(_) => {}
            Act::Go { tile, line, member } => self.go(tile, line, member),
            Act::Box(id) => self.go_box(id),
            Act::Mode(mode) => self.set_mode(mode),
            Act::Look(mode) => { if self.mode.as_ref().is_some_and(|m| m.not != mode.not) { self.remember(); } self.mode = Some(mode); self.light(); }
            Act::WayTo(id) => self.ask_way(id, false),
            Act::WayFrom(id) => self.ask_way(id, true),
            Act::Pin(tile) => self.pin(tile),
            Act::Tour(number) => {
                let Some(name) = self.view.world.map.tours.get(number).map(|t| t.name.clone()) else { return };
                let was = self.walk.take().map_or_else(|| self.here(), |w| w.was);
                self.walk = Some(Walk { name, at: 0, was });
                self.stop_at();
            }
            Act::TourGo(on) => self.walk_on(on),
            Act::TourLeave => self.end_walk(true),
            Act::TourStop => self.end_walk(false),
            Act::Tidy => { self.step(); (self.kept.code, self.kept.tests) = Default::default(); self.arrange(None); self.made(); self.go_box(None); }
            Act::Open(tile, line) => self.open(tile, line),
            Act::Copy(text) => {
                for item in &mut self.doc.items { if let Item::Place { text: own, copied, .. } = item { *copied = *own == text; } }
                self.wishes.push(Wish::Copy(text));
            }
            Act::More(at) => self.doc.more(at),
            Act::Fold(at) => { self.doc.fold(at); if let Some((name, open)) = self.doc.section(at) { self.kept.folds.insert(name, open); self.keep(); } }
            Act::Back => self.travel(true),
            Act::Forward => self.travel(false),
            Act::Search => self.start_search("A function, a type, a member, or words in the code…".into(), None),
            Act::Tests => self.switch_tests(),
            Act::Card(i) => if let Some(id) = self.strip.card(i) { self.go_box(Some(id)); },
            Act::Unfold(key) => { if let Some(mode) = &mut self.mode { if mode.opened.contains(&key) { mode.opened.retain(|k| *k != key); } else { mode.opened.push(key); } } self.light(); }
            Act::Choose(at) => self.choose(at),
            Act::CloseSearch => self.search.open = false,
            Act::Since(since) => self.compare(since),
            Act::Past => {
                self.start_search("A commit, a branch or a tag…".into(), Some(Pick::Past));
                if self.search.open { self.look(); self.wishes.push(Wish::Past); }
            }
            Act::Looked(yes) => { self.say("Comparing…".into(), false); self.wishes.push(Wish::Looked(yes)); }
            Act::Read(tile) => self.read(tile),
            Act::Page(page, part) => self.read_page(page, part),
            Act::Problem(on) => self.next_problem(on),
            Act::Leaf(leaf) => { self.leaf = leaf; self.page = None; self.light(); }
            Act::Moving => self.moving = !self.moving,
            Act::LetGo(id) => {
                if id >= self.view.plan.boxes.len() { return }
                self.step();
                let (old, before) = (self.view.plan.clone(), self.view.camera);
                old.let_go(id, if self.tests { &mut self.kept.tests } else { &mut self.kept.code });
                self.arrange(None);
                self.made();
                self.glide(&old, before);
            }
            Act::Undo(back) => self.undo(back),
            Act::Save => { self.commit(); }
            Act::NewNote => { let at = (self.view.w / 2.0 - 100.0, self.view.h / 2.0 - 60.0); self.new_note(at); }
            Act::Note(number) => self.write_note(number),
            Act::NoteGo(number) => self.go_note(number),
            Act::NoteOff(number) => {
                let many = self.kept.notes.len();
                self.written();
                if number >= self.kept.notes.len() || self.kept.notes.len() < many { return } // it was empty, so it's gone already
                self.step();
                self.kept.notes.remove(number);
                self.made();
                self.light();
            }
            Act::NoteInk(number, ink) => if self.kept.notes.get(number).is_some_and(|n| n.ink != ink) {
                if self.writing.is_none() { self.step(); }
                self.kept.notes[number].ink = ink;
                self.made();
                self.light();
            }
            Act::NoteSize(..) => {}
            Act::Again => if !self.reading { self.reading = true; self.say("Reading the code…".into(), false); self.wishes.push(Wish::Again); },
            Act::Pick | Act::Enter(_) | Act::Tab(_) | Act::Close(_) | Act::NewTab | Act::Answer(_) => {} // not mine, but the desk's
        }
    }

    // --- what you make yourself: notes, and boxes where you want them. All of it can be undone

    fn own(&mut self) -> &mut HashMap<String, Own> { if self.tests { &mut self.kept.tests.own } else { &mut self.kept.code.own } }
    fn as_it_is(&mut self) -> Step { Step { tests: self.tests, own: self.own().clone(), notes: self.kept.notes.clone() } }
    // your notes, without one you haven't written anything in yet
    fn notes_made(&self) -> impl Iterator<Item = &Note> { self.kept.notes.iter().filter(|n| !n.text.trim().is_empty()) }
    fn work(&self) -> Made { Made { code: self.kept.code.own.clone(), tests: self.kept.tests.own.clone(), notes: self.notes_made().cloned().collect() } }
    // You made something. Is it still what you saved? Undo it all, and it is
    fn made(&mut self) {
        self.pending = !(self.kept.code.own == self.saved.code && self.kept.tests.own == self.saved.tests && self.notes_made().eq(&self.saved.notes));
        self.keep();
    }
    // Saves your project. false: it couldn't, and then it still waits
    pub fn commit(&mut self) -> bool {
        let work = self.work();
        let before = std::mem::replace(&mut self.saved, work);
        self.pending = false;
        self.keep();
        if self.save() { self.say_short("Saved"); return true }
        self.saved = before;
        self.made();
        false
    }
    // back to how you saved it. Only when it closes
    pub fn forget(&mut self) {
        let saved = self.saved.clone();
        (self.writing, self.kept.code.own, self.kept.tests.own, self.kept.notes, self.pending) = (None, saved.code, saved.tests, saved.notes, false);
        self.keep();
    }

    // before you change something
    fn step(&mut self) {
        let now = self.as_it_is();
        self.steps.push(now);
        if self.steps.len() > STEPS { self.steps.remove(0); }
        self.undone.clear();
    }
    fn undo(&mut self, back: bool) {
        if !self.ready { return }
        self.written();
        let Some(to) = (if back { self.steps.pop() } else { self.undone.pop() }) else { return };
        if to.tests != self.tests { self.switch_tests(); }
        let now = self.as_it_is();
        let same = now.own == to.own;
        if back { self.undone.push(now); } else { self.steps.push(now); }
        (*self.own(), self.kept.notes) = (to.own, to.notes);
        self.made();
        if same { return self.light() }
        let (old, before) = (self.view.plan.clone(), self.view.camera);
        self.arrange(None);
        self.glide(&old, before);
    }

    // everything goes to its new place, so you see what moved
    fn glide(&mut self, old: &Plan, before: Camera) {
        // most of what you saw stays where it was. The middle one of all the steps they took says how far the map went
        let new = &self.view.plan;
        let (w, h) = (self.view.w / 2.0 / before.zoom, self.view.h / 2.0 / before.zoom);
        let seen = old.boxes.iter().enumerate().filter(|(_, b)| b.x < before.x + w && b.x + b.w > before.x - w && b.y < before.y + h && b.y + b.h > before.y - h);
        let (mut x, mut y): (Vec<f64>, Vec<f64>) = seen.filter_map(|(id, b)| new.find(old.key(id)).map(|n| (new.boxes[n].x - b.x, new.boxes[n].y - b.y))).unzip();
        let middle = |list: &mut Vec<f64>| { list.sort_by(f64::total_cmp); list.get(list.len() / 2).copied() };
        if let (Some(dx), Some(dy)) = (middle(&mut x), middle(&mut y)) { self.view.camera = Camera { x: before.x + dx, y: before.y + dy, zoom: before.zoom }; }
        self.view.keep(false);
        let c = self.view.camera;
        self.view.glide(old, (c.x - before.x, c.y - before.y), None, self.now);
    }

    // you let go of a box
    fn put(&mut self, id: Id, x: f64, y: f64) {
        self.step();
        let (old, before) = (self.view.plan.clone(), self.view.camera);
        old.put(id, (x, y), if self.tests { &mut self.kept.tests } else { &mut self.kept.code });
        self.arrange(None);
        self.made();
        // it's exactly where you let go of it
        let Some(new) = self.view.plan.find(old.key(id)) else { return };
        let (b, was) = (&self.view.plan.boxes[new], &old.boxes[id]);
        self.view.camera = Camera { x: before.x + b.x - x, y: before.y + b.y - y, zoom: before.zoom };
        let by = (b.x - x, b.y - y);
        self.view.keep(false);
        self.view.glide(&old, by, Some((id, x - was.x, y - was.y)), self.now);
    }

    #[cfg(feature = "check")]
    pub fn notes(&self) -> usize { self.kept.notes.len() }
    #[cfg(feature = "check")]
    pub fn strange_note(&self) -> Option<String> { self.kept.notes.iter().find(|n| !n.fine()).map(|n| format!("{n:?}")) }
    #[cfg(feature = "check")]
    pub fn say_notes(&self) -> String { self.kept.notes.iter().enumerate().map(|(i, n)| { let s = n.spot(&self.view.plan, i); let at = self.view.to_screen(s.x, s.y); format!("at {:.0} {:.0}, wide {:.0}, high {:.0}, {:.2} big here, pending {}: {}\n", at.0, at.1, n.wide, n.high, s.k * self.view.camera.zoom, self.pending, n.first()) }).collect() }
    #[cfg(feature = "check")]
    pub fn put_by(&mut self, id: Id, x: f64, y: f64) { let b = &self.view.plan.boxes[id]; let to = (b.x + x, b.y + y); self.put(id, to.0, to.1); }

    fn new_note(&mut self, (x, y): (f64, f64)) {
        if !self.ready { return }
        self.written();
        self.step();
        let (mx, my) = self.view.to_map(x, y);
        let mut note = Note { wide: WIDE, ink: self.kept.notes.last().map_or(0, |n| n.ink), ..Note::default() };
        note.stick(&self.view.plan, self.view.hit(x, y).at, mx, my, 1.0 / self.view.camera.zoom);
        self.kept.notes.push(note);
        self.writing = Some(Writing::new(self.kept.notes.len() - 1, ""));
        self.made();
        self.light();
    }
    fn write_note(&mut self, number: usize) {
        if self.writing.as_ref().is_some_and(|w| w.note == number) { return }
        self.written();
        let Some(note) = self.kept.notes.get(number) else { return };
        self.writing = Some(Writing::new(number, &note.text));
        let far = note.spot(&self.view.plan, number).k * self.view.camera.zoom < FAR;
        self.step();
        if far { self.go_note(number); }
    }
    // done with it. Nothing in it? Then it's gone
    pub fn written(&mut self) {
        let Some(writing) = self.writing.take() else { return };
        self.clicked = None;
        if self.kept.notes.get(writing.note).is_some_and(|n| n.text.trim().is_empty()) { self.kept.notes.remove(writing.note); }
        let now = self.as_it_is();
        if self.steps.last() == Some(&now) { self.steps.pop(); } // nothing changed
        self.made();
        self.light();
    }
    fn go_note(&mut self, number: usize) {
        let Some(note) = self.kept.notes.get(number) else { return };
        let (spot, half) = (note.spot(&self.view.plan, number), note.wide / 2.0);
        let zoom = (1.0 / spot.k).min(4.0);
        self.remember();
        self.hide();
        self.view.fly(Camera { x: spot.x + half / zoom, y: spot.y + 60.0 / zoom, zoom }, self.now);
    }
    fn key_in_note(&mut self, key: Press, held: Held) {
        let Some(w) = &mut self.writing else { return };
        let word = held.ctrl || held.alt;
        match key {
            Press::Escape => return self.written(),
            Press::Enter => w.line.write("\n", true),
            Press::Backspace => w.line.erase(word),
            Press::Delete => w.line.delete(),
            Press::Left => w.line.move_to(w.line.cursor.saturating_sub(1)),
            Press::Right => w.line.move_to(w.line.cursor + 1),
            Press::Up | Press::Down => w.step(key == Press::Down),
            Press::Home | Press::End => w.edge(key == Press::End),
            Press::Char('a') if held.ctrl => w.line.all = !w.line.text.is_empty(),
            Press::Char('v') if held.ctrl => self.wishes.push(Wish::Paste),
            Press::Char('c') if held.ctrl => { let text = w.line.typed(); self.wishes.push(Wish::Copy(text)); }
            Press::Char('z') if held.ctrl => return self.undo(!held.shift),
            Press::Char('s') if held.ctrl => return self.act(Act::Save),
            _ => {}
        }
        self.wrote();
    }
    // it's kept while you type
    fn wrote(&mut self) {
        let Some(w) = &self.writing else { return };
        if let Some(note) = self.kept.notes.get_mut(w.note) { let text = w.line.typed(); if note.text != text { note.text = text; self.made(); } }
    }
    pub fn typing(&self) -> bool { self.search.open || self.writing.is_some() }

    fn compare(&mut self, since: Since) {
        self.kept.since = since.clone();
        self.keep();
        self.say("Comparing…".into(), false);
        self.wishes.push(Wish::Since(since));
    }
    pub fn past(&mut self, list: Vec<Past>) { if self.search.open && self.search.pick == Some(Pick::Past) { self.search.past = Some(list); self.look(); } }

    // you understand this change, or you don't after all. It counts for this code: change it, and it's open again
    fn read(&mut self, tile: usize) {
        let Some(turn) = self.view.world.map.tiles.get(tile).and_then(|t| t.turn.as_ref()).filter(|t| !t.how.quiet()) else { return };
        if self.view.read.remove(&turn.mark) { self.kept.read.retain(|m| *m != turn.mark); } else {
            self.view.read.insert(turn.mark);
            self.kept.read.push(turn.mark);
            let many = self.kept.read.len().saturating_sub(READ);
            for old in self.kept.read.drain(..many) { self.view.read.remove(&old); }
        }
        self.keep();
        self.light();
    }
    // the strip with your change is open: this one is done, on to the next. Not all of it was there? Then that comes first
    fn read_on(&mut self) {
        let Some(card) = self.strip.focus.or_else(|| self.strip.unread(0)) else { return };
        self.strip.focus = Some(card);
        if let Some(key) = self.strip.hides(card) { return self.act(Act::Unfold(key)) }
        if let Some(tile) = self.strip.page(card).filter(|&t| !self.view.is_read(t)) { self.read(tile); }
        if let Some(next) = self.strip.unread(card) { self.strip.look_at(next); self.point_card(next); }
    }
    fn point_card(&mut self, card: usize) { self.view.trail = self.strip.light(Some(card)); let tile = self.strip.card(card).and_then(|id| self.view.what(id)).map(|w| (w.0, None)); self.point(tile); }

    fn open(&mut self, tile: usize, line: usize) {
        let map = &self.view.world.map;
        if let Some(tile) = map.tiles.get(tile) { self.wishes.push(Wish::Open { file: map.files[tile.file].path.clone(), line: tile.line + line }); }
    }

    fn pin(&mut self, tile: usize) {
        let Some(id) = self.view.plan.tiles.get(tile).copied().flatten() else { return };
        self.pins.toggle(self.view.plan.key(id));
        self.kept.pins = self.pins.keys.clone();
        self.keep();
        self.light();
    }

    fn switch_tests(&mut self) {
        self.tests = !self.tests;
        if !self.ready { return }
        let whole = self.sees_all();
        self.arrange(None);
        if whole { self.view.camera = self.view.aim(None); }
    }

    fn start_search(&mut self, hint: String, pick: Option<Pick>) {
        if !self.ready { return }
        self.hide();
        self.written();
        self.search.start(hint, pick);
    }
    fn look(&mut self) {
        let mut search = std::mem::take(&mut self.search);
        search.look(&self.view, &self.panel(&|_| false), &self.kept.notes);
        self.search = search;
    }
    pub fn typed(&mut self, words: &str) {
        if self.search.open { self.search.line.write(words, false); self.look(); }
        else if let Some(w) = &mut self.writing { w.line.write(words, true); self.wrote(); }
    }
    fn choose(&mut self, at: usize) {
        let Some(found) = self.search.found(at).filter(|f| *f != Found::Nothing) else { return };
        self.search.open = false;
        let key = |id: Id| self.view.plan.key(id).to_string();
        match (self.search.pick, found) {
            (Some(Pick::To(from)), Found::Box(id)) => { let mode = Mode::between(Ask::Way, &key(from), &key(id)); self.set_mode(Some(mode)); }
            (Some(Pick::From(to)), Found::Box(id)) => { let mode = Mode::between(Ask::Way, &key(id), &key(to)); self.set_mode(Some(mode)); }
            (_, Found::Since(since)) => self.compare(since),
            (_, Found::Page(page, part)) => self.read_page(page, part),
            (_, Found::Note(number)) => self.go_note(number),
            (_, Found::Box(id)) => self.go_box(Some(id)),
            (_, Found::Words) => { let text = self.search.typed().trim().to_string(); self.set_mode(Some(Mode { text, ..Mode::new(Ask::Text) })); }
            (_, Found::Line(tile, line)) => self.go(tile, Some(line), None),
            (_, Found::Nothing) => {}
        }
    }

    // --- the map itself. Lays everything out again, and stays where you were looking. `fresh`: a newer one

    pub fn arrange(&mut self, fresh: Option<World>) {
        let first = !self.ready;
        // What you look at stays where it is: what you chose, if you can see it. Or else what's in the middle, and what that's in
        let whole = !first && self.sees_all();
        let chosen = self.view.selected.filter(|&id| { let r = self.view.rect(id); r.right() > 0.0 && r.x < self.view.w && r.bottom() > 0.0 && r.y < self.view.h });
        let old = if first { None } else { chosen.or_else(|| self.view.hit(self.view.w / 2.0, self.view.h / 2.0).at) };
        let was: Vec<(String, f64, f64, f64)> = old.into_iter().flat_map(|id| self.view.plan.up(id)).map(|id| { let b = &self.view.plan.boxes[id]; (self.view.plan.key(id).to_string(), b.x, b.y, b.k) }).collect();
        let selected = self.view.selected.map(|id| self.view.plan.key(id).to_string());
        let picking = self.search.pick.and_then(|p| match p { Pick::To(id) | Pick::From(id) => Some((p, self.view.plan.key(id).to_string())), Pick::Past => None });
        let newer = fresh.is_some();
        let world = fresh.map_or_else(|| self.view.world.clone(), Rc::new);
        if newer { self.stories.clear(); }
        // with tests it's another map, so it has its own memory
        let memory = if self.tests { &mut self.kept.tests } else { &mut self.kept.code };
        let saved = if self.tests { &mut self.saved.tests } else { &mut self.saved.code };
        let same = memory.own == *saved;
        let plan = Plan::new(&world.map, self.view.char_width, self.tests, memory);
        if same { saved.clone_from(&memory.own); } // new code needs a place too. You didn't do that, so there's nothing to save
        // an introduction you have open: its number can be another one now
        if newer && let Some((number, part)) = self.page {
            let same = |a: &crate::data::Page, b: &crate::data::Page| a.path == b.path && a.folder == b.folder;
            let old = self.view.world.map.pages.get(number);
            self.page = old.and_then(|old| world.map.pages.iter().position(|p| same(p, old))).map(|n| (n, part.min(world.map.pages[n].parts.len().saturating_sub(1))));
        }
        self.view.stop();
        self.view.show(world, Rc::new(plan));
        self.view.set_problems(&self.checked);
        self.ready = true;
        self.keep();
        self.last = None;
        // whatever the mouse was on had numbers from the old map
        self.zones.clear();
        if matches!(self.down, Some(Down::Zone(_) | Down::Box { .. })) { self.down = None; }
        self.hide();
        self.fit();
        if first || (whole && chosen.is_none()) { self.view.camera = self.view.aim(None); }
        else {
            // the smallest one that's still there. It can have another scale now, and then you'd see it bigger or smaller
            if let Some((now, x, y, k)) = was.into_iter().find_map(|(key, x, y, k)| Some((self.view.plan.find(&key)?, x, y, k))) {
                let b = &self.view.plan.boxes[now];
                let (c, by) = (&mut self.view.camera, b.k / k);
                (c.x, c.y, c.zoom) = (b.x + (c.x - x) * by, b.y + (c.y - y) * by, c.zoom / by);
            }
            self.view.keep(false);
            self.view.selected = selected.and_then(|k| self.view.plan.find(&k));
        }
        let top = self.doc.slide.at;
        self.light();
        self.doc.slide.at = if first { 0.0 } else { top };
        if self.search.open {
            // the same words, in the new code
            match picking.map(|(p, key)| (p, self.view.plan.find(&key))) {
                Some((_, None)) => self.search.open = false,
                Some((Pick::To(_), Some(id))) => self.search.pick = Some(Pick::To(id)),
                Some((Pick::From(_), Some(id))) => self.search.pick = Some(Pick::From(id)),
                _ => {}
            }
            self.look();
        }
        // the notes or the code changed: same tour, new text
        if let Some(walk) = &mut self.walk {
            match self.view.world.map.tours.iter().find(|t| t.name == walk.name) { Some(tour) => walk.at = walk.at.min(tour.steps.len() - 1), None => self.end_walk(false) }
        }
    }

    // --- the mouse

    fn on_map(&self, x: f64, y: f64) -> Option<(f64, f64)> { let map = self.map_frame(); (self.ready && !self.search.open && map.has(x, y) && self.zones.at(x, y).is_none()).then_some((x - map.x, y - map.y)) }

    // a note is no reason not to zoom
    fn over_note(&self, x: f64, y: f64) -> Option<(f64, f64)> { let map = self.map_frame(); (!self.search.open && self.zones.at(x, y).is_some_and(|z| matches!(z.act, Act::Note(_) | Act::NoteOff(_) | Act::NoteInk(..) | Act::NoteSize(..)))).then_some((x - map.x, y - map.y)) }

    pub fn moved(&mut self, x: f64, y: f64) {
        let (before, map) = (self.mouse.replace((x, y)), self.map_frame());
        match &mut self.down {
            Some(Down::Map { x: px, y: py, moved, camera, .. }) => {
                let (dx, dy) = (x - *px, y - *py);
                if !*moved && dx.hypot(dy) < 4.0 { return }
                *moved = true;
                (self.view.camera.x, self.view.camera.y) = (camera.x - dx / self.view.camera.zoom, camera.y - dy / self.view.camera.zoom);
                self.view.keep(false);
                return;
            }
            Some(Down::Box { id, x: px, y: py, grab, moved }) => {
                if !*moved && (x - *px).hypot(y - *py) < 4.0 { return }
                *moved = true;
                let (id, grab, b) = (*id, *grab, &self.view.plan.boxes[*id]);
                let (mx, my) = self.view.to_map(x - map.x, y - map.y);
                let to = self.view.snap(id, mx - grab.0, my - grab.1);
                self.view.moving = Some((id, to.0 - b.x, to.1 - b.y));
                return;
            }
            Some(Down::Note { note, x: px, y: py, grab, moved }) => {
                if !*moved && (x - *px).hypot(y - *py) < 4.0 { return }
                let (note, grab, first) = (*note, *grab, !std::mem::replace(moved, true));
                if first && self.writing.is_none() { self.step(); }
                let (x, y) = (x - map.x - grab.0, y - map.y - grab.1);
                let ((mx, my), on) = (self.view.to_map(x, y), self.view.hit(x, y).at);
                if let Some(one) = self.kept.notes.get_mut(note) { let k = one.spot(&self.view.plan, note).k; one.stick(&self.view.plan, on, mx, my, k); }
                self.made();
                return;
            }
            Some(Down::Size { note, edge, from, high, off, x: px, y: py, moved }) => {
                if !*moved && (x - *px).hypot(y - *py) < 3.0 { return }
                let (note, (ex, ey), mut to, high, off, first) = (*note, *edge, *from, *high, *off, !std::mem::replace(moved, true));
                if first && self.writing.is_none() { self.step(); }
                let (mx, my) = self.view.to_map(x - map.x - off.0, y - map.y - off.1);
                match ex { -1 => to[0] = mx, 1 => to[2] = mx, _ => {} }
                match ey { -1 => to[1] = my, 1 => to[3] = my, _ => {} }
                // from now on this is the zoom where it's 100%: you see its text the way you'd write it here
                let zoom = self.view.camera.zoom;
                let wide = ((to[2] - to[0]) * zoom).clamp(LEAST.0, MOST_WIDE);
                let tall = if ey == 0 { high * zoom } else { ((to[3] - to[1]) * zoom).clamp(LEAST.1, 4000.0) };
                let left = if ex < 0 { to[2] - wide / zoom } else { to[0] };
                if let Some(one) = self.kept.notes.get_mut(note) {
                    let on = one.spot(&self.view.plan, note).on;
                    one.stick(&self.view.plan, on, left, to[1], 1.0 / zoom);
                    (one.wide, one.high) = (wide, tall);
                    if ey < 0 { self.hang = Some((note, to[3])); }
                }
                self.made();
                return;
            }
            Some(Down::Bar(what, last)) => { let (what, by) = (*what, y - *last); *last = y; self.slide(what).drag(by); return }
            _ => {}
        }
        if before != self.mouse { self.rest(true); }
    }
    pub fn busy(&self) -> bool { self.down.is_some() } // a button is down that was pressed in here
    pub fn left(&mut self) { self.mouse = None; self.rest(false); }

    fn slide(&mut self, what: Scroll) -> &mut crate::ui::Slide { match what { Scroll::Panel => &mut self.doc.slide, Scroll::Strip => &mut self.strip.slide, Scroll::Pins => &mut self.pins.slide, Scroll::Found => &mut self.search.slide } }

    // the mouse is here now: what does it rest on? true: on something else than before
    fn rest(&mut self, moved: bool) -> bool {
        let zone = self.mouse.and_then(|(x, y)| self.zones.at(x, y)).cloned();
        let (x, y) = self.mouse.unwrap_or_default();
        let changed = zone != self.zones.hot;
        if changed {
            // let go of the last one
            match self.zones.hot.as_ref().map_or(Point::None, |z| z.point) {
                Point::Tile(..) => self.point(None),
                Point::Card(_) | Point::Chip(_) => { self.point(None); self.view.trail = self.strip.light(None); }
                _ => {}
            }
            self.hide();
            self.zones.hot = zone.clone();
            if let Some(zone) = zone {
                match zone.point {
                    Point::Tile(tile, member) => self.point(Some((tile, member))),
                    Point::Code(tile, line) => self.due = Some((self.now + 220.0, Peek::Code { tile, line }, x, y)),
                    Point::Card(i) => {
                        self.view.trail = self.strip.light(Some(i));
                        let at = self.strip.beside(i, self.strip_frame());
                        self.rest_on(self.strip.card(i), at);
                    }
                    Point::Chip(id) => self.rest_on(Some(id), (zone.place.right(), zone.place.y)),
                    _ => {}
                }
                if !zone.tip.is_empty() && self.due.is_none() { self.due = Some((self.now + 600.0, Peek::Words(zone.tip), x, y)); }
            }
        }
        if moved && let Some(Point::Found(i)) = self.zones.hot.as_ref().map(|z| z.point) { self.search.chosen = i; }
        // what's under the mouse on the map
        let hit = self.mouse.and_then(|(x, y)| self.on_map(x, y)).map(|(x, y)| self.view.hit(x, y));
        if let Some(hit) = hit && hit != self.view.hover {
            self.view.hover = hit;
            self.hide();
            let link = self.view.link(&hit).copied();
            self.mark(link.map(|l| (l.to, l.member)).or_else(|| hit.member.and_then(|m| self.view.what(m))));
            if let Some(problem) = hit.problem.or_else(|| self.view.badges.iter().find(|b| Some(b.id) == hit.badge).and_then(|b| b.one)) {
                let words = self.view.problems[problem].problem.short().replace('`', "");
                self.due = Some((self.now + 220.0, Peek::Words(words), x, y));
            }
            else if let Some(l) = link { self.due = Some((self.now + 220.0, Peek::Code { tile: l.to, line: l.target }, x, y)); }
            else if let Some(tile) = hit.chip.and_then(|c| c.0).filter(|&id| self.view.plan.is_tile(id)).map(|id| self.view.plan.boxes[id].tile) { self.due = Some((self.now + 220.0, Peek::Code { tile, line: 0 }, x, y)); }
            else if let (Some(removed), Some(id)) = (hit.removed, hit.at) { self.peek = Some((Peek::Gone { tile: self.view.plan.boxes[id].tile, removed }, x, y)); }
            return true;
        }
        if hit.is_none() && self.zones.hot.as_ref().is_none_or(|z| matches!(z.point, Point::None | Point::Code(..) | Point::Found(_))) && self.view.hover != Hit::default() && self.strip.focus.is_none() { self.point(None); return true }
        changed
    }

    // where it is on the map at once, and a moment later its code
    fn rest_on(&mut self, id: Option<Id>, (right, top): (f64, f64)) {
        let Some((tile, member)) = id.and_then(|id| self.view.what(id)) else { return };
        self.point(Some((tile, None)));
        let line = member.map_or(0, |m| self.view.world.map.tiles[tile].members[m].from.0);
        self.due = Some((self.now + 450.0, Peek::Code { tile, line }, right + 8.0, top - 10.0));
    }

    pub fn pressed(&mut self, x: f64, y: f64, left: bool) {
        self.moved(x, y);
        self.hide();
        let map = self.map_frame();
        let zone = self.zones.at(x, y).cloned();
        let mine = zone.as_ref().and_then(|z| match z.act { Act::Note(n) | Act::NoteOff(n) | Act::NoteInk(n, _) | Act::NoteSize(n, _) => Some(n), _ => None });
        if let Some(w) = &self.writing {
            if mine != Some(w.note) { self.written(); return } // a click next to it: done
            if matches!(zone.as_ref().map(|z| &z.act), Some(Act::Note(_))) && w.over(x - map.x, y - map.y) { self.clicked = Some((x - map.x, y - map.y)); return }
        }
        if let Some(zone) = zone {
            if left {
                self.down = Some(match zone.act {
                    Act::Drag(what) => Down::Bar(what, y),
                    Act::Note(note) => {
                        let Some(spot) = self.kept.notes.get(note).map(|n| n.spot(&self.view.plan, note)) else { return };
                        let at = self.view.to_screen(spot.x, spot.y);
                        Down::Note { note, x, y, grab: (x - map.x - at.0, y - map.y - at.1), moved: false }
                    }
                    Act::NoteSize(note, edge) => {
                        let (Some(r), Some(one)) = (self.placed.get(&note).copied(), self.kept.notes.get(note)) else { return };
                        let ((left, top), (right, bottom), zoom) = (self.view.to_map(r.x, r.y), self.view.to_map(r.right(), r.bottom()), self.view.camera.zoom);
                        let side = |which: i8, low: f64, high: f64| if which < 0 { low } else { high };
                        // how high you made it, without what its text needs
                        let high = if r.w > one.wide * FAR * 0.99 { one.high * r.w / one.wide / zoom } else { 0.0 };
                        Down::Size { note, edge, from: [left, top, right, bottom], high, off: (x - map.x - side(edge.0, r.x, r.right()), y - map.y - side(edge.1, r.y, r.bottom())), x, y, moved: false }
                    }
                    _ => Down::Zone(zone),
                });
            }
            return;
        }
        if left && (self.moving || self.held.shift) && let Some((sx, sy)) = self.on_map(x, y) && let Some(id) = self.view.grab_at(sx, sy) {
            self.view.stop();
            let ((mx, my), b) = (self.view.to_map(sx, sy), &self.view.plan.boxes[id]);
            self.down = Some(Down::Box { id, x, y, grab: (mx - b.x, my - b.y), moved: false });
            return;
        }
        if self.on_map(x, y).is_some() { self.view.stop(); self.down = Some(Down::Map { x, y, moved: false, camera: self.view.camera, left }); }
    }

    pub fn released(&mut self, x: f64, y: f64) {
        match self.down.take() {
            Some(Down::Zone(zone)) => if self.zones.at(x, y).is_some_and(|z| z.act == zone.act) { self.act(zone.act); },
            Some(Down::Box { id, moved: true, .. }) => { if let Some((_, dx, dy)) = self.view.moving.take() { let b = &self.view.plan.boxes[id]; let to = (b.x + dx, b.y + dy); self.put(id, to.0, to.1); } }
            Some(Down::Note { note, moved: false, .. }) => self.act(Act::Note(note)),
            Some(Down::Note { .. } | Down::Size { .. }) => self.light(),
            Some(Down::Map { moved: false, left: true, .. } | Down::Box { .. }) => if let Some((x, y)) = self.on_map(x, y) { self.click_map(x, y); },
            _ => {}
        }
    }

    fn click_map(&mut self, x: f64, y: f64) {
        let hit = self.view.hit(x, y);
        if let Some(sign) = hit.sign { if let Some(to) = self.view.aim_sign(sign) { self.remember(); self.view.fly(to, self.now); } return }
        if let Some(id) = hit.badge {
            // the only one in there? Then that's what you mean. Or else the box, with all of them on the right
            return match self.view.badges.iter().find(|b| b.id == id).and_then(|b| b.one) { Some(one) => self.look_at(one), None => self.select(Some(id), None) }
        }
        if let Some((to, _)) = hit.chip { if to.is_some() { self.go_box(to); } return }
        if let Some(l) = self.view.link(&hit).copied() { return self.go(l.to, Some(l.target), l.member) }
        if let Some((from, to)) = hit.arrow {
            // the end of an arrow: a line of code stands for its function
            let key = |end| match end { crate::view::End::Box(id) | crate::view::End::Line(id, _) => self.view.plan.key(id).to_string() };
            let mode = Mode::between(Ask::Arrow, &key(from), &key(to));
            return self.set_mode(Some(mode));
        }
        match (hit.member, hit.at) {
            (Some(member), _) => self.select(Some(member), None),
            (_, None) => self.select(None, None),
            // the first click only selects it, and the map stays where it is. The next one goes there, unless you're already reading it
            (_, Some(id)) if self.view.selected == Some(id) && !(self.view.plan.is_tile(id) && self.view.openness(id) > 0.9) => self.go_box(Some(id)),
            (_, id) => self.select(id, None),
        }
    }

    // `dy`: how many pixels a text would move up. A touchpad can go sideways too
    pub fn wheel(&mut self, x: f64, y: f64, mut dx: f64, mut dy: f64, held: Held) {
        self.mouse = Some((x, y));
        if held.shift && dx == 0.0 { (dx, dy) = (dy, 0.0); }
        let over = |r: Rect| r.has(x, y);
        if self.search.open { self.search.slide.by(dy); }
        else if over(self.panel_frame()) { let frame = self.doc_frame(); if dx.abs() > dy.abs() { self.doc.move_across(frame, y, dx); } else { self.doc.slide.by(dy); } }
        else if over(self.strip_frame()) { self.strip.slide.by(dy); }
        else if over(self.pins_frame()) { if dx.abs() > dy.abs() { self.pins.move_across(x, y, dx); } else { self.pins.slide.by(dy); } }
        else if let Some((sx, sy)) = self.on_map(x, y).or_else(|| self.over_note(x, y)) {
            self.view.stop();
            self.view.zoom_at(sx, sy, (-dy.clamp(-240.0, 240.0) * 0.0018).exp());
            if matches!(self.down, Some(Down::Box { .. } | Down::Note { .. } | Down::Size { moved: true, .. })) { self.moved(x, y); } // what's in your hand stays there
        }
        self.hide();
    }
    pub fn pinch(&mut self, by: f64) { if let Some((x, y)) = self.mouse.and_then(|(x, y)| self.on_map(x, y)) { self.hide(); self.view.stop(); self.view.zoom_at(x, y, (1.0 + by).clamp(0.5, 2.0)); } }
    pub fn side_button(&mut self, back: bool) { if self.ready && !self.search.open { self.travel(back); } }

    // --- keys

    pub fn key(&mut self, key: Press, held: Held) {
        if key == Press::F11 { self.wishes.push(Wish::Whole); return }
        if key == Press::F5 { return self.act(Act::Again) }
        if key == Press::F8 && self.ready && !self.search.open && self.writing.is_none() { return self.next_problem(!held.shift) }
        if self.search.open { return self.key_in_search(key, held) }
        if self.writing.is_some() { return self.key_in_note(key, held) }
        if held.ctrl && self.ready { match key { Press::Char('z') => return self.undo(!held.shift), Press::Char('y') => return self.undo(false), Press::Char('s') => return self.act(Act::Save), _ => {} } }
        if key == Press::Escape && matches!(self.down, Some(Down::Box { .. })) { (self.down, self.view.moving) = (None, None); return } // it stays where it was
        if key == Press::Char('/') || (key == Press::Char('k') && held.ctrl) { return self.act(Act::Search) }
        if held.ctrl || !self.ready { return }
        let walking = self.walk.is_some() && !held.alt;
        match key {
            Press::Right | Press::Char(' ') if walking => return self.walk_on(true),
            Press::Left if walking => return self.walk_on(false),
            Press::Escape if walking => return self.end_walk(true),
            Press::Down | Press::Up if self.strip.open && !held.alt => {
                if let Some(card) = self.strip.step(key == Press::Down) { self.point_card(card); }
                return;
            }
            Press::Char(' ') if self.mode.as_ref().is_some_and(|m| m.ask == Ask::Read) && !held.alt => return self.read_on(),
            Press::Enter if self.strip.open && !held.alt => { if let Some(card) = self.strip.focus { self.act(Act::Card(card)); } return }
            _ => {}
        }
        let selected = self.view.selected;
        let what = selected.and_then(|id| self.view.what(id));
        let runs = selected.and_then(|id| self.view.start_of(id)).is_some();
        match key {
            Press::Backspace => self.travel(!held.shift),
            Press::Left if held.alt => self.travel(true),
            Press::Right if held.alt => self.travel(false),
            _ if held.alt => {}
            Press::Char('f') | Press::Home => self.go_box(None),
            Press::Char('t') => self.switch_tests(),
            Press::Char('m') => self.act(Act::Moving),
            Press::Char('n') => { let at = self.mouse.and_then(|(x, y)| self.on_map(x, y)); if let Some(at) = at { self.new_note(at); } else { self.act(Act::NewNote); } }
            Press::Escape if self.moving && self.mode.is_none() && self.view.selected.is_none() => self.moving = false,
            Press::Char('p') => if let Some((tile, _)) = what { self.pin(tile); },
            Press::Char('e') => if let Some((tile, member)) = what { let line = self.view.target.unwrap_or_else(|| member.map_or(0, |m| self.view.world.map.tiles[tile].members[m].from.0)); self.open(tile, line); },
            Press::Char('c') if !self.view.changed().is_empty() => self.set_mode(Some(Mode::new(Ask::Read))),
            Press::Char('r') => if let Some(tile) = self.strip.focus.and_then(|c| self.strip.page(c)).or(what.map(|w| w.0)) { self.read(tile); },
            Press::Char('u') if what.is_some() => self.set_mode(Some(Mode::new(Ask::Up))),
            Press::Char('d') if runs => self.set_mode(Some(Mode::new(Ask::Down))),
            Press::Char('d') => if let Some((tile, None)) = what { let tile = &self.view.world.map.tiles[tile]; if !tile.members.is_empty() && tile.kind != crate::data::Kind::Trait { self.set_mode(Some(Mode::new(Ask::Holds))); } },
            Press::Char('w') if runs => if let Some(id) = selected { self.ask_way(id, false); },
            Press::Escape => { self.hide(); if self.mode.is_some() { self.set_mode(None); } else { self.select(None, None); } }
            Press::PageDown => self.doc.slide.by(self.h * 0.8),
            Press::PageUp => self.doc.slide.by(-self.h * 0.8),
            _ => {}
        }
    }

    fn key_in_search(&mut self, key: Press, held: Held) {
        let (before, end) = (self.search.typed(), self.search.line.text.len());
        match key {
            Press::Escape => self.search.open = false,
            Press::Down | Press::Up => self.search.step(key == Press::Down),
            Press::Enter => self.choose(self.search.chosen),
            Press::Backspace => self.search.line.erase(held.ctrl || held.alt),
            Press::Delete => self.search.line.delete(),
            Press::Left => self.search.line.move_to(if self.search.line.all { 0 } else { self.search.line.cursor.saturating_sub(1) }),
            Press::Right => self.search.line.move_to(if self.search.line.all { end } else { self.search.line.cursor + 1 }),
            Press::Home => self.search.line.move_to(0),
            Press::End => self.search.line.move_to(end),
            Press::Char('a') if held.ctrl => self.search.line.all = end > 0,
            Press::Char('v') if held.ctrl => self.wishes.push(Wish::Paste),
            Press::Char('c') if held.ctrl && end > 0 => self.wishes.push(Wish::Copy(before.clone())),
            _ => {}
        }
        if self.search.open && self.search.typed() != before { self.look(); }
    }

    // --- drawing. true: draw again, something still moves

    pub fn paint(&mut self, p: &mut Painter, now: f64) -> bool {
        self.now = now;
        self.catch_up();
        self.fit();
        if let Some((when, ..)) = self.due && now >= when && let Some((_, peek, x, y)) = self.due.take() { self.peek = Some((peek, x, y)); }
        let mut zones = std::mem::take(&mut self.zones);
        zones.all.clear();
        let map = self.map_frame();
        let can = self.down.is_none() && (self.moving || self.held.shift) && self.writing.is_none();
        self.view.grab = match &self.down { Some(Down::Box { id, .. }) => Some(*id), _ => self.mouse.filter(|_| can).and_then(|(x, y)| self.on_map(x, y)).and_then(|(x, y)| self.view.grab_at(x, y)) };
        let mut more = p.inside(map, |p| {
            p.shift = (map.x, map.y);
            let more = self.view.paint(p, now);
            self.draw_notes(p, &mut zones);
            p.shift = (0.0, 0.0);
            more
        });
        p.layer = 5;
        if !self.ready && self.trouble.is_none() {
            let words = p.cut(Font::Ui, 14.0, map.w - 40.0, &self.state.0);
            p.squeezed(map.x + map.w / 2.0, map.y + map.h / 2.0, crate::paint::Side::Middle, Font::Ui, 14.0, map.w, if self.state.1 { GONE } else { DIM }, &words);
        }

        let (steps, pins, side) = (self.strip_frame(), self.pins_frame(), self.panel_frame());
        zones.block(p, side);
        p.fill(side, 0.0, PANEL);
        p.fill(rect(side.x, side.y, 1.0, side.h), 0.0, EDGE);
        let page = self.doc_frame();
        self.doc.draw(p, &mut zones, page);
        self.draw_leaves(p, &mut zones, side);
        if pins.w > 0.0 { self.pins.draw(p, &mut zones, &self.view, pins); }
        if self.strip.open {
            let mut strip = std::mem::take(&mut self.strip);
            strip.draw(p, &mut zones, &self.view, &self.panel(&|_| false), steps);
            self.strip = strip;
        }
        self.draw_header(p, &mut zones);
        self.warn(p, &mut zones, map);
        if let Some(walk) = &self.walk && let Some(tour) = self.view.world.map.tours.iter().find(|t| t.name == walk.name) { draw_tour(p, &mut zones, tour, walk.at, map); }

        p.layer = 6;
        if self.search.open { self.caret = self.search.draw(p, &mut zones, self.w, self.h); }
        p.layer = 7;
        if let Some((peek, x, y)) = &self.peek { draw_peek(p, &self.view.world, self.view.char_width, peek, *x, *y, (self.w, self.h)); }
        self.zones = zones;
        // things moved under the mouse
        if self.down.is_none() { more |= self.rest(false); }
        self.tend(now);
        more
    }

    fn draw_notes(&mut self, p: &mut Painter, zones: &mut Zones) {
        if !self.ready { return }
        p.layer = 4;
        if let (Some(at), Some(w)) = (self.clicked.take(), &mut self.writing) { w.click(at, &mut |s| p.wide(Font::Ui, 1.0, s)); }
        let last = self.writing.as_ref().map(|w| w.note);
        self.placed.clear();
        if let Some((number, bottom)) = self.hang.take() && let Some(note) = self.kept.notes.get_mut(number) {
            let spot = note.spot(&self.view.plan, number);
            if let Some(b) = spot.on.map(|id| &self.view.plan.boxes[id]) { note.y = (bottom - tall(p, note) * spot.k - b.y) / b.k; self.made(); }
        }
        // the one you're writing is on top
        for number in (0..self.kept.notes.len()).filter(|&n| Some(n) != last).chain(last) {
            let Some(note) = self.kept.notes.get(number) else { continue };
            let spot = note.spot(&self.view.plan, number);
            // on the box you're dragging? Then it's above that one
            p.layer = if self.view.moving.zip(spot.on).is_some_and(|(m, on)| self.view.plan.up(on).any(|u| u == m.0)) { 5 } else { 4 };
            let mut at = self.view.to_screen(spot.x, spot.y);
            // it moves along with its box, also while you drag that
            if let Some(id) = spot.on { let (r, b) = (self.view.rect(id), &self.view.plan.boxes[id]); let still = self.view.to_screen(b.x, b.y); at = (at.0 + r.x - still.0, at.1 + r.y - still.1); }
            let writing = self.writing.as_mut().filter(|w| w.note == number);
            if let Some(it) = draw(p, zones, note, number, at, (spot.k * self.view.camera.zoom).min(BIGGEST), writing) {
                self.placed.insert(number, it.place);
                if let Some(caret) = it.caret { self.caret = caret; }
            }
        }
    }

    fn is_type(&self) -> bool { self.view.selected.and_then(|id| self.view.what(id)).is_some_and(|w| self.view.world.map.tiles[w.0].kind.is_type()) }

    fn draw_leaves(&self, p: &mut Painter, zones: &mut Zones, side: Rect) {
        if !self.ready { return }
        let bar = rect(side.x + 1.0, side.y, side.w - 1.0, LEAVES);
        p.fill(bar, 0.0, color(0x101010));
        p.fill(rect(bar.x, bar.bottom() - 1.0, bar.w, 1.0), 0.0, EDGE);
        let (now, changed) = (self.leaf(), self.view.changed().len());
        let errors = self.checked.list.iter().filter(|p| p.level == Level::Error).count();
        let here = if self.view.about.is_some() { "Problem" } else if self.mode.is_some() { "Answer" } else { match self.view.selected.map(|id| self.view.plan.boxes[id].what) {
            None => "", Some(What::Folder) => "Folder", Some(What::File) => "File", Some(What::Member) => "Member", Some(What::Tile) if self.view.start_of(self.view.selected.unwrap_or(0)).is_some() => "Function", Some(What::Tile) if self.is_type() => "Type", Some(What::Tile) => "Code", Some(_) => "Type",
        } };
        let numbered = |name: &str, n: usize| if n > 0 { format!("{name} {n}") } else { name.into() };
        let all = [(Leaf::Here, here.to_string()), (Leaf::Project, "Project".into()), (Leaf::Problems, numbered("Problems", errors)), (Leaf::Changes, numbered("Changes", changed)), (Leaf::Notes, numbered("Notes", self.kept.notes.len())), (Leaf::Help, "Help".into())];
        let long: Vec<f64> = all.iter().map(|(_, name)| if name.is_empty() { 0.0 } else { p.wide(Font::UiMedium, 12.5, name) }).collect();
        let many = long.iter().filter(|w| **w > 0.0).count() as f64;
        // many of them, with long numbers: a bit smaller
        let part = ((bar.w - 16.0 - many * 5.0) / long.iter().sum::<f64>().max(1.0)).min(1.0);
        let long: Vec<f64> = long.into_iter().map(|w| w * part).collect();
        let gap = ((bar.w - 16.0 - long.iter().sum::<f64>()) / many.max(1.0)).clamp(4.0, 22.0);
        let mut x = bar.x + 8.0;
        for ((leaf, name), wide) in all.into_iter().zip(long) {
            if name.is_empty() { continue }
            let r = rect(x, bar.y, wide + gap, bar.h);
            let hot = zones.add(p, r, Act::Leaf(leaf), Point::None, "");
            let on = leaf == now;
            if on { p.fill(rect(r.x + gap / 2.0 - 3.0, r.bottom() - 3.0, wide + 6.0, 3.0), 1.5, ACCENT); }
            p.text(x + gap / 2.0, bar.y + bar.h / 2.0, Font::UiMedium, 12.5 * part, if on { crate::ui::BRIGHT } else if leaf == Leaf::Problems && errors > 0 { GONE } else if hot { TEXT } else { DIM }, &name);
            x += wide + gap;
        }
    }

    // also when nobody sees it
    pub fn tend(&mut self, now: f64) {
        self.now = now;
        self.catch_up();
        if self.until.is_some_and(|t| now >= t) { (self.until, self.state) = (None, Default::default()); }
        if self.dirty.is_some_and(|since| now > since + 1500.0) { self.save(); }
    }

    // One line on top of the map: there's something in the code that can't be read yet, like when you're in the middle of typing it.
    // A click goes there
    fn late(&self, p: &mut Painter, zones: &mut Zones, map: Rect) {
        let all = &self.view.world.map;
        let mut late = all.files.iter().enumerate().filter_map(|(n, f)| Some((n, f, f.late.as_ref()?)));
        let Some((number, file, one)) = late.next() else { return };
        let more = late.count();
        let more = if more > 0 { format!(" And {} more", crate::data::count(more, "file")) } else { String::new() };
        let words = p.cut(Font::Ui, 13.0, (map.w - 80.0).max(0.0), &format!("{}, line {}: {}.{more}", file.name, one.line, one.why));
        if words.is_empty() { return }
        let r = rect(map.x + (map.w - p.wide(Font::Ui, 13.0, &words) - 46.0) / 2.0, map.y + 12.0, p.wide(Font::Ui, 13.0, &words) + 46.0, 30.0);
        let tile = all.tiles.iter().enumerate().find_map(|(n, t)| self.view.plan.tiles[n].filter(|_| t.file == number && t.late));
        let act = tile.map_or(Act::None, |b| Act::Box(Some(b)));
        let hot = zones.add(p, r, act.clone(), Point::None, "This can’t be read yet, so that piece is still how it was before. Everything else is new");
        p.shadow(r, 8.0, 14.0, color(0).part(0.6));
        p.fill(r, 8.0, if hot && act != Act::None { crate::ui::HOVER } else { crate::ui::RAISED });
        p.border(r, 8.0, 1.0, GONE.part(0.7));
        p.dot(r.x + 17.0, r.y + 15.0, 3.5, GONE);
        p.text(r.x + 30.0, r.y + 15.0, Font::Ui, 13.0, TEXT, &words);
    }

    // on top of the map: it can't be read
    fn warn(&self, p: &mut Painter, zones: &mut Zones, map: Rect) {
        if self.reading { return }
        if self.trouble.is_none() { return self.late(p, zones, map) }
        let (head, ink) = (if self.ready { "It can’t be read right now. This is the map from before." } else { "Strata can’t read this project." }, GONE);
        let button = "Try again";
        let wide = 560.0f64.min(map.w - 24.0).max(0.0);
        let mut why = self.trouble.as_ref().map(|why| flow(p, &[dim(why)], wide - 36.0)).unwrap_or_default();
        why.truncate(12);
        let high = 72.0 + if why.is_empty() { 0.0 } else { why.len() as f64 * 19.0 + 8.0 };
        let y = if self.ready { map.y + 14.0 } else { (map.y + map.h * 0.42 - high / 2.0).max(map.y + 14.0) };
        let r = rect(map.x + (map.w - wide) / 2.0, y, wide, high);
        p.shadow(rect(r.x, r.y + 6.0, r.w, r.h), 9.0, 24.0, color(0).part(0.7));
        let hot = zones.add(p, r, Act::Again, Point::None, "");
        p.fill(r, 9.0, if hot { crate::ui::HOVER } else { crate::ui::RAISED });
        p.border(r, 9.0, 1.5, ink);
        let middle = r.x + r.w / 2.0;
        p.squeezed(middle, r.y + 23.0, crate::paint::Side::Middle, Font::UiBold, 13.5, r.w - 24.0, ink, head);
        write(p, &why, r.x + 18.0, r.y + 38.0, 19.0);
        p.squeezed(middle, r.bottom() - 23.0, crate::paint::Side::Middle, Font::Ui, 13.5, r.w - 24.0, ACCENT, button);
    }

    fn draw_header(&mut self, p: &mut Painter, zones: &mut Zones) {
        let bar = rect(0.0, 0.0, self.w, HEADER);
        zones.block(p, bar);
        p.fill(bar, 0.0, PANEL);
        p.fill(rect(0.0, HEADER - 1.0, self.w, 1.0), 0.0, EDGE);
        let middle = 19.5;
        let mut x = 10.0;
        for (sign, act, tip, can) in [("←", Act::Back, "Back (Backspace)", !self.history.is_empty()), ("→", Act::Forward, "Forward (Shift + Backspace)", !self.ahead.is_empty())] {
            x += button(p, zones, x, middle, sign, 7.0, if can { TEXT } else { TEXT.part(0.35) }, None, if can { act } else { Act::None }, tip) + 4.0;
        }
        x += button(p, zones, x, middle, "Whole map", 9.0, TEXT, None, Act::Box(None), "The whole map (F)") + 4.0;

        // from the right
        let mut right = self.w - 10.0;
        let wide = p.wide(Font::Ui, 13.0, "Search") + 18.0 + 24.0;
        right -= wide;
        let r = rect(right, middle - 13.75, wide, 27.5);
        if zones.add(p, r, Act::Search, Point::None, "") { p.fill(r, 5.0, crate::ui::HOVER); }
        p.text(right + 9.0, middle, Font::Ui, 13.0, TEXT, "Search");
        key_cap(p, r.right() - 7.0, middle, "/");
        let wide = p.wide(Font::Ui, 13.0, "Note") + 18.0;
        right -= wide + 4.0;
        button(p, zones, right, middle, "Note", 9.0, TEXT, None, Act::NewNote, "A sticky note on the map (N)");
        if self.pending {
            let wide = p.wide(Font::Ui, 13.0, "Save") + 22.0;
            right -= wide + 6.0;
            let r = rect(right, middle - 12.5, wide, 25.0);
            let over = zones.add(p, r, Act::Save, Point::None, "You made something since you last saved this project (Ctrl S)");
            p.fill(r, 5.0, if over { color(0xA5C4F8) } else { ACCENT });
            p.text(right + 11.0, middle, Font::Ui, 13.0, DARK, "Save");
        }
        if !self.steps.is_empty() {
            right -= p.wide(Font::Ui, 13.0, "Undo") + 22.0;
            button(p, zones, right, middle, "Undo", 9.0, TEXT, None, Act::Undo(true), "Undo what you did to a box or a note (Ctrl Z)");
        }
        for (name, act, tip, on) in [("Tests", Act::Tests, "Show the tests, benchmarks and examples too (T)", self.tests), ("Move boxes", Act::Moving, "Drag boxes instead of the map (M). Or hold Shift while you drag", self.moving)] {
        let wide = p.wide(Font::Ui, 13.0, name) + 18.0 + 19.0;
        right -= wide + 4.0;
        let r = rect(right, middle - 13.75, wide, 27.5);
        let over = zones.add(p, r, act, Point::None, tip);
        let tick = rect(right + 9.0, middle - 6.5, 13.0, 13.0);
        if on {
            p.fill(tick, 2.5, ACCENT);
            p.path(&[(tick.x + 3.0, tick.y + 6.8), (tick.x + 5.4, tick.y + 9.2), (tick.x + 10.0, tick.y + 3.8)], 1.8, DARK, None);
        } else { p.fill(tick, 2.5, color(0x2B2B2B)); p.edge(tick, 2.5, color(if over { 0x9B9B9B } else { 0x757575 })); }
        p.text(right + 28.0, middle, Font::Ui, 13.0, TEXT, name);
        }

        let slow = self.updating.is_some_and(|t| self.now > t + SLOW);
        if self.ready && (slow || !self.state.0.is_empty()) {
            let words = p.cut(Font::Ui, 13.0, self.w * 0.45, if self.state.0.is_empty() { "Catching up…" } else { &self.state.0 });
            let wide = p.wide(Font::Ui, 13.0, &words);
            right -= wide + 14.0;
            p.text(right, middle, Font::Ui, 13.0, if self.state.1 { GONE } else { DIM }, &words);
            if self.state.1 { zones.add(p, rect(right, 6.0, wide, 27.0), Act::None, Point::None, &self.state.0); }
        }
        if !self.ready { return }
        // the path: what's selected, if you can see it. Or else what's in the middle
        x += 8.0;
        for (i, id) in self.crumbs().into_iter().enumerate() {
            let name = self.view.plan.boxes[id].name.clone();
            if x + p.wide(Font::Ui, 13.0, &name) + 24.0 > right { break }
            if i > 0 { x += p.text(x, middle, Font::Ui, 13.0, color(0x5E5E5E), "/"); }
            x += button(p, zones, x, middle, &name, 6.0, TEXT, None, Act::Box(Some(id)), "");
        }
    }

    pub fn crumbs(&self) -> Vec<Id> {
        let (view, plan) = (&self.view, &self.view.plan);
        let mut at = view.selected.filter(|&id| { let r = view.rect(id); self.mode.is_some() || !(r.x > view.w || r.y > view.h || r.right() < 0.0 || r.bottom() < 0.0) });
        if at.is_none() { at = view.hit(view.w / 2.0, view.h / 2.0).at.filter(|&id| plan.boxes[id].what != What::Folder || view.openness(id) >= 0.5); } // far out: you see everything
        let mut list: Vec<Id> = Vec::new();
        for id in at.into_iter().flat_map(|id| plan.up(id)) {
            let b = &plan.boxes[id];
            if b.what == What::Block || (b.what == What::Type && list.last().is_some_and(|&l| plan.boxes[l].name == b.name)) { continue }
            list.push(id);
        }
        list.reverse();
        list
    }

    // when something has to happen, even if nobody touches anything
    pub fn next(&self) -> Option<f64> { [self.due.as_ref().map(|d| d.0), self.dirty.map(|d| d + 1550.0), self.until, self.updating.map(|t| t + SLOW + 1.0).filter(|&t| t > self.now)].into_iter().flatten().reduce(f64::min) }

    // Writes down how everything is, and what you didn't save yet as a draft. false: it couldn't, and it tries again in a moment
    pub fn save(&mut self) -> bool {
        if self.dirty.take().is_none() { return true }
        let mut out = self.kept.clone();
        if self.pending { out.draft = Some(self.work()); }
        let saved = self.saved.clone();
        (out.code.own, out.tests.own, out.notes) = (saved.code, saved.tests, saved.notes);
        let (Some(file), Ok(text)) = (&self.file, serde_json::to_string(&out)) else { return true };
        let Err(why) = crate::places::keep(file, &text) else { return true };
        let words = format!("Can’t save: {why}");
        self.dirty = Some(self.now + 8000.0);
        self.say(words, true);
        false
    }

    pub fn cursor(&self) -> Cursor {
        if let Some(Down::Map { moved: true, .. } | Down::Box { moved: true, .. } | Down::Note { moved: true, .. }) = self.down { return Cursor::Grabbing }
        let Some((x, y)) = self.mouse else { return Cursor::Arrow };
        if let Some(Down::Size { edge, .. }) = self.down { return Cursor::Size(edge) }
        if self.down.is_none() && let Some(Act::NoteSize(_, edge)) = self.zones.at(x, y).map(|z| &z.act) { return Cursor::Size(*edge) }
        if matches!(self.zones.at(x, y).map(|z| &z.act), Some(Act::Note(_))) { let map = self.map_frame(); return if self.writing.as_ref().is_some_and(|w| w.over(x - map.x, y - map.y)) { Cursor::Text } else { Cursor::Grab } }
        if self.view.grab.is_some() { return Cursor::Grab }
        if let Some(zone) = self.zones.at(x, y) { return if self.search.open && zone.act == Act::None { Cursor::Text } else if matches!(zone.act, Act::None | Act::CloseSearch | Act::Drag(_)) { Cursor::Arrow } else { Cursor::Hand } }
        if self.on_map(x, y).is_none() { return Cursor::Arrow }
        let hover = &self.view.hover;
        if hover.at.is_some() || hover.arrow.is_some() || hover.chip.is_some_and(|c| c.0.is_some()) { Cursor::Hand } else { Cursor::Grab }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Map;

    fn place(name: &str) -> PathBuf { std::env::temp_dir().join(format!("strata-{name}-{}", std::process::id())).join("shop.json") }

    #[test]
    fn what_you_made_comes_back() {
        let file = place("kept");
        let mut app = App::new(8.0, Some(file.clone()));
        app.kept.notes.push(Note { text: "ask about the cart\nă".into(), wide: WIDE, k: 1.0, ..Note::default() });
        app.kept.folds.insert("Calls".into(), false);
        app.made();
        assert!(app.pending && app.save());
        // you didn't save, and it stopped: it's back, and still not saved
        let mut again = App::new(8.0, Some(file.clone()));
        assert!(again.pending && again.kept.notes == app.kept.notes && again.kept.folds == app.kept.folds);
        assert!(again.commit() && !again.pending);
        let mut saved = App::new(8.0, Some(file.clone()));
        assert!(!saved.pending && saved.kept.notes == app.kept.notes);
        // something else, and not that after all
        saved.kept.notes[0].text = "never mind".into();
        saved.made();
        assert!(saved.pending && saved.save());
        saved.forget();
        assert!(!saved.pending && saved.save());
        let last = App::new(8.0, Some(file.clone()));
        assert!(!last.pending && last.kept.notes == app.kept.notes);
        // an older file has no notes in it
        std::fs::write(&file, r#"{"read":[5]}"#).unwrap();
        let old = App::new(8.0, Some(file.clone()));
        assert!(old.kept.notes.is_empty() && old.kept.read == [5]);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn a_file_it_cant_read_isnt_lost() {
        let file = place("broken");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "{\"notes\": my hand slipped").unwrap();
        let mut app = App::new(8.0, Some(file.clone()));
        app.keep();
        assert!(app.save());
        assert_eq!(std::fs::read_to_string(file.with_extension("broken.json")).unwrap(), "{\"notes\": my hand slipped");
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn no_room_to_save_and_it_says_so() {
        let file = place("full");
        let folder = file.parent().unwrap().to_path_buf();
        std::fs::write(&folder, "a file, where the folder has to be").unwrap();
        let mut app = App::new(8.0, Some(file));
        app.kept.notes.push(Note { text: "x".into(), wide: WIDE, k: 1.0, ..Note::default() });
        app.made();
        assert!(!app.commit());
        assert!(app.state.1 && app.dirty.is_some() && app.pending); // it tries again, and it still isn't saved
        let _ = std::fs::remove_file(folder);
    }

    // a shop with some folders, and functions with so many lines
    fn shop(lines: &[usize]) -> Box<World> {
        let mut map = Map::default();
        for (n, &many) in lines.iter().enumerate() {
            map.folders.insert(format!("shelf{n}"), String::new());
            map.files.push(crate::data::File { path: format!("src/shelf{n}/a.rs"), folder: format!("shelf{n}"), name: "a.rs".into(), note: String::new(), late: None });
            let mut tile = crate::data::tests::tile(&format!("fn sell{n}() {{\n{}}}", "    cart();\n".repeat(many)), None);
            (tile.file, tile.name) = (n, format!("sell{n}"));
            map.tiles.push(tile);
        }
        Box::new(World::new(map.checked()))
    }

    #[test]
    fn a_new_map_doesnt_move_what_you_look_at() {
        let mut app = App::new(8.0, None);
        app.resize(1600.0, 900.0);
        app.news(News::Ready(shop(&[5, 5, 5, 5])));
        let id = app.view.plan.tiles[2].unwrap();
        (app.view.selected, app.view.camera) = (Some(id), app.view.aim(Some(id)));
        let before = app.view.rect(id);
        // everything around it grows
        app.news(News::Updating);
        app.news(News::Ready(shop(&[90, 5, 5, 60, 40])));
        let id = app.view.plan.tiles[2].unwrap();
        let after = app.view.rect(id);
        assert_eq!(app.view.selected, Some(id));
        for (a, b) in [(before.x, after.x), (before.y, after.y), (before.w, after.w), (before.h, after.h)] { assert!((a - b).abs() < 0.5, "{before:?} {after:?}"); }
        assert!(app.updating.is_none() && !app.pending);
        // you saw all of it? Then you still do
        (app.view.selected, app.view.camera) = (None, app.view.aim(None));
        app.news(News::Ready(shop(&[5, 5])));
        assert!(app.sees_all());
    }

    #[test]
    fn a_new_map_waits_until_you_let_go() {
        let mut app = App::new(8.0, None);
        app.resize(1600.0, 900.0);
        app.news(News::Ready(shop(&[5, 5])));
        let map = app.map_frame();
        app.pressed(map.x + 5.0, map.bottom() - 5.0, true);
        assert!(app.busy());
        app.news(News::Ready(shop(&[5, 5, 5])));
        app.news(News::Ready(shop(&[5, 5, 5, 5]))); // only the last one counts
        assert_eq!(app.view.world.map.tiles.len(), 2);
        app.released(map.x + 5.0, map.bottom() - 5.0);
        app.tend(10.0);
        assert_eq!(app.view.world.map.tiles.len(), 4);
        // it can't be read: the map stays, and it says why. Fine again: that's gone
        app.news(News::Problem("Cargo.toml: no".into()));
        assert!(app.trouble.is_some() && app.view.world.map.tiles.len() == 4);
        app.news(News::Ready(shop(&[5])));
        assert!(app.trouble.is_none() && app.waiting.is_none());
    }
}
