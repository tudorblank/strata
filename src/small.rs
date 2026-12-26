use std::collections::HashMap;

use crate::changes::{Past, Since};
use crate::code::kind_color;
use crate::data::{count, Kind, Tour};
use crate::doc::{draw_spans, flow, plain, span, write, Span};
use crate::fonts::Font;
use crate::intro::Part;
use crate::layout::{letters, Id, What};
use crate::paint::{color, rect, Color, Painter, Rect, Side};
use crate::panel::Panel;
use crate::sticky::{Note, Typing};
use crate::ui::{button, Act, Point, Scroll, Slide, Zones, ACCENT, BRIGHT, DARK, DIM, EDGE, FAINT, HOVER, PANEL, RAISED, TEXT};
use crate::view::{View, COLORS, FRESH};
use crate::world::World;

// the small things around the map: the functions you keep open, the window with code, the tour and the search

// --- functions you keep on screen while you go on: next to the map, always up to date

pub const PINS: usize = 8;
#[derive(Default)]
pub struct Pins { pub keys: Vec<String>, pub slide: Slide, across: HashMap<String, f64>, frames: Vec<(String, Rect, f64)> }

impl Pins {
    pub fn new(keys: Vec<String>) -> Self { Self { keys, ..Self::default() } }
    pub fn toggle(&mut self, key: &str) {
        if self.keys.iter().any(|k| k == key) { self.keys.retain(|k| k != key); } else { self.keys.insert(0, key.into()); self.keys.truncate(PINS); }
    }
    // a test can be hidden for a moment: it comes back with its key
    pub fn shown(&self, view: &View) -> Vec<usize> { self.keys.iter().filter_map(|k| view.plan.find(k)).filter(|&id| view.plan.is_tile(id)).map(|id| view.plan.boxes[id].tile).collect() }

    pub fn draw(&mut self, p: &mut Painter, zones: &mut Zones, view: &View, frame: Rect) {
        zones.block(p, frame);
        p.fill(frame, 0.0, PANEL);
        p.fill(rect(frame.x, frame.y, 1.0, frame.h), 0.0, EDGE);
        self.frames.clear();
        let map = &view.world.map;
        let (size, high, char) = (12.0, 17.0, view.char_width * 12.0 / 13.0);
        p.inside(rect(frame.x + 1.0, frame.y, frame.w - 1.0, frame.h), |p| {
            let mut y = frame.y - self.slide.at;
            for id in self.shown(view) {
                let tile = &map.tiles[id];
                let key = view.plan.tiles[id].map(|b| view.plan.key(b).to_string()).unwrap_or_default();
                let code = rect(frame.x + 1.0, y + 34.0, frame.w - 1.0, tile.code.len() as f64 * high + 14.0);
                let longest = tile.code.iter().map(|l| letters(l)).max().unwrap_or(0) as f64 * char + 32.0;
                let across = self.across.get(&key).copied().unwrap_or(0.0).min((longest - code.w).max(0.0));
                p.inside(code, |p| {
                    let (first, last) = (((frame.y - code.y) / high).floor().max(0.0) as usize, ((frame.bottom() - code.y) / high).ceil().max(0.0) as usize);
                    for (n, parts) in view.world.parts(id).iter().enumerate().take(last).skip(first) {
                        let top = code.y + 2.0 + n as f64 * high;
                        if tile.changed.contains(&n) { p.fill(rect(code.x, top, code.w, high), 0.0, FRESH.part(0.09)); }
                        for part in parts {
                            let x = code.x + 16.0 - across + part.at as f64 * char;
                            p.text(x, top + high / 2.0, Font::Code, size, COLORS[part.color], &part.text);
                            let Some(link) = part.link.map(|l| &tile.links[l]).filter(|l| view.seen(l.to)) else { continue };
                            let r = rect(x, top, letters(&part.text) as f64 * char, high);
                            if zones.add(p, r, Act::Go { tile: link.to, line: Some(link.target), member: link.member }, Point::Code(link.to, link.target), "") { p.fill(rect(r.x, r.bottom() - 2.0, r.w, 1.0), 0.0, COLORS[part.color]); }
                        }
                    }
                });
                self.frames.push((key, code, (longest - code.w).max(0.0)));
                // its name stays on top while you see any of it
                let bottom = code.bottom();
                let top = y.max(frame.y).min(bottom - 34.0);
                let bar = rect(frame.x + 1.0, top, frame.w - 1.0, 34.0);
                zones.block(p, bar);
                p.fill(bar, 0.0, PANEL);
                let middle = top + 17.0;
                let end = bar.right() - 48.0;
                button(p, zones, end, middle, "×", 9.0, TEXT, None, Act::Pin(id), "Close");
                let name = p.cut(Font::Code, 12.5, bar.w * 0.6, &map.full(id));
                let wide = p.wide(Font::Code, 12.5, &name) + 18.0;
                let r = rect(bar.x + 8.0, middle - 13.0, wide, 26.0);
                if zones.add(p, r, Act::Go { tile: id, line: None, member: None }, Point::None, "") { p.fill(r, 5.0, HOVER); }
                p.text(r.x + 9.0, middle, Font::Code, 12.5, COLORS[kind_color(tile.kind)], &name);
                let small = p.cut(Font::Ui, 11.5, end - r.right() - 16.0, &map.place(id));
                p.text(r.right() + 8.0, middle, Font::Ui, 11.5, FAINT, &small);
                y = bottom;
                p.fill(rect(frame.x, y, frame.w, 1.0), 0.0, EDGE);
                y += 1.0;
            }
            self.slide.set(y + self.slide.at - frame.y, frame.h);
            self.slide.draw(p, zones, frame, Scroll::Pins);
        });
    }

    pub fn move_across(&mut self, x: f64, y: f64, by: f64) {
        if let Some((key, _, most)) = self.frames.iter().find(|f| f.1.has(x, y)) { let at = self.across.entry(key.clone()).or_default(); *at = (*at + by).clamp(0.0, *most); }
    }
}

// --- a small window with the code of what's under the mouse

#[derive(Clone, PartialEq, Debug)]
pub enum Peek { Code { tile: usize, line: usize }, Gone { tile: usize, removed: usize }, Words(String) }

const FRAME: Color = color(0x474747);

// `x` and `y`: where the mouse is, or the card
pub fn draw_peek(p: &mut Painter, world: &World, char_width: f64, peek: &Peek, x: f64, y: f64, window: (f64, f64)) {
    let (size, high, char) = (12.0, 17.0, char_width * 12.0 / 13.0);
    let (head, lines): (String, Vec<Vec<Span>>);
    let mut note = Vec::new();
    let mut here = None;
    match peek {
        Peek::Words(words) => {
            let lines = flow(p, &[span(words.trim(), Font::Ui, 12.0, TEXT)], 420.0);
            let wide = lines.iter().filter_map(|l| l.last()).map(|(at, s)| at + f64::from(p.fonts.wide(s.font, s.size as f32, s.text.trim_end()))).fold(0.0, f64::max);
            let lines: Vec<_> = lines.into_iter().take(14).collect();
            let (w, h) = (wide + 16.0, lines.len() as f64 * 17.0 + 10.0);
            let r = put(x, y, w, h, window);
            p.shadow(rect(r.x, r.y + 3.0, r.w, r.h), 5.0, 12.0, color(0).part(0.6));
            p.fill(r, 5.0, HOVER);
            p.edge(r, 5.0, FRAME);
            write(p, &lines, r.x + 8.0, r.y + 5.0, 17.0);
            return;
        }
        Peek::Code { tile: id, line } => {
            let Some(tile) = world.map.tiles.get(*id) else { return };
            let first = if tile.code.len() > 16 { line.saturating_sub(6).min(tile.code.len() - 16) } else { 0 };
            let more = tile.code.len().saturating_sub(first + 16);
            head = format!("{}:{}{}", world.map.place(*id), tile.line, if more > 0 { format!(", {}", count(more, "more line")) } else { String::new() });
            if !tile.note.is_empty() { note = flow(p, &[plain(&tile.note)], 520.0); }
            lines = world.parts(*id).iter().skip(first).take(16).map(|parts| parts.iter().map(|part| span(&part.text, Font::Code, size, COLORS[part.color])).collect()).collect();
            if !tile.members.is_empty() && *line >= first { here = Some(line - first); }
        }
        Peek::Gone { tile, removed } => {
            let Some((_, gone)) = world.map.tiles.get(*tile).and_then(|t| t.removed.get(*removed)) else { return };
            head = "Taken away here".into();
            lines = gone.iter().take(16).map(|l| vec![span(l, Font::Code, size, color(0xE39A9A))]).collect();
        }
    }
    let long = lines.iter().map(|l| l.iter().map(|s| letters(&s.text)).sum::<usize>()).max().unwrap_or(0) as f64 * char;
    let wide = long.max(p.wide(Font::Ui, 12.0, &head)).max(if note.is_empty() { 0.0 } else { 300.0 });
    let note_high = if note.is_empty() { 0.0 } else { note.len() as f64 * 19.5 + 6.0 };
    let r = put(x, y, (wide + 28.0).min(660.0), (24.0 + 20.0 + note_high + lines.len() as f64 * high).min(330.0), window);
    p.shadow(rect(r.x, r.y + 10.0, r.w, r.h), 7.0, 26.0, color(0).part(0.6));
    p.fill(r, 7.0, color(0x1C1C1C));
    p.edge(r, 7.0, FRAME);
    p.inside(rect(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0), |p| {
        p.text(r.x + 14.0, r.y + 20.0, Font::Ui, 12.0, DIM, &head);
        write(p, &note, r.x + 14.0, r.y + 34.0, 19.5);
        let top = r.y + 34.0 + note_high;
        for (i, line) in lines.iter().enumerate() {
            let y = top + i as f64 * high;
            if here == Some(i) { p.fill(rect(r.x, y, r.w, high), 0.0, color(0xFFFFFF).part(0.08)); }
            draw_spans(p, line, r.x + 14.0, y + high / 2.0, f64::MAX);
        }
    });
}

fn put(x: f64, y: f64, w: f64, h: f64, (width, height): (f64, f64)) -> Rect { rect(x.min(width - w - 8.0).max(8.0), if y + 24.0 + h < height { y + 24.0 } else { (y - h - 16.0).max(44.0) }, w, h) }

// --- a walk through the code, written by hand in the notes: where to look, and what to know there

pub fn draw_tour(p: &mut Painter, zones: &mut Zones, tour: &Tour, at: usize, map: Rect) {
    let Some(step) = tour.steps.get(at) else { return };
    let wide = 520.0f64.min(map.w - 24.0).max(200.0);
    let lines = flow(p, &[span(&step.text, Font::Ui, 14.5, BRIGHT)], wide - 28.0);
    let high = 27.5 + 16.0 + lines.len() as f64 * 21.75 + 27.5 + 22.0;
    let r = rect(map.x + (map.w - wide) / 2.0, map.bottom() - 22.0 - high, wide, high);
    zones.block(p, r);
    p.shadow(rect(r.x, r.y + 10.0, r.w, r.h), 9.0, 26.0, color(0).part(0.6));
    p.fill(r, 9.0, color(0x1C1C1C));
    p.edge(r, 9.0, FRAME);
    let middle = r.y + 10.0 + 13.75;
    let name = p.cut(Font::UiBold, 13.0, wide - 130.0, &tour.name);
    let end = r.x + 14.0 + p.text(r.x + 14.0, middle, Font::UiBold, 13.0, BRIGHT, &name);
    p.text(end + 10.0, middle, Font::Ui, 11.0, DIM, &format!("{} of {}", at + 1, tour.steps.len()));
    button(p, zones, r.right() - 40.0, middle, "×", 9.0, TEXT, Some(RAISED), Act::TourLeave, "Leave, and go back to where you were (Esc)");
    write(p, &lines, r.x + 14.0, r.y + 43.5, 21.75);
    let (low, last) = (r.bottom() - 12.0 - 13.75, at + 1 == tour.steps.len());
    let next = if last { "Done" } else { "Next" };
    let x = r.right() - 14.0 - p.wide(Font::Ui, 13.0, next) - 18.0;
    button(p, zones, x, low, next, 9.0, DARK, Some(ACCENT), if last { Act::TourStop } else { Act::TourGo(true) }, if last { "Stay here" } else { "Right arrow" });
    let x = x - 10.0 - p.wide(Font::Ui, 13.0, "Back") - 18.0;
    button(p, zones, x, low, "Back", 9.0, if at > 0 { TEXT } else { TEXT.part(0.35) }, Some(RAISED), if at > 0 { Act::TourGo(false) } else { Act::None }, "Left arrow");
}

// --- search: names first, then the code itself

#[derive(Clone, PartialEq, Debug)]
pub enum Found { Box(Id), Words, Line(usize, usize), Since(Since), Page(usize, usize), Note(usize), Nothing }
struct Hit { name: String, ink: Color, code: bool, place: String, it: Found }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pick { To(Id), From(Id), Past } // we're choosing something for this one, and not going there. Or a commit

#[derive(Default)]
pub struct Search {
    pub open: bool,
    pub pick: Option<Pick>,
    hint: String,
    pub line: Typing,
    pub past: Option<Vec<Past>>, // commits to choose from. None: git is still looking
    hits: Vec<Hit>,
    pub chosen: usize,
    pub slide: Slide,
}

impl Search {
    pub fn start(&mut self, hint: String, pick: Option<Pick>) { *self = Self { open: true, hint, pick, ..Self::default() }; }
    pub fn typed(&self) -> String { self.line.typed() }

    pub fn look(&mut self, view: &View, panel: &Panel, notes: &[Note]) {
        let map = &view.world.map;
        let words = self.typed().trim().to_string();
        let text = words.to_lowercase();
        (self.chosen, self.slide.at) = (0, 0.0);
        self.hits.clear();
        if self.pick == Some(Pick::Past) { return self.look_back(&words) }
        if text.is_empty() { return }
        // starts with it, then has it. Shorter names first
        let score = |id: Id| -> Option<usize> {
            let b = &view.plan.boxes[id];
            if b.what == What::Type || (b.what == What::Block && (!b.name.contains(" for ") || self.pick.is_some())) { return None }
            let own = view.what(id);
            match self.pick {
                Some(Pick::To(from)) if id == from || own.is_none() => return None,
                Some(Pick::From(to)) if id == to || view.start_of(id).is_none() => return None,
                _ => {}
            }
            let name = b.name.to_lowercase();
            if !name.contains(&text) && !panel.name(id).to_lowercase().contains(&text) { return None }
            // a type is what you usually mean. Then its functions, files and folders, and members last
            let kind = match own { Some((t, None)) if matches!(map.tiles[t].kind, Kind::Struct | Kind::Enum | Kind::Trait | Kind::Union) => 0, Some((_, None)) => 100, Some(_) => 500, None => 200 };
            Some(if name == text { 0 } else if name.starts_with(&text) { 1 } else { 2 } * 1000 + kind + letters(&b.name))
        };
        let mut names: Vec<(usize, Id)> = view.plan.in_order().into_iter().filter_map(|id| Some((score(id)?, id))).collect();
        names.sort_by_key(|n| n.0);
        self.hits.extend(names.into_iter().take(30).map(|(_, id)| {
            let b = &view.plan.boxes[id];
            let place = match b.what { What::Tile | What::Member => map.place(b.tile), What::Block => "its functions".into(), What::File => "file".into(), _ => "folder".into() };
            let ink = match view.what(id) { Some((t, None)) => COLORS[kind_color(map.tiles[t].kind)], Some((t, Some(m))) => COLORS[crate::code::member_color(&map.tiles[t].members[m])], None => TEXT };
            Hit { name: panel.name(id), ink, code: view.what(id).is_some(), place, it: Found::Box(id) }
        }));
        // your own notes
        if self.pick.is_none() {
            let mine = notes.iter().enumerate().filter(|(_, n)| n.text.to_lowercase().contains(&text)).take(12);
            self.hits.extend(mine.map(|(i, n)| Hit { name: n.text.lines().find(|l| l.to_lowercase().contains(&text)).unwrap_or(&n.text).trim().chars().take(120).collect(), ink: n.paper(), code: false, place: "your note".into(), it: Found::Note(i) }));
        }
        // what the project says about itself: whole words count, not names
        if letters(&words) > 2 && self.pick.is_none() {
            let text = text.as_str();
            let found = map.pages.iter().enumerate().flat_map(|(n, page)| page.parts.iter().enumerate().filter_map(move |(at, part)| Some((n, at, page, part, part.text().to_lowercase().find(&text)?))));
            let mut found: Vec<_> = found.collect();
            found.sort_by_key(|f| (!matches!(f.3, Part::Title(_)), matches!(f.3, Part::Code(_)), f.0)); // titles first, examples last
            self.hits.extend(found.into_iter().take(12).map(|(n, at, page, part, byte)| {
                let said = part.text();
                let before = said.get(..byte).map_or(0, |s| s.chars().count());
                let name = if before > 30 { std::iter::once('…').chain(said.chars().skip(before - 20).take(120)).collect() } else { said.chars().take(120).collect() };
                Hit { name, ink: TEXT, code: false, place: format!("says {}", page.folder.as_deref().map_or(page.path.as_str(), |f| if page.home { f } else { &page.path })), it: Found::Page(n, at) }
            }));
        }
        let hits = if letters(&words) > 1 && self.pick.is_none() { view.in_code(&words) } else { Vec::new() };
        if !hits.is_empty() {
            self.hits.push(Hit { name: format!("Show “{words}” on the map"), ink: ACCENT, code: false, place: format!("{} in the code", hits.iter().map(|h| h.1.len()).sum::<usize>()), it: Found::Words });
            self.hits.extend(hits.iter().take(40).filter_map(|(tile, lines)| {
                let &(line, column, _) = lines.first()?;
                let code = &map.tiles[*tile].code[line];
                // start a bit before the words, so you always see them
                let at = column.saturating_sub(code.chars().take_while(|c| c.is_whitespace()).count());
                let name = if at > 40 { std::iter::once('…').chain(code.trim().chars().skip(at - 25)).collect() } else { code.trim().to_string() };
                Some(Hit { name, ink: TEXT, code: true, place: format!("{}{}", map.full(*tile), if lines.len() > 1 { format!(", {}×", lines.len()) } else { String::new() }), it: Found::Line(*tile, line) })
            }));
        }
        if self.hits.is_empty() { self.hits.push(Hit { name: if self.pick.is_some() { "Nothing like that to choose" } else { "Nothing with these words" }.into(), ink: DIM, code: false, place: String::new(), it: Found::Nothing }); }
    }

    fn look_back(&mut self, words: &str) {
        let line = |name: String, ink: Color, place: String, it: Found| Hit { name, ink, code: false, place, it };
        let Some(past) = &self.past else { self.hits.push(line("Asking git…".into(), DIM, String::new(), Found::Nothing)); return };
        let text = words.to_lowercase();
        let fits = |p: &&Past| text.is_empty() || p.name.to_lowercase().contains(&text) || p.title.to_lowercase().contains(&text) || (text.len() > 5 && p.rev.starts_with(&text));
        self.hits.extend(past.iter().filter(fits).take(60).map(|p| {
            let short = p.rev != p.name; // a commit: what it says, says more than its number
            let called = if short && !p.title.is_empty() { &p.title } else { &p.name };
            line(called.clone(), TEXT, format!("{}{}", if short { format!("{}, ", p.name) } else { String::new() }, crate::panel::ago(p.when)), Found::Since(Since::At(p.rev.clone(), called.clone())))
        }));
        if !words.is_empty() && !past.iter().any(|p| p.name == words) { self.hits.push(line(format!("Ask git for “{words}”"), ACCENT, "like v1.2 or HEAD~3".into(), Found::Since(Since::At(words.into(), words.into())))); }
        if self.hits.is_empty() { self.hits.push(line("No commits".into(), DIM, String::new(), Found::Nothing)); }
    }

    pub fn found(&self, at: usize) -> Option<Found> { self.hits.get(at).map(|h| h.it.clone()) }
    pub fn step(&mut self, down: bool) {
        self.chosen = if down { (self.chosen + 1).min(self.hits.len().saturating_sub(1)) } else { self.chosen.saturating_sub(1) };
        self.slide.show(self.chosen as f64 * 32.0, self.chosen as f64 * 32.0 + 44.0);
    }
    #[cfg(feature = "check")]
    pub fn words(&self) -> Vec<String> { self.hits.iter().map(|h| format!("{}{}", h.name, h.place)).collect() }

    // gives back where the cursor is, for writing Chinese and so on
    pub fn draw(&mut self, p: &mut Painter, zones: &mut Zones, w: f64, h: f64) -> Rect {
        zones.add(p, rect(0.0, 0.0, w, h), Act::CloseSearch, Point::None, "");
        p.fill(rect(0.0, 0.0, w, h), 0.0, color(0).part(0.53));
        let wide = 620.0f64.min(w * 0.9);
        let list = if self.hits.is_empty() { 0.0 } else { (self.hits.len() as f64 * 32.0 + 12.0).min(h * 0.5) };
        let r = rect((w - wide) / 2.0, h * 0.12, wide, 52.0 + list);
        zones.block(p, r);
        p.shadow(rect(r.x, r.y + 16.0, r.w, r.h), 9.0, 40.0, color(0).part(0.8));
        p.fill(r, 9.0, color(0x1C1C1C));
        p.edge(r, 9.0, color(0x383838));
        let (typed, middle) = (self.typed(), r.y + 26.0);
        let mut cursor = rect(r.x + 16.0, middle - 10.0, 1.5, 20.0);
        p.inside(rect(r.x + 14.0, r.y, r.w - 28.0, 52.0), |p| {
            if typed.is_empty() { p.text(r.x + 16.0, middle, Font::Ui, 16.0, color(0x757575), &self.hint); }
            let before: String = self.line.text[..self.line.cursor.min(self.line.text.len())].iter().collect();
            let at = p.wide(Font::Ui, 16.0, &before);
            let across = (at - (r.w - 40.0)).max(0.0); // a long one: the end stays in view
            let long = p.wide(Font::Ui, 16.0, &typed);
            if self.line.all { p.fill(rect(r.x + 16.0 - across, middle - 11.0, long, 22.0), 2.0, ACCENT.part(0.35)); }
            p.text(r.x + 16.0 - across, middle, Font::Ui, 16.0, TEXT, &typed);
            cursor.x += at - across;
            p.fill(cursor, 0.0, BRIGHT);
        });
        if self.hits.is_empty() { return cursor }
        let body = rect(r.x + 1.0, r.y + 52.0, r.w - 2.0, list - 1.0);
        p.fill(rect(body.x, body.y, body.w, 1.0), 0.0, EDGE);
        self.slide.set(self.hits.len() as f64 * 32.0 + 12.0, body.h);
        p.inside(body, |p| {
            for (i, hit) in self.hits.iter().enumerate() {
                let r = rect(body.x + 6.0, body.y + 6.0 + i as f64 * 32.0 - self.slide.at, body.w - 12.0, 32.0);
                if r.bottom() < body.y || r.y > body.bottom() { continue }
                zones.add(p, r, Act::Choose(i), Point::Found(i), "");
                if self.chosen == i { p.fill(r, 5.0, HOVER); }
                let place = p.cut(Font::Ui, 13.0, r.w * 0.5, &hit.place);
                let small = p.wide(Font::Ui, 13.0, &place);
                p.squeezed(r.right() - 10.0, r.y + 16.0, Side::Right, Font::Ui, 13.0, small, DIM, &place);
                let (font, size) = if hit.code { (Font::Code, 12.0) } else { (Font::Ui, 13.0) };
                let name = p.cut(font, size, r.w - 32.0 - small, &hit.name);
                p.text(r.x + 10.0, r.y + 16.0, font, size, hit.ink, &name);
            }
            self.slide.draw(p, zones, body, Scroll::Found);
        });
        cursor
    }
}
