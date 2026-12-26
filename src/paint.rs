use std::f64::consts::PI;

use crate::fonts::{Font, Fonts};
use crate::gpu::{self, Shape};

// Collects what has to be drawn. Everything here is in the window's own pixels; a sharper screen has more of its own

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub u32, pub f64); // 0xRRGGBB, and how much of it

pub const fn color(rgb: u32) -> Color { Color(rgb, 1.0) }
impl Color {
    pub fn part(self, part: f64) -> Self { Self(self.0, self.1 * part) }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
pub const fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect { Rect { x, y, w, h } }
impl Rect {
    pub fn has(&self, x: f64, y: f64) -> bool { x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h }
    pub fn right(&self) -> f64 { self.x + self.w }
    pub fn bottom(&self) -> f64 { self.y + self.h }
    pub fn both(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        rect(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
}

pub type Point = (f64, f64);

#[derive(Clone, Copy, PartialEq)]
pub enum Side { Left, Middle, Right }

pub struct Painter {
    pub fonts: Fonts,
    pub scale: f64, // how many real pixels one of ours is
    layers: Vec<Vec<Shape>>,
    pub layer: usize, // later layers cover earlier ones
    pub clip: Rect,
    pub shift: Point,
    pub top: f64, // everything goes this much lower: a project doesn't know there are tabs above it
}

pub const LAYERS: usize = 8;

impl Painter {
    pub fn new(fonts: Fonts) -> Self { Self { fonts, scale: 1.0, layers: vec![Vec::new(); LAYERS], layer: 0, clip: Rect::default(), shift: (0.0, 0.0), top: 0.0 } }

    pub fn start(&mut self, scale: f64, w: f64, h: f64) {
        self.scale = scale;
        for layer in &mut self.layers { layer.clear(); }
        self.layer = 0;
        self.clip = rect(0.0, 0.0, w, h);
        self.shift = (0.0, 0.0);
        self.top = 0.0;
    }
    pub fn done(&self) -> Vec<Shape> { self.layers.concat() }

    // draws inside a frame. `clip` is where it is in the window
    pub fn inside<T>(&mut self, frame: Rect, draw: impl FnOnce(&mut Self) -> T) -> T {
        let old = self.clip;
        self.clip = old.both(&rect(frame.x + self.shift.0, frame.y + self.shift.1, frame.w, frame.h));
        let out = draw(self);
        self.clip = old;
        out
    }

    fn add(&mut self, kind: u32, a: [f64; 4], b: [f64; 4], color: Color, more: [f64; 2]) {
        let alpha = (color.1.clamp(0.0, 1.0) * 255.0).round() as u8;
        if alpha == 0 || self.clip.w <= 0.0 || self.clip.h <= 0.0 { return }
        let s = self.scale;
        let all = |v: [f64; 4]| v.map(|n| n as f32);
        let clip = [self.clip.x, self.clip.y + self.top, self.clip.right(), self.clip.bottom() + self.top].map(|n| (n * s).round() as f32);
        self.layers[self.layer].push(Shape { a: all(a), b: all(b), clip, color: [(color.0 >> 16) as u8, (color.0 >> 8) as u8, color.0 as u8, alpha], kind, more: more.map(|n| n as f32) });
    }

    fn real(&self, r: Rect) -> [f64; 4] { let s = self.scale; [(r.x + self.shift.0) * s, (r.y + self.shift.1 + self.top) * s, r.w * s, r.h * s] }
    fn point(&self, p: Point) -> Point { ((p.0 + self.shift.0) * self.scale, (p.1 + self.shift.1 + self.top) * self.scale) }
    fn hidden(&self, r: Rect) -> bool { let (x, y) = (r.x + self.shift.0, r.y + self.shift.1); x > self.clip.right() || y > self.clip.bottom() || x + r.w < self.clip.x || y + r.h < self.clip.y }

    pub fn fill(&mut self, r: Rect, round: f64, color: Color) {
        if r.w <= 0.0 || r.h <= 0.0 || self.hidden(r) { return }
        self.add(gpu::BOX, self.real(r), [0.0; 4], color, [round.min(r.w / 2.0).min(r.h / 2.0) * self.scale, 0.0]);
    }
    pub fn border(&mut self, r: Rect, round: f64, thick: f64, color: Color) {
        if self.hidden(rect(r.x - thick, r.y - thick, r.w + thick * 2.0, r.h + thick * 2.0)) { return }
        self.add(gpu::BORDER, self.real(r), [0.0; 4], color, [round.min(r.w / 2.0).min(r.h / 2.0).max(0.0) * self.scale, thick * self.scale]);
    }
    // a border that's completely inside, and sharp. For boxes that don't move around
    pub fn edge(&mut self, r: Rect, round: f64, color: Color) { self.border(rect(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0), round, 1.0, color); }
    pub fn shadow(&mut self, r: Rect, round: f64, far: f64, color: Color) { self.add(gpu::SHADOW, self.real(r), [0.0; 4], color, [round * self.scale, far * self.scale]); }
    // dots, `step` away from each other, and one of them is at `from`. `between`: how much you see of the ones halfway
    pub fn grid(&mut self, r: Rect, from: Point, step: f64, between: f64, radius: f64, color: Color) {
        let (from, s) = (self.point(from), self.scale);
        self.add(gpu::GRID, self.real(r), [from.0, from.1, step * s, between], color, [radius * s, 0.0]);
    }
    pub fn dot(&mut self, x: f64, y: f64, radius: f64, color: Color) { self.fill(rect(x - radius, y - radius, radius * 2.0, radius * 2.0), radius, color); }
    pub fn ring(&mut self, x: f64, y: f64, radius: f64, thick: f64, color: Color) { self.border(rect(x - radius, y - radius, radius * 2.0, radius * 2.0), radius, thick, color); }

    // --- text. `y` is the middle of its height. Gives back how wide it is

    pub fn wide(&mut self, font: Font, size: f64, text: &str) -> f64 { f64::from(self.fonts.wide(font, 1.0, text)) * size }

    pub fn text(&mut self, x: f64, y: f64, font: Font, size: f64, color: Color, text: &str) -> f64 {
        let wide = self.wide(font, size, text);
        if color.1 * 255.0 < 0.5 || self.hidden(rect(x, y - size, wide, size * 2.0)) { return wide }
        let at = self.point((x, y));
        let real = (size * self.scale) as f32;
        let mut spots = Vec::new();
        self.fonts.place(font, real, text, at.0 as f32, at.1 as f32, |s| spots.push(s));
        for s in spots { self.add(gpu::LETTER, [s.at[0], s.at[1], s.size[0], s.size[1]].map(f64::from), [f64::from(s.sheet[0]), f64::from(s.sheet[1]), 0.0, 0.0], color, [0.0; 2]); }
        wide
    }

    // smaller if it doesn't fit
    #[allow(clippy::too_many_arguments)]
    pub fn squeezed(&mut self, x: f64, y: f64, side: Side, font: Font, size: f64, room: f64, color: Color, text: &str) {
        let wide = self.wide(font, size, text);
        let size = if wide > room { size * room.max(0.0) / wide } else { size };
        let wide = wide.min(room);
        self.text(match side { Side::Left => x, Side::Middle => x - wide / 2.0, Side::Right => x - wide }, y, font, size, color, text);
    }

    // with … at its end if it doesn't fit
    pub fn cut(&mut self, font: Font, size: f64, room: f64, text: &str) -> String {
        if self.wide(font, size, text) <= room { return text.to_string() }
        let letters: Vec<char> = text.chars().collect();
        let (mut low, mut high) = (0, letters.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            let tried: String = letters[..middle].iter().chain(&['…']).collect();
            if self.wide(font, size, &tried) <= room { low = middle; } else { high = middle - 1; }
        }
        if low == 0 { return String::new() }
        letters[..low].iter().chain(&['…']).collect()
    }

    // --- lines


    // `dash`: how long a piece is, and how long the hole after it
    pub fn path(&mut self, points: &[Point], thick: f64, color: Color, dash: Option<(f64, f64)>) {
        let mut real: Vec<Point> = Vec::with_capacity(points.len());
        for &p in points { let p = self.point(p); if real.last().is_none_or(|l| (l.0 - p.0).hypot(l.1 - p.1) > 0.05) { real.push(p); } }
        if real.len() < 2 { return }
        let way = |a: Point, b: Point| { let far = (b.0 - a.0).hypot(b.1 - a.1).max(1e-9); ((b.0 - a.0) / far, (b.1 - a.1) / far) };
        // which way it goes at every point: halfway between the line before and the line after
        let ways: Vec<Point> = (0..real.len()).map(|i| {
            let before = if i > 0 { way(real[i - 1], real[i]) } else { way(real[0], real[1]) };
            let after = if i + 1 < real.len() { way(real[i], real[i + 1]) } else { before };
            let both = (before.0 + after.0, before.1 + after.1);
            if both.0.hypot(both.1) < 0.2 { after } else { way((0.0, 0.0), both) }
        }).collect();
        let more = [thick * self.scale, 0.0];
        let Some((full, hole)) = dash.map(|(a, b)| (a * self.scale, b * self.scale)) else {
            for i in 0..real.len() - 1 { self.add(gpu::LINE, [real[i].0, real[i].1, real[i + 1].0, real[i + 1].1], [ways[i].0, ways[i].1, ways[i + 1].0, ways[i + 1].1], color, more); }
            return;
        };
        let mut gone = 0.0;
        for i in 0..real.len() - 1 {
            let (a, b) = (real[i], real[i + 1]);
            let (long, way) = ((b.0 - a.0).hypot(b.1 - a.1), way(a, b));
            // zoomed in, a line can be thousands of screens long: only the pieces you can see
            let Some((first, last)) = self.seen(a, way, long, thick * self.scale) else { gone += long; continue };
            let mut at = first;
            while at < last {
                let part = (gone + at) % (full + hole);
                let end = (at + if part < full { full - part } else { full + hole - part }).max(at + 0.01).min(long);
                if part < full {
                    let from = if at == 0.0 { ways[i] } else { way };
                    let to = if end == long { ways[i + 1] } else { way };
                    self.add(gpu::LINE, [a.0 + way.0 * at, a.1 + way.1 * at, a.0 + way.0 * end, a.1 + way.1 * end], [from.0, from.1, to.0, to.1], color, more);
                }
                at = end;
            }
            gone += long;
        }
    }

    // from where to where a line is on screen. In real pixels
    fn seen(&self, a: Point, way: Point, long: f64, more: f64) -> Option<(f64, f64)> {
        let c = [self.clip.x, self.clip.right(), self.clip.y + self.top, self.clip.bottom() + self.top].map(|n| n * self.scale);
        let (mut first, mut last) = (0.0f64, long);
        for (from, step, low, high) in [(a.0, way.0, c[0] - more, c[1] + more), (a.1, way.1, c[2] - more, c[3] + more)] {
            if step.abs() < 1e-9 { if from < low || from > high { return None } continue }
            let (one, two) = ((low - from) / step, (high - from) / step);
            (first, last) = (first.max(one.min(two)), last.min(one.max(two)));
        }
        (first < last).then_some((first, last))
    }

    pub fn head(&mut self, a: Point, b: Point, c: Point, color: Color) {
        let (a, b, c) = (self.point(a), self.point(b), self.point(c));
        self.add(gpu::HEAD, [a.0, a.1, b.0, b.1], [c.0, c.1, 0.0, 0.0], color, [0.0; 2]);
    }

    // the tip of an arrow that arrives at `at`
    pub fn tip(&mut self, at: Point, angle: f64, size: f64, color: Color) {
        let corner = |side: f64| (at.0 + (angle + side).cos() * size, at.1 + (angle + side).sin() * size);
        self.head(at, corner(PI * 0.8435), corner(-PI * 0.8435), color);
    }
}

// a curve as points. The longer it is, the more
pub fn curve(p: Point, a: Point, b: Point, q: Point) -> Vec<Point> {
    let long = (a.0 - p.0).hypot(a.1 - p.1) + (b.0 - a.0).hypot(b.1 - a.1) + (q.0 - b.0).hypot(q.1 - b.1);
    let steps = (long / 9.0).clamp(8.0, 64.0) as usize;
    (0..=steps).map(|i| {
        let t = i as f64 / steps as f64;
        on_curve(p, a, b, q, t)
    }).collect()
}

pub fn on_curve(p: Point, a: Point, b: Point, q: Point, t: f64) -> Point {
    let s = 1.0 - t;
    let mix = |p: f64, a: f64, b: f64, q: f64| s * s * s * p + 3.0 * s * s * t * a + 3.0 * s * t * t * b + t * t * t * q;
    (mix(p.0, a.0, b.0, q.0), mix(p.1, a.1, b.1, q.1))
}
