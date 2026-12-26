use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use indexmap::IndexMap;

use crate::code::{kind_color, member_color};
use crate::data::{Kind, Link};
use crate::fonts::Font;
use crate::layout::{letters, Id, Plan, Section, What, FONT, LINE, PAD, TOP};
use crate::paint::{color, curve, on_curve, rect, Color, Painter, Point, Rect, Side};
use crate::ui::ACCENT;
use crate::marks::{Badge, Found, Mark};
use crate::world::World;

pub const COLORS: [Color; 9] = [color(0xA9A9A9), color(0xC586A8), color(0xC9B27C), color(0x8A8A8A), color(0x8CB4F5), color(0x7ACEB0), color(0xEE94C2), color(0xC5D86D), color(0xF09A6C)];
pub const OUT: Color = color(0x8CB4F5);
pub const IN: Color = color(0xF09A6C);
pub const FRESH: Color = color(0xE8C547);
pub const GONE: Color = color(0xEC7070);
const GRAY: f64 = 0.45; // how much is left of code that's switched off
pub const WHITE: Color = color(0xF0F0F0);
pub const GREY: Color = color(0x8C8C8C);

// each step inside is clearly lighter, and code is dark again. Every box has a line around it, and a file and a type a bar with their name
const GROUND: Color = color(0x090909);
const DOTS: Color = color(0x333333);
const GRID: f64 = 26.0; // this far from each other, up to twice that
const FOLDER: (u32, u32) = (0x191919, 0x5E5E5E);
const FILE: (u32, u32) = (0x272727, 0x747474);
const TYPE: (u32, u32) = (0x353535, 0x686868);
const CODE: (u32, u32) = (0x0F0F0F, 0x505050);
const MEMBERS: u32 = 0x353A20;
const FUNCTIONS: u32 = 0x202C40;
const AROUND: Color = color(0xACACAC); // what's around the box you point at
const BESIDE: Color = color(0x8E8E8E); // and what's next to it

const FADE: f64 = 140.0; // milliseconds
const ASIDE_TIME: f64 = 200.0; // to make room for a box you moved
const READABLE: f64 = 9.5; // pixels. Smaller code is worse than none: you try to read it anyway
const ASIDE: f64 = 0.5; // how much is left of a name that has nothing to do with it

// what's drawn on top of what
const BOXES: usize = 0;
const ARROWS: usize = 1;
const COVER: usize = 2; // arrows never cross text
const OVER: usize = 3;
const NAMES: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera { pub x: f64, pub y: f64, pub zoom: f64 } // the middle of the view, on the map

// where an arrow starts or ends: a box, or a line of a tile
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End { Box(Id), Line(Id, usize) }

#[derive(Clone, Copy)]
pub struct Line { pub from: End, pub to: End, pub out: bool, pub step: usize, pub dash: bool }

// `on`: what it's drawn on, and it goes behind everything in there
struct Drawn { points: [Point; 4], from: End, to: End, on: On, faint: bool }
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum On { Ground, Folder, All }

// Of the lines you can see, the first ones are clear, and then it's less and less
const CLEAR: f64 = 10.0;
const FAINT: f64 = 30.0;
const LEAST: f64 = 0.12;
fn share(place: f64) -> f64 { (1.0 - (place - CLEAR) / (FAINT - CLEAR)).clamp(LEAST, 1.0) }

// Lines (from, to, how often) in the order you should notice them: what's used most first, and then the short ones, because
// a long line crosses more
fn ranked(plan: &Plan, lines: impl Iterator<Item = (usize, Id, Id, usize)>) -> Vec<Ranked> {
    let middle = |id: Id| { let b = &plan.boxes[id]; (b.x + b.w / 2.0, b.y + b.h / 2.0) };
    let mut list: Vec<_> = lines.map(|(number, from, to, times)| { let (a, b) = (middle(from), middle(to)); (Ranked { number, from, to }, times, (a.0 - b.0).hypot(a.1 - b.1)) }).collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.total_cmp(&b.2)));
    list.into_iter().map(|it| it.0).collect()
}
#[derive(Clone, Copy)]
struct Ranked { number: usize, from: Id, to: Id }
// how much of it you see, and is it a line of what you point at
struct Shown { line: Ranked, share: f64, mine: bool }

// a name at the edge, for an arrow that leaves the screen. No box: "12 more"
struct Chip { to: Option<Id>, text: String, out: bool, away: bool, kind: Option<Kind>, at: f64, place: Rect, lines: Vec<(End, Line)> }

// how long the pieces of a line are, and the holes. None: it has no holes
struct Dash(Option<(f64, f64)>);
impl From<bool> for Dash { fn from(on: bool) -> Self { Self(on.then_some((6.0, 5.0))) } }
impl From<Option<(f64, f64)>> for Dash { fn from(it: Option<(f64, f64)>) -> Self { Self(it) } }

// From which zoom most of its files are open, and from which one most of the screen is functions.
// That's very different for each project, and for a small folder that's drawn bigger
fn levels(plan: &Plan, folder: Id) -> (f64, f64) {
    let (mut files, mut code, mut todo) = (Vec::new(), Vec::new(), vec![folder]);
    while let Some(id) = todo.pop() {
        let b = &plan.boxes[id];
        match b.what { What::File => files.extend(b.opens), What::Tile => code.push(READABLE / (FONT * b.k)), _ => {} }
        todo.extend(&b.children);
    }
    let middle = |mut list: Vec<f64>| { list.retain(|n| n.is_finite()); list.sort_by(f64::total_cmp); list.get(list.len() / 2).copied() };
    let files = middle(files).unwrap_or(0.0);
    (files, (files * middle(code).unwrap_or(1.0)).sqrt())
}

// how far a point is from the line between two others
fn beside_line(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (a.0 + dx * t - p.0).hypot(a.1 + dy * t - p.1)
}

// what's under the mouse
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Hit {
    pub at: Option<Id>,
    pub link: Option<usize>, // of that tile
    pub member: Option<Id>,
    pub removed: Option<usize>,
    pub arrow: Option<(End, End)>,
    pub chip: Option<(Option<Id>, bool)>,
    pub badge: Option<Id>, // how many problems there are in that box
    pub sign: Option<usize>,
    pub problem: Option<usize>, // what the compiler says here
}

struct Flight { from: Camera, to: Camera, start: f64, time: f64, way: Way }
enum Way { Straight { w0: f64, sign: f64, long: f64 }, Arc { w0: f64, r0: f64, d: f64, long: f64 } }
const RHO: f64 = 1.3;

pub struct View {
    pub world: Rc<World>,
    pub plan: Rc<Plan>,
    pub w: f64, pub h: f64,
    pub char_width: f64,
    pub camera: Camera,
    pub selected: Option<Id>,
    pub target: Option<usize>, // the line we came for
    pub hover: Hit,
    pub marks: Option<(usize, Option<usize>)>, // a tile or a member: every use of it is marked in the code
    pub uses: Vec<Vec<(usize, usize)>>, // how often each member is used, and how often it's changed
    pub found: HashMap<usize, Vec<(usize, usize, usize)>>, // tile -> where the words are that we search for
    pub lit: IndexMap<usize, (usize, Color)>, // tile -> how far from the selected one
    pub spread: HashMap<Id, usize>, // closed box -> how many of the lit tiles are in it
    pub lines: Vec<Line>, // arrows of what's selected
    pub trail: Vec<Line>, // the way you point at in the strip
    pub chosen_arrow: Option<(End, End)>,
    pub pairs: Option<Vec<usize>>, // folders that use each other: only their arrows
    pub quiet: bool, // we asked something: the rest steps back
    pub problems: Vec<Found>, // what the compiler says, see marks.rs
    pub marked: HashMap<usize, Vec<Mark>>, // tile -> where in it
    pub badges: Vec<Badge>,
    pub signs: Vec<(Rect, Id, usize)>, // where they are, and which line they're about
    pub about: Option<usize>, // the one you asked about
    pub below: f64, // how much of the bottom is covered
    pub read: HashSet<u64>, // the changes you've read: the marks of that code
    pub unread: HashSet<Id>, // boxes with a change in them that you haven't
    pub moving: Option<(Id, f64, f64)>, // the box you're dragging, and how far it is from its place
    pub grab: Option<Id>, // the one you'd drag
    was: Option<(Vec<Rect>, f64)>, // where everything was before the last move, and when that was
    eased: f64, // how far they are on their way. 1: there
    lift: usize, // what you drag is above everything
    around: Vec<Id>, // the box you point at, and those around it
    drawn: Vec<Drawn>, // the arrows on screen, to click on
    on: On, // what the arrows of now are drawn on
    ranks: Vec<Ranked>, // the arrows between folders, the most important one first
    inside: HashMap<Id, Vec<Ranked>>, // the same for the files in each folder
    chips: Vec<Chip>,
    pub fit: f64,
    levels: Vec<(f64, f64)>, // of each folder: from which zoom you see what's in its files, and from which one you're deep inside
    links: Option<(f64, f64)>, // the arrows between folders. How much of them is dots, and how much you see of them
    open: Vec<Option<f64>>, // box -> how open it is, once you've seen it
    seen: Vec<u64>,
    told: HashSet<Id>, // the ones that already say what they're for
    frame: u64,
    last: f64,
    flight: Option<Flight>,
}

const ROW: f64 = 1.18; // how far apart the rows of a name are

// default_types.rs -> default_, types.rs: a long name on several rows, none wider than `room` if that's possible
fn rows(name: &str, room: f64, mut wide: impl FnMut(&str) -> f64) -> Vec<&str> {
    let letters: Vec<(usize, char)> = name.char_indices().collect();
    let cut = |w: &[(usize, char)]| -> Option<usize> {
        let ((a, before), (b, after)) = (w[0], w[1]);
        if matches!(before, '_' | '-' | '/' | ' ' | ':') && !matches!(after, '_' | ':') { return Some(b) }
        if after == '.' && a > 0 { return Some(b) }
        (before.is_lowercase() && after.is_uppercase()).then_some(b) // DirEntry
    };
    let cuts: Vec<usize> = letters.windows(2).filter_map(cut).chain([name.len()]).collect();
    let (mut out, mut from, mut last) = (Vec::new(), 0, 0);
    for to in cuts {
        if last > from && wide(&name[from..to]) > room { out.push(&name[from..last]); from = last; }
        last = to;
    }
    out.push(&name[from..]);
    out
}

impl View {
    pub fn is_read(&self, tile: usize) -> bool { self.world.map.tiles[tile].turn.as_ref().is_some_and(|t| self.read.contains(&t.mark)) }
    pub fn find_unread(&mut self) {
        let plan = self.plan.clone();
        self.unread = self.changed().into_iter().filter(|&t| !self.is_read(t)).filter_map(|t| plan.tiles[t]).flat_map(|id| plan.up(id)).collect();
    }

    pub fn new(char_width: f64) -> Self {
        Self {
            read: HashSet::new(), unread: HashSet::new(),
            world: Rc::new(World::nothing()), plan: Rc::new(Plan::default()), w: 100.0, h: 100.0, char_width, camera: Camera { x: 0.0, y: 0.0, zoom: 1.0 }, selected: None, target: None, hover: Hit::default(),
            marks: None, uses: Vec::new(), found: HashMap::new(), lit: IndexMap::new(), spread: HashMap::new(), lines: Vec::new(), trail: Vec::new(), chosen_arrow: None, pairs: None, quiet: false, problems: Vec::new(), marked: HashMap::new(), badges: Vec::new(), signs: Vec::new(), about: None, below: 0.0,
            moving: None, grab: None, was: None, eased: 1.0, lift: 0, around: Vec::new(), drawn: Vec::new(), on: On::All, ranks: Vec::new(), inside: HashMap::new(), chips: Vec::new(), fit: 1.0, levels: Vec::new(), links: None, open: Vec::new(), seen: Vec::new(), told: HashSet::new(), frame: 1, last: 0.0, flight: None,
        }
    }

    pub fn show(&mut self, world: Rc<World>, plan: Rc<Plan>) {
        self.uses = world.map.tiles.iter().map(|t| vec![(0, 0); t.members.len()]).collect();
        for (_, tile) in world.map.tiles.iter().enumerate().filter(|(id, _)| plan.tiles[*id].is_some()) {
            for l in &tile.links { if let Some(m) = l.member { let one = &mut self.uses[l.to][m]; one.0 += 1; one.1 += usize::from(l.changes()); } }
        }
        self.open = vec![None; plan.boxes.len()];
        self.seen = vec![0; plan.boxes.len()];
        (self.world, self.plan) = (world, plan);
        (self.hover, self.marks, self.selected, self.chosen_arrow, self.pairs) = (Hit::default(), None, None, None, None);
        (self.moving, self.grab, self.was, self.eased) = (None, None, None, 1.0);
        self.around.clear();
        // whoever shows another map places them again
        self.problems.clear(); self.marked.clear(); self.badges.clear(); self.signs.clear(); self.about = None;
        self.drawn.clear(); self.chips.clear(); self.lines.clear(); self.trail.clear(); self.lit.clear(); self.spread.clear(); self.found.clear(); self.told.clear();
        self.fit = self.fit_zoom();
        self.links = None;
        self.levels = self.plan.folders.iter().map(|&f| levels(&self.plan, f)).collect();
        let plan = &*self.plan;
        let folder = |name: &str| plan.folders.iter().copied().find(|&f| plan.boxes[f].name == name);
        self.ranks = ranked(plan, plan.arrows.iter().enumerate().filter_map(|(i, a)| Some((i, folder(&a.from)?, folder(&a.to)?, a.times))));
        let mut each: HashMap<Id, Vec<_>> = HashMap::new();
        for (i, &(from, to, times)) in plan.inside.iter().enumerate() { if let Some(up) = plan.boxes[from].parent { each.entry(up).or_default().push((i, from, to, times)); } }
        self.inside = each.into_iter().map(|(f, list)| (f, ranked(plan, list.into_iter()))).collect();
    }

    pub fn resize(&mut self, w: f64, h: f64) {
        (self.w, self.h) = (w.max(50.0), h.max(50.0));
        self.fit = self.fit_zoom();
        self.keep(false);
    }
    fn fit_zoom(&self) -> f64 { if self.plan.w > 0.0 { ((self.w - 60.0).max(20.0) / self.plan.w).min((self.h - 60.0).max(20.0) / self.plan.h) } else { 1.0 } }

    // --- where things are

    pub fn to_map(&self, x: f64, y: f64) -> Point { let c = self.camera; ((x - self.w / 2.0) / c.zoom + c.x, (y - self.h / 2.0) / c.zoom + c.y) }
    pub fn to_screen(&self, x: f64, y: f64) -> Point { let c = self.camera; ((x - c.x) * c.zoom + self.w / 2.0, (y - c.y) * c.zoom + self.h / 2.0) }
    fn on_screen(&self, x: f64, y: f64, w: f64, h: f64) -> Rect { let (sx, sy) = self.to_screen(x, y); rect(sx, sy, w * self.camera.zoom, h * self.camera.zoom) }
    pub fn rect(&self, id: Id) -> Rect { let r = self.place(id); self.on_screen(r.x, r.y, r.w, r.h) }
    // where it is on the map right now: maybe you're dragging it, or it's making room for one you moved
    fn place(&self, id: Id) -> Rect {
        let b = &self.plan.boxes[id];
        let mut r = rect(b.x, b.y, b.w, b.h);
        if let Some((moving, dx, dy)) = self.moving && self.plan.up(id).any(|u| u == moving) { (r.x, r.y) = (r.x + dx, r.y + dy); }
        if self.eased < 1.0 && let Some(was) = self.was.as_ref().and_then(|w| w.0.get(id)) {
            let mix = |a: f64, b: f64| a + (b - a) * self.eased;
            r = rect(mix(was.x, r.x), mix(was.y, r.y), mix(was.w, r.w), mix(was.h, r.h));
        }
        r
    }
    // everything was somewhere else: `old`, and the camera moved by this much
    // `moved`: the one you let go of, and how far it was from its place then
    pub fn glide(&mut self, old: &Plan, by: Point, moved: Option<(Id, f64, f64)>, now: f64) {
        let places = (0..self.plan.boxes.len()).map(|id| {
            let b = &self.plan.boxes[id];
            old.find(self.plan.key(id)).map_or(rect(b.x, b.y, b.w, b.h), |o| {
                let (dx, dy) = moved.filter(|m| old.up(o).any(|u| u == m.0)).map_or((0.0, 0.0), |m| (m.1, m.2));
                let o = &old.boxes[o];
                rect(o.x + by.0 + dx, o.y + by.1 + dy, o.w, o.h)
            })
        }).collect();
        (self.was, self.eased) = (Some((places, now)), 0.0);
    }
    // The box you'd drag from here: the deepest one you can see. Its bar or its edge is the box itself, a function in it isn't
    pub fn grab_at(&self, x: f64, y: f64) -> Option<Id> {
        let (mx, my) = self.to_map(x, y);
        let plan = &*self.plan;
        let inside = |id: Id| { let b = &plan.boxes[id]; rect(b.x, b.y, b.w, b.h).has(mx, my) };
        let label = |&f: &Id| { let r = self.rect(f); self.openness(f) > 0.5 && rect(r.x, r.y - 20.0, r.w, 20.0).has(x, y) };
        let mut at = plan.folders.iter().copied().find(|&f| inside(f)).or_else(|| plan.folders.iter().copied().find(label))?;
        while self.openness(at) > 0.5 && let Some(next) = plan.boxes[at].children.iter().copied().find(|&c| inside(c)) { at = next; }
        Some(at)
    }
    // put next to others, it lines up with them
    pub fn snap(&self, id: Id, x: f64, y: f64) -> Point {
        let plan = &*self.plan;
        let b = &plan.boxes[id];
        let near = 8.0 / self.camera.zoom;
        let (list, gap) = b.parent.map_or((&plan.folders, 0.0), |up| (&plan.boxes[up].children, crate::layout::gap(plan.boxes[up].what) * b.k));
        let others = || list.iter().filter(|&&o| o != id).map(|&o| &plan.boxes[o]);
        let best = |at: f64, all: &mut dyn Iterator<Item = f64>| all.filter(|t| (t - at).abs() < near).min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs())).unwrap_or(at);
        (best(x, &mut others().flat_map(|o| [o.x, o.x + o.w - b.w, o.x + o.w + gap, o.x - b.w - gap])), best(y, &mut others().flat_map(|o| [o.y, o.y + o.h + gap, o.y - b.h - gap])))
    }
    pub fn rect_of(&self, end: End) -> Rect {
        match end {
            End::Box(id) => self.rect(id),
            End::Line(tile, line) => { let (b, r) = (&self.plan.boxes[tile], self.place(tile)); self.on_screen(r.x, r.y + self.plan.y_of(tile, line as f64) - b.y, r.w, LINE * b.k) }
        }
    }

    pub fn zoom_at(&mut self, x: f64, y: f64, factor: f64) {
        let (mx, my) = self.to_map(x, y);
        // code never gets bigger than four times its size
        let over = self.plan.folders.iter().map(|&f| &self.plan.boxes[f]).find(|f| rect(f.x, f.y, f.w, f.h).has(mx, my));
        let most = (4.0 / over.map_or(1.0, |f| f.k)).max(self.fit * 2.0);
        let c = &mut self.camera;
        c.zoom = (self.fit * 0.6).max(if factor > 1.0 { c.zoom.max(most.min(c.zoom * factor)) } else { c.zoom * factor });
        c.x = mx - (x - self.w / 2.0) / c.zoom;
        c.y = my - (y - self.h / 2.0) / c.zoom;
        self.keep(factor > 1.0);
    }

    // never lost: the middle of the screen stays on the map, and zooming in never ends between two boxes
    pub fn keep(&mut self, zoomed: bool) {
        let plan = self.plan.clone();
        let c = &mut self.camera;
        c.x = c.x.min(plan.w).max(0.0);
        c.y = c.y.min(plan.h).max(0.0);
        if !zoomed { return }
        // the closest folder, in there the closest file... down to the code
        let mut list = &plan.folders;
        while !list.is_empty() {
            let mut best: Option<(f64, f64, f64, f64, Id)> = None;
            for &id in list {
                let b = &plan.boxes[id];
                // how far it has to come to be a fifth of the way in, or whole
                let (wide, high) = ((self.w * 0.2 / c.zoom).min(b.w), (self.h * 0.2 / c.zoom).min(b.h));
                let (half_w, half_h) = (self.w / 2.0 / c.zoom, self.h / 2.0 / c.zoom);
                let x = (b.x + wide - c.x - half_w).max(0.0) + (b.x + b.w - wide - c.x + half_w).min(0.0);
                let y = (b.y + high - c.y - half_h).max(0.0) + (b.y + b.h - high - c.y + half_h).min(0.0);
                let far = x.hypot(y);
                let middle = (b.x - c.x).max(0.0).max(c.x - b.x - b.w).hypot((b.y - c.y).max(0.0).max(c.y - b.y - b.h));
                if best.is_none_or(|o| far < o.0 || (far == o.0 && middle < o.1)) { best = Some((far, middle, x, y, id)); }
            }
            let Some((_, _, x, y, id)) = best else { return };
            c.x += x;
            c.y += y;
            list = &plan.boxes[id].children;
        }
    }

    // how big the code in it is on screen: 1 is 100%
    pub fn scale(&self, id: Id) -> f64 { self.camera.zoom * self.plan.boxes[id].k }

    // is it big enough on screen to show what's inside?
    fn roomy(&self, id: Id) -> bool {
        // open already? Then it closes a bit later than it opened, so it never flickers
        let zoom = self.camera.zoom * if self.open[id].is_some_and(|o| o > 0.5) { 1.18 } else { 1.0 };
        self.opens(id, zoom)
    }
    fn opens(&self, id: Id, zoom: f64) -> bool {
        let b = &self.plan.boxes[id];
        match b.what {
            What::Folder => zoom / self.fit > 1.5,
            What::Tile => FONT * zoom * b.k > READABLE,
            _ => b.opens.is_none_or(|opens| zoom > opens),
        }
    }

    // would you see its code from there
    pub fn readable_at(&self, id: Id, zoom: f64) -> bool { self.plan.up(id).all(|up| self.opens(up, zoom)) }

    // 0: closed, only a name. 1: open, you see what's inside. In between only while it switches
    pub fn openness(&self, id: Id) -> f64 { self.open[id].unwrap_or_else(|| if self.roomy(id) { 1.0 } else { 0.0 }) }

    // one step of the switching, for every box you could see. true: not done yet
    fn switching(&mut self, id: Id, now: f64) -> bool {
        let goal = if self.roomy(id) { 1.0 } else { 0.0 };
        let step = if self.seen[id] + 1 == self.frame { ((now - self.last) / FADE).clamp(0.0, 1.0) } else { 1.0 }; // just appeared: no fade
        let open = self.open[id].unwrap_or(goal);
        let open = if goal > open { (open + step).min(goal) } else { (open - step).max(goal) };
        self.open[id] = Some(open);
        self.seen[id] = self.frame;
        let mut more = open != goal;
        if open > 0.0 { let plan = self.plan.clone(); for &child in &plan.boxes[id].children { more |= self.switching(child, now); } }
        more
    }

    // the deepest thing under the mouse, and the name in the code if there is one
    pub fn hit(&self, x: f64, y: f64) -> Hit {
        if let Some(sign) = self.signs.iter().position(|s| s.0.has(x, y)) { return Hit { sign: Some(sign), ..Default::default() } }
        if let Some(badge) = self.badges.iter().rev().find(|b| b.place.has(x, y)) { return Hit { badge: Some(badge.id), ..Default::default() } }
        if let Some(chip) = self.chips.iter().find(|c| c.place.has(x, y)) { return Hit { chip: Some((chip.to, chip.out)), ..Default::default() } }
        let plan = &*self.plan;
        let (mx, my) = self.to_map(x, y);
        let inside = |id: Id| { let b = &plan.boxes[id]; rect(b.x, b.y, b.w, b.h).has(mx, my) };
        let mut at = plan.folders.iter().copied().find(|&f| inside(f));
        while let Some(here) = at && self.openness(here) > 0.5 && let Some(next) = plan.boxes[here].children.iter().copied().find(|&c| inside(c)) { at = Some(next); }
        while let Some(here) = at && plan.boxes[here].what == What::Block { at = plan.boxes[here].parent; }
        let mut hit = Hit { at, ..Default::default() };
        // arrows are behind the code and behind closed boxes
        if !at.is_some_and(|b| plan.is_tile(b) || self.openness(b) <= 0.5) { hit.arrow = self.arrow_at(x, y, match at.map(|b| plan.boxes[b].what) { None => On::Ground, Some(What::Folder) => On::Folder, _ => On::All }); }
        if let Some(id) = at.filter(|&b| plan.is_tile(b) && self.openness(b) > 0.5) {
            let (b, tile) = (&plan.boxes[id], &self.world.map.tiles[plan.boxes[id].tile]);
            let (line, column) = ((((my - b.y) / b.k - TOP) / LINE).floor(), ((mx - b.x) / b.k - PAD) / self.char_width);
            if line >= 0.0 {
                let line = line as usize;
                if line < tile.code.len() { hit.problem = self.mistake_at(b.tile, line, column); }
                if column < 0.0 { hit.removed = tile.removed.iter().position(|r| r.0.min(tile.code.len() - 1) == line); }
                hit.link = tile.links.iter().position(|l| l.line == line && column >= l.start as f64 && column < l.end as f64).filter(|&l| plan.tiles[tile.links[l].to].is_some());
            }
            let size = |m: &Id| plan.boxes[*m].w * plan.boxes[*m].h;
            hit.member = b.members.iter().copied().filter(|&m| inside(m)).reduce(|a, b| if size(&b) < size(&a) { b } else { a });
        }
        hit
    }

    pub fn link(&self, hit: &Hit) -> Option<&Link> { self.world.map.tiles[self.plan.boxes[hit.at?].tile].links.get(hit.link?) }

    // the arrow under the mouse, closest first
    fn arrow_at(&self, x: f64, y: f64, on: On) -> Option<(End, End)> {
        let (mut best, mut near) = (None, 7.0);
        for d in self.drawn.iter().filter(|d| d.on >= on && !d.faint) { // you can't see the others here
            let [p, a, b, q] = d.points;
            // too far away for sure
            let (left, right) = (p.0.min(a.0).min(b.0).min(q.0), p.0.max(a.0).max(b.0).max(q.0));
            let (top, bottom) = (p.1.min(a.1).min(b.1).min(q.1), p.1.max(a.1).max(b.1).max(q.1));
            if x < left - near || x > right + near || y < top - near || y > bottom + near { continue }
            let mut last = p;
            for i in 1..=64 {
                let at = on_curve(p, a, b, q, f64::from(i) / 64.0);
                let far = beside_line((x, y), last, at);
                if far < near { near = far; best = Some((d.from, d.to)); }
                last = at;
            }
        }
        best
    }

    // --- moving

    // how to look at a box so it can be read
    pub fn aim(&self, id: Option<Id>) -> Camera {
        let (w, h) = (self.w, self.h - self.below);
        let plan = &*self.plan;
        let mut to = match id {
            None => Camera { x: plan.w / 2.0, y: plan.h / 2.0, zoom: self.fit },
            Some(id) => match plan.boxes[id].what {
                What::Member => { // the whole type, so you see who uses it
                    let tile = plan.boxes[id].parent.unwrap_or(id);
                    let block = plan.boxes[tile].parent.filter(|&p| plan.boxes[p].what == What::Block);
                    self.readable(block.and_then(|b| plan.boxes[b].parent).unwrap_or(tile), 0.8, 1.15, w, h)
                }
                What::Tile => self.readable(id, 0.8, 1.25, w, h),
                what => {
                    // a small folder has empty space around its files: look at the files
                    let b = &plan.boxes[id];
                    let all = self.around(&b.children);
                    let edge = if what == What::Folder { 60.0 } else { 20.0 } * b.k;
                    let (wide, high) = (all.w + edge * 2.0, all.bottom() - b.y + edge);
                    let mut zoom = ((w - 60.0) / wide).min((h - 60.0) / high).min(1.25 / b.k);
                    if what == What::Folder { zoom = zoom.max(self.fit * 1.7); }
                    Camera { x: all.x + all.w / 2.0, y: b.y + high / 2.0, zoom }
                }
            },
        };
        to.zoom = to.zoom.max(1e-6);
        to.y += self.below / 2.0 / to.zoom;
        to
    }

    // on the map: what's around all of these
    fn around(&self, ids: &[Id]) -> Rect {
        let all = ids.iter().map(|&i| &self.plan.boxes[i]);
        let (x, y) = (all.clone().map(|b| b.x).fold(f64::MAX, f64::min), all.clone().map(|b| b.y).fold(f64::MAX, f64::min));
        rect(x, y, all.clone().map(|b| b.x + b.w).fold(f64::MIN, f64::max) - x, all.map(|b| b.y + b.h).fold(f64::MIN, f64::max) - y)
    }

    // big enough to read. Doesn't fit? Then its top left corner
    fn readable(&self, id: Id, least: f64, most: f64, w: f64, h: f64) -> Camera {
        let b = &self.plan.boxes[id];
        let zoom = (most / b.k).min((least / b.k).max(((w - 80.0) / b.w).min((h - 80.0) / b.h)));
        let (wide, high) = (b.w * zoom > w - 80.0, b.h * zoom > h - 80.0);
        Camera { zoom, x: if wide { b.x + (w / 2.0 - 40.0) / zoom } else { b.x + b.w / 2.0 }, y: if high { b.y + (h / 2.0 - 40.0) / zoom } else { b.y + b.h / 2.0 } }
    }

    // so that all of these are on screen
    pub fn aim_all(&self, ids: &[Id]) -> Camera {
        let k = |ids: &[Id]| ids.iter().map(|&i| self.plan.boxes[i].k).fold((f64::MAX, 0.0f64), |(a, b), k| (a.min(k), b.max(k)));
        let look = |ids: &[Id]| {
            let all = self.around(ids);
            Camera { x: all.x + all.w / 2.0, y: all.y + all.h / 2.0, zoom: ((self.w - 80.0).max(20.0) / all.w).min((self.h - 80.0).max(20.0) / all.h).min(1.25 / k(ids).1) }
        };
        let aim = look(ids);
        if aim.zoom * k(ids).0 >= 0.4 { return aim }
        // that far out you only see files, so then those have to fit
        look(&ids.iter().map(|&i| self.plan.file_of(i)).collect::<Vec<_>>())
    }

    // out, across and in again, so you see where you're going (van Wijk's smooth zoom)
    pub fn fly(&mut self, to: Camera, now: f64) {
        // it can be from an older, bigger map
        let to = Camera { x: to.x.min(self.plan.w).max(0.0), y: to.y.min(self.plan.h).max(0.0), ..to };
        let from = self.camera;
        let (w0, w1) = (self.w / from.zoom, self.w / to.zoom);
        let d = (to.x - from.x).hypot(to.y - from.y);
        let way = if d < 1e-3 * w0 {
            Way::Straight { w0, sign: if w1 < w0 { -1.0 } else { 1.0 }, long: (w1 / w0).ln().abs() / RHO }
        } else {
            let b = |w: f64, sign: f64| (w1 * w1 - w0 * w0 + sign * RHO.powi(4) * d * d) / (2.0 * w * RHO * RHO * d);
            let r = |b: f64| -b.asinh();
            let (r0, r1) = (r(b(w0, 1.0)), r(b(w1, -1.0)));
            Way::Arc { w0, r0, d, long: (r1 - r0) / RHO }
        };
        let long = match way { Way::Straight { long, .. } | Way::Arc { long, .. } => long };
        if !long.is_finite() { self.camera = to; self.flight = None; return }
        self.flight = Some(Flight { from, to, start: now, time: (160.0 + long * 110.0).min(480.0), way });
    }

    pub fn stop(&mut self) { self.flight = None; }
    pub fn flies(&self) -> bool { self.flight.is_some() }

    fn flying(&mut self, now: f64) -> bool {
        let Some(f) = &self.flight else { return false };
        let t = ((now - f.start) / f.time).clamp(0.0, 1.0);
        if t >= 1.0 { self.camera = f.to; self.flight = None; return false }
        let eased = 1.0 - (1.0 - t).powi(3);
        let (u, w) = match f.way {
            Way::Straight { w0, sign, long } => (0.0, w0 * (sign * RHO * eased * long).exp()),
            Way::Arc { w0, r0, d, long } => {
                let s = eased * long;
                (w0 / (RHO * RHO) * (r0.cosh() * (RHO * s + r0).tanh() - r0.sinh()) / d, w0 * r0.cosh() / (RHO * s + r0).cosh())
            }
        };
        self.camera = Camera { x: f.from.x + (f.to.x - f.from.x) * u, y: f.from.y + (f.to.y - f.from.y) * u, zoom: self.w / w };
        true
    }

    // --- drawing. true: something still moves, so draw again

    pub fn paint(&mut self, p: &mut Painter, now: f64) -> bool {
        let mut more = self.flying(now);
        p.layer = BOXES;
        p.fill(rect(0.0, 0.0, self.w, self.h), 0.0, GROUND);
        self.dots(p);
        let plan = self.plan.clone();
        self.frame += 1;
        if let Some((_, start)) = self.was {
            let t = ((now - start) / ASIDE_TIME).clamp(0.0, 1.0);
            self.eased = 1.0 - (1.0 - t).powi(3);
            if t >= 1.0 { self.was = None; } else { more = true; }
        }
        self.around = self.grab.or(self.hover.at).map_or(Vec::new(), |id| plan.up(id).collect());
        for &folder in &plan.folders { more |= self.switching(folder, now); }
        more |= self.fade_links(now);
        self.last = now;
        self.drawn.clear();
        self.chips.clear();
        // From the back to the front: the dots, the arrows between folders, a folder, the arrows between its files, its files.
        // So an arrow never runs over something you're looking at
        self.on = On::Ground;
        if self.lines.is_empty() { self.folder_arrows(p, 1.0); } else if !self.quiet { self.folder_arrows(p, 0.4); } // behind what you selected they're still there
        self.on = On::Folder;
        for &folder in &plan.folders { self.draw_box(p, folder, 1.0); }
        if let Some((id, ..)) = self.moving {
            self.lift = OVER;
            let r = self.rect(id);
            p.layer = BOXES + self.lift;
            p.shadow(rect(r.x, r.y + 8.0, r.w, r.h), 8.0, 30.0, color(0).part(0.8));
            self.draw_box(p, id, 1.0);
            self.lift = 0;
        }
        p.layer = ARROWS;
        self.on = On::All;
        self.draw_arrows(p);
        p.layer = NAMES;
        self.draw_badges(p);
        self.draw_chips(p);
        self.draw_signs(p);
        self.name_hovered(p);
        more
    }

    fn away(&self, id: Id) -> f64 { if self.quiet && !self.spread.is_empty() && !self.spread.contains_key(&id) { ASIDE } else { 1.0 } }

    fn draw_box(&mut self, p: &mut Painter, id: Id, alpha: f64) {
        let r = self.rect(id);
        if r.x > self.w || r.y > self.h || r.right() < 0.0 || r.bottom() < 0.0 || alpha < 0.01 { return }
        let plan = self.plan.clone();
        let b = &plan.boxes[id];
        if self.lift == 0 && self.moving.is_some_and(|m| m.0 == id) { // it's in your hand: a hole where it was
            let hole = self.on_screen(b.x, b.y, b.w, b.h);
            p.layer = COVER;
            p.border(hole, 6.0, 1.0, GREY.part(0.6));
            return;
        }
        if b.what == What::Tile { p.layer = COVER + self.lift; self.draw_tile(p, id, r, alpha); return }

        let open = self.openness(id);
        p.layer = BOXES + self.lift;
        self.shape(p, id, r, alpha);
        if b.what == What::Folder && self.lines.is_empty() { self.file_arrows(p, id, open); }
        if open < 1.0 {
            p.layer = COVER + self.lift;
            self.shape(p, id, r, alpha * (1.0 - open));
            // nothing we asked about is in here: it steps back
            self.face(p, id, r, alpha * (1.0 - open) * self.away(id), open);
        }
        if open <= 0.0 { return }

        // its name on top
        p.layer = BOXES + self.lift;
        let (strip, scale) = (b.header * self.camera.zoom, self.scale(id));
        let folder = b.what == What::Folder;
        // the bar its name is on
        if matches!(b.what, What::File | What::Type) && strip >= 7.0 {
            let round = 8.0f64.min(10.0 * scale.max(0.25)).min(r.h / 3.0);
            p.inside(rect(r.x, r.y, r.w, strip * 0.92), |p| p.fill(rect(r.x, r.y, r.w, strip + round), round, color(0xFFFFFF).part(alpha * open * 0.085)));
        }
        p.layer = COVER + self.lift; // above the arrows of what you selected
        let size = if b.what == What::Block { 12.0 * scale } else { 22.0f64.min(strip * 0.5).max(if strip >= 8.5 { 8.0 } else { 0.0 }) };
        if size >= if folder { 11.0 } else { 6.0 } {
            let font = if folder || b.what == What::File { Font::UiBold } else { Font::CodeBold };
            let middle = r.y + strip / 2.0;
            // a small folder has empty space around its files: the name goes right above them
            let left = if folder { b.children.iter().map(|&c| self.rect(c).x).fold(f64::MAX, f64::min) } else { r.x + if b.what == What::File { 26.0 } else { 16.0 } * scale };
            let seen = alpha * open;
            match b.section {
                Some(section) => {
                    let after = left + p.wide(font, size, section.word()) + p.wide(font, size, " ");
                    p.squeezed(left, middle, Side::Left, font, size, r.w, section_color(section).part(seen), section.word());
                    p.text(after, middle, Font::Code, size, GREY.part(seen), &b.name);
                }
                None => p.squeezed(left, middle, Side::Left, font, size, r.w, color(0xE7E7E7).part(seen), &b.name),
            }
            if !b.note.is_empty() && size >= 11.0 {
                let after = left + p.wide(font, size, &b.name) + 14.0;
                let small = (size * 0.8).min(13.0);
                if after + p.wide(Font::Ui, small, &b.note) < r.right() - 12.0 { p.text(after, middle + 1.0, Font::Ui, small, GREY.part(seen), &b.note); }
            }
        }
        // too small to read in there: on top of the box, always the same size
        if folder && size < 11.0 && r.w > 40.0 {
            p.layer = OVER + self.lift;
            p.squeezed(r.x + 1.0, r.y - 10.0, Side::Left, Font::UiBold, 12.5, r.w, color(0xE2E2E2).part(alpha * open * self.away(id)), &b.name);
        }
        for &child in &b.children { self.draw_box(p, child, alpha * open); }
    }

    fn fill_of(&self, id: Id) -> (u32, u32) {
        let b = &self.plan.boxes[id];
        match (b.what, b.section) { (What::Folder, _) => FOLDER, (What::File, _) => FILE, (_, Some(Section::Members)) => (MEMBERS, 0), (_, Some(Section::Functions)) => (FUNCTIONS, 0), _ => TYPE }
    }

    // The dots on the ground. They're part of the map, so they move and zoom with it. Twice as big is the same picture again,
    // with the dots in between for the next one
    fn dots(&self, p: &mut Painter) {
        let part = self.camera.zoom.log2().rem_euclid(1.0);
        if !part.is_finite() { return }
        let step = GRID * part.exp2();
        let from = self.to_screen(0.0, 0.0);
        p.grid(rect(0.0, 0.0, self.w, self.h), (from.0.rem_euclid(step), from.1.rem_euclid(step)), step, part, 1.1, DOTS);
    }

    fn shape(&self, p: &mut Painter, id: Id, r: Rect, alpha: f64) {
        let b = &self.plan.boxes[id];
        let (chosen, over) = (self.selected == Some(id), self.hover.at == Some(id));
        let round = 8.0f64.min(10.0 * self.scale(id).max(0.25)).min(r.h / 3.0);
        let (fill, line) = self.fill_of(id);
        p.fill(r, round, color(fill).part(alpha));
        if self.grab == Some(id) { p.border(r, round, 2.0, ACCENT.part(alpha)); return }
        if b.what == What::Block { return }
        let holds = self.quiet && self.spread.contains_key(&id) && b.what != What::Folder;
        let edge = if chosen { WHITE } else if b.fresh { FRESH.part(if self.unread.contains(&id) { 0.6 } else { 0.2 }) } else if self.around.contains(&id) { if over { WHITE.part(0.85) } else { AROUND } } else if holds || self.beside(id) { BESIDE } else { color(line) };
        // a tiny one doesn't need a thick line
        let thick: f64 = if chosen { 2.5 } else if self.around.contains(&id) { 1.75 } else { 1.25 };
        p.border(r, round, thick.min(r.h / 6.0).max(0.75), edge.part(alpha));
    }

    // next to the box you point at, so you see what you can choose from
    fn beside(&self, id: Id) -> bool { let up = self.plan.boxes[id].parent; self.around.iter().find(|&&a| self.plan.boxes[a].what != What::Block).is_some_and(|&a| up.is_some() && self.plan.boxes[a].parent == up) }

    // a closed box: what it's called and what it's for
    fn face(&mut self, p: &mut Painter, id: Id, r: Rect, alpha: f64, open: f64) {
        let plan = self.plan.clone();
        let b = &plan.boxes[id];
        let code = matches!(b.what, What::Type | What::Block);
        let alpha = if b.off { alpha * GRAY } else { alpha };
        let room = r.w - 20.0f64.min(r.w * 0.2);
        if room < 16.0 || alpha < 0.004 { return }
        let font = if code { Font::CodeBold } else { Font::UiBold };
        let mut size = match b.what { What::Folder => 21.0, What::File => 15.0, What::Type => 13.0, _ => 12.0 };
        let mut name = b.name.as_str();
        // tokio/runtime: the package small, on top
        let lead = if b.what == What::Folder { name.rfind('/').map_or("", |at| &name[..at]) } else { "" };
        if !lead.is_empty() { name = &name[lead.len() + 1..]; }
        let mut wide = p.wide(font, size, name);
        // no room for its folder
        if size * room / wide.max(0.1) < 9.0 && let Some((_, last)) = name.rsplit_once('/') { name = last; wide = p.wide(font, size, name); }
        // still too long for one line: on two or three, if that makes it bigger
        let mut broken = vec![name];
        let high = r.h - if !lead.is_empty() && r.h > 34.0 { 20.0 } else { 6.0 };
        size = size.min(high / ROW);
        let most = size;
        size = size.min(most * room / wide.max(0.1));
        if size < 10.0 {
            for i in 1..20 {
                let tried = rows(name, wide * (1.0 - f64::from(i) * 0.04), |s| p.wide(font, most, s));
                let widest = tried.iter().map(|s| p.wide(font, most, s)).fold(0.1, f64::max);
                let fits = (most * room / widest).min(most.min(12.0)).min(high / (tried.len() as f64 * ROW));
                if tried.len() <= 4 && fits > size * 1.1 { (size, broken) = (fits, tried); }
            }
        }
        if size < 7.5 || size > r.h { return }
        let extra = (broken.len() - 1) as f64 * size * ROW;

        let mut lines: Vec<String> = Vec::new();
        if b.what == What::Type {
            if r.h > 44.0 && r.w > 96.0 {
                for section in [Section::Members, Section::Functions] {
                    let tiles = b.children.iter().filter(|&&c| plan.boxes[c].section == Some(section)).flat_map(|&c| &plan.boxes[c].children);
                    let n: usize = tiles.map(|&t| if section == Section::Members { self.world.map.tiles[plan.boxes[t].tile].members.iter().filter(|m| m.inside.is_none()).count() } else { 1 }).sum();
                    if n > 0 { lines.push(format!("{n} {}", if n == 1 { &section.word()[..section.word().len() - 1] } else { section.word() })); }
                }
            }
        } else if !b.note.is_empty() {
            lines = wrap(p, &b.note, Font::Ui, 12.5, room.min(260.0), " ");
            if size * 1.4 + extra + lines.len() as f64 * 17.0 + if lead.is_empty() { 0.0 } else { 14.0 } > r.h - 12.0 { lines.clear(); }
            for line in &mut lines { *line = p.cut(Font::Ui, 12.5, room, line); }
        }
        if !lines.is_empty() && !lines.iter().any(|l| l.ends_with('…') || l.is_empty()) { self.told.insert(id); } else { self.told.remove(&id); }
        // and what's in it: its types, then its functions
        let mut names: Vec<(String, Color)> = Vec::new();
        if b.what == What::File && r.w > 130.0 && r.h > 96.0 {
            let kind = |c: Id| self.world.map.tiles[plan.boxes[c].tile].kind;
            let is_type = |c: Id| plan.boxes[c].what == What::Type;
            let mut all: Vec<Id> = b.children.iter().copied().filter(|&c| is_type(c) || kind(c) == Kind::Fn || kind(c).is_type()).collect();
            let area = |c: Id| plan.boxes[c].w * plan.boxes[c].h;
            all.sort_by(|&a, &b| is_type(b).cmp(&is_type(a)).then(area(b).total_cmp(&area(a))));
            let most = 7.min(((r.h - 50.0 - extra - lines.len() as f64 * 17.0) / 16.0).floor().max(0.0) as usize);
            if most > 0 {
                let shown = if all.len() > most { most - 1 } else { most };
                names.extend(all.iter().take(shown).map(|&c| (plan.boxes[c].name.clone(), COLORS[if is_type(c) { crate::code::TYPE } else { kind_color(kind(c)) }])));
                if all.len() > names.len() && !names.is_empty() { names.push((format!("{} more", all.len() - names.len()), COLORS[3])); }
            }
        }
        let high = lines.len() as f64 * 17.0 + if names.is_empty() { 0.0 } else { names.len() as f64 * 16.0 + 8.0 };
        // how much of what's lit is in here
        if let Some(inside) = self.spread.get(&id) {
            let text = inside.to_string();
            let wide = p.wide(Font::UiBold, 11.5, &text) + 13.0;
            if wide + 12.0 < r.w && r.h > 30.0 { // on its corner, so it never covers the name
                let layer = std::mem::replace(&mut p.layer, OVER + self.lift);
                p.fill(rect(r.right() - wide + 5.0, r.y - 7.0, wide, 18.0), 9.0, color(0xE7E7E7).part(alpha));
                p.squeezed(r.right() + 5.0 - wide / 2.0, r.y + 2.5, Side::Middle, Font::UiBold, 11.5, wide, color(0x0E0E0E).part(alpha), &text);
                p.layer = layer;
            }
        }
        let middle = r.x + r.w / 2.0;
        let mut top = r.y + r.h / 2.0 - (high + extra) / 2.0;
        if !lead.is_empty() && r.h > 34.0 {
            top += 6.0;
            p.squeezed(middle, top - size / 2.0 - 9.0, Side::Middle, Font::UiMedium, 11.0, room, color(0x9B9B9B).part(alpha * (1.0 - open)), lead);
        }
        // while it opens, the name slides to where it will be
        let goal = if b.what == What::Folder { r.y - 10.0 } else { r.y + b.header * self.camera.zoom / 2.0 };
        let half = wide.min(room) / 2.0;
        let ink = b.section.map_or(if code { COLORS[crate::code::TYPE] } else { WHITE }, section_color);
        if let [_] = broken[..] { p.squeezed(middle + (r.x + half + 6.0 - middle) * open, top + (goal - top) * open, Side::Middle, font, size, f64::MAX, ink.part(alpha), name); }
        else { for (n, row) in broken.iter().enumerate() { p.squeezed(middle, top + n as f64 * size * ROW, Side::Middle, font, size, f64::MAX, ink.part(alpha), row); } }
        top += extra;
        top += size / 2.0 + 14.0;
        for line in &lines {
            let ink = if !code { color(0x9B9B9B) } else { section_color(if line.contains("member") { Section::Members } else { Section::Functions }) };
            p.squeezed(middle, top, Side::Middle, Font::Ui, 12.5, f64::MAX, ink.part(alpha), line);
            top += 17.0;
        }
        top += 8.0;
        for (name, ink) in &names { p.squeezed(middle, top, Side::Middle, Font::Code, 11.5, room, ink.part(alpha), name); top += 16.0; }
    }

    fn draw_tile(&mut self, p: &mut Painter, id: Id, r: Rect, mut alpha: f64) {
        let (plan, world) = (self.plan.clone(), self.world.clone());
        let b = &plan.boxes[id];
        let tile = &world.map.tiles[b.tile];
        let (zoom, open) = (self.scale(id), self.openness(id));
        let lit = self.lit.get(&b.tile).copied();
        let (chosen, over) = (self.selected == Some(id), self.hover.at == Some(id));
        let whole = alpha;
        // looking at one thing from far away: the rest steps back
        if self.lit.len() > 1 && lit.is_none() { alpha *= if self.quiet { ASIDE } else { ASIDE + (1.0 - ASIDE) * open }; }

        let round = 6.0f64.min(6.0 * zoom + 1.0).min(r.h / 3.0);
        // it steps back, but the arrows behind it shouldn't come through
        if alpha < whole && let Some(up) = b.parent { p.fill(r, round, color(self.fill_of(up).0).part(whole * 0.75)); }
        p.fill(r, round, color(CODE.0).part(alpha));
        let edge = if chosen { Some(WHITE) } else if let Some((_, side)) = lit { Some(side) } else if tile.late || self.wrong(b.tile) { Some(GONE) } else if b.fresh { Some(if self.unread.contains(&id) { FRESH } else { FRESH.part(0.35) }) } else if self.grab == Some(id) { Some(ACCENT) } else if over { Some(WHITE.part(0.85)) } else if self.beside(id) { Some(BESIDE) } else if r.h > 5.0 { Some(color(CODE.1)) } else { None };
        if let Some(edge) = edge { p.border(r, round, if chosen { 2.5 } else if over || lit.is_some() || self.grab == Some(id) { 1.75 } else { 1.0 }, edge.part(alpha)); }

        if tile.off { alpha *= GRAY; }
        let ink = COLORS[kind_color(tile.kind)];
        let closed = alpha * (1.0 - open);
        if open < 1.0 && !self.name_members(p, id, r, closed) && !self.summary(p, id, r, closed, ink) { // only its name
            let size = 13.0f64.min(r.h * 0.75).min((r.w - 6.0) / (letters(&tile.name).max(1) as f64 * 0.61));
            if size >= 7.0 { p.squeezed(r.x + r.w / 2.0, r.y + r.h / 2.0, Side::Middle, Font::CodeMedium, size, f64::MAX, ink.part(closed), &tile.name); }
            else if r.h > 2.0 { p.fill(rect(r.x + r.w * 0.15, r.y + r.h / 2.0 - 0.5, r.w * 0.7, 1.0), 0.0, ink.part(alpha * 0.45)); }
        }
        if open <= 0.0 { return }
        let alpha = alpha * open;
        p.inside(r, |p| self.draw_code(p, id, r, zoom, alpha, chosen, over));
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_code(&self, p: &mut Painter, id: Id, r: Rect, zoom: f64, alpha: f64, chosen: bool, over: bool) {
        let b = &self.plan.boxes[id];
        let tile = &self.world.map.tiles[b.tile];
        let (line, char, left, top) = (LINE * zoom, self.char_width * zoom, r.x + PAD * zoom, r.y + TOP * zoom);
        let first = (-top / line).floor().max(0.0) as usize;
        let last = (((self.h - top) / line).ceil().max(0.0) as usize).min(tile.code.len());
        let y = |n: usize| top + n as f64 * line;
        for &n in tile.changed.iter().filter(|&&n| n >= first && n < last) {
            p.fill(rect(r.x, y(n), r.w, line), 0.0, FRESH.part(alpha * 0.09));
            p.fill(rect(r.x, y(n), 3.0 * zoom, line), 0.0, FRESH.part(alpha));
        }
        // a red edge where lines were taken away. Rest on it to read them
        for (n, _) in &tile.removed { p.fill(rect(r.x, y(*n) - 2.5 * zoom, 9.0 * zoom, 5.0 * zoom), 0.0, GONE.part(alpha)); }
        let mark = |n: usize, column: usize, long: usize| rect(left + column as f64 * char - 2.0 * zoom, y(n) + line * 0.06, long as f64 * char + 4.0 * zoom, line * 0.88);
        for &(n, column, long) in self.found.get(&b.tile).into_iter().flatten().filter(|f| f.0 >= first && f.0 < last) { p.fill(mark(n, column, long), 3.0 * zoom, color(0xFFFFFF).part(alpha * 0.22)); }
        if chosen && let Some(target) = self.target { p.fill(rect(r.x, y(target), r.w, line), 0.0, color(0xFFFFFF).part(0.1)); }
        // far away it's only still here because it fades out: nobody sees these letters, and there can be hundreds of thousands
        if FONT * zoom < 3.0 { return }
        for &m in &b.members { self.draw_member(p, m, alpha); }
        let parts = self.world.parts(b.tile);
        // why it's gray, on the right of its first line, if there's room
        let whole = if tile.off { vec![(0, 0, tile.why.clone())] } else { Vec::new() };
        for (n, _, why) in tile.gray.iter().chain(&whole).filter(|g| g.0 >= first && g.0 < last && !g.2.is_empty()) {
            let size = 11.0 * zoom;
            let used = left + letters(&tile.code[*n]) as f64 * char + 20.0 * zoom;
            if used + p.wide(Font::Ui, size, why) < r.right() { p.squeezed(r.right() - 8.0 * zoom, y(*n) + line / 2.0, Side::Right, Font::Ui, size, r.w, WHITE.part(if tile.off { alpha } else { alpha * GRAY }), why); }
        }
        let told = self.told_lines(b.tile);
        for (n, parts) in parts.iter().enumerate().take(last).skip(first) {
            let alpha = if told.as_ref().is_some_and(|t| !t.contains(&n)) { alpha * 0.5 } else { alpha };
            let alpha = if tile.gray.iter().any(|g| g.0 <= n && n <= g.1) { alpha * GRAY } else { alpha };
            let middle = y(n) + line / 2.0;
            for part in parts {
                let link = part.link.map(|l| &tile.links[l]);
                if let Some(l) = link && self.marks == Some((l.to, l.member)) {
                    let (ink, much) = if l.changes() { (IN, 0.42) } else { (COLORS[part.color], 0.24) };
                    p.fill(mark(n, part.at, letters(&part.text)), 3.0 * zoom, ink.part(alpha * much));
                }
                let x = left + part.at as f64 * char;
                p.text(x, middle, Font::Code, FONT * zoom, COLORS[part.color].part(alpha), &part.text);
                if part.link.is_some() && over && part.link == self.hover.link { p.fill(rect(x, middle + line * 0.36, letters(&part.text) as f64 * char, zoom.max(1.0)), 0.0, COLORS[part.color].part(alpha)); }
            }
        }
        self.draw_mistakes(p, b.tile, tile, r, zoom, alpha, (first, last), &y);
    }

    // a member in the code: a row with how often it's used and a dot, where its arrows end
    fn draw_member(&self, p: &mut Painter, id: Id, alpha: f64) {
        let (b, zoom, r) = (&self.plan.boxes[id], self.scale(id), self.rect(id));
        if r.y > self.h || r.bottom() < 0.0 { return }
        let member = &self.world.map.tiles[b.tile].members[b.number];
        let ink = COLORS[member_color(member)];
        let much = if self.selected == Some(id) { 0.26 } else if self.marks == Some((b.tile, Some(b.number))) { 0.18 } else if member.inside.is_none() { 0.075 } else { 0.05 };
        let (gap, side) = (zoom.max(0.5), if b.row { 4.0 * zoom } else { 0.0 });
        p.fill(rect(r.x + side, r.y + gap / 2.0, r.w - side * 2.0, r.h - gap), 4.0 * zoom, ink.part(alpha * much));
        if !b.row { return }
        let (uses, changes) = self.uses[b.tile][b.number];
        if uses == 0 && member.at.is_none() { return } // no name: we can't tell
        let middle = r.y + LINE * zoom / 2.0;
        let seen = ink.part(alpha * if uses > 0 { 1.0 } else { 0.35 });
        // full: something changes it. A ring: it stays the way it was made
        if member.kind == Kind::Field && changes == 0 { p.ring(r.right() - 13.0 * zoom, middle, 2.9 * zoom, 1.1 * zoom, seen); } else { p.dot(r.right() - 13.0 * zoom, middle, 3.4 * zoom, seen); }
        p.squeezed(r.right() - 21.0 * zoom, middle, Side::Right, Font::Code, 11.0 * zoom, f64::MAX, ink.part(alpha * 0.75), &uses.to_string());
    }

    // too far away for code, close enough for a list: the type's name, then its members.
    // As many columns as make the text biggest
    fn name_members(&self, p: &mut Painter, id: Id, r: Rect, alpha: f64) -> bool {
        let b = &self.plan.boxes[id];
        let tile = &self.world.map.tiles[b.tile];
        let list: Vec<_> = tile.members.iter().filter(|m| m.inside.is_none()).collect();
        if list.is_empty() { return false }
        let left = r.x + 12.0f64.min(r.w * 0.06);
        let room = r.right() - 4.0 - left;
        let longest = list.iter().map(|m| letters(&m.name)).max().unwrap_or(0) as f64;
        let (mut size, mut rows, mut row, mut wide) = (0.0, 1, 0.0, 0.0);
        for columns in 1..=4 {
            let many = list.len().div_ceil(columns);
            let (high, each) = ((r.h - 4.0) / (many as f64 + 1.0), room / columns as f64);
            let fits = 12.0f64.min(high * 0.8).min(each / ((longest + 1.5) * 0.61));
            if fits > size + 0.4 { (size, rows, row, wide) = (fits, many, high, each); }
        }
        if size < 7.0 { return false }
        p.squeezed(left, r.y + 2.0 + row / 2.0, Side::Left, Font::CodeBold, size, r.w - 10.0, COLORS[kind_color(tile.kind)].part(alpha), &tile.name);
        for (i, m) in list.iter().enumerate() {
            let (middle, start) = (r.y + 2.0 + ((i % rows) as f64 + 1.5) * row, left + 6.0 + (i / rows) as f64 * wide);
            let name = if m.ty.is_empty() { m.name.clone() } else { format!("{}: ", m.name) };
            let after = start + letters(&name) as f64 * size * 0.6;
            let fits = ((start + wide - 10.0 - after) / (size * 0.6)).floor();
            let typed = !m.ty.is_empty() && fits > 3.0;
            p.text(start, middle, Font::Code, size, COLORS[member_color(m)].part(alpha), if typed { &name } else { &m.name });
            if typed {
                let ty = if letters(&m.ty) as f64 > fits { m.ty.chars().take(fits as usize - 1).chain(['…']).collect() } else { m.ty.clone() };
                p.text(after, middle, Font::Code, size, COLORS[3].part(alpha), &ty);
            }
        }
        true
    }

    // Too far away for code: what it's called, what it takes, what it's for and what it calls.
    // Under that the shape of the code, so you recognize it when you come closer
    fn summary(&self, p: &mut Painter, id: Id, r: Rect, alpha: f64, ink: Color) -> bool {
        if r.w < 84.0 || r.h < 34.0 { return false }
        let tile = &self.world.map.tiles[self.plan.boxes[id].tile];
        let (zoom, left, room) = (self.scale(id), r.x + 8.0, r.w - 16.0);
        let about = self.world.about(self.plan.boxes[id].tile);
        let (size, high) = (11.5, 16.0);
        let name = 13.0f64.min(room / (letters(&tile.name).max(1) as f64 * 0.61));
        if name < 7.0 { return false }
        // the name stays on screen while you see any of it
        let top = r.y.max(4.0).min(r.bottom() - 34.0);
        let after = left + p.text(left, top + 14.0, Font::CodeBold, name, ink.part(alpha), &tile.name) + 9.0;
        if tile.takes == "&mut self" && after < r.right() - 8.0 { p.dot(after, top + 14.0, 3.0, IN.part(alpha)); }
        let mut at = top + 31.0;
        // with types if there's room for them, or only the names
        let full = about.args.join(", ") + &about.gives;
        let long = about.args.iter().any(|a| p.wide(Font::Code, size, a) > room) || p.wide(Font::Code, size, &full) > room * 2.0;
        let brief = || about.args.iter().map(|a| format!("{}{}", if a.contains(": &mut ") { "&mut " } else { "" }, a.split(':').next().unwrap_or_default())).collect::<Vec<_>>().join(", ") + &about.gives;
        let takes = if long { brief() } else { full };
        for (text, font, size, ink, most, joint) in [(&takes, Font::Code, size, COLORS[0], 3, ", "), (&about.says, Font::Ui, 12.0, color(0xC4C4C4), 3, " "), (&about.calls, Font::Code, size, COLORS[4], 4, ", ")] {
            if text.is_empty() { continue }
            let mut lines = wrap(p, text, font, size, room, joint);
            if lines.len() > most { lines.truncate(most); if let Some(last) = lines.last_mut() { last.push_str(" …"); } }
            if at + lines.len() as f64 * high > r.bottom() - 2.0 { continue }
            for line in &lines { let line = p.cut(font, size, room, line); p.text(left, at, font, size, ink.part(alpha), &line); at += high; }
            at += 3.0;
        }
        let (line, char) = (LINE * zoom, self.char_width * zoom);
        if line < 2.0 { return true }
        let start = r.y + TOP * zoom;
        for (n, &(indent, long)) in about.shape.iter().enumerate().skip(((at - start) / line).ceil().max(0.0) as usize) {
            let row = start + n as f64 * line;
            if row > self.h { break }
            if long > 2 { p.fill(rect(r.x + PAD * zoom + indent as f64 * char, row + line * 0.25, (long as f64 * char).min(r.w), (line * 0.5).max(1.0)), 0.0, color(0xFFFFFF).part(alpha * 0.085)); }
        }
        true
    }

    // --- arrows

    // An arrow that leaves the screen: the name of what's there, at the edge. Click it to go there.
    // Several from one file are one name
    fn leaving(&mut self, p: &mut Painter) -> Vec<Line> {
        let plan = self.plan.clone();
        let (w, h) = (self.w, self.h - self.below);
        let off = |r: Rect| r.x > w - 6.0 || r.y > h - 6.0 || r.right() < 6.0 || r.bottom() < 6.0;
        struct Far { owner: Id, near: End, line: Line }
        let mut groups: IndexMap<(Id, bool), (bool, Vec<Far>)> = IndexMap::new();
        let mut stays = Vec::new();
        for &line in &self.lines {
            let (a, b) = (self.visible(line.from), self.visible(line.to));
            let (gone, here) = (off(self.rect_of(a)), off(self.rect_of(b)));
            if gone == here { if !gone { stays.push(line); } continue } // both far away: nothing to see
            let (far, near) = if gone { (line.from, b) } else { (line.to, a) };
            let owner = match far { End::Line(tile, _) => tile, End::Box(id) if plan.is_member(id) => plan.boxes[id].parent.unwrap_or(id), End::Box(id) => id };
            groups.entry((plan.file_of(owner), line.out)).or_insert((gone, Vec::new())).1.push(Far { owner, near, line });
        }
        let mut sides: [Vec<Chip>; 4] = Default::default(); // left, right, top, bottom
        let many_groups = groups.len();
        for ((file, out), (away, list)) in groups {
            let owners: HashSet<Id> = list.iter().map(|l| l.owner).collect();
            let (list, many) = if owners.len() <= 1 || many_groups + list.len() <= 7 { (list, None) } else { (list.into_iter().take(1).map(|l| Far { owner: file, ..l }).collect(), Some(owners.len())) };
            for Far { owner, near, line } in list {
                let (n, o) = (self.port(near), self.rect(owner));
                let (cx, cy) = ((n.x + n.w / 2.0).max(0.0).min(w), (n.y + n.h / 2.0).max(0.0).min(h));
                let (dx, dy) = (o.x + o.w / 2.0 - cx, o.y + o.h / 2.0 - cy);
                let until = |d: f64, at: f64, end: f64| if d > 0.0 { (end - at) / d } else if d < 0.0 { -at / d } else { f64::INFINITY };
                let (tx, ty) = (until(dx, cx, w), until(dy, cy, h));
                let flat = tx >= ty;
                let side = &mut sides[if !flat { usize::from(dx > 0.0) } else { 2 + usize::from(dy > 0.0) }];
                if let Some(old) = side.iter_mut().find(|c| c.to == Some(owner) && c.out == line.out) { old.lines.push((near, line)); continue }
                let b = &plan.boxes[owner];
                let text = match many { Some(many) => format!("{}  {many}", b.name), None if b.what == What::Tile => self.world.map.full(b.tile), None => b.name.clone() };
                let at = if flat { cx + if ty.is_finite() { dx * ty } else { 0.0 } } else { cy + dy * tx };
                side.push(Chip { to: Some(owner), text, out, away, kind: (b.what == What::Tile).then(|| self.world.map.tiles[b.tile].kind), at, place: Rect::default(), lines: vec![(near, line)] });
            }
        }
        for (side, mut list) in sides.into_iter().enumerate() {
            let flat = side >= 2;
            let most = if flat { 5 } else { 8 };
            list.sort_by_key(|c| std::cmp::Reverse(c.lines.len()));
            if list.len() > most {
                let more = list.split_off(most - 1);
                list.push(Chip { to: None, text: format!("{} more", more.len()), out: more[0].out, away: more[0].away, kind: None, at: more[0].at, place: Rect::default(), lines: Vec::new() });
            }
            list.sort_by(|a, b| a.at.total_cmp(&b.at));
            for chip in &mut list { chip.place = rect(0.0, 0.0, (p.wide(Font::CodeMedium, 11.5, &chip.text) + 18.0).min(230.0), 21.0); }
            // next to each other, as close as they can be to where the arrow would leave
            let long = |c: &Chip| if flat { c.place.w } else { c.place.h } + 5.0;
            let mut from: f64 = 8.0;
            let mut starts: Vec<f64> = list.iter().map(|c| { let start = from.max(c.at - long(c) / 2.0); from = start + long(c); start }).collect();
            let mut to = if flat { w } else { h } - 8.0;
            for (start, chip) in starts.iter_mut().zip(&list).rev() { *start = start.min(to - long(chip)).max(8.0); to = *start; }
            for (mut chip, start) in list.into_iter().zip(starts) {
                (chip.place.x, chip.place.y) = match side { 0 => (8.0, start), 1 => (w - chip.place.w - 8.0, start), 2 => (start, 8.0), _ => (start, h - chip.place.h - 8.0) };
                self.chips.push(chip);
            }
        }
        stays
    }

    fn draw_chips(&self, p: &mut Painter) {
        for chip in &self.chips {
            let (r, over) = (chip.place, self.hover.chip == Some((chip.to, chip.out)));
            p.fill(r, 6.0, color(if over { 0x2B2B2B } else { 0x191919 }));
            p.border(r, 6.0, if over { 1.75 } else { 1.0 }, if chip.out { OUT } else { IN });
            p.squeezed(r.x + 9.0, r.y + r.h / 2.0 + 0.5, Side::Left, Font::CodeMedium, 11.5, r.w - 16.0, chip.kind.map_or(color(0xDBDBDB), |k| COLORS[kind_color(k)]), &chip.text);
        }
    }

    // a box too small for its name, or a folder with no room for what it's for: you see it when you point at it
    fn name_hovered(&self, p: &mut Painter) {
        let Some(id) = self.hover.at else { return };
        let b = &self.plan.boxes[id];
        if b.what == What::Member || self.openness(id) > 0.5 { return }
        let r = self.rect(id);
        let put = |wide: f64| (r.x + r.w / 2.0 - wide / 2.0).min(self.w - wide - 4.0).max(4.0);
        if b.what == What::Folder {
            if b.note.is_empty() || self.told.contains(&id) { return }
            let lines = wrap(p, &b.note, Font::Ui, 12.5, 300.0, " ");
            let wide = lines.iter().map(|l| p.wide(Font::Ui, 12.5, l)).fold(0.0, f64::max) + 20.0;
            let high = lines.len() as f64 * 17.0 + 12.0;
            let (left, top) = (put(wide), if r.bottom() + high + 10.0 < self.h { r.bottom() + 6.0 } else { r.y - high - 6.0 });
            p.fill(rect(left, top, wide, high), 7.0, color(0x2B2B2B));
            for (i, line) in lines.iter().enumerate() { p.text(left + 10.0, top + 15.0 + i as f64 * 17.0, Font::Ui, 12.5, color(0xDBDBDB), line); }
            return;
        }
        let name = if b.what == What::Tile { self.world.map.full(b.tile) } else { b.name.clone() };
        if r.w > letters(&name) as f64 * 8.5 + 20.0 && r.h > 22.0 { return }
        let font = if b.what == What::File { Font::UiBold } else { Font::CodeBold };
        let wide = p.wide(font, 12.5, &name) + 16.0;
        let (left, top) = (put(wide), if r.y > 30.0 { r.y - 27.0 } else { r.bottom() + 5.0 });
        p.fill(rect(left, top, wide, 22.0), 6.0, color(0x2B2B2B));
        let ink = match b.what { What::Tile => COLORS[kind_color(self.world.map.tiles[b.tile].kind)], What::File => WHITE, _ => COLORS[crate::code::TYPE] };
        p.text(left + 8.0, top + 11.5, font, 12.5, ink, &name);
    }

    // a tile, or the closed box it's hidden in
    fn visible(&self, end: End) -> End {
        let (mut shown, mut up) = (end, match end { End::Box(id) => self.plan.boxes[id].parent, End::Line(tile, _) => Some(tile) });
        while let Some(id) = up { if self.openness(id) < 0.5 { shown = End::Box(id); } up = self.plan.boxes[id].parent; }
        shown
    }
    pub fn visible_box(&self, id: Id) -> Id { match self.visible(End::Box(id)) { End::Box(id) | End::Line(id, _) => id } }

    fn precise(&self, end: End) -> bool { match end { End::Line(..) => true, End::Box(id) => self.plan.is_member(id) } }

    fn draw_arrows(&mut self, p: &mut Painter) {
        let plan = self.plan.clone();
        if !self.lines.is_empty() {
            let many = self.quiet && self.lines.len() > 14;
            let bad = self.about.map(|n| crate::marks::ink(self.problems[n].problem.level));
            let ink = |out: bool| bad.unwrap_or(if out { OUT } else { IN });
            let mut lines = if self.quiet { self.lines.clone() } else { self.leaving(p) };
            let mut leave = Vec::new();
            for chip in &self.chips {
                for &(near, line) in &chip.lines {
                    // it starts at the part you can see
                    let part = self.port(near).both(&rect(0.0, 0.0, self.w, self.h));
                    leave.push((line, if chip.away { (chip.place, part) } else { (part, chip.place) }, chip.out, self.precise(near)));
                }
            }
            for (line, (a, b), out, level) in leave { self.arrow(p, (line.from, line.to), a, b, if out { OUT } else { IN }.part(0.8), 1.5, level, line.dash); }
            // solid ones first: if one of several changes something, that's what you see
            lines.sort_by_key(|l| l.dash);
            let mut seen = HashSet::new();
            for line in lines {
                let (a, b) = (self.visible(line.from), self.visible(line.to));
                let spot = |end: End| match end { End::Box(id) => (plan.boxes[id].x.to_bits(), plan.boxes[id].y.to_bits()), End::Line(tile, line) => (plan.boxes[tile].x.to_bits(), plan.y_of(tile, line as f64).to_bits()) };
                if a == b || !seen.insert((spot(a), spot(b))) { continue }
                let (much, thick) = if many { (0.2, 1.25) } else { ((0.95 - line.step as f64 * 0.12).max(0.5), 1.75) };
                self.arrow(p, (a, b), self.port(a), self.port(b), ink(line.out).part(much), thick, self.precise(a) || self.precise(b), line.dash);
            }
            for line in self.trail.clone() {
                let (a, b) = (self.visible(line.from), self.visible(line.to));
                if a != b { self.arrow(p, (a, b), self.port(a), self.port(b), if line.out { OUT } else { IN }, 2.25, false, false); }
            }
        }
    }

    // How far you are into the folder in the middle of the screen says how its arrows look
    fn fade_links(&mut self, now: f64) -> bool {
        let far = |f: Id| { let b = &self.plan.boxes[f]; (b.x - self.camera.x).max(self.camera.x - b.x - b.w).max(0.0).hypot((b.y - self.camera.y).max(self.camera.y - b.y - b.h).max(0.0)) };
        let Some((files, deep)) = self.plan.folders.iter().zip(&self.levels).min_by(|a, b| far(*a.0).total_cmp(&far(*b.0))).map(|f| *f.1) else { return false };
        let (files, deep) = (files.max(self.fit * 2.5), deep.max(self.fit * 5.0));
        let between = |low: f64, high: f64| ((self.camera.zoom / low).ln() / (high / low).ln()).clamp(0.0, 1.0);
        let goal = (between(files * 0.9, files * 1.4), 1.0 - between(deep, deep * 1.7));
        let step = ((now - self.last) / (FADE * 2.0)).clamp(0.0, 1.0);
        let to = |from: f64, goal: f64| from + (goal - from).clamp(-step, step);
        // the first time it's there at once
        let next = self.links.map_or(goal, |l| (to(l.0, goal.0), to(l.1, goal.1)));
        self.links = Some(next);
        next != goal
    }

    // Which folders use each other. Lines at first, dots once you see what's in the files, and gone when you're reading functions
    fn folder_arrows(&mut self, p: &mut Painter, part: f64) {
        let plan = self.plan.clone();
        let (dots, alpha) = self.links.unwrap_or((0.0, 1.0));
        let alpha = alpha * part;
        if alpha <= 0.01 { return }
        let dash = (dots > 0.0).then_some((10.0 - dots * 7.0, dots * 6.0));
        let folder = |id: Option<Id>| id.filter(|&i| plan.boxes[i].what == What::Folder);
        let about = if self.quiet { None } else { folder(self.selected).or(folder(self.hover.at).filter(|_| self.hover.arrow.is_none())) };
        for Shown { line: Ranked { number, from: a, to: b }, share, mine } in self.shares(&self.ranks, about) {
            let arrow = &plan.arrows[number];
            if self.pairs.as_ref().is_some_and(|pairs| !pairs.contains(&number)) { continue }
            let wrong = self.world.map.broken.iter().any(|r| r.from == arrow.from && r.to == arrow.to);
            let ink = if wrong { GONE } else if !mine { GREY } else if Some(a) == about { OUT } else { IN };
            let much = if mine || wrong || self.pairs.is_some() { share.max(0.6) } else { share * if about.is_some() { 0.25 } else { 0.62 } };
            self.arrow(p, (End::Box(a), End::Box(b)), self.rect(a), self.rect(b), ink.part(alpha * much), (0.8 + (arrow.times as f64).log2() * 0.35).min(4.0).max(dots * 1.8), false, dash);
        }
    }

    // Which lines matter most now. One between two things you see takes a whole place, one that leaves the screen half of one, and
    // one that only passes by none: that one is in the way. The lines of what you point at have places of their own.
    // The last ones go over the others
    fn shares(&self, lines: &[Ranked], about: Option<Id>) -> Vec<Shown> {
        let seen = |id: Id| {
            let r = self.rect(id);
            let part = |from: f64, to: f64, room: f64| (to.min(room) - from.max(0.0)) / (to - from).min(room).max(1.0);
            (part(r.x, r.right(), self.w).min(part(r.y, r.bottom(), self.h)) * 5.0).clamp(0.0, 1.0)
        };
        let mut places = [0.0, 0.0];
        let mut list: Vec<Shown> = lines.iter().map(|&line| {
            let mine = about.is_some_and(|id| id == line.from || id == line.to);
            let here = (seen(line.from) + seen(line.to)) / 2.0;
            let place = &mut places[usize::from(mine)];
            let share = share(*place) * if mine { 1.0 } else { 0.08 + 0.92 * here };
            *place += here;
            Shown { line, share, mine }
        }).collect();
        list.reverse();
        list.sort_by_key(|l| l.mine);
        list
    }

    // inside an open folder: which files use each other
    fn file_arrows(&mut self, p: &mut Painter, folder: Id, open: f64) {
        if self.pairs.is_some() || open <= 0.0 { return }
        let plan = self.plan.clone();
        let file = |id: Option<Id>| id.map(|i| plan.file_of(i)).filter(|&f| plan.boxes[f].what == What::File);
        let about = self.selected.filter(|&s| plan.boxes[s].what == What::File).or(file(self.hover.at).filter(|_| self.hover.arrow.is_none())).filter(|&f| plan.boxes[f].parent == Some(folder));
        let list = self.inside.get(&folder).map_or(Vec::new(), |lines| self.shares(lines, about));
        for Shown { line: Ranked { number, from, to }, share, mine } in list {
            let ink = if !mine { GREY } else if Some(from) == about { OUT } else { IN };
            let much = if mine { share.max(0.5) } else { share * if about.is_some() { 0.25 } else { 0.6 } };
            self.arrow(p, (End::Box(from), End::Box(to)), self.rect(from), self.rect(to), ink.part(open * much), (0.8 + (plan.inside[number].2 as f64).log2() * 0.35).min(3.0), false, false);
        }
    }

    // a line of code or a member: arrows touch the edge of its tile, at that height
    fn port(&self, end: End) -> Rect {
        let r = self.rect_of(end);
        if !self.precise(end) { return r }
        let tile = match end { End::Line(tile, _) => tile, End::Box(id) => self.plan.boxes[id].parent.unwrap_or(id) };
        let up = self.rect(tile);
        rect(up.x, r.y, up.w, r.h.min(LINE * self.scale(tile)))
    }

    // leaves and arrives at the sides that face each other. `level`: only left or right, at half height
    #[allow(clippy::too_many_arguments)]
    fn arrow(&mut self, p: &mut Painter, it: (End, End), a: Rect, b: Rect, mut ink: Color, mut thick: f64, level: bool, dash: impl Into<Dash>) {
        let (dx, dy) = (b.x + b.w / 2.0 - a.x - a.w / 2.0, b.y + b.h / 2.0 - a.y - a.h / 2.0);
        let (gap_x, gap_y) = ((b.x - a.right()).max(a.x - b.right()), (b.y - a.bottom()).max(a.y - b.bottom()));
        let slide = |from: f64, size: f64, toward: f64| toward.max(from + size * 0.12).min(from + size * 0.88);
        let bend = |far: f64| (far * 0.45).max(18.0).min(far * 0.6);
        let points = if level && gap_x <= 24.0 { // above each other: around the right side
            let (from, to) = ((a.right(), a.y + a.h / 2.0), (b.right() + 2.0, b.y + b.h / 2.0));
            let out = from.0.max(to.0) + (26.0 + (to.1 - from.1).abs() * 0.22).min(130.0);
            [from, (out, from.1), (out, to.1), to]
        } else if level || gap_y < gap_x {
            let right = if dx >= 0.0 { 1.0 } else { -1.0 };
            let (from_y, to_y) = if level { (a.y + a.h / 2.0, b.y + b.h / 2.0) } else { (slide(a.y, a.h, a.y + a.h / 2.0 + dy * 0.3), slide(b.y, b.h, b.y + b.h / 2.0 - dy * 0.3)) };
            let from = (if right > 0.0 { a.right() } else { a.x }, from_y);
            let to = (if right > 0.0 { b.x } else { b.right() } - right * 2.0, to_y);
            let bend = bend((to.0 - from.0).abs()) * right;
            [from, (from.0 + bend, from.1), (to.0 - bend, to.1), to]
        } else {
            let down = if dy >= 0.0 { 1.0 } else { -1.0 };
            let from = (slide(a.x, a.w, a.x + a.w / 2.0 + dx * 0.3), if down > 0.0 { a.bottom() } else { a.y });
            let to = (slide(b.x, b.w, b.x + b.w / 2.0 - dx * 0.3), if down > 0.0 { b.y } else { b.bottom() } - down * 2.0);
            let bend = bend((to.1 - from.1).abs()) * down;
            [from, (from.0, from.1 + bend), (to.0, to.1 - bend), to]
        };
        if Some(it) == self.chosen_arrow { ink = WHITE; thick += 1.0; } else if Some(it) == self.hover.arrow { ink = Color(ink.0, 1.0); thick += 0.8; }
        let [from, c1, c2, to] = points;
        self.drawn.push(Drawn { points, from: it.0, to: it.1, on: self.on, faint: ink.1 < 0.06 });
        // nothing of it on screen
        let all = |f: fn(f64, f64) -> f64, n: fn(&Point) -> f64| points.iter().map(n).reduce(f).unwrap_or(0.0);
        if all(f64::max, |p| p.0) < -9.0 || all(f64::min, |p| p.0) > self.w + 9.0 || all(f64::max, |p| p.1) < -9.0 || all(f64::min, |p| p.1) > self.h + 9.0 { return }
        let (head, angle) = (5.0 + thick * 1.6, (to.1 - c2.1).atan2(to.0 - c2.0));
        let base = (to.0 - angle.cos() * head, to.1 - angle.sin() * head);
        p.path(&curve(from, c1, c2, base), thick, ink, dash.into().0);
        p.tip(to, angle, head * 1.1, ink);
    }

    // which arrow on screen goes from this one to that one
    pub fn drawn_between(&self, fits: impl Fn(End, End) -> bool) -> Option<(End, End)> { self.drawn.iter().find(|d| fits(d.from, d.to)).map(|d| (d.from, d.to)) }
}

fn section_color(section: Section) -> Color { match section { Section::Members => COLORS[crate::code::MEMBER], Section::Functions => COLORS[crate::code::FN] } }

pub fn wrap(p: &mut Painter, text: &str, font: Font, size: f64, room: f64, joint: &str) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(joint) {
        let Some(last) = lines.last_mut() else { break };
        if last.is_empty() { last.push_str(word); continue }
        let next = format!("{last}{joint}{word}");
        if p.wide(font, size, &next) > room { lines.push(word.to_string()); } else { *last = next; }
    }
    lines
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_first_lines_are_clear() {
        assert!((super::share(0.0), super::share(10.0), super::share(500.0)) == (1.0, 1.0, super::LEAST));
        assert!((1..60).all(|n| super::share(f64::from(n)) <= super::share(f64::from(n - 1))));
    }
    #[test]
    fn long_names_break() {
        let rows = |name, room: usize| super::rows(name, room as f64, |s| s.chars().count() as f64).join("|");
        assert_eq!(rows("default_types.rs", 10), "default_|types.rs");
        assert_eq!(rows("tokio-stream", 7), "tokio-|stream");
        assert_eq!(rows("IncrementalIgnoreOptions", 13), "Incremental|IgnoreOptions");
        assert_eq!(rows("flags", 2), "flags");
        assert_eq!(rows("__é_ß", 1), "__|é_|ß");
        assert_eq!(rows("", 1), "");
    }
}
