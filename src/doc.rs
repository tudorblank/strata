use std::collections::HashMap;

use crate::fonts::Font;
use crate::paint::{color, rect, Color, Painter, Rect, Side};
use crate::ui::{Act, Point, Scroll, Slide, Zones, ACCENT, BRIGHT, DARK, DIM, FAINT, HOVER, RAISED, TEXT};
use crate::view::{FRESH, GONE};

// the side panel is a list of these, from top to bottom

#[derive(Clone, PartialEq, Debug)]
pub struct Span { pub text: String, pub ink: Color, pub font: Font, pub size: f64, pub back: Option<Color> }

pub fn span(text: impl Into<String>, font: Font, size: f64, ink: Color) -> Span { Span { text: text.into(), ink, font, size, back: None } }
pub fn plain(text: impl Into<String>) -> Span { span(text, Font::Ui, 13.0, TEXT) }
pub fn dim(text: impl Into<String>) -> Span { span(text, Font::Ui, 13.0, DIM) }

#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub lead: String, // a number in front
    pub spans: Vec<Span>,
    pub small: String, // on the right
    pub inner: bool,
    pub fresh: Option<bool>, // it changed. And have you read that?
    pub gone: bool,
    pub act: Act,
    pub point: Point,
    pub tip: String,
}
impl Row { pub fn new(spans: Vec<Span>, small: impl Into<String>, act: Act) -> Self { Self { lead: String::new(), spans, small: small.into(), inner: false, fresh: None, gone: false, act, point: Point::None, tip: String::new() } } }

pub struct Tool { pub text: &'static str, pub tip: &'static str, pub act: Act, pub key: &'static str }

pub enum Item {
    Title(Vec<Span>, Act), // the act is for its first part
    Head { text: String, count: Option<String>, ink: Color }, // `sections` makes a Section of it, with everything below it
    Section { text: String, count: Option<String>, ink: Color, inner: Vec<Item>, open: usize },
    Text { spans: Vec<Span>, above: f64, note: bool, tip: String },
    Row(Row),
    Wide { text: String, act: Act, on: bool, tip: &'static str },
    Tools(Vec<Tool>),
    Choices(Vec<(String, &'static str, Act, bool)>), // the words, more words, and if it's the one we have
    Place { text: String, open: Act, copied: bool },
    Code(Vec<(Color, String)>), // with a frame around it, and as wide as it wants
    Fold { row: Row, inner: Vec<Item>, open: usize }, // `open`: how many it put below itself
    More(String, Vec<Item>), // the rest of a long list, and what to call it
    Here, // nothing to see: this is what we came for
    Keys(&'static [(&'static str, &'static str)]),
    Legend,
}

const SIDE: f64 = 16.0;
type Lines = Vec<Vec<(f64, Span)>>; // where each part starts
struct Placed { y: f64, h: f64, lines: Lines }

#[derive(Default)]
pub struct Doc {
    pub items: Vec<Item>,
    placed: Vec<Placed>,
    wide: f64,
    pub slide: Slide,
    pub across: HashMap<usize, f64>, // how far a piece of code is moved to the left
    aim: bool, // go to `Here` once we know where that is
}

impl Doc {
    pub fn set(&mut self, items: Vec<Item>, stay: bool) {
        self.items = items;
        self.across.clear();
        if !stay { self.slide.at = 0.0; }
        self.aim = !stay && self.items.iter().any(|i| matches!(i, Item::Here));
        self.changed();
    }
    pub fn changed(&mut self) { self.wide = 0.0; }

    // the rest of a long list: now
    pub fn more(&mut self, at: usize) {
        if let Some(Item::More(_, rest)) = self.items.get_mut(at) { let rest = std::mem::take(rest); self.grow(at, rest.len() as isize - 1); self.items.splice(at..=at, rest); self.across.clear(); self.changed(); }
    }
    // a section you opened or closed: what it's called, and is it open now?
    pub fn section(&self, at: usize) -> Option<(String, bool)> { match self.items.get(at) { Some(Item::Section { text, open, .. }) => Some((stable(text).to_string(), *open > 0)), _ => None } }
    // what's open around it gets longer with it, or else closing that would forget some
    fn grow(&mut self, at: usize, by: isize) {
        for (i, item) in self.items.iter_mut().enumerate().take(at) { if let Item::Fold { open, .. } | Item::Section { open, .. } = item && i + *open >= at { *open = open.saturating_add_signed(by); } }
    }
    pub fn fold(&mut self, at: usize) {
        let Some(Item::Fold { inner, open, .. } | Item::Section { inner, open, .. }) = self.items.get_mut(at) else { return };
        if *open > 0 {
            let many = std::mem::take(open);
            let end = (at + 1 + many).min(self.items.len());
            self.grow(at, -(many as isize));
            let back: Vec<Item> = self.items.drain(at + 1..end).collect();
            if let Some(Item::Fold { inner, .. } | Item::Section { inner, .. }) = self.items.get_mut(at) { *inner = back; }
        } else {
            let list = std::mem::take(inner);
            *open = list.len();
            self.grow(at, list.len() as isize);
            self.items.splice(at + 1..at + 1, list);
        }
        self.across.clear();
        self.changed();
    }

    fn arrange(&mut self, p: &mut Painter, wide: f64) {
        self.wide = wide;
        let room = wide - SIDE * 2.0;
        let mut y = 18.0;
        self.placed.clear();
        for item in &self.items {
            let (above, h, lines) = match item {
                Item::Title(spans, _) => { let lines = flow(p, spans, room); let high = if spans.iter().any(|s| s.font == Font::CodeBold) { 21.0 } else { 23.0 }; (0.0, lines.len() as f64 * high, lines) }
                Item::Head { text, count, ink } => {
                    let side = count.as_ref().map_or(0.0, |c| p.wide(Font::Ui, 12.0, c) + 10.0);
                    let lines = flow(p, &[span(text, Font::UiBold, 12.0, *ink)], room - side);
                    (22.0, 0.5 + lines.len() as f64 * 18.0, lines)
                }
                Item::Section { .. } => (12.0, 34.0, Vec::new()),
                Item::Text { spans, above, note, .. } => { let lines = flow(p, spans, room - if *note { 12.0 } else { 0.0 }); (*above, lines.len() as f64 * 19.5, lines) }
                Item::Row(row) => (0.0, if is_line(row) { 24.5 } else { 26.5 }, Vec::new()),
                Item::Fold { .. } | Item::More(..) => (0.0, 26.5, Vec::new()),
                Item::Here => (0.0, 0.0, Vec::new()),
                Item::Wide { .. } => (14.0, 33.5, Vec::new()),
                Item::Choices(list) => (4.0, list.len().div_ceil(2) as f64 * 34.0 - 4.0, Vec::new()),
                Item::Tools(list) => (14.0, list.len().div_ceil(2) as f64 * 37.5 - 6.0, Vec::new()),
                Item::Place { .. } => (2.0, 25.5, Vec::new()),
                Item::Code(lines) => (6.0, lines.len() as f64 * 18.4 + 16.0, Vec::new()),
                Item::Keys(list) => (8.0, list.len() as f64 * 24.5 - 5.0, Vec::new()),
                Item::Legend => (8.0, 19.5, Vec::new()),
            };
            self.placed.push(Placed { y: y + above, h, lines });
            y += above + h;
        }
        self.slide.high = y + 32.0;
    }

    pub fn draw(&mut self, p: &mut Painter, zones: &mut Zones, frame: Rect) {
        if (self.wide - frame.w).abs() > 0.5 { self.arrange(p, frame.w); }
        self.slide.set(self.slide.high, frame.h);
        if std::mem::take(&mut self.aim) && let Some(place) = self.items.iter().position(|i| matches!(i, Item::Here)).and_then(|at| self.placed.get(at)) { self.slide.at = place.y - 70.0; self.slide.by(0.0); }
        let top = self.slide.at;
        p.inside(frame, |p| {
            for (number, item) in self.items.iter().enumerate() {
                let Some(place) = self.placed.get(number) else { break };
                if place.y + place.h < top - 20.0 { continue }
                if place.y > top + frame.h { break }
                let y = frame.y + place.y - top;
                let r = rect(frame.x + SIDE, y, frame.w - SIDE * 2.0, place.h);
                self.draw_one(p, zones, number, item, place, r);
            }
            self.slide.draw(p, zones, frame, Scroll::Panel);
        });
    }

    fn draw_one(&self, p: &mut Painter, zones: &mut Zones, number: usize, item: &Item, place: &Placed, r: Rect) {
        let middle = r.y + r.h / 2.0;
        match item {
            Item::Title(_, act) => {
                let high = r.h / place.lines.len().max(1) as f64;
                write(p, &place.lines, r.x, r.y, high);
                if *act != Act::None && let Some((x, first)) = place.lines.first().and_then(|l| l.first()) {
                    let wide = p.wide(first.font, first.size, &first.text);
                    if zones.add(p, rect(r.x + x, r.y, wide, high), act.clone(), Point::None, "") { p.fill(rect(r.x + x, r.y + high - 3.0, wide, 1.0), 0.0, first.ink); }
                }
            }
            Item::Head { count, ink, .. } => {
                write(p, &place.lines, r.x, r.y - 1.5, 18.0);
                if let Some(count) = count { p.squeezed(r.right(), r.y + 7.5, Side::Right, Font::Ui, 12.0, 100.0, *ink, count); }
            }
            Item::Section { text, count, ink, inner, open } => {
                let bar = rect(r.x - 8.0, r.y, r.w + 16.0, r.h - 6.0);
                let middle = bar.y + bar.h / 2.0;
                let can = *open > 0 || !inner.is_empty();
                let hot = can && zones.add(p, bar, Act::Fold(number), Point::None, "");
                p.fill(bar, 5.0, if hot { color(0x353535) } else { color(0x262626) });
                let (x, side) = (r.x + 3.0, 3.5);
                if *open > 0 { p.head((x - side, middle - 2.0), (x + side, middle - 2.0), (x, middle + 3.0), DIM); } else if can { p.head((x - 2.0, middle - side), (x + 3.0, middle), (x - 2.0, middle + side), DIM); }
                let small = count.as_ref().map_or(0.0, |c| p.wide(Font::Ui, 12.0, c) + 10.0);
                let words = p.cut(Font::UiBold, 13.0, r.w - 16.0 - small, text);
                p.text(r.x + 14.0, middle, Font::UiBold, 13.0, if *ink == DIM { BRIGHT } else { *ink }, &words);
                if let Some(count) = count { p.squeezed(r.right(), middle, Side::Right, Font::Ui, 12.0, 100.0, DIM, count); }
            }
            Item::Text { note, tip, .. } => {
                if *note { p.fill(rect(r.x, r.y, 2.0, r.h), 0.0, color(0x474747)); }
                write(p, &place.lines, r.x + if *note { 12.0 } else { 0.0 }, r.y, 19.5);
                if !tip.is_empty() { zones.add(p, r, Act::None, Point::None, tip); }
            }
            Item::Row(row) => draw_row(p, zones, row, rect(r.x - 8.0, r.y, r.w + 16.0, r.h)),
            Item::Fold { row, open, .. } => {
                let mut row = row.clone();
                (row.act, row.inner) = (Act::Fold(number), true);
                draw_row(p, zones, &row, rect(r.x - 8.0, r.y, r.w + 16.0, r.h));
                // which way it goes
                let (x, side) = (r.x + 3.0, 3.0);
                if *open > 0 { p.head((x - side, middle - 2.0), (x + side, middle - 2.0), (x, middle + 2.5), FAINT); } else { p.head((x - 2.0, middle - side), (x + 2.5, middle), (x - 2.0, middle + side), FAINT); }
            }
            Item::More(many, _) => {
                let wide = rect(r.x - 8.0, r.y, r.w + 16.0, r.h);
                if zones.add(p, wide, Act::More(number), Point::None, "") { p.fill(wide, 5.0, HOVER); }
                p.text(r.x, middle, Font::Ui, 13.0, ACCENT, many);
            }
            Item::Here => {}
            Item::Wide { text, act, on, tip } => {
                let hot = zones.add(p, r, act.clone(), Point::None, tip);
                p.fill(r, 5.0, if *on { ACCENT } else if hot { HOVER } else { RAISED });
                p.text(r.x + 10.0, middle, Font::Ui, 13.0, if *on { DARK } else { TEXT }, text);
            }
            Item::Tools(list) => for (i, tool) in list.iter().enumerate() {
                let wide = (r.w - 6.0) / 2.0;
                let r = rect(r.x + (i % 2) as f64 * (wide + 6.0), r.y + (i / 2) as f64 * 37.5, wide, 31.5);
                let hot = zones.add(p, r, tool.act.clone(), Point::None, tool.tip);
                p.fill(r, 5.0, if hot { HOVER } else { RAISED });
                let key = if tool.key.is_empty() { 0.0 } else { key_cap(p, r.right() - 8.0, r.y + r.h / 2.0, tool.key) + 6.0 };
                let text = p.cut(Font::Ui, 13.0, wide - 18.0 - key, tool.text);
                p.text(r.x + 10.0, r.y + r.h / 2.0, Font::Ui, 13.0, TEXT, &text);
            },
            Item::Choices(list) => for (i, (words, tip, act, on)) in list.iter().enumerate() {
                let wide = (r.w - 6.0) / 2.0;
                let r = rect(r.x + (i % 2) as f64 * (wide + 6.0), r.y + (i / 2) as f64 * 34.0, wide, 28.0);
                let hot = zones.add(p, r, act.clone(), Point::None, tip);
                if *on { p.edge(r, 5.0, FRESH.part(0.7)); } else { p.fill(r, 5.0, if hot { HOVER } else { RAISED }); }
                let text = p.cut(Font::Ui, 12.5, wide - 18.0, words);
                p.text(r.x + 10.0, r.y + r.h / 2.0, Font::Ui, 12.5, if *on { BRIGHT } else { TEXT }, &text);
            },
            Item::Place { text, open, copied } => {
                let (word, small) = (if *copied { "copied" } else { "copy" }, 11.5);
                let side = p.wide(Font::Ui, small, word) + 18.0;
                let right = rect(r.right() + 8.0 - side, r.y, side, r.h);
                if zones.add(p, right, Act::Copy(text.clone()), Point::None, "") { p.fill(right, 5.0, HOVER); }
                p.text(right.x + 9.0, middle, Font::Ui, small, FAINT, word);
                let left = rect(r.x - 8.0, r.y, r.w + 16.0 - side, r.h);
                if zones.add(p, left, open.clone(), Point::None, "Open in your editor (E)") { p.fill(left, 5.0, HOVER); }
                let text = p.cut(Font::Ui, 13.0, left.w - 12.0, text);
                p.text(r.x, middle, Font::Ui, 13.0, DIM, &text);
            }
            Item::Code(lines) => {
                p.fill(r, 5.0, color(0x111111));
                let across = self.across.get(&number).copied().unwrap_or(0.0);
                p.inside(rect(r.x + 1.0, r.y, r.w - 2.0, r.h), |p| for (i, (ink, line)) in lines.iter().enumerate() {
                    p.text(r.x + 10.0 - across, r.y + 8.0 + (i as f64 + 0.5) * 18.4, Font::Code, 11.5, *ink, line);
                });
            }
            Item::Keys(list) => for (i, (key, what)) in list.iter().enumerate() {
                let y = r.y + i as f64 * 24.5 + 9.75;
                p.text(r.x, y, Font::Ui, 13.0, TEXT, key);
                p.text(r.x + 124.0, y, Font::Ui, 13.0, DIM, what);
            },
            Item::Legend => {
                let mut x = r.x;
                for (text, ink) in [("function", crate::code::FN), ("type", crate::code::TYPE), ("member", crate::code::MEMBER), ("constant", crate::code::VALUE)] { x += p.text(x, middle, Font::Code, 12.0, crate::view::COLORS[ink], text) + 14.0; }
            }
        }
    }

    // the piece of code under the mouse can be wider than the panel
    pub fn move_across(&mut self, frame: Rect, y: f64, by: f64) -> bool {
        let y = y - frame.y + self.slide.at;
        let Some(number) = self.placed.iter().position(|p| y >= p.y && y < p.y + p.h) else { return false };
        let Some(Item::Code(lines)) = self.items.get(number) else { return false };
        let longest = lines.iter().map(|l| l.1.chars().count()).max().unwrap_or(0) as f64 * 11.5 * 0.6;
        let most = (longest + 20.0 - (frame.w - SIDE * 2.0)).max(0.0);
        let at = self.across.entry(number).or_default();
        *at = (*at + by).clamp(0.0, most);
        most > 0.0
    }
}

// "Changed since …" is always the same section, whatever it's compared with
fn stable(name: &str) -> &str { ["Changed", "Called through"].into_iter().find(|s| name.starts_with(s)).unwrap_or(name) }

// Everything below a head goes in a section that opens and closes. `open`: does this one start open?
pub fn sections(items: Vec<Item>, open: &dyn Fn(&str) -> bool) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    let mut last: Option<(String, Option<String>, Color, Vec<Item>)> = None;
    let close = |out: &mut Vec<Item>, last: Option<(String, Option<String>, Color, Vec<Item>)>| {
        let Some((text, count, ink, inner)) = last else { return };
        if open(stable(&text)) { out.push(Item::Section { text, count, ink, open: inner.len(), inner: Vec::new() }); out.extend(inner); } else { out.push(Item::Section { text, count, ink, inner, open: 0 }); }
    };
    for item in items {
        match (item, &mut last) {
            (Item::Head { text, count, ink }, _) => close(&mut out, last.replace((text, count, ink, Vec::new()))),
            (item, Some((.., inner))) => inner.push(item),
            (item, None) => out.push(item),
        }
    }
    close(&mut out, last);
    out
}

fn is_line(row: &Row) -> bool { row.spans.first().is_some_and(|s| s.size == 11.5 && s.font == Font::Code) }

pub fn key_cap(p: &mut Painter, right: f64, middle: f64, key: &str) -> f64 {
    let wide = p.wide(Font::Code, 11.0, key) + 12.0;
    p.edge(rect(right - wide, middle - 8.5, wide, 17.0), 3.0, color(0x3A3A3A));
    p.text(right - wide + 6.0, middle, Font::Code, 11.0, DIM, key);
    wide
}

pub fn draw_row(p: &mut Painter, zones: &mut Zones, row: &Row, r: Rect) {
    if zones.add(p, r, row.act.clone(), row.point, &row.tip) && row.act != Act::None { p.fill(r, 5.0, HOVER); }
    let middle = r.y + r.h / 2.0;
    let mut x = r.x + if row.inner { 22.0 } else { 8.0 };
    if !row.lead.is_empty() {
        let wide = p.wide(Font::Ui, 11.5, &row.lead).max(12.0);
        p.squeezed(x - 4.0 + wide, middle, Side::Right, Font::Ui, 11.5, 60.0, FAINT, &row.lead);
        x += wide + 6.0;
    }
    let small = if row.small.is_empty() { 0.0 } else { p.wide(Font::Ui, 11.5, &row.small).min(r.w * 0.62) };
    if small > 0.0 { let text = p.cut(Font::Ui, 11.5, small + 0.5, &row.small); p.squeezed(r.right() - 8.0, middle, Side::Right, Font::Ui, 11.5, small, FAINT, &text); }
    let end = r.right() - 8.0 - small - if small > 0.0 { 10.0 } else { 0.0 } - if row.fresh.is_some() { 15.0 } else { 0.0 };
    let start = x;
    x = draw_spans(p, &row.spans, x, middle, end);
    if let Some(read) = row.fresh { circle(p, x + 11.0, middle, 3.5, read); }
    if row.gone { p.fill(rect(start, middle, x - start, 1.0), 0.0, GONE); }
}

// a change. Open: you haven't read it
pub fn circle(p: &mut Painter, x: f64, y: f64, radius: f64, read: bool) { if read { p.dot(x, y, radius, FRESH); } else { p.ring(x, y, radius, 1.3, FRESH); } }

// one line. What doesn't fit ends in …
pub fn draw_spans(p: &mut Painter, spans: &[Span], mut x: f64, middle: f64, end: f64) -> f64 {
    for s in spans {
        let wide = p.wide(s.font, s.size, &s.text);
        let fits = x + wide <= end + 0.5;
        let text = if fits { s.text.clone() } else { p.cut(s.font, s.size, end - x, &s.text) };
        let wide = if fits { wide } else { p.wide(s.font, s.size, &text) };
        if let Some(back) = s.back { p.fill(rect(x, middle - s.size * 0.72, wide, s.size * 1.44), 3.0, back); }
        p.text(x, middle, s.font, s.size, s.ink, &text);
        x += wide;
        if !fits { break }
    }
    x
}

// words, one line after the other. A word that's longer than a line is cut
pub fn flow(p: &mut Painter, spans: &[Span], room: f64) -> Lines {
    let mut lines: Lines = vec![Vec::new()];
    let mut x = 0.0;
    let put = |lines: &mut Lines, x: &mut f64, s: &Span, text: String, wide: f64| {
        let Some(line) = lines.last_mut() else { return };
        match line.last_mut() { Some((_, last)) if last.font == s.font && last.ink == s.ink && last.size == s.size => last.text += &text, _ => line.push((*x, Span { text, ..s.clone() })) }
        *x += wide;
    };
    for s in spans {
        for word in s.text.split_inclusive(' ') {
            let wide = p.wide(s.font, s.size, word.trim_end());
            if x > 0.0 && x + wide > room && wide <= room { lines.push(Vec::new()); x = 0.0; }
            if wide > room {
                for c in word.chars() {
                    let c = c.to_string();
                    let wide = p.wide(s.font, s.size, &c);
                    if x + wide > room && x > 0.0 { lines.push(Vec::new()); x = 0.0; }
                    put(&mut lines, &mut x, s, c, wide);
                }
                continue;
            }
            let wide = p.wide(s.font, s.size, word);
            put(&mut lines, &mut x, s, word.to_string(), wide);
        }
    }
    lines
}

pub fn write(p: &mut Painter, lines: &Lines, x: f64, y: f64, high: f64) {
    for (i, line) in lines.iter().enumerate() { for (at, s) in line { p.text(x + at, y + (i as f64 + 0.5) * high, s.font, s.size, s.ink, &s.text); } }
}

pub fn title(text: impl Into<String>) -> Item { Item::Title(vec![span(text, Font::UiBold, 17.0, BRIGHT)], Act::None) }
pub fn code_title(text: impl Into<String>) -> Item { Item::Title(vec![span(text, Font::CodeBold, 15.0, BRIGHT)], Act::None) }
pub fn head(text: impl Into<String>, count: Option<usize>, ink: Color) -> Item { Item::Head { text: text.into(), count: count.map(|n| n.to_string()), ink } }
pub fn text(spans: Vec<Span>) -> Item { Item::Text { spans, above: 8.0, note: false, tip: String::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_open_and_close() {
        let line = |s: &str| text(vec![plain(s)]);
        let list = || vec![line("top"), head("Calls", Some(2), DIM), line("a"), Item::More("rest".into(), vec![line("b"), line("c"), line("d")]), head("Changed since monday", None, DIM), line("e")];
        let mut doc = Doc::default();
        doc.set(sections(list(), &|name| name == "Calls"), false);
        assert_eq!(doc.items.len(), 5); // top, Calls, a, rest, Changed
        assert_eq!(doc.section(4), Some(("Changed".into(), false)));
        doc.more(3);
        assert_eq!(doc.items.len(), 7);
        doc.fold(1); // all of it goes, also what came later
        assert_eq!((doc.items.len(), doc.section(1)), (3, Some(("Calls".into(), false))));
        doc.fold(1);
        doc.fold(6);
        assert_eq!((doc.items.len(), doc.section(6)), (8, Some(("Changed".into(), true))));
    }
}
