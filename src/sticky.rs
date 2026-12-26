use serde::{Deserialize, Serialize};

use crate::fonts::Font;
use crate::layout::{Id, Plan, What};
use crate::paint::{color, rect, Color, Painter, Rect, Side};
use crate::ui::{Act, Edge, Point, Zones};

// Your own notes on the map. A note sticks to a box: when that moves, the note goes along

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub text: String,
    pub on: Vec<String>, // the box it's on, and everything around that one: is it gone? Then the next one
    pub x: f64, pub y: f64, // from the corner of that box, in its units
    pub k: f64, // how big it is there: it's 100% at the zoom you made it at, or gave it another size at
    pub wide: f64,
    pub high: f64, // at least. 0: as high as its text
    pub ink: usize,
}

const PAPER: [Color; 4] = [color(0xEBD57A), color(0xF0A9B8), color(0xA8D8A0), color(0xA6C8F0)];
const INK: Color = color(0x1D1A12);
const TOP: f64 = 22.0;
const SIDE: f64 = 11.0;
const LINE: f64 = 18.5;
const SIZE: f64 = 13.5;
pub const WIDE: f64 = 230.0;
pub const LEAST: (f64, f64) = (120.0, TOP + LINE + 11.0); // smaller than this and you can't use it
pub const MOST_WIDE: f64 = 1900.0;
pub const FAR: f64 = 0.5; // smaller than this it's only a square
pub const EDGES: [Edge; 8] = [(0, -1), (0, 1), (-1, 0), (1, 0), (-1, -1), (1, -1), (-1, 1), (1, 1)]; // corners are on top of sides
const MOST: usize = 10_000; // letters

// where it is on the map, and how much bigger than one unit
pub struct Spot { pub x: f64, pub y: f64, pub k: f64, pub on: Option<Id>, pub lost: bool }

impl Note {
    #[cfg(feature = "check")]
    pub fn fine(&self) -> bool { [self.x, self.y].iter().all(|n| n.abs() < 1e8) && self.k > 1e-6 && self.k < 1e6 && (100.0..2000.0).contains(&self.wide) && (0.0..1e5).contains(&self.high) }
    // it comes from a file, and only what's strange in it is replaced
    pub fn repair(&mut self) {
        if ![self.x, self.y].iter().all(|n| n.abs() < 1e8) { (self.x, self.y) = (12.0, 12.0); }
        if !(self.k > 1e-6 && self.k < 1e6) { self.k = 1.0; }
        if !(100.0..2000.0).contains(&self.wide) { self.wide = WIDE; }
        if !(0.0..1e5).contains(&self.high) { self.high = 0.0; }
    }

    pub fn spot(&self, plan: &Plan, number: usize) -> Spot {
        let found = self.on.iter().enumerate().find_map(|(i, key)| Some((i, plan.find(key)?)));
        match found {
            Some((i, id)) => {
                let b = &plan.boxes[id];
                let (x, y) = if i == 0 { (self.x, self.y) } else { (12.0, 12.0) }; // what it was on is gone
                Spot { x: b.x + x * b.k, y: b.y + y * b.k, k: self.k * b.k, on: Some(id), lost: i > 0 }
            }
            None => { let k = (plan.w / 4000.0).max(1.0); Spot { x: (number % 8) as f64 * 250.0 * k, y: -60.0 * k, k, on: None, lost: true } }
        }
    }

    // sticks it to a box, or to the closest folder when it's next to everything
    pub fn stick(&mut self, plan: &Plan, on: Option<Id>, x: f64, y: f64, k: f64) {
        let far = |id: &Id| { let b = &plan.boxes[*id]; (b.x - x).max(x - b.x - b.w).max(0.0).hypot((b.y - y).max(y - b.y - b.h).max(0.0)) };
        let Some(id) = on.or_else(|| plan.folders.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b)))) else { return };
        let b = &plan.boxes[id];
        (self.x, self.y, self.k) = ((x - b.x) / b.k, (y - b.y) / b.k, k / b.k);
        self.on = plan.up(id).filter(|&u| plan.boxes[u].what != What::Block).map(|u| plan.key(u).to_string()).collect();
    }

    // its first words, for a list
    pub fn first(&self) -> String { let line = self.text.lines().find(|l| !l.trim().is_empty()).unwrap_or("…").trim(); line.chars().take(120).collect() }
    pub fn paper(&self) -> Color { PAPER[self.ink % PAPER.len()] }
}

// words you're typing
#[derive(Default, Clone)]
pub struct Typing { pub text: Vec<char>, pub cursor: usize, pub all: bool } // all: everything is selected

impl Typing {
    pub fn new(text: &str) -> Self { let text: Vec<char> = text.chars().collect(); Self { cursor: text.len(), text, all: false } }
    pub fn typed(&self) -> String { self.text.iter().collect() }
    fn over(&mut self) -> bool { let all = std::mem::take(&mut self.all); if all { self.text.clear(); self.cursor = 0; } all }
    pub fn write(&mut self, words: &str, lines: bool) {
        self.over();
        for c in words.chars().filter(|&c| !c.is_control() || (lines && c == '\n')) { if self.text.len() >= MOST { return } self.text.insert(self.cursor.min(self.text.len()), c); self.cursor += 1; }
    }
    // `word`: all of it, back to the space before
    pub fn erase(&mut self, word: bool) {
        if self.over() { return }
        let start = if word { self.text[..self.cursor].iter().rposition(|c| !c.is_whitespace()).and_then(|end| self.text[..end].iter().rposition(|c| c.is_whitespace())).map_or(0, |at| at + 1) } else { self.cursor.saturating_sub(1) };
        self.text.drain(start..self.cursor);
        self.cursor = start;
    }
    pub fn delete(&mut self) { if !self.over() && self.cursor < self.text.len() { self.text.remove(self.cursor); } }
    pub fn move_to(&mut self, at: usize) { self.all = false; self.cursor = at.min(self.text.len()); }
}

// the note you're writing now
pub struct Writing { pub note: usize, pub line: Typing, lines: Vec<(usize, usize)>, place: Rect, size: f64 }

impl Writing {
    pub fn new(note: usize, text: &str) -> Self { Self { note, line: Typing::new(text), lines: Vec::new(), place: Rect::default(), size: 1.0 } }

    fn row(&self) -> usize { self.lines.iter().rposition(|l| l.0 <= self.line.cursor).unwrap_or(0) }
    // to the line above or below, about as far from the left
    pub fn step(&mut self, down: bool) {
        let row = self.row();
        let Some(&(start, _)) = self.lines.get(row) else { return };
        let next = if down { row + 1 } else { row.wrapping_sub(1) };
        let to = match self.lines.get(next) { Some(&(from, end)) => (from + self.line.cursor - start).min(end), None => if down { self.line.text.len() } else { 0 } };
        self.line.move_to(to);
    }
    pub fn edge(&mut self, end: bool) { if let Some(&(from, to)) = self.lines.get(self.row()) { self.line.move_to(if end { to } else { from }); } }
    pub fn over(&self, x: f64, y: f64) -> bool { self.place.has(x, y) }
    pub fn click(&mut self, p: (f64, f64), wide: &mut dyn FnMut(&str) -> f64) {
        let row = (((p.1 - self.place.y) / (LINE * self.size)).max(0.0) as usize).min(self.lines.len().saturating_sub(1));
        let Some(&(from, to)) = self.lines.get(row) else { return };
        let x = p.0 - self.place.x;
        let far = |n: usize, wide: &mut dyn FnMut(&str) -> f64| wide(&self.line.text[from..n].iter().collect::<String>()) * SIZE * self.size;
        let at = (from..=to).map(|n| (n, (far(n, wide) - x).abs())).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(to, |a| a.0);
        self.line.move_to(at);
    }
}

// from which letter to which letter each line goes
fn lines(text: &[char], room: f64, mut wide: impl FnMut(&str) -> f64) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    for part in text.split(|&c| c == '\n') {
        let end = start + part.len();
        let (mut from, mut at, mut long) = (start, start, 0.0);
        while at < end {
            // a word, and the spaces behind it
            let word = text[at..end].iter().position(|c| c.is_whitespace()).map_or(end, |n| at + n);
            let next = text[word..end].iter().position(|c| !c.is_whitespace()).map_or(end, |n| word + n);
            let size = wide(&text[at..word].iter().collect::<String>());
            if long + size > room && at > from { out.push((from, at)); (from, long) = (at, 0.0); }
            if size > room { // longer than a line: cut it
                for n in at..word {
                    let one = wide(&text[n].to_string());
                    if long + one > room && n > from { out.push((from, n)); (from, long) = (n, 0.0); }
                    long += one;
                }
            } else { long += size; }
            long += wide(&text[word..next].iter().collect::<String>());
            at = next;
        }
        out.push((from, end));
        start = end + 1;
    }
    out
}

// how high it is with all of its text, at 100%
pub fn tall(p: &mut Painter, note: &Note) -> f64 {
    let text: Vec<char> = note.text.chars().collect();
    needs(note, lines(&text, note.wide - SIDE * 2.0, |s| p.wide(Font::Ui, SIZE, s)).len())
}
fn needs(note: &Note, rows: usize) -> f64 { note.high.max(TOP + rows.max(if note.high > 0.0 { 1 } else { 2 }) as f64 * LINE + 11.0) }

pub struct Drawn { pub place: Rect, pub caret: Option<Rect> }

// `at`: where its corner is, `size`: 1 is 100%. Gives back where it is, and the cursor if you're typing in it
pub fn draw(p: &mut Painter, zones: &mut Zones, note: &Note, number: usize, at: (f64, f64), size: f64, mut writing: Option<&mut Writing>) -> Option<Drawn> {
    let (paper, open) = (note.paper(), writing.is_some());
    let grab = Act::Note(number);
    if size < FAR && !open { // too far away to read: you still see there is one
        let r = rect(at.0, at.1, 15.0, 15.0);
        let hot = zones.add(p, r, grab, Point::None, &note.text);
        p.shadow(rect(r.x, r.y + 2.0, r.w, r.h), 3.0, 6.0, color(0).part(0.6));
        p.fill(r, 3.0, paper);
        p.border(r, 3.0, 1.5, if hot { color(0xFFFFFF) } else { color(0x0E0E0E) });
        for n in 0..3 { p.fill(rect(r.x + 3.5, r.y + 4.0 + f64::from(n) * 3.0, if n == 2 { 5.0 } else { 8.0 }, 1.0), 0.0, INK.part(0.7)); }
        // from here you can make it big enough to read
        zones.add(p, rect(r.right() - 4.0, r.bottom() - 4.0, 10.0, 10.0), Act::NoteSize(number, (1, 1)), Point::None, "Drag to make it readable from here");
        return Some(Drawn { place: r, caret: None });
    }
    let size = if open { size.max(0.9) } else { size };
    let wide = note.wide * size;
    let text: Vec<char> = writing.as_ref().map_or_else(|| note.text.chars().collect(), |w| w.line.text.clone());
    let list = lines(&text, note.wide - SIDE * 2.0, |s| p.wide(Font::Ui, SIZE, s));
    let r = rect(at.0, at.1, wide, needs(note, list.len()) * size);
    let frame = p.clip;
    if r.x + p.shift.0 > frame.right() || r.y + p.shift.1 > frame.bottom() || r.right() + p.shift.0 < frame.x || r.bottom() + p.shift.1 < frame.y { if !open { return None } }
    let hot = zones.add(p, r, grab, Point::None, "");
    p.shadow(rect(r.x, r.y + 5.0 * size, r.w, r.h), 4.0 * size, 16.0 * size, color(0).part(0.65));
    p.fill(r, 4.0 * size, paper);
    p.inside(rect(r.x, r.y, r.w, TOP * size), |p| p.fill(rect(r.x, r.y, r.w, TOP * size + 8.0), 4.0 * size, color(0).part(0.1)));
    if open { p.border(r, 4.0 * size, 2.0, color(0xFFFFFF)); }
    let over = |zones: &Zones| zones.hot.as_ref().is_some_and(|z| matches!(z.act, Act::Note(n) | Act::NoteOff(n) | Act::NoteInk(n, _) | Act::NoteSize(n, _) if n == number));
    let middle = r.y + TOP * size / 2.0;
    if hot || open || over(zones) {
        let (big, end) = (18.0 * size, r.right() - 13.0 * size);
        let close = rect(end - big / 2.0, middle - big / 2.0, big, big);
        if zones.add(p, close, Act::NoteOff(number), Point::None, "Throw it away (Ctrl Z brings it back)") { p.fill(close, 3.0, INK.part(0.18)); }
        p.squeezed(end, middle, Side::Middle, Font::UiBold, 14.0 * size, big, INK, "×");
        for (i, ink) in PAPER.iter().enumerate() {
            let x = r.x + (14.0 + i as f64 * 17.0) * size;
            zones.add(p, rect(x - 8.0 * size, r.y, 17.0 * size, TOP * size), Act::NoteInk(number, i), Point::None, "");
            p.dot(x, middle, 5.0 * size, *ink);
            p.ring(x, middle, 5.0 * size, if note.ink % PAPER.len() == i { 1.8 } else { 0.8 }, INK.part(0.75));
        }
    }
    let (left, top) = (r.x + SIDE * size, r.y + (TOP + 4.0) * size);
    let mut caret = None;
    if text.is_empty() { p.text(left, top + LINE * size / 2.0, Font::Ui, SIZE * size, INK.part(0.5), if open { "Type your note…" } else { "…" }); }
    if let Some(w) = &mut writing { (w.lines, w.place, w.size) = (list.clone(), rect(left, top, r.w - SIDE * 2.0 * size, r.bottom() - top), size); }
    let row = writing.as_ref().map(|w| w.row());
    for (n, &(from, to)) in list.iter().enumerate() {
        let (y, line) = (top + (n as f64 + 0.5) * LINE * size, text[from..to].iter().collect::<String>());
        if let Some(w) = &writing && w.line.all { let wide = p.wide(Font::Ui, SIZE * size, &line); p.fill(rect(left, y - LINE * size / 2.0, wide, LINE * size), 0.0, INK.part(0.25)); }
        p.text(left, y, Font::Ui, SIZE * size, INK, &line);
        if row == Some(n) && let Some(w) = &writing {
            let before: String = text[from..w.line.cursor.clamp(from, to)].iter().collect();
            let c = rect(left + p.wide(Font::Ui, SIZE * size, &before) - 0.5, y - LINE * size * 0.45, 1.6, LINE * size * 0.9);
            p.fill(c, 0.0, INK);
            caret = Some(rect(c.x + p.shift.0, c.y + p.shift.1, c.w, c.h));
        }
    }
    // every side and every corner gives it another size. You can grab it just outside too, so you don't have to aim
    let mut held = None;
    for edge in EDGES {
        let inside: f64 = if edge.1 < 0 { 4.0 } else if edge.0 != 0 && edge.1 != 0 { 13.0 } else { 6.0 }; // at the top are its buttons
        let span = |side: i8, from: f64, to: f64, room: f64| match side { -1 => (from - 7.0, 7.0 + room), 1 => (to - room, 7.0 + room), _ => (from + 5.0, (to - from - 10.0).max(1.0)) };
        let ((x, w), (y, h)) = (span(edge.0, r.x, r.right(), inside.min(r.w / 4.0)), span(edge.1, r.y, r.bottom(), inside.min(r.h / 4.0)));
        zones.add(p, rect(x, y, w, h), Act::NoteSize(number, edge), Point::None, "");
        if zones.hot.as_ref().is_some_and(|z| z.act == Act::NoteSize(number, edge)) { held = Some(edge); }
    }
    if hot || open || over(zones) { for n in 1..3 { let far = f64::from(n) * 4.0; p.path(&[(r.right() - 3.0 - far, r.bottom() - 3.0), (r.right() - 3.0, r.bottom() - 3.0 - far)], 1.2, INK.part(0.5), None); } }
    if let Some((x, y)) = held { // this is what you'd drag
        if x != 0 { p.fill(rect(if x < 0 { r.x - 1.0 } else { r.right() - 2.0 }, r.y, 3.0, r.h), 1.5, color(0xFFFFFF)); }
        if y != 0 { p.fill(rect(r.x, if y < 0 { r.y - 1.0 } else { r.bottom() - 2.0 }, r.w, 3.0), 1.5, color(0xFFFFFF)); }
    }
    Some(Drawn { place: r, caret })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing() {
        let mut s = Typing::default();
        s.write("one two", false);
        s.erase(true);
        assert_eq!(s.typed(), "one ");
        s.erase(true);
        assert_eq!(s.typed(), "");
        s.erase(false);
        s.delete();
        s.write("ăb\n", false);
        s.move_to(1);
        s.erase(false);
        assert_eq!((s.typed().as_str(), s.cursor), ("b", 0));
        s.all = true;
        s.write("x\ny", true);
        assert_eq!(s.typed(), "x\ny");
    }

    #[test]
    fn every_letter_is_on_one_line() {
        for words in ["", "\n", "a", "a b", "one two three four", "  spaces   in  between ", "averyveryverylongwordwithoutspaces and more", "ends with a line\n", "\n\nă ș ț\n"] {
            let text: Vec<char> = words.chars().collect();
            let list = lines(&text, 10.0, |s| s.chars().count() as f64);
            let mut at = 0;
            for &(from, to) in &list { assert!(from == at || (from == at + 1 && text[at] == '\n'), "{words:?} {list:?}"); assert!(to >= from); at = to; }
            assert_eq!(at, text.len(), "{words:?} {list:?}");
            assert!(list.iter().all(|l| text[l.0..l.1].iter().collect::<String>().trim_end().chars().count() <= 10), "{words:?} {list:?}");
        }
    }
}
