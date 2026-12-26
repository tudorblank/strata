use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, Receiver, Sender};

use crate::app::{App, Cursor, Held, Press, Wish};
use crate::doc::{dim, flow, key_cap, write};
use crate::fonts::Font;
use crate::links::Reader;
use crate::looked::Looked;
use crate::paint::{color, rect, Painter, Rect, Side};
use crate::places;
use crate::reader::{News, Order, Project};
use crate::rust_analyzer::Stop;
use crate::ui::{button, Act, Answer, Point, Zones, ACCENT, BRIGHT, DARK, DIM, FAINT, HOVER, PANEL, TEXT};
use crate::view::{FRESH, GONE};

// The projects you have open, each in a tab with a window's worth of things of its own, and what you see when there's none

pub const BAR: f64 = 36.0;
const RECENT: usize = 8;
const LOOK_IN: usize = 3000; // folders, to find a project inside the one you chose

pub struct Tab { pub id: u64, pub root: PathBuf, pub app: App, orders: Sender<Order>, stop: Stop }

// for whoever reads that project from now on. It ends when its tab is closed
pub struct Job { pub id: u64, pub project: Project, pub orders: Receiver<Order> }

pub struct Desk {
    pub tabs: Vec<Tab>,
    pub at: Option<u64>, // the one you see. None: the start page
    last: Option<u64>, // the one before that
    number: u64, // of the newest one
    pub jobs: Vec<Job>, // not started yet
    pub pick: bool, // you want to choose a folder
    pub close: bool, // the window
    careful: bool, // don't run the project's build.rs and macros
    char_width: f64,
    keep: bool, // remember things for the next time
    recent: Vec<PathBuf>, // the last one first
    trouble: String, // why it couldn't be opened
    inside: Vec<PathBuf>, // but there are projects in there
    zones: Zones,
    down: Option<Act>, // a button that's down
    asking: Option<Option<u64>>, // this tab isn't saved, and you want to close it. None in it: all of them, with the window
    size: (f64, f64),
}

impl Desk {
    pub fn new(char_width: f64, careful: bool, keep: bool) -> Self {
        let recent = if keep { std::fs::read_to_string(recent_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() } else { Vec::new() };
        Self { tabs: Vec::new(), at: None, last: None, number: 0, jobs: Vec::new(), pick: false, close: false, careful, char_width, keep, recent, trouble: String::new(), inside: Vec::new(), zones: Zones::default(), down: None, asking: None, size: (1000.0, 700.0) }
    }

    pub fn tab(&mut self) -> Option<&mut Tab> { let at = self.at?; self.tabs.iter_mut().find(|t| t.id == at) }
    pub fn app(&mut self) -> Option<&mut App> { self.tab().map(|t| &mut t.app) }
    pub fn news(&mut self, id: u64, news: News) { if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) { tab.app.news(news); } } // closed already? Then nobody wants to know
    pub fn title(&mut self) -> String { self.app().map_or("Strata".into(), |a| a.title()) }

    // where to start looking for the next one: next to the last one
    pub fn near(&self) -> Option<PathBuf> { self.recent.iter().filter_map(|r| r.parent()).find(|p| p.is_dir()).map(PathBuf::from) }

    // --- opening and closing

    pub fn open(&mut self, folder: &Path) {
        (self.trouble, self.inside, self.asking) = Default::default();
        let root = match project(folder) {
            Ok(root) => root,
            Err(why) => { (self.trouble, self.inside) = (why, inside(folder)); return self.show(None) }
        };
        if let Some(tab) = self.tabs.iter().find(|t| t.root == root) { let id = tab.id; return self.show(Some(id)) }
        self.number += 1;
        let (id, memory) = (self.number, self.keep.then(|| memory(&root)));
        let looked = Looked::open(memory.as_ref().map(|m| m.with_extension("seen.json")));
        let app = App::new(self.char_width, memory);
        let ((orders, listen), stop) = (channel(), Stop::default());
        self.jobs.push(Job { id, project: Project::new(root.clone(), Reader::new(self.careful, stop.clone()), looked, app.since()), orders: listen });
        self.recent.retain(|r| *r != root);
        self.recent.insert(0, root.clone());
        self.recent.truncate(RECENT);
        // no room, or no permission? Then it's forgotten when the window closes
        if self.keep && let Ok(text) = serde_json::to_string(&self.recent) { let _ = places::keep(&recent_file(), &text); }
        self.tabs.push(Tab { id, root, app, orders, stop });
        self.show(Some(id));
    }

    fn show(&mut self, id: Option<u64>) {
        if id == self.at { return }
        if let Some(app) = self.app() { app.left(); }
        self.last = self.at;
        self.at = id.filter(|id| self.tabs.iter().any(|t| t.id == *id));
        // the one you see keeps up with its files
        for tab in self.tabs.iter().filter(|t| Some(t.id) == self.last || Some(t.id) == self.at) { let _ = tab.orders.send(Order::Front(Some(tab.id) == self.at)); }
        if self.at.is_some() { (self.trouble, self.inside) = Default::default(); }
    }

    // Closing asks first, if there's something you haven't saved
    fn close(&mut self, id: u64) {
        let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) else { return };
        tab.app.written();
        if !tab.app.pending { return self.shut(id) }
        self.show(Some(id));
        self.asking = Some(Some(id));
    }
    pub fn quit(&mut self) {
        for tab in &mut self.tabs { tab.app.written(); }
        if self.tabs.iter().any(|t| t.app.pending) { self.asking = Some(None); } else { self.close = true; }
    }
    fn answer(&mut self, answer: Answer) {
        let Some(which) = self.asking.take() else { return };
        if answer == Answer::Stay { return }
        for tab in self.tabs.iter_mut().filter(|t| t.app.pending && which.is_none_or(|id| id == t.id)) {
            if answer == Answer::Drop { tab.app.forget(); } else if !tab.app.commit() { let id = tab.id; return self.show(Some(id)) } // it says why, and stays open
        }
        match which { Some(id) => self.shut(id), None => self.close = true }
    }

    fn shut(&mut self, id: u64) {
        let Some(at) = self.tabs.iter().position(|t| t.id == id) else { return };
        let mut tab = self.tabs.remove(at);
        tab.app.save();
        tab.stop.store(true, Relaxed); // it could still be reading
        if self.at == Some(id) { let next = self.last.filter(|l| self.tabs.iter().any(|t| t.id == *l)).or_else(|| self.tabs.get(at).or(self.tabs.last()).map(|t| t.id)); self.show(next); }
    }
    pub fn save(&mut self) { for tab in &mut self.tabs { tab.app.save(); } }

    fn step(&mut self, on: bool) {
        let many = self.tabs.len();
        if many == 0 { return }
        let next = match self.at.and_then(|at| self.tabs.iter().position(|t| t.id == at)) { Some(at) => (at + if on { 1 } else { many - 1 }) % many, None => if on { 0 } else { many - 1 } };
        self.show(Some(self.tabs[next].id));
    }

    fn act(&mut self, act: Act) {
        match act {
            Act::Pick => self.pick = true,
            Act::Enter(folder) => self.open(&folder),
            Act::Tab(id) => self.show(Some(id)),
            Act::Close(id) => self.close(id),
            Act::NewTab => self.show(None),
            Act::Answer(answer) => self.answer(answer),
            _ => {}
        }
    }

    // What the tabs want. What's about reading goes to whoever reads that project, the rest is for the window
    pub fn wishes(&mut self) -> Vec<(u64, PathBuf, Wish)> {
        let mut rest = Vec::new();
        for tab in &mut self.tabs {
            for wish in std::mem::take(&mut tab.app.wishes) {
                let order = match wish {
                    Wish::Again => Order::Read,
                    Wish::Since(since) => Order::Since(since),
                    Wish::Looked(yes) => if yes { Order::Looked } else { Order::NotLooked },
                    Wish::Story { file, first, last } => Order::Story(file, first, last),
                    other => { rest.push((tab.id, tab.root.clone(), other)); continue }
                };
                let _ = tab.orders.send(order); // nobody there? Then the window is closing
            }
        }
        rest
    }

    // --- the mouse and the keys. A project starts below the bar, and doesn't know there is one

    pub fn moved(&mut self, x: f64, y: f64) {
        self.zones.hot = self.zones.at(x, y).cloned();
        let busy = self.down.is_some() || y < BAR || self.asking.is_some();
        if let Some(app) = self.app() { if busy && !app.busy() { app.left(); } else { app.moved(x, y - BAR); } }
    }
    pub fn hold(&mut self, held: Held) { for tab in &mut self.tabs { tab.app.held = held; } }
    pub fn left(&mut self) { self.zones.hot = None; if let Some(app) = self.app() { app.left(); } }

    pub fn pressed(&mut self, x: f64, y: f64, button: Button) {
        self.moved(x, y);
        if y < BAR || self.at.is_none() || self.asking.is_some() {
            self.down = self.zones.at(x, y).map(|z| z.act.clone()).map(|act| match act { Act::Tab(id) if button == Button::Middle => Act::Close(id), act => act });
            if button == Button::Right { self.down = None; }
        } else if let Some(app) = self.app() { app.pressed(x, y - BAR, button == Button::Left); }
    }
    pub fn released(&mut self, x: f64, y: f64) {
        let Some(down) = self.down.take() else { if let Some(app) = self.app() { app.released(x, y - BAR); } return };
        let here = self.zones.at(x, y).map(|z| z.act.clone());
        if here.as_ref() == Some(&down) || matches!((&here, &down), (Some(Act::Tab(a)), Act::Close(b)) if a == b) { self.act(down); }
    }
    pub fn wheel(&mut self, x: f64, y: f64, dx: f64, dy: f64, held: Held) { if y >= BAR && self.asking.is_none() && let Some(app) = self.app() { app.wheel(x, y - BAR, dx, dy, held); } }

    pub fn key(&mut self, key: Press, held: Held) {
        if self.asking.is_some() { match key { Press::Enter => self.answer(Answer::Save), Press::Escape => self.answer(Answer::Stay), _ => {} } return }
        match key {
            Press::Tab if held.ctrl => return self.step(!held.shift),
            Press::PageDown | Press::PageUp if held.ctrl => return self.step(key == Press::PageDown),
            Press::Char('o') if held.ctrl => { self.pick = true; return }
            Press::Char('t') if held.ctrl => return self.show(None),
            Press::Char('q') if held.ctrl => return self.quit(),
            Press::Char('w') if held.ctrl => return match self.at { Some(id) => self.close(id), None if self.tabs.is_empty() => self.close = true, None => self.back() },
            Press::Char(c @ '1'..='9') if held.ctrl => { if let Some(tab) = self.tabs.get(c as usize - '1' as usize) { let id = tab.id; self.show(Some(id)); } return }
            _ => {}
        }
        match (self.app(), key) {
            (Some(app), _) => app.key(key, held),
            (None, Press::Escape) => self.back(),
            (None, Press::Enter) => self.pick = true,
            _ => {}
        }
    }
    // from the start page to where you were
    fn back(&mut self) { let id = self.last.filter(|l| self.tabs.iter().any(|t| t.id == *l)).or(self.tabs.last().map(|t| t.id)); self.show(id); }

    pub fn cursor(&mut self) -> Cursor {
        if let Some(app) = self.app() && app.busy() { return app.cursor() }
        if let Some(zone) = &self.zones.hot { return if zone.act == Act::None { Cursor::Arrow } else { Cursor::Hand } }
        self.app().map_or(Cursor::Arrow, |a| a.cursor())
    }
    // when something has to happen, even if nobody touches anything
    pub fn next(&self) -> Option<f64> { self.tabs.iter().filter_map(|t| t.app.next()).reduce(f64::min) }

    // --- drawing. true: draw again, something still moves

    pub fn paint(&mut self, p: &mut Painter, w: f64, h: f64, now: f64) -> bool {
        self.size = (w, h);
        let (low, at) = ((h - BAR).max(1.0), self.at);
        let whole = p.clip;
        let mut more = false;
        for tab in &mut self.tabs {
            tab.app.resize(w, low);
            if Some(tab.id) != at { tab.app.tend(now); continue }
            (p.top, p.clip) = (BAR, rect(0.0, 0.0, w, low));
            more = tab.app.paint(p, now);
            (p.top, p.clip, p.shift) = (0.0, whole, (0.0, 0.0));
        }
        p.layer = 7;
        let mut zones = std::mem::take(&mut self.zones);
        zones.all.clear();
        if at.is_none() { self.draw_start(p, &mut zones); }
        self.draw_bar(p, &mut zones);
        if let Some(which) = self.asking { self.draw_question(p, &mut zones, which); }
        self.zones = zones;
        more
    }

    fn draw_bar(&self, p: &mut Painter, zones: &mut Zones) {
        let (w, middle) = (self.size.0, BAR / 2.0 + 1.0);
        let bar = rect(0.0, 0.0, w, BAR);
        zones.block(p, bar);
        p.fill(bar, 0.0, color(0x0B0B0B));
        let wide = ((w - 50.0) / self.tabs.len().max(1) as f64).clamp(4.0, 210.0);
        let mut x = 6.0;
        for (tab, name) in self.tabs.iter().zip(self.names()) {
            let (r, here) = (rect(x, 5.0, wide - 3.0, BAR - 5.0), self.at == Some(tab.id));
            x += wide;
            let close = rect(r.right() - 25.0, middle - 10.0, 20.0, 20.0);
            let hot = zones.add(p, r, Act::Tab(tab.id), Point::None, "");
            let room = r.w >= 70.0;
            let over = room && zones.add(p, close, Act::Close(tab.id), Point::None, "");
            if here { p.inside(bar, |p| p.fill(rect(r.x, r.y, r.w, r.h + 8.0), 7.0, PANEL)); } else if hot || over { p.fill(rect(r.x, r.y, r.w, r.h - 3.0), 7.0, color(0x1D1D1D)); }
            // how it is: newer than its map, can't be read, or still reading
            let mark = if tab.app.changed { Some(FRESH) } else if tab.app.trouble.is_some() { Some(GONE) } else if tab.app.reading { Some(FAINT) } else { None };
            let mut left = r.x + 11.0;
            if let Some(ink) = mark && r.w > 24.0 { if tab.app.reading { p.ring(left + 3.5, middle, 3.5, 1.5, ink); } else { p.dot(left + 3.5, middle, 3.5, ink); } left += 14.0; }
            let words = p.cut(Font::Ui, 13.0, r.right() - left - if room { 28.0 } else { 6.0 }, &name);
            p.text(left, middle, Font::Ui, 13.0, if here { BRIGHT } else { DIM }, &words);
            if over { p.fill(close, 4.0, HOVER); }
            if tab.app.pending && !over { p.dot(if room { close.x + 10.0 } else { r.right() - 8.0 }, middle, 4.0, BRIGHT); } // not saved yet, like in an editor
            else if room && (here || hot || over) { p.squeezed(close.x + 10.0, middle, Side::Middle, Font::Ui, 14.0, 20.0, if over { BRIGHT } else { DIM }, "×"); }
        }
        button(p, zones, x + 2.0, middle, "+", 9.0, if self.at.is_none() { BRIGHT } else { DIM }, self.at.is_none().then_some(PANEL), Act::NewTab, "");
    }

    fn draw_question(&self, p: &mut Painter, zones: &mut Zones, which: Option<u64>) {
        let (w, h) = self.size;
        let all = rect(0.0, 0.0, w, h);
        zones.block(p, all);
        p.fill(all, 0.0, color(0).part(0.6));
        let names: Vec<String> = self.tabs.iter().zip(self.names()).filter(|(t, _)| t.app.pending && which.is_none_or(|id| id == t.id)).map(|(_, name)| name).collect();
        let wide = 460.0f64.min(w - 24.0).max(0.0);
        let words = format!("You have notes or moved boxes that aren’t saved in {}. If you don’t save, {} back to how you last saved {}.", names.join(", "), if names.len() > 1 { "those go" } else { "it goes" }, if names.len() > 1 { "them" } else { "it" });
        let mut lines = flow(p, &[dim(words)], wide - 44.0);
        lines.truncate(8);
        let high = 118.0 + lines.len() as f64 * 19.0;
        let r = rect((w - wide) / 2.0, ((h - high) * 0.4).max(0.0), wide, high);
        p.shadow(rect(r.x, r.y + 8.0, r.w, r.h), 10.0, 32.0, color(0).part(0.8));
        p.fill(r, 10.0, color(0x222222));
        p.border(r, 10.0, 1.0, color(0x4A4A4A));
        p.squeezed(r.x + 22.0, r.y + 30.0, Side::Left, Font::UiBold, 15.0, wide - 44.0, BRIGHT, if names.len() > 1 { "Save your Strata projects?" } else { "Save your Strata project?" });
        write(p, &lines, r.x + 22.0, r.y + 50.0, 19.0);
        let (mut x, middle) = (r.right() - 22.0, r.bottom() - 32.0);
        for (words, answer) in [("Save", Answer::Save), ("Don’t save", Answer::Drop), ("Cancel", Answer::Stay)] {
            let long = p.wide(Font::Ui, 13.0, words) + 30.0;
            x -= long;
            let place = rect(x, middle - 16.0, long, 32.0);
            let (hot, main) = (zones.add(p, place, Act::Answer(answer), Point::None, ""), answer == Answer::Save);
            p.fill(place, 6.0, if main { if hot { color(0xA5C4F8) } else { ACCENT } } else if hot { color(0x3D3D3D) } else { color(0x303030) });
            p.squeezed(x + long / 2.0, middle, Side::Middle, Font::Ui, 13.0, long, if main { DARK } else { TEXT }, words);
            x -= 8.0;
        }
    }

    // two with the same name? Then with the folder they're in
    fn names(&self) -> Vec<String> {
        let name = |root: &Path| root.file_name().map_or_else(|| root.display().to_string(), |n| n.to_string_lossy().into_owned());
        self.tabs.iter().map(|t| {
            let own = name(&t.root);
            if self.tabs.iter().filter(|o| name(&o.root) == own).count() < 2 { return own }
            t.root.parent().and_then(|p| p.file_name()).map_or(own.clone(), |up| format!("{}/{own}", up.to_string_lossy()))
        }).collect()
    }

    fn draw_start(&self, p: &mut Painter, zones: &mut Zones) {
        let (w, h) = self.size;
        p.fill(rect(0.0, BAR, w, h - BAR), 0.0, DARK);
        let wide = 520.0f64.min(w - 40.0).max(0.0);
        let x = (w - wide) / 2.0;
        let why = if self.trouble.is_empty() { Vec::new() } else { flow(p, &[crate::doc::span(&self.trouble, Font::Ui, 13.0, GONE)], wide) };
        let high = 130.0 + why.len() as f64 * 19.0 + (self.inside.len() + self.recent.len()) as f64 * 30.0 + 60.0;
        let mut y = (BAR + (h - BAR - high) * 0.4).max(BAR + 16.0);
        p.text(x, y + 14.0, Font::UiBold, 26.0, BRIGHT, "Strata");
        y += 44.0;
        let words = flow(p, &[dim("Open a folder with a Rust project, and see it as a map.")], wide);
        write(p, &words, x, y, 19.0);
        y += 36.0;
        let r = rect(x, y, 190.0f64.min(wide), 36.0);
        let hot = zones.add(p, r, Act::Pick, Point::None, "");
        p.fill(r, 6.0, if hot { color(0xA5C4F8) } else { ACCENT });
        p.squeezed(r.x + r.w / 2.0, r.y + 18.0, Side::Middle, Font::Ui, 13.5, r.w - 16.0, DARK, "Open a folder…");
        key_cap(p, r.right() + 58.0, r.y + 18.0, if cfg!(target_os = "macos") { "⌘ O" } else { "Ctrl O" });
        y += 54.0;
        write(p, &why, x, y, 19.0);
        y += why.len() as f64 * 19.0;
        let list = |p: &mut Painter, zones: &mut Zones, y: &mut f64, head: &str, folders: &[PathBuf]| {
            if folders.is_empty() { return }
            *y += 20.0;
            p.text(x, *y, Font::UiBold, 12.0, DIM, head);
            *y += 14.0;
            for folder in folders {
                let r = rect(x - 10.0, *y, wide + 20.0, 30.0);
                *y += 30.0;
                if zones.add(p, r, Act::Enter(folder.clone()), Point::None, "") { p.fill(r, 5.0, HOVER); }
                let name = p.cut(Font::Ui, 13.5, wide * 0.5, &folder.file_name().unwrap_or_default().to_string_lossy());
                let long = p.text(x, r.y + 15.0, Font::Ui, 13.5, TEXT, &name);
                let place = p.cut(Font::Ui, 12.0, wide - long - 20.0, &folder.parent().unwrap_or(folder).display().to_string());
                p.squeezed(x + wide, r.y + 15.0, Side::Right, Font::Ui, 12.0, wide, FAINT, &place);
            }
        };
        list(p, zones, &mut y, "In there are projects, though", &self.inside);
        list(p, zones, &mut y, "Opened before", &self.recent);
    }

    // where the cursor is in the search, or in a note. None: you aren't typing anything
    pub fn caret(&mut self) -> Option<Rect> { if self.asking.is_some() { return None }
        self.app().filter(|a| a.typing()).map(|a| rect(a.caret.x, a.caret.y + BAR, a.caret.w, a.caret.h)) }

    #[cfg(feature = "check")]
    pub fn asks(&self) -> bool { self.asking.is_some() }
    #[cfg(feature = "check")]
    pub fn places(&self) -> &Zones { &self.zones }
    #[cfg(feature = "check")]
    pub fn said(&self) -> String { format!("{}\n{}", self.trouble, self.inside.iter().map(|f| f.display().to_string()).collect::<Vec<_>>().join("\n")) }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button { Left, Middle, Right }

// The project this folder belongs to: somewhere inside one is fine too, like with cargo
pub fn project(folder: &Path) -> Result<PathBuf, String> {
    let full = places::real(folder).map_err(|e| format!("Can’t open {}: {e}", folder.display()))?;
    full.ancestors().find(|f| f.join("Cargo.toml").is_file()).map(PathBuf::from).ok_or_else(|| format!("There’s no Rust project in {}: no Cargo.toml in it, or in a folder above it.", full.display()))
}

// maybe you meant one of these: the closest projects inside it
fn inside(folder: &Path) -> Vec<PathBuf> {
    let (mut found, mut now, mut left) = (Vec::new(), vec![folder.to_path_buf()], LOOK_IN);
    for _ in 0..3 {
        let mut next = Vec::new();
        for entry in now.iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten().take(left) {
            left -= 1;
            let name = entry.file_name();
            if !entry.file_type().is_ok_and(|t| t.is_dir()) || name == "target" || name == "node_modules" || name.to_string_lossy().starts_with('.') { continue }
            let path = entry.path();
            if path.join("Cargo.toml").is_file() { found.push(path); } else { next.push(path); }
        }
        if !found.is_empty() || left == 0 { break }
        now = next;
    }
    found.sort();
    found.truncate(RECENT);
    found
}

fn recent_file() -> PathBuf { places::home().join("memory").join("recent.json") }

// where everything was the last time, one file for each project. Only on this computer: git ignores it
fn memory(root: &Path) -> PathBuf {
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    let name = root.file_name().unwrap_or_default().to_string_lossy();
    places::home().join("memory").join(format!("{name}-{:x}.json", hash.finish()))
}
