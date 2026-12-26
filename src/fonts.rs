use std::collections::HashMap;
use std::rc::Rc;

use swash::scale::{Render, ScaleContext, Source};
use swash::shape::ShapeContext;
use swash::text::{Codepoint, Script};
use swash::{CacheKey, FontRef};
use swash::zeno::{Format, Vector};

// the fonts of this computer, and the sheet with every letter we've drawn so far

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Font { Ui, UiMedium, UiBold, Code, CodeMedium, CodeBold }

struct Face { data: Rc<Vec<u8>>, offset: u32, key: CacheKey, weight: Option<f32>, bold: bool, up: f32, down: f32 }

impl Face {
    fn font(&self) -> FontRef<'_> { FontRef { data: &self.data, offset: self.offset, key: self.key } }
    fn has(&self, c: char) -> bool { self.font().charmap().map(c) != 0 }
    fn weights(&self) -> impl Iterator<Item = (&'static str, f32)> { self.weight.map(|w| ("wght", w)).into_iter() }
}

// a text, at size 1
pub struct Shaped { letters: Vec<Letter>, pub wide: f32 }
struct Letter { face: usize, id: u16, x: f32, y: f32 }

// one letter, ready to draw: where it is on the sheet, and where it goes
pub struct Spot { pub sheet: [f32; 2], pub size: [f32; 2], pub at: [f32; 2] }

pub struct Fonts {
    all: fontdb::Database,
    faces: Vec<Face>, // the six of `Font`, then the ones for letters those don't have
    opened: HashMap<fontdb::ID, usize>,
    strange: HashMap<char, usize>, // which face has it
    others: Vec<fontdb::ID>, // see `others`
    shaped: [HashMap<String, Rc<Shaped>>; 6],
    shaper: ShapeContext,
    scaler: ScaleContext,
    pub sheet: Sheet,
}

// ours first, then what Windows and macOS have
const UI: [&str; 4] = ["Inter", "Inter Variable", "Segoe UI", "Helvetica Neue"];
const CODE: [&str; 5] = ["JetBrains Mono", "Cascadia Mono", "SF Mono", "Menlo", "Consolas"];
const WIDE: [&str; 5] = ["Noto Sans", "DejaVu Sans", "Noto Sans Symbols", "Noto Sans Symbols 2", "Noto Sans CJK SC"];
const STEP: f32 = 16.0; // sizes are rounded to a sixteenth of a pixel, so zooming doesn't need endless letters

// where to look for a letter we don't have: one face of each family, and first the families made to have everything.
// A computer can have thousands of fonts
fn others(all: &fontdb::Database) -> Vec<fontdb::ID> {
    let mut list: Vec<(usize, &str, u16, fontdb::ID)> = all.faces().filter(|f| f.style == fontdb::Style::Normal).filter_map(|f| {
        let name = f.families.first()?.0.as_str();
        let rank = WIDE.iter().position(|w| name == *w).unwrap_or(if name.starts_with("Noto Sans") { WIDE.len() } else { WIDE.len() + 1 });
        Some((rank, name, f.weight.0.abs_diff(400), f.id))
    }).collect();
    list.sort_by_key(|f| (f.0, f.1, f.2));
    list.dedup_by_key(|f| f.1);
    list.into_iter().map(|f| f.3).collect()
}

impl Fonts {
    pub fn new() -> Result<Self, String> {
        let mut all = fontdb::Database::new();
        all.load_system_fonts();
        let mut it = Self { all, faces: Vec::new(), opened: HashMap::new(), strange: HashMap::new(), others: Vec::new(), shaped: Default::default(), shaper: ShapeContext::new(), scaler: ScaleContext::new(), sheet: Sheet::new(1024) };
        for (names, code) in [(&UI[..], false), (&CODE[..], true)] {
            for weight in [400, 500, 600] {
                let face = it.find(names, code, weight).ok_or("there's no font on this computer that we can read")?;
                it.faces.push(face);
            }
        }
        Ok(it)
    }

    fn find(&self, names: &[&str], code: bool, weight: u16) -> Option<Face> {
        let last = if code { fontdb::Family::Monospace } else { fontdb::Family::SansSerif };
        let families: Vec<fontdb::Family> = names.iter().map(|n| fontdb::Family::Name(n)).chain([last]).collect();
        let query = fontdb::Query { families: &families, weight: fontdb::Weight(weight), ..Default::default() };
        // not even one of those? Any font that's as wide everywhere, or any font
        let known = self.all.query(&query).into_iter();
        let rest = self.all.faces().filter(|f| f.monospaced == code && f.style == fontdb::Style::Normal).chain(self.all.faces()).map(|f| f.id);
        known.chain(rest).find_map(|id| self.open(id, weight).filter(|f| f.has('a')))
    }

    fn open(&self, id: fontdb::ID, weight: u16) -> Option<Face> {
        // the same file isn't kept twice
        let (data, index) = self.all.with_face_data(id, |data, index| {
            let same = self.faces.iter().find(|f| f.data.as_slice() == data).map(|f| f.data.clone());
            (same.unwrap_or_else(|| Rc::new(data.to_vec())), index)
        })?;
        let font = FontRef::from_index(&data, index as usize)?;
        let changes = font.variations().any(|v| v.tag() == swash::tag_from_bytes(b"wght"));
        let units = f32::from(font.metrics(&[]).units_per_em.max(1));
        let (up, down) = (font.metrics(&[]).ascent / units, font.metrics(&[]).descent.abs() / units);
        let bold = !changes && weight >= 600 && self.all.face(id).is_some_and(|f| f.weight.0 < 500);
        let (offset, key) = (font.offset, font.key);
        Some(Face { offset, key, weight: changes.then_some(f32::from(weight)), bold, up, down, data })
    }

    // the face that has this letter. None has it: the usual one, which draws an empty box
    fn face_for(&mut self, own: usize, c: char) -> usize {
        if c.is_ascii() || self.faces[own].has(c) { return own }
        if let Some(&face) = self.strange.get(&c) { return if face == usize::MAX { own } else { face } }
        let has = |f: &Face| f.has(c);
        let mut found = self.faces.iter().position(has);
        if found.is_none() && !c.is_whitespace() && !c.is_control() {
            if self.others.is_empty() { self.others = others(&self.all); }
            for id in self.others.clone() {
                if self.opened.contains_key(&id) { continue }
                let fits = self.all.with_face_data(id, |data, index| FontRef::from_index(data, index as usize).is_some_and(|f| f.charmap().map(c) != 0)).unwrap_or(false);
                if !fits { continue }
                let Some(face) = self.open(id, 400) else { continue };
                self.faces.push(face);
                self.opened.insert(id, self.faces.len() - 1);
                found = Some(self.faces.len() - 1);
                break;
            }
        }
        self.strange.insert(c, found.unwrap_or(usize::MAX));
        found.unwrap_or(own)
    }

    pub fn shape(&mut self, font: Font, text: &str) -> Rc<Shaped> {
        if let Some(known) = self.shaped[font as usize].get(text) { return known.clone() }
        let mut out = Shaped { letters: Vec::new(), wide: 0.0 };
        // parts that one face can draw
        let mut runs: Vec<(usize, String)> = Vec::new();
        for c in text.chars() {
            let c = if c.is_control() { ' ' } else { c };
            let face = match runs.last() { Some((face, _)) if c == ' ' => *face, _ => self.face_for(font as usize, c) };
            match runs.last_mut() { Some((last, run)) if *last == face => run.push(c), _ => runs.push((face, c.to_string())) }
        }
        for (number, run) in runs {
            let face = &self.faces[number];
            let script = run.chars().map(|c| c.script()).find(|s| !matches!(s, Script::Common | Script::Inherited | Script::Unknown)).unwrap_or(Script::Latin);
            let mut shaper = self.shaper.builder(face.font()).script(script).size(1.0).variations(face.weights()).build();
            shaper.add_str(&run);
            shaper.shape_with(|cluster| for g in cluster.glyphs {
                out.letters.push(Letter { face: number, id: g.id, x: out.wide + g.x, y: g.y });
                out.wide += g.advance;
            });
        }
        let out = Rc::new(out);
        let known = &mut self.shaped[font as usize];
        if known.len() > 60_000 { known.clear(); } // a big project has endless texts
        known.insert(text.to_string(), out.clone());
        out
    }

    pub fn wide(&mut self, font: Font, size: f32, text: &str) -> f32 { self.shape(font, text).wide * size }

    // every letter of a text on whole pixels, or it would be blurry. `x` and `y`: its left end, and the middle of its height
    pub fn place(&mut self, font: Font, size: f32, text: &str, x: f32, y: f32, mut to: impl FnMut(Spot)) {
        let shaped = self.shape(font, text);
        let size = (size * STEP).round().max(1.0) / STEP;
        let usual = &self.faces[font as usize];
        let line = (y + (usual.up - usual.down) / (usual.up + usual.down).max(0.1) * size / 2.0).round();
        for letter in &shaped.letters {
            let at = x + letter.x * size;
            let quarter = ((at - at.floor()) * 4.0).floor();
            let key = (letter.face, letter.id, (size * STEP) as u32, quarter as u8);
            let Some(cut) = self.cut(key) else { continue };
            to(Spot { sheet: [cut.x as f32, cut.y as f32], size: [cut.w as f32, cut.h as f32], at: [at.floor() + cut.left as f32, line - (letter.y * size).round() - cut.top as f32] });
        }
    }

    fn cut(&mut self, key: Key) -> Option<Cut> {
        if let Some(&known) = self.sheet.known.get(&key) { return known }
        let (face, id, size, quarter) = key;
        let face = &self.faces[face];
        let size = size as f32 / STEP;
        let mut scaler = self.scaler.builder(face.font()).size(size).hint(false).variations(face.weights()).build();
        let image = Render::new(&[Source::Outline]).format(Format::Alpha).offset(Vector::new(f32::from(quarter) / 4.0, 0.0)).embolden(if face.bold { size / 40.0 } else { 0.0 }).render(&mut scaler, id);
        let cut = match image {
            Some(i) if i.placement.width > 0 && i.placement.height > 0 => match self.sheet.add(i.placement.width as usize, i.placement.height as usize, &i.data) {
                Some((x, y)) => Some(Cut { x, y, w: i.placement.width as usize, h: i.placement.height as usize, left: i.placement.left, top: i.placement.top }),
                None => return None, // full: the frame is drawn again, on an empty sheet
            },
            _ => None, // a space
        };
        self.sheet.known.insert(key, cut);
        cut
    }
}

// --- the sheet

type Key = (usize, u16, u32, u8); // face, letter, size, and how far into its pixel it starts
#[derive(Clone, Copy)]
struct Cut { x: usize, y: usize, w: usize, h: usize, left: i32, top: i32 }

pub struct Sheet {
    pub size: usize, // as wide as it's high
    pub dots: Vec<u8>,
    known: HashMap<Key, Option<Cut>>,
    x: usize, y: usize, high: usize, // the row we're filling
    new: Option<(usize, usize)>, // which lines the graphics card doesn't have yet
    pub full: bool,
}

const BIGGEST: usize = 4096;

impl Sheet {
    fn new(size: usize) -> Self { Self { size, dots: vec![0; size * size], known: HashMap::new(), x: 0, y: 0, high: 0, new: None, full: false } }

    fn add(&mut self, w: usize, h: usize, dots: &[u8]) -> Option<(usize, usize)> {
        if self.x + w > self.size { self.x = 0; self.y += self.high + 1; self.high = 0; }
        if w > self.size || self.y + h > self.size || dots.len() < w * h { self.full = true; return None }
        for (row, line) in dots.chunks_exact(w).take(h).enumerate() {
            let at = (self.y + row) * self.size + self.x;
            self.dots[at..at + w].copy_from_slice(line);
        }
        let place = (self.x, self.y);
        self.x += w + 1;
        self.high = self.high.max(h);
        let (top, bottom) = self.new.unwrap_or((self.y, self.y));
        self.new = Some((top.min(self.y), bottom.max(self.y + h)));
        Some(place)
    }

    // starts over. It was full again right away: a bigger one
    pub fn clear(&mut self, bigger: bool) {
        let size = if bigger { (self.size * 2).min(BIGGEST) } else { self.size };
        *self = Self::new(size);
        self.all_new();
    }

    pub fn all_new(&mut self) { self.new = Some((0, self.size)); }
    pub fn take_new(&mut self) -> Option<(usize, usize)> { self.new.take() }
}
