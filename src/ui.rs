use std::path::PathBuf;

use crate::ask::{Key, Mode};
use crate::changes::Since;
use crate::fonts::Font;
use crate::layout::Id;
use crate::paint::{color, rect, Color, Painter, Rect};

// what's shared by everything around the map: colors, what a click does, and the places you can click

pub const PANEL: Color = color(0x161616);
pub const RAISED: Color = color(0x202020);
pub const HOVER: Color = color(0x2B2B2B);
pub const EDGE: Color = color(0x2B2B2B);
pub const TEXT: Color = color(0xDBDBDB);
pub const DIM: Color = color(0x9B9B9B);
pub const FAINT: Color = color(0x8A8A8A);
pub const BRIGHT: Color = color(0xF0F0F0);
pub const ACCENT: Color = color(0x8CB4F5);
pub const DARK: Color = color(0x0E0E0E);

// a side of something, or a corner: -1 is left or top, 1 is right or bottom
pub type Edge = (i8, i8);

// there are things you haven't saved, and it's about to close
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Answer { Save, Drop, Stay }

#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    None,
    Go { tile: usize, line: Option<usize>, member: Option<usize> },
    Box(Option<Id>), // none: the whole map
    Mode(Option<Mode>), // a question. Back undoes it
    Look(Mode), // the same question, a bit different
    WayTo(Id),
    WayFrom(Id),
    Pin(usize),
    Tour(usize),
    TourGo(bool), // on, or back
    TourLeave,
    TourStop,
    Tidy,
    Open(usize, usize), // a tile and a line of it, in your editor
    Copy(String),
    More(usize), // of the panel
    Fold(usize),
    Back,
    Forward,
    Search,
    Tests,
    Card(usize),
    Unfold(Key),
    Choose(usize),
    CloseSearch,
    Since(Since), // compare the code with that one
    Past, // choose a commit to compare with
    Looked(bool), // seen it all. Or not, that was too early
    Read(usize), // you understand this one. Or not anymore
    Drag(Scroll),
    Page(usize, usize), // what the project says about itself, and which piece of that
    Again, // read the project once more
    Problem(bool), // the next thing the compiler says, or the one before
    Leaf(Leaf), // another page of the side bar
    Moving, // drag boxes instead of the map, or not anymore
    LetGo(Id), // what you moved in here goes back
    Undo(bool), // what you did to boxes and notes. Or do it after all
    Save,
    NewNote,
    Note(usize), // write in it. Or drag it
    NoteGo(usize), // to where it is
    NoteOff(usize),
    NoteInk(usize, usize),
    NoteSize(usize, Edge), // drag this side or corner of it
    // of the tabs, see desk.rs
    Pick, // choose a folder
    Enter(PathBuf), // open this one
    Tab(u64),
    Close(u64),
    NewTab,
    Answer(Answer),
}

// the pages of the side bar
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Leaf { #[default] Here, Project, Problems, Changes, Notes, Help }

// what can be scrolled
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scroll { Panel, Strip, Pins, Found }

// what resting on something shows
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Point {
    None,
    Tile(usize, Option<usize>), // lights up on the map
    Card(usize), // and its way in the strip, and its code a moment later
    Chip(Id),
    Code(usize, usize), // a small window with this tile, at this line
    Found(usize),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Zone { pub place: Rect, pub act: Act, pub point: Point, pub tip: String }

// everything you can click right now. The last one on top
#[derive(Default)]
pub struct Zones { pub all: Vec<Zone>, pub hot: Option<Zone> }

impl Zones {
    // true: the mouse is on it
    pub fn add(&mut self, p: &Painter, r: Rect, act: Act, point: Point, tip: &str) -> bool {
        let place = p.clip.both(&rect(r.x + p.shift.0, r.y + p.shift.1, r.w, r.h));
        if place.w <= 0.0 || place.h <= 0.0 { return false }
        let zone = Zone { place, act, point, tip: tip.into() };
        let hot = self.hot.as_ref() == Some(&zone);
        self.all.push(zone);
        hot
    }
    // nothing below it can be clicked
    pub fn block(&mut self, p: &Painter, r: Rect) { self.add(p, r, Act::None, Point::None, ""); }
    pub fn at(&self, x: f64, y: f64) -> Option<&Zone> { self.all.iter().rev().find(|z| z.place.has(x, y)) }
    pub fn clear(&mut self) { self.all.clear(); self.hot = None; }
}

// a button with text, as wide as it has to be. Gives back how wide that was
#[allow(clippy::too_many_arguments)]
pub fn button(p: &mut Painter, zones: &mut Zones, x: f64, middle: f64, text: &str, side: f64, ink: Color, back: Option<Color>, act: Act, tip: &str) -> f64 {
    let wide = p.wide(Font::Ui, 13.0, text) + side * 2.0;
    let r = rect(x, middle - 13.75, wide, 27.5);
    let hot = act != Act::None && zones.add(p, r, act, Point::None, tip);
    if let Some(back) = if hot && back != Some(ACCENT) { Some(HOVER) } else if hot { Some(color(0xA5C4F8)) } else { back } { p.fill(r, 5.0, back); }
    p.text(x + side, middle, Font::Ui, 13.0, ink, text);
    wide
}

// how far something is scrolled, and the bar on its right
#[derive(Default, Clone, Copy)]
pub struct Slide { pub at: f64, pub high: f64, pub shown: f64 }

impl Slide {
    pub fn set(&mut self, high: f64, shown: f64) { (self.high, self.shown) = (high, shown); self.by(0.0); }
    pub fn by(&mut self, by: f64) { self.at = (self.at + by).min(self.high - self.shown).max(0.0); }
    // so that this part can be seen
    pub fn show(&mut self, from: f64, to: f64) { if from < self.at { self.at = from; } else if to > self.at + self.shown { self.at = to - self.shown; } self.by(0.0); }

    pub fn draw(&self, p: &mut Painter, zones: &mut Zones, frame: Rect, what: Scroll) {
        if self.high <= self.shown + 1.0 { return }
        let long = (self.shown / self.high * frame.h).max(28.0);
        let y = frame.y + self.at / (self.high - self.shown) * (frame.h - long);
        let hot = zones.add(p, rect(frame.right() - 11.0, y, 11.0, long), Act::Drag(what), Point::None, "");
        p.fill(rect(frame.right() - 8.0, y + 2.0, 5.0, long - 4.0), 2.5, color(if hot { 0x5A5A5A } else { 0x383838 }));
    }
    // the bar was moved this far
    pub fn drag(&mut self, by: f64) {
        let long = (self.shown / self.high.max(1.0) * self.shown).max(28.0);
        self.by(by * (self.high - self.shown) / (self.shown - long).max(1.0));
    }
}
