use std::collections::HashSet;
use std::rc::Rc;

use indexmap::IndexMap;

use crate::ask::Data;
use crate::data::Tile;
use crate::fonts::Font;
use crate::layout::{letters, Id, What, LINE, PAD};
use crate::paint::{color, rect, Color, Painter, Point, Rect, Side};
use crate::problems::{At, Checked, Level, Lines, Moment, Problem};
use crate::view::{Camera, End, Line, View, GONE, WHITE};

// what the compiler says, drawn on the map

pub const WARN: Color = color(0xD69A4C);
const QUIET: Color = color(0xB4B4B4);
const PAPER: Color = color(0x1C1C1C);
const SIGN: f64 = 11.5; // how big its letters are
const WIDEST: f64 = 420.0;

pub struct Found { pub problem: Rc<Problem>, pub at: Vec<At> } // where each of its places is on this map
// on a line of a tile. `spot`: which place of that problem
#[derive(Clone, Copy)]
pub struct Mark { pub line: usize, pub from: usize, pub to: usize, pub problem: usize, pub spot: usize }
// on the corner of a closed box. `one`: the only problem in there
pub struct Badge { pub place: Rect, pub id: Id, pub one: Option<usize> }

pub fn ink(level: Level) -> Color { match level { Level::Error => GONE, Level::Warning => WARN } }

// ○ it starts, ✕ that can't be, ● it's still needed. Or only a dot: this is what it's about
pub fn glyph(p: &mut Painter, moment: Option<Moment>, main: bool, x: f64, y: f64, r: f64, bad: Color) {
    match moment {
        Some(Moment::Trouble) => for (a, b) in [((-r, -r), (r, r)), ((-r, r), (r, -r))] { p.path(&[(x + a.0, y + a.1), (x + b.0, y + b.1)], r * 0.55, bad, None); },
        Some(Moment::Start) => p.ring(x, y, r, r * 0.42, WHITE),
        Some(Moment::Needed) => p.dot(x, y, r, WHITE),
        None if main => p.dot(x, y, r, bad),
        None => p.ring(x, y, r, r * 0.42, QUIET),
    }
}

impl View {
    // Everything the compiler said, on the map of now
    pub fn set_problems(&mut self, checked: &Checked) {
        let world = self.world.clone();
        let mut lines = Lines::new(&world.map);
        self.problems = checked.list.iter().map(|p| Found { at: lines.place(p), problem: Rc::new(p.clone()) }).collect();
        self.about = None;
        self.badges.clear();
        self.marked.clear();
        for (problem, found) in self.problems.iter().enumerate() {
            for (spot, at) in found.at.iter().enumerate() {
                if let At::Line { tile, line, from, to } = *at { self.marked.entry(tile).or_default().push(Mark { line, from, to, problem, spot }); }
            }
        }
    }

    pub fn box_of(&self, at: At) -> Option<Id> {
        match at {
            At::Line { tile, .. } | At::Tile(tile) => self.plan.tiles[tile],
            At::Block(tile) => self.plan.tiles[tile].map(|id| self.plan.boxes[id].parent.filter(|&up| self.plan.boxes[up].what == What::Block).unwrap_or(id)),
            At::File(file) | At::Changed(file) => self.plan.folders.iter().flat_map(|&f| &self.plan.boxes[f].children).copied().find(|&b| self.plan.boxes[b].file == file),
            At::Away => None,
        }
    }
    // is there an error in it
    pub fn wrong(&self, tile: usize) -> bool { self.marked.get(&tile).is_some_and(|m| m.iter().any(|m| m.spot == 0 && self.problems[m.problem].problem.level == Level::Error)) }
    // where it mainly is
    pub fn home_of(&self, problem: usize) -> Option<Id> { self.problems[problem].at.first().and_then(|&at| self.box_of(at)) }
    // the problems in this box, errors first
    pub fn problems_in(&self, id: Id) -> Vec<usize> { (0..self.problems.len()).filter(|&n| self.home_of(n).is_some_and(|home| self.plan.up(home).any(|b| b == id))).collect() }
    // only in the tests, and you don't see those now
    pub fn hidden(&self, problem: usize) -> bool { matches!(self.problems[problem].at.first(), Some(&(At::Line { tile, .. } | At::Tile(tile) | At::Block(tile))) if self.plan.tiles[tile].is_none()) || (self.home_of(problem).is_none() && matches!(self.problems[problem].at.first(), Some(At::File(_)))) }
    pub fn problem(&self, key: &str) -> Option<usize> { self.problems.iter().position(|f| f.problem.key == key) }

    // --- one problem: everything it's about lights up

    pub fn ask_problem(&mut self, key: &str) -> Option<Data> {
        let number = self.problem(key)?;
        self.about = Some(number);
        let found = &self.problems[number];
        let end = |at: At| match at { At::Line { tile, line, .. } => self.plan.tiles[tile].map(|id| End::Line(id, line)), other => self.box_of(other).map(End::Box) };
        let ends: Vec<Option<End>> = found.at.iter().map(|&at| end(at)).collect();
        let inside = |end: End| match end { End::Box(id) | End::Line(id, _) => id };
        let bad = ink(found.problem.level);
        let tiles: Vec<usize> = found.at.iter().filter_map(|at| match *at { At::Line { tile, .. } | At::Tile(tile) => Some(tile), _ => None }).collect();
        let mut seen: HashSet<Id> = HashSet::new();
        let mut lines = Vec::new();
        if let Some(from) = ends.first().copied().flatten() {
            seen.insert(inside(from));
            // one line to each other box. In the same one you can see it yourself
            for to in ends.iter().skip(1).flatten() { if seen.insert(inside(*to)) { lines.push(Line { from, to: *to, out: true, step: 0, dash: false }); } }
        }
        for (n, tile) in tiles.into_iter().enumerate() { self.light(tile, n.min(1), if n == 0 { bad } else { QUIET }); }
        self.lines.extend(lines);
        Some(Data::Problem(number))
    }

    // Close enough to read it. All of it if that fits, and else the main place: the others have a sign at the edge
    pub fn aim_problem(&self) -> Option<Camera> {
        let found = &self.problems[self.about?];
        let first = found.at.first()?;
        let home = self.box_of(*first)?;
        let mut boxes: Vec<Id> = found.at.iter().filter_map(|&at| self.box_of(at)).collect();
        boxes.sort_unstable();
        boxes.dedup();
        if boxes.len() > 1 && boxes.iter().all(|&b| self.plan.is_tile(b)) {
            let all = self.aim_all(&boxes);
            if boxes.iter().all(|&b| self.readable_at(b, all.zoom * 0.98)) { return Some(all) }
        }
        let mut to = self.aim(Some(home));
        // a long one: the lines it's about have to be on screen
        let lines: Vec<f64> = found.at.iter().filter_map(|&at| match at { At::Line { line, .. } if self.box_of(at) == Some(home) => Some(self.plan.y_of(home, line as f64)), _ => None }).collect();
        if let (Some(top), Some(bottom)) = (lines.iter().copied().reduce(f64::min), lines.iter().copied().reduce(f64::max)) {
            let half = (self.h / 2.0 - 60.0).max(10.0) / to.zoom;
            if top < to.y - half || bottom > to.y + half { to.y = if bottom - top < half * 2.0 { (top + bottom) / 2.0 } else { lines[0] }; }
        }
        Some(to)
    }
    // to one of the others
    pub fn aim_sign(&self, sign: usize) -> Option<Camera> {
        let &(_, id, line) = self.signs.get(sign)?;
        let mut to = self.aim(Some(id));
        if self.plan.is_tile(id) { let (y, half) = (self.plan.y_of(id, line as f64), self.h / 2.0 / to.zoom); if (y - to.y).abs() > half - 60.0 / to.zoom { to.y = y; } }
        Some(to)
    }

    // --- in the code

    // the lines it's about, when you asked for one: the others step back
    pub fn told_lines(&self, tile: usize) -> Option<HashSet<usize>> {
        let about = self.about?;
        let lines: HashSet<usize> = self.marked.get(&tile)?.iter().filter(|m| m.problem == about).map(|m| m.line).collect();
        (!lines.is_empty()).then_some(lines)
    }

    // a wave below what's wrong, and behind the line what the compiler says about it
    #[allow(clippy::too_many_arguments)]
    pub fn draw_mistakes(&self, p: &mut Painter, tile: usize, code: &Tile, r: Rect, zoom: f64, alpha: f64, seen: (usize, usize), y: &dyn Fn(usize) -> f64) {
        let Some(marks) = self.marked.get(&tile) else { return };
        let (char, left, line) = (self.char_width * zoom, r.x + PAD * zoom, LINE * zoom);
        let mut said: HashSet<usize> = HashSet::new();
        // errors come first in the list, so they get the place behind the line
        for mark in marks.iter().filter(|m| m.line >= seen.0 && m.line < seen.1) {
            let one = &self.problems[mark.problem].problem;
            let (spot, about) = (&one.spots[mark.spot], self.about == Some(mark.problem));
            if !spot.main && !about || self.about.is_some() && !about { continue }
            let ink = if spot.main { ink(one.level) } else { QUIET };
            let (from, to, low) = (left + mark.from as f64 * char, left + mark.to as f64 * char, y(mark.line) + line * 0.9);
            if spot.main { p.path(&wave(from, to.max(from + char), low, zoom), zoom.max(0.8) * 1.1, ink.part(alpha), None); } else { p.fill(rect(from, low, to - from, zoom.max(0.8)), 0.0, ink.part(alpha)); }
            if !spot.main || about || !said.insert(mark.line) { continue }
            let (x, size) = (left + (letters(&code.code[mark.line]) as f64 + 2.0) * char, 11.5 * zoom);
            let room = r.right() - 8.0 * zoom - x;
            if room < 70.0 * zoom || size < 6.0 { continue }
            let words = p.cut(Font::Ui, size, room, &one.short().replace('`', ""));
            p.text(x, y(mark.line) + line / 2.0, Font::Ui, size, ink.part(alpha * 0.9), &words);
        }
        self.draw_borrow(p, tile, r, zoom, alpha, y);
    }

    // The life of a borrow, beside the code: from where it starts to where it's needed the last time, and what's in its way
    fn draw_borrow(&self, p: &mut Painter, tile: usize, r: Rect, zoom: f64, alpha: f64, y: &dyn Fn(usize) -> f64) {
        let Some(about) = self.about else { return };
        let one = &self.problems[about].problem;
        let all: Vec<(Moment, usize)> = self.marked[&tile].iter().filter(|m| m.problem == about).filter_map(|m| Some((one.spots[m.spot].moment?, m.line))).collect();
        let (Some(first), Some(last)) = (all.iter().map(|m| m.1).min(), all.iter().map(|m| m.1).max()) else { return };
        let (x, middle) = (r.x + PAD * 0.52 * zoom, |line: usize| y(line) + LINE * zoom / 2.0);
        if last > first { p.path(&[(x, middle(first)), (x, middle(last))], zoom.max(0.8), QUIET.part(alpha), Some((3.0 * zoom, 3.0 * zoom))); }
        for (moment, line) in all {
            p.dot(x, middle(line), 5.0 * zoom, color(0x0F0F0F).part(alpha)); // the line stops around it
            glyph(p, Some(moment), false, x, middle(line), 3.3 * zoom, ink(one.level));
        }
    }

    // the problem whose words or wave are here
    pub fn mistake_at(&self, tile: usize, line: usize, column: f64) -> Option<usize> {
        let end = letters(&self.world.map.tiles[tile].code[line]) as f64 + 1.0;
        let main = |m: &&Mark| m.line == line && self.problems[m.problem].problem.spots[m.spot].main;
        let marks = self.marked.get(&tile)?;
        marks.iter().filter(main).find(|m| column >= m.from as f64 && column < m.to as f64).or_else(|| marks.iter().find(main).filter(|_| column > end)).map(|m| m.problem)
    }

    // --- from far away

    // how many problems there are in a closed box, on its corner. A box that's too small for a number gets a dot
    pub fn draw_badges(&mut self, p: &mut Painter) {
        self.badges.clear();
        let mut boxes: IndexMap<Id, Vec<usize>> = IndexMap::new();
        for number in 0..self.problems.len() {
            if self.about.is_some_and(|a| a != number) { continue }
            let Some(home) = self.home_of(number) else { continue };
            let id = self.visible_box(home);
            // you can read it already
            if id == home && self.plan.is_tile(id) && self.openness(id) > 0.5 && !matches!(self.problems[number].at[0], At::Tile(_)) { continue }
            boxes.entry(id).or_default().push(number);
        }
        for (id, list) in boxes {
            let r = self.rect(id);
            if r.x > self.w || r.y > self.h || r.right() < 0.0 || r.bottom() < 0.0 { continue }
            let errors = list.iter().filter(|&&n| self.problems[n].problem.level == Level::Error).count();
            let (many, bad) = if errors > 0 { (errors, true) } else { (list.len(), false) };
            let words = if many > 99 { "99+".into() } else { many.to_string() };
            let over = self.hover.badge == Some(id);
            let place = if r.w < 34.0 || r.h < 16.0 {
                let size = if bad { 4.0 } else { 3.0 };
                p.dot(r.x + 1.0, r.y + 1.0, size + 1.5, color(0x0A0A0A));
                p.dot(r.x + 1.0, r.y + 1.0, size, if bad { GONE } else { WARN });
                rect(r.x - 6.0, r.y - 6.0, 14.0, 14.0)
            } else {
                let wide = p.wide(Font::UiBold, 11.0, &words) + 11.0;
                let place = rect(r.x - 5.0, r.y - 8.0, wide.max(17.0), 17.0);
                p.fill(rect(place.x - 1.5, place.y - 1.5, place.w + 3.0, place.h + 3.0), 10.0, color(0x0A0A0A));
                // errors are full, warnings only have an edge
                if bad { p.fill(place, 8.5, if over { color(0xFF9A9A) } else { GONE }); } else { p.fill(place, 8.5, if over { color(0x3A2F20) } else { PAPER }); p.border(place, 8.5, 1.25, WARN); }
                p.squeezed(place.x + place.w / 2.0, place.y + 9.0, Side::Middle, Font::UiBold, 11.0, place.w, if bad { color(0x140808) } else { WARN }, &words);
                place
            };
            self.badges.push(Badge { place, id, one: (list.len() == 1).then(|| list[0]) });
        }
    }

    // What it says about each place, right there on the map. In code you can read it's behind the line, and else below the closed box.
    // A place that isn't on screen has its words at the edge, with its line of code: so you never have to go and look
    pub fn draw_signs(&mut self, p: &mut Painter) {
        self.signs.clear();
        let Some(number) = self.about else { return };
        let Found { problem, at } = &self.problems[number];
        let bad = ink(problem.level);
        let words = |row: &[usize]| {
            let all: Vec<String> = row.iter().map(|&n| { let s = &problem.spots[n]; if s.words.is_empty() && s.main { &problem.what } else { &s.words } }.replace('`', "")).filter(|w| !w.is_empty()).collect();
            all.join(", ")
        };
        let window = rect(0.0, 0.0, self.w, self.h);
        let seen = |r: &Rect| { let both = r.both(&window); both.w > 0.0 && both.h > 0.0 };
        let (mut closed, mut taken): (IndexMap<Id, Vec<Vec<usize>>>, Vec<(Rect, Id, usize)>) = (IndexMap::new(), Vec::new());
        for row in problem.in_rows() {
            let n = row[0];
            let Some(home) = self.box_of(at[n]) else { continue };
            let id = self.visible_box(home);
            let (high, main) = (LINE * self.scale(id), row.iter().any(|&n| problem.spots[n].main));
            let At::Line { tile, line, .. } = at[n] else { closed.entry(id).or_default().push(row); continue };
            let r = self.rect_of(End::Line(home, line));
            if id != home || self.openness(id) <= 0.5 || high < 13.0 || !seen(&r) { closed.entry(id).or_default().push(row); continue }
            let (zoom, text) = (self.scale(id), words(&row));
            if text.is_empty() { continue }
            let (h, size) = (high.min(21.0), SIGN.min(high * 0.62));
            let start = r.x + (PAD + (letters(&self.world.map.tiles[tile].code[line]) as f64 + 1.5) * self.char_width) * zoom;
            let room = (self.w - 8.0 - start).max(180.0);
            let text = p.cut(Font::UiMedium, size, room - 28.0, &text);
            let wide = p.wide(Font::UiMedium, size, &text) + 28.0;
            // no room behind it? Then it covers the end of that line
            let place = rect(start.min(self.w - 8.0 - wide), r.y + (r.h - h) / 2.0, wide, h);
            sign(p, place, if main { bad } else { QUIET }, false);
            glyph(p, problem.spots[n].moment, main, place.x + 11.0, place.y + h / 2.0, 3.3, bad);
            p.text(place.x + 20.0, place.y + h / 2.0 + 0.5, Font::UiMedium, size, WHITE, &text);
            taken.push((place, home, line));
        }
        for (id, list) in closed {
            let r = self.rect(id);
            let (gone, inside) = (!seen(&r), self.openness(id) > 0.5);
            let away = gone || inside;
            let mut rows: Vec<(usize, bool, Vec<(Font, Color, String)>)> = Vec::new();
            for row in list.iter().take(4) {
                let n = row[0];
                let mut lines = Vec::new();
                if away && rows.is_empty() { lines.push((Font::UiMedium, QUIET, match at[n] { At::Line { tile, .. } | At::Tile(tile) => self.world.map.full(tile), _ => self.plan.boxes[id].name.clone() })); }
                if !matches!(at[n], At::Changed(_)) { lines.push((Font::Code, color(0xCFCFCF), problem.spots[n].text.trim().to_string())); }
                lines.push((Font::UiMedium, WHITE, words(row)));
                lines.retain(|l| !l.2.is_empty());
                for line in &mut lines { line.2 = p.cut(line.0, SIGN, WIDEST - 34.0, &line.2); }
                rows.push((n, row.iter().any(|&n| problem.spots[n].main), lines));
            }
            let wide = rows.iter().flat_map(|r| &r.2).map(|l| p.wide(l.0, SIGN, &l.2)).fold(0.0, f64::max) + 34.0;
            let high = rows.iter().map(|r| r.2.len() as f64 * 16.0 + 4.0).sum::<f64>() + 8.0;
            let (right, low) = ((self.w - 8.0 - wide).max(8.0), (self.h - 8.0 - high).max(8.0));
            // an open box you see, but none of its code: next to its name
            let x = if gone { r.x + (r.w - wide) / 2.0 } else if inside { r.right() - wide - 8.0 } else { r.x }.clamp(8.0, right);
            let y = if inside && !gone { r.y + 6.0 } else if gone { r.y + (r.h - high) / 2.0 } else if r.bottom() + 7.0 <= low { r.bottom() + 7.0 } else { r.y - high - 7.0 }.clamp(8.0, low);
            // not on top of another one: right below it, or right above it
            let free = |y: f64| y >= 8.0 && y <= low && taken.iter().all(|t| { let both = t.0.both(&rect(x, y, wide, high)); both.w <= 0.0 || both.h <= 0.0 });
            let mut tries: Vec<f64> = std::iter::once(y).chain(taken.iter().flat_map(|t| [t.0.bottom() + 5.0, t.0.y - high - 5.0])).filter(|&y| free(y)).collect();
            tries.sort_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()));
            let place = rect(x, tries.first().copied().unwrap_or(y), wide, high);
            sign(p, place, if rows.iter().any(|r| r.1) { bad } else { QUIET }, self.hover.sign.is_some_and(|n| n == taken.len()));
            let mut y = place.y + 14.5;
            for (n, main, lines) in &rows {
                glyph(p, problem.spots[*n].moment, *main, place.x + 13.0, y, 3.6, bad);
                for (font, ink, text) in lines { p.text(place.x + 24.0, y, *font, SIGN, *ink, text); y += 16.0; }
                y += 4.0;
            }
            let first = list[0][0];
            taken.push((place, self.box_of(at[first]).unwrap_or(id), match at[first] { At::Line { line, .. } => line, _ => 0 }));
        }
        self.signs = taken;
    }
}

fn sign(p: &mut Painter, r: Rect, edge: Color, over: bool) {
    p.shadow(rect(r.x, r.y + 2.0, r.w, r.h), 6.0, 10.0, color(0).part(0.7));
    p.fill(r, 6.0, if over { color(0x2B2B2B) } else { PAPER });
    p.border(r, 6.0, 1.25, edge.part(0.9));
}

fn wave(from: f64, to: f64, y: f64, zoom: f64) -> Vec<Point> {
    let step = 2.6 * zoom.max(0.5);
    let many = (((to - from) / step).ceil().max(1.0) as usize).min(400);
    (0..=many).map(|i| ((from + i as f64 * step).min(to), y + if i % 2 == 0 { 1.1 } else { -1.1 } * zoom)).collect()
}

