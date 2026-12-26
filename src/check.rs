use std::collections::HashMap;
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use crate::app::{App, Held, Press, Wish};
use crate::ask::{Ask, Mode};
use crate::changes::{self, Since};
use crate::compiler;
use crate::desk::{Button, Desk, BAR};
use crate::doc::Item;
use crate::fonts::{Font, Fonts};
use crate::gpu::Paper;
use crate::layout::{Id, Plan, What};
use crate::links::Reader;
use crate::looked::Looked;
use crate::paint::Painter;
use crate::panel::Panel;
use crate::problems::{Checked, Hint, Level, Moment, Problem, Spot};
use crate::reader::{self, News, Order, Project};
use crate::ui::{Act, Leaf};
use crate::window::frame;
use crate::world::World;

// Only with `--features check`: the whole app without a window. It reads what to do from the input, one thing on each line,
// and can save pictures and everything it says. Two versions can be compared that way

struct Test { desk: Desk, spare: App, painter: Painter, paper: Option<Paper>, w: f64, h: f64, scale: f64, now: f64, mouse: (f64, f64), held: Held, news: Receiver<(u64, News)>, tell: Sender<(u64, News)> }

pub fn run(folders: &[PathBuf], careful: bool) -> Result<(), String> {
    let mut painter = Painter::new(Fonts::new()?);
    let wide = painter.wide(Font::Code, 13.0, "M");
    let (tell, news) = channel();
    let mut t = Test { desk: Desk::new(wide, careful, false), spare: App::new(wide, None), painter, paper: None, w: 1600.0, h: 949.0, scale: 1.0, now: 0.0, mouse: (0.0, 0.0), held: Held::default(), news, tell };
    for folder in folders { t.desk.open(folder); }
    t.paint();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let (what, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let numbers: Vec<f64> = rest.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let n = |i: usize| numbers.get(i).copied().unwrap_or(0.0);
        match what {
            "" | "#" => {}
            "echo" => println!("{rest}"),
            // the first time that's what opening does, and later what the button does
            "read" => { if t.desk.jobs.is_empty() { t.app().act(Act::Again); } t.grant()?; }
            "open" => { t.desk.open(Path::new(rest)); t.paint(); }
            "start" => t.start(), // reads, and doesn't wait for it
            "tabs" => { let at = t.desk.at; for tab in &t.desk.tabs { println!("{}{}{}{}{}", if at == Some(tab.id) { "> " } else { "  " }, tab.app.title(), if tab.app.changed { ", changed" } else { "" }, if tab.app.reading { ", reading" } else { "" }, tab.app.trouble.as_ref().map(|w| format!(", trouble: {w}")).unwrap_or_default()); } println!("{}", t.desk.said().trim()); }
            // what comes in while so many real milliseconds go by
            "watch" => { let end = Instant::now() + Duration::from_millis(n(0) as u64); while let Ok((id, news)) = t.news.recv_timeout(end.saturating_duration_since(Instant::now())) { t.desk.news(id, news); } t.paint(); }
            "size" => { (t.w, t.h, t.scale) = (n(0), n(1), if n(2) > 0.0 { n(2) } else { 1.0 }); t.settle(); }
            "shot" => { t.settle(); t.shot(rest)?; }
            "now" => { t.paint(); t.shot(rest)?; }
            "wait" => { t.now += n(0); t.paint(); }
            "move" => t.to(n(0), n(1)),
            "click" | "middle" => { let button = if what == "click" { Button::Left } else { Button::Middle }; t.to(n(0), n(1)); t.desk.pressed(n(0), n(1), button); t.desk.released(n(0), n(1)); t.settle(); }
            "drag" => { t.to(n(0), n(1)); t.desk.pressed(n(0), n(1), Button::Left); t.desk.moved(n(2), n(3)); t.desk.released(n(2), n(3)); t.paint(); }
            "drop" => { let id = t.app().view.plan.find(rest).ok_or(format!("no {rest}"))?; let start = Instant::now(); t.app().put_by(id, 40.0, 30.0); println!("moved in {:.0} ms", start.elapsed().as_secs_f64() * 1000.0); t.settle(); }
            "hold" => { t.held = key(rest).1; t.desk.hold(t.held); t.paint(); }
            "down" => { t.to(n(0), n(1)); t.desk.pressed(n(0), n(1), Button::Left); t.paint(); }
            "up" => { t.desk.released(n(0), n(1)); t.settle(); }
            "wheel" => { t.desk.wheel(n(0), n(1), 0.0, n(2), Held::default()); t.paint(); }
            "key" => { let (key, held) = key(rest); t.desk.key(key, held); t.settle(); }
            "type" => { t.app().typed(rest); t.settle(); }
            "go" => { let id = t.app().view.plan.find(rest).ok_or(format!("no {rest}"))?; t.app().go_box(Some(id)); t.settle(); }
            // where the notes are on screen, and drag a side or corner of the first one
            "rects" => for z in t.app().zones.all.iter().filter(|z| matches!(z.act, Act::Note(_))) { println!("  drawn from {:.0} {:.0} to {:.0} {:.0}", z.place.x, z.place.y + BAR, z.place.right(), z.place.bottom() + BAR); },
            "size-at" => {
                let edge = (n(0) as i8, n(1) as i8);
                let Some(z) = t.app().zones.all.iter().rev().find(|z| z.act == Act::NoteSize(0, edge)).map(|z| z.place) else { println!("no such side"); continue };
                let (x, y) = (z.x + z.w / 2.0, z.y + z.h / 2.0 + BAR);
                t.to(x, y); t.desk.pressed(x, y, Button::Left); t.to(x + n(2) / 2.0, y + n(3) / 2.0); t.to(x + n(2), y + n(3)); t.desk.released(x + n(2), y + n(3)); t.settle();
            }
            // what's selected, and where the map is
            "where" => { let v = &t.app().view; println!("{} at {:.1} {:.1}, zoom {:.4}", v.selected.map_or("nothing", |id| v.plan.key(id)), v.camera.x, v.camera.y, v.camera.zoom); }
            "notes" => print!("{}", t.app().say_notes()),
            "quit" => { t.desk.quit(); t.settle(); println!("{}, {} tabs", if t.desk.close { "closes" } else { "asks first" }, t.desk.tabs.len()); t.desk.close = false; }
            "say" => println!("{}", t.said()),
            "dump" => { let mut p = rest.split(' '); t.dump(p.next().unwrap_or_default(), p.next().and_then(|n| n.parse().ok()).unwrap_or(1))?; }
            "search" => { let mut list = Vec::new(); for word in rest.split(' ') { t.app().key(Press::Char('/'), Held::default()); t.app().typed(word); list.push(t.app().search.words()); t.app().key(Press::Escape, Held::default()); } println!("{}", serde_json::to_string(&list).unwrap_or_default()); }
            "random" => {
                // folders after the numbers: other projects. The map changes into theirs while you click
                let mut others = Vec::new();
                let folders: Vec<PathBuf> = t.desk.tabs.iter().map(|tab| tab.root.clone()).chain(rest.split_whitespace().skip(2).map(PathBuf::from)).collect();
                for folder in &folders { let mut other = Project::new(folder.clone(), Reader::default(), Looked::default(), Since::Commit); others.push(other.read()?.map); other.order(Order::Since(Since::At("HEAD~20".into(), "a while ago".into()))); others.push(other.compare()?.map); }
                t.random(n(0) as usize, n(1) as u64, &others, &folders)?;
            }
            // zooms all the way in and out again, and says how long a picture takes
            "speed" => {
                t.app().key(Press::Escape, Held::default()); t.app().key(Press::Char('f'), Held::default()); t.settle();
                let mut times: Vec<f64> = Vec::new();
                for i in 0..400 {
                    t.desk.wheel(t.w * 0.35, t.h * 0.45, 0.0, if i % 200 < 100 { -30.0 } else { 30.0 }, Held::default());
                    t.now += 16.0;
                    let start = Instant::now();
                    t.paint();
                    times.push(start.elapsed().as_secs_f64() * 1000.0);
                }
                times.sort_by(f64::total_cmp);
                println!("a picture takes {:.1} ms, 1 in 100 more than {:.1}, the slowest {:.1}", times[200], times[396], times[399]);
            }
            "prove" => { let mut p = rest.split(' '); prove(Path::new(p.next().unwrap_or_default()), p.next().and_then(|n| n.parse().ok()).unwrap_or(10), p.next().and_then(|n| n.parse().ok()).unwrap_or(1))?; }
            "past" => t.app().act(Act::Past),
            // until the compiler is done, and then what it said and where that is on the map
            "compiler" => { t.hear(|t| t.app().checking() || !t.app().heard())?; print!("{}", t.app().say_problems()); }
            "problem" => { t.app().act(Act::Problem(rest != "back")); t.settle(); }
            "page" => { t.app().act(Act::Leaf(match rest { "problems" => Leaf::Problems, "changes" => Leaf::Changes, "notes" => Leaf::Notes, "help" => Leaf::Help, _ => Leaf::Project })); t.settle(); }
            // half an evening later, without the evening
            "look" => t.app().act(Act::Looked(rest != "back")),
            "since" => t.app().act(Act::Since(match rest { "commit" => Since::Commit, "main" => Since::Main, "looked" => Since::Looked, rev => Since::At(rev.into(), rev.into()) })),
            other => return Err(format!("what is {other}?")),
        }
        // it threw away what had to be read, so nobody would answer
        if what == "random" { for tab in &mut t.desk.tabs { tab.app.wishes.clear(); tab.app.reading = false; } }
        if !matches!(what, "open" | "start" | "echo") { t.grant()?; }
    }
    Ok(())
}

fn key(words: &str) -> (Press, Held) {
    let mut held = Held::default();
    let mut key = Press::Escape;
    for word in words.split(' ') {
        match word {
            "ctrl" => held.ctrl = true, "shift" => held.shift = true, "alt" => held.alt = true,
            "Escape" => key = Press::Escape, "F8" => key = Press::F8, "Enter" => key = Press::Enter, "Backspace" => key = Press::Backspace, "Left" => key = Press::Left, "Right" => key = Press::Right, "Up" => key = Press::Up, "Down" => key = Press::Down, "Home" => key = Press::Home, "Space" => key = Press::Char(' '), "Tab" => key = Press::Tab, "F5" => key = Press::F5,
            other => if let Some(c) = other.chars().next() { key = Press::Char(c); },
        }
    }
    (key, held)
}

// what a compiler could say, about any place at all: also lines that aren't there, and columns behind the end
fn made_up(map: &crate::data::Map, next: &mut impl FnMut(usize) -> usize) -> Checked {
    let moments = [None, None, Some(Moment::Start), Some(Moment::Trouble), Some(Moment::Needed)];
    let words = ["", "borrowed here", "ă 🦀 `x`", "a very long sentence about this place that goes on and on and says nothing that helps you understand what is wrong with it"];
    let mut list = Vec::new();
    for n in 0..[0, 1, 5, 300][next(4)] {
        let spots = (0..next(5)).map(|i| {
            let tile = &map.tiles[next(map.tiles.len())];
            let line = next(tile.code.len() + 2);
            let from = next(60);
            Spot {
                file: if next(9) == 0 { "/somewhere/else.rs".into() } else { map.files[tile.file].path.clone() }, line: tile.line + line, from, to: from + next(50), words: words[next(words.len())].into(), main: i == 0, moment: moments[next(5)],
                text: if next(6) == 0 { "use a::b;".into() } else { format!("    {}", tile.code.get(line).map_or("", String::as_str)) },
            }
        }).collect();
        list.push(Problem {
            key: format!("{}", next(400) * 1000 + n), level: if next(3) == 0 { Level::Error } else { Level::Warning }, code: [None, Some("E0502".to_string()), Some("unused".into())][next(3)].clone(), what: words[next(words.len())].into(), spots,
            hints: vec![Hint { words: words[next(words.len())].into(), code: vec![String::new(), "let a = `1`;".into()] }], all: "error\n\n  --> here".into(),
        });
    }
    Checked { ran: next(5) > 0, trouble: ["", "", "no Cargo.toml"][next(3)].into(), list, left: vec!["one".into()] }
}

const MAY: &str = ".strata-may-write-here"; // a copy that's only there to be changed

// Changes a copy of a project again and again, and keeps up with it. Each time the map has to be exactly the one you'd get by
// reading all of it from the beginning. And code that's broken may not take a box away
fn prove(root: &Path, times: usize, seed: u64) -> Result<(), String> {
    let root = crate::places::real(root).map_err(|e| e.to_string())?;
    if !root.join(MAY).is_file() { return Err(format!("{} has no {MAY}: that's not a copy", root.display())) }
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = move |most: usize| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 20) as usize % most.max(1) };
    let open = || Project::new(root.clone(), Reader::default(), Looked::default(), Since::Commit);
    let guessed = std::cell::Cell::new((0, 0));
    let read = |project: &mut Project| -> Result<String, String> {
        project.read()?;
        if !project.sure() {
            project.settle(|| true)?;
            let different = project.wrong();
            let (all, right) = guessed.get();
            guessed.set((all + 1, right + usize::from(!different)));
            project.read()?;
        }
        Ok(project.map().map(|m| format!("{m:#?}")).unwrap_or_default())
    };
    let mut kept = open();
    let mut last = read(&mut kept)?;
    let (mut quick, mut slow, mut broken) = (Vec::new(), Vec::new(), 0);
    let (mut fresh_files, mut known) = (0, true); // is `last` how it is now
    for step in 0..times {
        let mut done = Vec::new();
        // some changes in a row, and then a look at all of it
        for _ in 0..1 + next(4) {
            let paths: Vec<String> = kept.map().map(|m| m.files.iter().map(|f| f.path.clone()).collect()).unwrap_or_default();
            let mut path = root.join(&paths[next(paths.len())]);
            let before = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let mut lines: Vec<String> = before.lines().map(String::from).collect();
            let at = next(lines.len());
            let kind = next(17);
            let inside = |lines: &[String]| (at..lines.len()).find(|&n| lines[n].trim_start().starts_with("let ") && lines[n].ends_with(';'));
            let mut made = None;
            done.push((kind, path.display().to_string(), at + 1));
            match kind {
                0 | 1 => if let Some(n) = inside(&lines) { lines.insert(n, "    let here = 1;\n    println!(\"{}\", here);".into()); },
                2 | 3 => if let Some(n) = inside(&lines) { lines.remove(n); },
                4 => { lines.insert(0, "// one line more".into()); }
                5 => { let line = lines[at].clone(); lines.insert(at, line); }
                6 => { lines.remove(at); }
                7 => { let other = next(lines.len()); lines.swap(at, other); }
                8 => lines.push(format!("pub struct More{step} {{ pub one: u32 }}\nimpl More{step} {{ pub fn new() -> Self {{ Self {{ one: 1 }} }} }}")),
                9 => { lines[at] = lines[at].replacen("pub ", "", 1).replacen("self", "this", 1); }
                10 => { // a new file, next to one that can have it
                    if path.ends_with("mod.rs") || path.ends_with("lib.rs") || path.ends_with("main.rs") {
                        fresh_files += 1;
                        let name = format!("extra{fresh_files}");
                        made = path.parent().map(|p| p.join(format!("{name}.rs")));
                        lines.push(format!("mod {name};\nfn use_{name}() {{ {name}::hello(); }}"));
                    }
                }
                12 | 13 => if let Some(n) = (at..lines.len()).find(|&n| lines[n].contains("fn ") && lines[n].contains('(') && !lines[n].trim_start().starts_with("//")) { lines[n] = lines[n].replacen('(', "_now(", 1); },
                14 => if let Some(n) = lines.iter().position(|l| l.starts_with("use ") && l.ends_with(';')) { lines.remove(n); },
                // the same module in another place: cart.rs -> cart/mod.rs. It has no files of its own, or they'd be lost
                15 => if !path.ends_with("mod.rs") && !path.ends_with("lib.rs") && !path.ends_with("main.rs") && !path.with_extension("").exists() && !before.contains("mod ") && path.components().any(|c| c.as_os_str() == "src") {
                    std::fs::create_dir_all(path.with_extension("")).and_then(|_| std::fs::rename(&path, path.with_extension("").join("mod.rs"))).map_err(|e| e.to_string())?;
                    path = path.with_extension("").join("mod.rs");
                },
                _ => { lines[at].push_str([" (", " {", " \"", " }", " /*", " )"][next(6)]); }
            }
            if let Some(made) = &made { std::fs::write(made, "pub fn hello() { there() }\nfn there() {}\n").map_err(|e| e.to_string())?; }
            std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
            let boxes = kept.map().map_or(0, |m| m.tiles.len());
            let start = Instant::now();
            kept.read()?;
            quick.push((start.elapsed().as_secs_f64(), kind));
            // you're quicker than it can check everything: it stops halfway, and nothing may get lost
            if next(3) == 0 && !kept.map().is_some_and(|m| m.files.iter().any(|f| f.late.is_some())) {
                let part = std::cell::Cell::new(next(3));
                kept.settle(|| part.replace(part.get().saturating_sub(1)) > 0)?;
                known = false;
                continue;
            }
            let now = read(&mut kept)?;
            let map = kept.map().ok_or("no map")?;
            if map.files.iter().any(|f| f.late.is_some()) {
                broken += 1;
                if map.tiles.len() < boxes { return Err(format!("step {step}: something broken in {} took away {} boxes", path.display(), boxes - map.tiles.len())) }
                // a fresh one can't know how it was
                std::fs::write(&path, &before).map_err(|e| e.to_string())?;
                if let Some(made) = made { std::fs::remove_file(made).map_err(|e| e.to_string())?; }
                let back = read(&mut kept)?;
                if known && back != last { return Err(format!("step {step}: broken and back again isn't the same: {}", differs(&last, &back))) }
                last = back;
            } else { last = now; }
            known = true;
        }
        if !known { last = read(&mut kept)?; known = true; }
        let start = Instant::now();
        let fresh = read(&mut open())?;
        slow.push(start.elapsed().as_secs_f64());
        if fresh != last { return Err(format!("step {step}: not the same as reading it again, after {done:?}. {}", differs(&fresh, &last))) }
    }
    let middle = |mut list: Vec<f64>| { list.sort_by(f64::total_cmp); list.get(list.len() / 2).copied().unwrap_or(0.0) };
    let small = |kind: usize| kind < 4;
    println!("{}: {} changes, {broken} of them broken, and the map was right each time. Inside a function {:.2} s, others {:.2} s, all of it again {:.2} s. {} times others could see it, and {} times nothing else changed", root.file_name().unwrap_or_default().display(), quick.len(),
        middle(quick.iter().filter(|q| small(q.1)).map(|q| q.0).collect()), middle(quick.iter().filter(|q| !small(q.1)).map(|q| q.0).collect()), middle(slow), guessed.get().0, guessed.get().1);
    Ok(())
}

fn differs(a: &str, b: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let at = a.iter().zip(&b).take_while(|(a, b)| a == b).count();
    let some = |list: &[&str]| list[at.saturating_sub(25).min(list.len())..(at + 6).min(list.len())].join("\n");
    format!("{} and {} lines. Fresh:\n{}\n--- kept:\n{}", a.len(), b.len(), some(&a), some(&b))
}

impl Test {
    fn app(&mut self) -> &mut App { match self.desk.app() { Some(app) => app, None => &mut self.spare } }
    // what the window would do, and then it waits until nobody is busy anymore. Commits of a piece of code aren't asked for:
    // `dump` looks at thousands
    fn start(&mut self) {
        for job in std::mem::take(&mut self.desk.jobs) {
            let (id, tell) = (job.id, self.tell.clone());
            std::thread::spawn(move || reader::watch(job.project, &job.orders, move |it| tell.send((id, it)).is_ok()));
        }
    }
    fn grant(&mut self) -> Result<(), String> {
        self.start();
        let mut open = 0;
        for tab in &mut self.desk.tabs { tab.app.wishes.retain(|w| !matches!(w, Wish::Story { .. })); open += tab.app.wishes.iter().filter(|w| matches!(w, Wish::Since(_) | Wish::Looked(_))).count(); }
        for (_, root, wish) in self.desk.wishes() {
            match wish {
                Wish::Past => { self.app().past(changes::past(&root)); self.settle(); }
                Wish::Explain(code) => { let text = compiler::explain(&root, &code); self.app().news(News::Explained(code, text)); self.settle(); }
                _ => {}
            }
        }
        while open > 0 || self.desk.tabs.iter().any(|t| t.app.reading) {
            let (id, news) = self.news.recv_timeout(Duration::from_secs(600)).map_err(|_| "nobody answers")?;
            let reading = self.desk.tabs.iter().any(|t| t.id == id && t.app.reading);
            if !reading && matches!(news, News::Ready(_) | News::Compared(_)) { open = open.saturating_sub(1); }
            self.desk.news(id, news);
            if open == 0 { self.settle(); }
        }
        Ok(())
    }
    fn hear(&mut self, wait: impl Fn(&mut Self) -> bool) -> Result<(), String> {
        while wait(self) {
            let (id, news) = self.news.recv_timeout(Duration::from_secs(600)).map_err(|_| "nobody answers")?;
            self.desk.news(id, news);
        }
        self.settle();
        Ok(())
    }
    fn paint(&mut self) -> (bool, Vec<crate::gpu::Shape>) { frame(&mut self.desk, &mut self.painter, self.scale, self.w, self.h, self.now) }
    // until nothing moves
    fn settle(&mut self) { for _ in 0..200 { self.now += 16.0; if !self.paint().0 { break } } self.paint(); }
    fn to(&mut self, x: f64, y: f64) { self.mouse = (x, y); self.desk.moved(x, y); self.paint(); }

    fn pixels(&mut self) -> Result<([u32; 2], Vec<u8>, usize), String> {
        let (_, shapes) = self.paint();
        let size = [(self.w * self.scale) as u32, (self.h * self.scale) as u32];
        // the graphics card only when there's a picture to make. Many of these at once can lock it up, and the whole computer with it
        let paper = match &mut self.paper { Some(paper) => paper, none => none.insert(Paper::new()?) };
        Ok((size, paper.draw(size, &shapes, &mut self.painter.fonts.sheet)?, shapes.len()))
    }
    fn shot(&mut self, path: &str) -> Result<(), String> {
        let start = Instant::now();
        let ([w, h], bytes, shapes) = self.pixels()?;
        let file = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
        let mut png = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header().and_then(|mut to| to.write_image_data(&bytes)).map_err(|e| e.to_string())?;
        eprintln!("{path}: {shapes} shapes, {:.1} ms", start.elapsed().as_secs_f64() * 1000.0);
        Ok(())
    }

    fn said(&mut self) -> String {
        let mut words = String::new();
        items(&self.app().doc.items, &mut words);
        words
    }

    // everything it says about each box and each question, and where the boxes are
    fn dump(&mut self, path: &str, every: usize) -> Result<(), String> {
        let plan = self.app().view.plan.clone();
        let boxes: Vec<Id> = plan.in_order();
        let mut names: HashMap<String, usize> = HashMap::new();
        let (mut said, mut places) = (serde_json::Map::new(), Vec::new());
        let front = self.said();
        said.insert("front".into(), serde_json::json!([front, ""]));
        for (number, &id) in boxes.iter().enumerate() {
            let name: String = plan.up(id).collect::<Vec<_>>().into_iter().rev().map(|b| format!("{}:{}/", kind(plan.boxes[b].what), plan.boxes[b].name)).collect();
            let seen = names.entry(name.clone()).or_default();
            *seen += 1;
            let name = if *seen > 1 { format!("{name}#{}", *seen - 1) } else { name };
            let b = &plan.boxes[id];
            places.push(serde_json::json!([name, b.x, b.y, b.w, b.h, b.k]));
            if number % every != 0 { continue }
            for (mode, word) in [(None, ""), (Some(Mode::new(Ask::Up)), "up"), (Some(Mode::new(Ask::Up).changing(true)), "change"), (Some(Mode::new(Ask::Down)), "down"), (Some(Mode::new(Ask::Holds)), "holds")] {
                if mode.is_some() && b.what == What::Folder { continue }
                self.app().select(Some(id), None);
                if mode.is_some() { self.app().set_mode(mode); }
                let never = |_: usize| false;
                let app = self.app();
                let panel = Panel { leaf: Leaf::Here, page: None, ..app.panel(&never) };
                let strip = if app.strip.open { app.strip.words(&app.view, &panel).concat() } else { String::new() };
                said.insert(format!("{name} {word}"), { let words = self.said(); serde_json::json!([words, strip]) });
            }
        }
        // the questions about the whole map, and ways between far apart things
        self.app().select(None, None);
        let mut modes: Vec<(String, Mode)> = [(Ask::Impact, "impact"), (Ask::Crash, "crash"), (Ask::Unused, "none"), (Ask::OnlyTests, "onlyTests"), (Ask::Both, "both")].map(|(ask, name)| (name.to_string(), Mode::new(ask))).to_vec();
        for word in ["new", "Error", "self."] { modes.push((format!("text {word}"), Mode { text: word.into(), ..Mode::new(Ask::Text) })); }
        let ends: Vec<Id> = boxes.iter().copied().filter(|&id| self.app().view.what(id).is_some()).collect();
        for i in 0..150 { let (a, b) = (ends[i * 7919 % ends.len()], ends[(i * 104_729 + 13) % ends.len()]); modes.push((format!("way {i}"), Mode::between(Ask::Way, plan.key(a), plan.key(b)))); }
        for (i, a) in plan.arrows.iter().enumerate().take(60) { modes.push((format!("arrow {i}"), Mode::between(Ask::Arrow, &a.from, &a.to))); }
        for (name, mode) in modes {
            self.app().set_mode(Some(mode));
            let never = |_: usize| false;
            let app = self.app();
                let panel = Panel { leaf: Leaf::Here, page: None, ..app.panel(&never) };
            let strip = if app.strip.open { app.strip.words(&app.view, &panel).concat() } else { String::new() };
            said.insert(format!("whole {name}"), { let words = if self.app().mode.is_some() { self.said() } else { String::new() }; serde_json::json!([words, strip]) });
            self.app().set_mode(None);
        }
        let all = serde_json::json!({ "said": said, "places": places, "map": [plan.w, plan.h] });
        std::fs::write(path, all.to_string()).map_err(|e| e.to_string())
    }

    // someone who presses anything. It may not stop, and the map may not end up out of view
    fn random(&mut self, times: usize, seed: u64, others: &[crate::data::Map], folders: &[PathBuf]) -> Result<(), String> {
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = move |most: usize| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 20) as usize % most.max(1) };
        let mut slowest: (f64, usize) = (0.0, 0);
        let (mut empty, mut alone, mut own, mut notes, mut asked) = (0, 0, 0, 0, 0);
        for i in 0..times {
            let (x, y) = (next(self.w as usize) as f64, next(self.h as usize) as f64);
            let did = next(24);
            let button = [Button::Left, Button::Left, Button::Left, Button::Middle, Button::Right][next(5)];
            match did {
                0..=3 => { self.desk.pressed(x, y, button); self.desk.released(x, y); }
                4 | 5 => { self.desk.pressed(x, y, Button::Left); let (a, b) = (next(1600) as f64, next(900) as f64); self.desk.moved(a, b); self.desk.released(a, b); }
                6..=8 => { let by = next(480) as f64 - 260.0; self.desk.wheel(x, y, 0.0, by, Held::default()); }
                9 => { self.desk.moved(x, y); self.now += 500.0; }
                10 => { let words = ["new", "fn ", "ă", "self", "Error", ""]; self.app().typed(words[next(words.len())]); }
                11 => { let sizes = [(1600.0, 913.0), (640.0, 400.0), (2560.0, 1400.0), (1501.0, 700.0), (1.0, 1.0)]; (self.w, self.h) = sizes[next(sizes.len())]; self.scale = [1.0, 1.25, 2.0][next(3)]; }
                12 if self.app().zones.all.len() > 1 => { let zones = &self.app().zones.all; let zone = zones[next(zones.len())].place; let (x, y) = (zone.x + 1.0, zone.y + 1.0 + BAR); self.desk.pressed(x, y, Button::Left); self.desk.released(x, y); }
                13 if !self.desk.places().all.is_empty() => { let zones = &self.desk.places().all; let zone = zones[next(zones.len())].place; let (x, y) = (zone.x + 1.0, zone.y + 1.0); self.desk.pressed(x, y, button); self.desk.released(x, y); }
                // boxes and notes: move them, write in them, change your mind, zoom while it's in your hand
                15 | 16 => {
                    self.desk.hold(Held { shift: next(4) > 0, ..Held::default() });
                    let (a, b) = (next(1600) as f64, next(900) as f64);
                    self.desk.moved(x, y);
                    self.desk.pressed(x, y, Button::Left);
                    self.desk.moved((x + a) / 2.0, (y + b) / 2.0);
                    if next(3) == 0 { self.paint(); self.desk.wheel(a, b, 0.0, next(400) as f64 - 200.0, Held::default()); }
                    self.desk.moved(a, b);
                    if next(5) > 0 { self.desk.released(a, b); }
                    self.desk.hold(Held::default());
                }
                17 => { self.desk.moved(x, y); self.desk.key(Press::Char('n'), Held::default()); let words = ["ask why\nthis is here", "", "ăîș 🦀 a_very_long_name_that_does_not_fit_anywhere_on_one_line_of_this_note", "x"]; self.app().typed(words[next(words.len())]); }
                18 => { let keys = [Press::Char('z'), Press::Char('z'), Press::Char('y'), Press::Char('s'), Press::Char('a'), Press::Char('c'), Press::Backspace]; self.desk.key(keys[next(keys.len())], Held { ctrl: true, shift: next(4) == 0, alt: false }); }
                19 => self.desk.key([Press::Char('m'), Press::Char('n'), Press::Delete, Press::Home, Press::End][next(5)], Held::default()),
                // a side or a corner of a note, wherever it is
                20 | 21 => {
                    let sides: Vec<_> = self.app().zones.all.iter().filter(|z| matches!(z.act, Act::NoteSize(..))).map(|z| z.place).collect();
                    if let Some(side) = sides.get(next(sides.len())) {
                        let (a, b) = (next(1700) as f64 - 50.0, next(1000) as f64 - 50.0);
                        let (x, y) = (side.x + side.w / 2.0, side.y + side.h / 2.0 + BAR);
                        self.desk.pressed(x, y, Button::Left);
                        self.desk.moved((x + a) / 2.0, (y + b) / 2.0);
                        if next(3) == 0 { self.paint(); self.desk.wheel(a, b, 0.0, next(500) as f64 - 250.0, Held::default()); }
                        self.desk.moved(a, b);
                        if next(6) > 0 { self.desk.released(a, b); }
                    }
                }
                22 => self.desk.quit(),
                14 => { let keys = [Press::Tab, Press::Char('t'), Press::Char('w'), Press::Char('1'), Press::Char('3'), Press::PageUp]; self.desk.key(keys[next(keys.len())], Held { ctrl: true, shift: next(2) == 0, alt: false }); }
                _ => {
                    let keys = [Press::F8, Press::F8, Press::Char('f'), Press::Char('t'), Press::Char('p'), Press::Char('u'), Press::Char('d'), Press::Char('w'), Press::Char('/'), Press::Escape, Press::Enter, Press::Backspace, Press::Up, Press::Down, Press::Left, Press::Right, Press::Char(' '), Press::PageDown, Press::Char('c'), Press::Char('c'), Press::Char('r'), Press::Char(' '), Press::F5];
                    self.desk.key(keys[next(keys.len())], Held { shift: next(6) == 0, ..Held::default() });
                }
            }
            if self.desk.asks() { asked += 1; if next(3) == 0 { self.desk.key([Press::Enter, Press::Escape][next(2)], Held::default()); } }
            if next(12) == 0 { self.desk.open(&folders[next(folders.len())]); }
            (self.desk.close, self.desk.pick) = (false, false);
            self.desk.jobs.clear();
            // a new one is read in no time here, and something is always going on with the others
            let map = &others[next(others.len())];
            let tab = next(self.desk.tabs.len());
            let news = match next(66) { 10..=12 => Some(News::Checked(Box::new(made_up(map, &mut next)))), 13 => Some(News::Checking), 14 => Some(News::Explained("E0502".into(), "# One\n\ntext `code`\n\n```\nlet a = 1;\n```\n".into())), 5 | 6 => Some(News::Updating), 7 => Some(News::Sure), 8 | 9 => Some(News::Compared(Box::new(World::new(map.clone())))), 0 | 1 => Some(News::Ready(Box::new(World::new(map.clone())))), 2 => Some(News::Changed(next(2) == 0)), 3 => Some(News::Problem("src/a.rs, line 3: expected something else than this ".repeat(next(9)))), 4 => Some(News::Reading("Reading…".into())), _ => None };
            if let Some((news, tab)) = news.zip(self.desk.tabs.get_mut(tab)) { tab.app.news(news); }
            if let Some(app) = self.desk.app().filter(|a| !a.ready) && next(3) > 0 { app.news(News::Ready(Box::new(World::new(map.clone())))); }
            self.now += next(300) as f64;
            let start = Instant::now();
            self.paint();
            let took = start.elapsed().as_secs_f64() * 1000.0;
            if took > slowest.0 { slowest = (took, i); }
            let Some(app) = self.desk.app().filter(|a| a.ready) else { alone += 1; continue };
            let (view, c) = (&app.view, app.view.camera);
            (own, notes) = (own.max(view.plan.boxes.iter().filter(|b| b.own).count()), notes.max(app.notes()));
            if let Some(note) = app.strange_note() { return Err(format!("step {i}: a strange note, {note}")) }
            if let Some(wrong) = wrong(&view.plan) { return Err(format!("step {i}: {wrong}")) }
            if !(c.x.is_finite() && c.y.is_finite() && c.zoom.is_finite() && c.zoom > 0.0) { return Err(format!("step {i}: the camera is {c:?}")) }
            let (left, top) = ((0.0 - c.x) * c.zoom + view.w / 2.0, (0.0 - c.y) * c.zoom + view.h / 2.0);
            if left > view.w || top > view.h || left + view.plan.w * c.zoom < 0.0 || top + view.plan.h * c.zoom < 0.0 { empty += 1; if empty < 4 { println!("out of view at step {i} ({did}): {c:?} fit {} view {}x{}", view.fit, view.w, view.h); } }
        }
        println!("{times} steps, {alone} without a map, {} tabs at the end, the slowest picture took {:.1} ms (step {}), {empty} times the map was out of view, at most {own} boxes with things you moved in them and {notes} notes, asked to save {asked} times", self.desk.tabs.len(), slowest.0, slowest.1);
        Ok(())
    }
}

// boxes you moved: still in the box around them, and never on top of each other
fn wrong(plan: &Plan) -> Option<String> {
    let whole = plan.boxes.iter().enumerate().filter(|(_, b)| b.own).map(|(id, b)| (Some(id), &b.children));
    for (up, list) in whole.chain([(None, &plan.folders)]) {
        for (n, &one) in list.iter().enumerate() {
            let b = &plan.boxes[one];
            if ![b.x, b.y, b.w, b.h].iter().all(|v| v.is_finite()) || b.w <= 0.0 || b.h <= 0.0 { return Some(format!("{} has no size", plan.key(one))) }
            let little = b.w.min(b.h) * 0.01;
            if let Some(up) = up { let u = &plan.boxes[up]; if b.x < u.x - little || b.y < u.y - little || b.x + b.w > u.x + u.w + little || b.y + b.h > u.y + u.h + little { return Some(format!("{} sticks out of {}", plan.key(one), plan.key(up))) } }
            for &two in &list[n + 1..] {
                let o = &plan.boxes[two];
                if b.x + little < o.x + o.w && o.x + little < b.x + b.w && b.y + little < o.y + o.h && o.y + little < b.y + b.h { return Some(format!("{} is on top of {}", plan.key(one), plan.key(two))) }
            }
        }
    }
    None
}

fn kind(what: What) -> &'static str { match what { What::Folder => "folder", What::File => "file", What::Type => "type", What::Block => "block", What::Tile => "tile", What::Member => "member" } }

fn items(list: &[Item], out: &mut String) {
    for item in list {
        match item {
            Item::Title(spans, _) | Item::Text { spans, .. } => for s in spans { out.push_str(&s.text); },
            Item::Head { text, count, .. } => { out.push_str(text); out.push_str(count.as_deref().unwrap_or_default()); }
            Item::Section { text, count, inner, .. } => { out.push_str(text); out.push_str(count.as_deref().unwrap_or_default()); if !inner.is_empty() { out.push('\n'); items(inner, out); } }
            Item::Row(row) => words(row, out),
            Item::Wide { text, .. } => out.push_str(text),
            Item::Tools(list) => for tool in list { out.push_str(tool.text); out.push_str(tool.key); },
            Item::Choices(list) => for (words, _, _, on) in list { out.push_str(if *on { "[x] " } else { "[ ] " }); out.push_str(words); out.push(' '); },
            Item::Place { text, copied, .. } => { out.push_str(text); out.push_str(if *copied { "copied" } else { "copy" }); }
            Item::Code(lines) => for (_, line) in lines { out.push_str(line); },
            Item::Fold { row, inner, .. } => { words(row, out); items(inner, out); }
            Item::More(many, _) => out.push_str(many),
            Item::Here => out.push_str("(here)"),
            Item::Keys(list) => for (key, what) in *list { out.push_str(key); out.push_str(what); },
            Item::Legend => out.push_str("functiontypememberconstant"),
        }
        out.push('\n');
    }
}
fn words(row: &crate::doc::Row, out: &mut String) { out.push_str(&row.lead); for s in &row.spans { out.push_str(&s.text); } out.push_str(&row.small); }
