use std::collections::hash_map::DefaultHasher;
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::changes::{self, Changes, Past, Since, Texts};
use crate::compare;
use crate::compiler::Compiler;
use crate::data::{Choices, Map};
use crate::files::SETUP;
use crate::links::Reader;
use crate::looked::Looked;
use crate::map;
use crate::notes::Notes;
use crate::places;
use crate::problems::Checked;
use crate::shelf::Shelf;
use crate::world::World;

// Reads a project when it's opened, and keeps up with it after that. And what only the computer can do: open your editor

const LOOK: Duration = Duration::from_millis(250); // how often we look for saved files. That takes 2 ms with 800 of them
const LOOK_AWAY: Duration = Duration::from_secs(1); // in a project you don't see
const QUIET: Duration = Duration::from_millis(60); // nothing is saved for so long: then it's done
const PATIENCE: Duration = Duration::from_secs(5); // it never stops? Then we don't wait for it
const REST: Duration = Duration::from_secs(300); // nobody looked at it for so long: rust-analyzer can close
const MANY: usize = 1000; // files

// what can open a file at a line, first one found
const EDITORS: [(&str, &str); 7] = [
    ("code", "code -g {file}:{line}"), ("codium", "codium -g {file}:{line}"), ("zed", "zed {file}:{line}"), ("zeditor", "zeditor {file}:{line}"),
    ("rustrover", "rustrover --line {line} {file}"), ("subl", "subl {file}:{line}"), ("kate", "kate -l {line} {file}"),
];

pub enum News {
    Reading(String),
    Updating, // something was saved
    Ready(Box<World>),
    Sure, // that map was right
    Compared(Box<World>), // the same code, compared with something else
    Problem(String),
    Changed(bool), // you don't look at it, and the files aren't what we read anymore. Or they are again
    Story((String, usize, usize), Vec<(u64, String)>),
    Past(Vec<Past>),
    Checking, // the compiler looks at it
    Checked(Box<Checked>),
    Explained(String, String), // an error, and the compiler's page about it
}

// what the window wants from it
pub enum Order { Read, Front(bool), Since(Since), Looked, NotLooked, Story(String, usize, usize) }

// the project, as it was read the last time. Comparing it with something else doesn't read it again: that takes seconds
pub struct Project { root: PathBuf, shelf: Shelf, reader: Reader, looked: Looked, since: Since, last: Option<(Map, Arc<Texts>)>,
    wrong: bool, // something on that map isn't right, and we know what is
}

impl Project {
    #[cfg(feature = "check")]
    pub fn wrong(&self) -> bool { self.wrong }
    #[cfg(feature = "check")]
    pub fn map(&self) -> Option<&Map> { self.last.as_ref().map(|l| &l.0) }
    pub fn new(root: PathBuf, reader: Reader, looked: Looked, since: Since) -> Self { Self { root, shelf: Shelf::default(), reader, looked, since, last: None, wrong: false } }
    // everything we know about its code
    pub fn forget(&mut self) { self.shelf = Shelf::default(); self.wrong = false; self.reader.forget(); }

    pub fn read(&mut self) -> Result<World, String> {
        let (root, shelf, reader) = (self.root.as_path(), &mut self.shelf, &mut self.reader);
        if !root.is_dir() { return Err(format!("{} isn’t there anymore", root.display())) }
        let (map, texts) = alone(|| map::build(root, shelf, reader)).unwrap_or_else(|| Err("Strata made a mistake here. That's a bug, and it's not your code".into()))?;
        (self.last, self.wrong) = (Some((map, Arc::new(texts))), false);
        self.compare()
    }

    // Is every name checked? After a change others can see, the map comes first, and then this
    pub fn sure(&self) -> bool { self.reader.sure() }
    pub fn settle(&mut self, go_on: impl Fn() -> bool) -> Result<(), String> { self.wrong |= self.reader.settle(&self.root, go_on)?; Ok(()) }

    pub fn compare(&mut self) -> Result<World, String> {
        let Some((map, texts)) = &self.last else { return Err("it isn't read yet".into()) };
        let (root, since, looked) = (self.root.as_path(), &self.since, &mut self.looked);
        alone(|| {
            let mut map = map.clone();
            let uses = compare::uses(&map);
            if looked.last().is_none() { looked.look(texts, &uses); } // the first time: from here on we know
            if let Some(commit) = changes::clean(root, texts) { looked.at(commit, &uses); }
            let last = looked.last().filter(|_| *since == Since::Looked);
            let found = match last { Some(last) => Changes::from(root, &last.files, texts), None => Changes::read(root, since, texts) };
            compare::compare(&mut map, &found, texts);
            if !found.files.is_empty() { map.paths = compare::paths(&map, last.map(|l| &l.uses).or_else(|| found.commit.as_ref().and_then(|c| looked.uses(c)))); }
            map.choices = Choices {
                since: if found.trouble.is_empty() { since.clone() } else { Since::Commit }, git: found.commit.is_some() || changes::diary(root).is_some(),
                main: changes::main(root).map(|m| m.0), looked: looked.last().map(|l| l.when), undo: looked.before().map(|l| l.when), trouble: found.trouble, hidden: found.hidden,
            };
            World::new(map.with_saved_lines().checked())
        }).ok_or("Strata made a mistake while it compared the two versions. That's a bug, and it's not your code".into())
    }

    pub fn order(&mut self, order: Order) {
        match (order, &self.last) {
            (Order::Since(since), _) => self.since = since,
            (Order::Looked, Some((map, texts))) => self.looked.look(texts, &compare::uses(map)),
            (Order::NotLooked, _) => self.looked.undo(),
            _ => {}
        }
    }
}

// On a thread of its own. What reads code for us never forgets a text it saw, until its thread ends: after a day of
// saving that's gigabytes. And if it ever stops halfway, only this stops. None: it did
fn alone<T: Send>(work: impl FnOnce() -> T + Send) -> Option<T> { thread::scope(|all| thread::Builder::new().stack_size(64 << 20).spawn_scoped(all, work).ok()?.join().ok()) }

// Reads it, and then keeps up with it by itself. A project you don't look at only says that it's behind, and catches up when you
// come back. `tell`: false when nobody listens anymore
pub fn watch(mut project: Project, orders: &Receiver<Order>, tell: impl Fn(News) -> bool + Clone + Send + 'static) {
    let mut seen = Seen::of(&project.root); // the files, as they were just before we read them
    let (mut front, mut since, mut behind) = (true, Instant::now(), false);
    let mut next = Some(Order::Read);
    // The compiler works next to all this, and nothing here waits for it
    let (mut compiler, mut unchecked) = (Compiler::new(project.reader.careful()), true);
    loop {
        if unchecked && front && let Some((map, _)) = &project.last {
            unchecked = false;
            compiler.start(&map.name, &project.root, project.reader.lock(), tell.clone());
        }
        let answer = match next.take() {
            // from the beginning, as if you had just opened it
            Some(Order::Read) => {
                project.forget();
                compiler.stop();
                (seen, behind, unchecked) = (Seen::of(&project.root), false, true);
                let words = if seen.files > MANY { format!("Reading {} files. This can take minutes. One part of the project is faster", seen.files) } else { "Reading the code…".into() };
                if !tell(News::Reading(words)) { return }
                read(&mut project, "read")
            }
            Some(Order::Front(yes)) => {
                (front, since) = (yes, Instant::now());
                if !front || !behind { continue }
                seen.wait(&project.root);
                (seen, behind, unchecked) = (Seen::of(&project.root), false, true);
                if !tell(News::Updating) { return }
                read(&mut project, "updated")
            }
            // which commits wrote these lines. Git needs a moment
            Some(Order::Story(file, first, last)) => {
                let Some((map, texts)) = &project.last else { continue };
                // the lines you see are those of the file. What we have can be a bit older
                let shown = |line: usize| map.files.iter().find(|f| f.path == file).and_then(|f| f.late.as_ref()).map_or(line, |l| l.shown(line.saturating_sub(1)) + 1);
                let (root, texts, tell, from, to) = (project.root.clone(), texts.clone(), tell.clone(), shown(first), shown(last));
                thread::spawn(move || { let list = changes::story(&root, &file, texts.get(&file).map_or("", String::as_str), from, to); tell(News::Story((file, first, last), list)) });
                continue;
            }
            Some(order) => { project.order(order); match project.compare() { Ok(world) => News::Compared(Box::new(world)), Err(_) => continue } } // not read yet: then it counts when it is
            None => match orders.recv_timeout(if !front { LOOK_AWAY } else if project.sure() { LOOK } else { Duration::ZERO }) {
                Ok(order) => { next = Some(order); continue }
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {
                    if !front && since.elapsed() > REST { project.reader.rest(); }
                    if !seen.touched(&project.root) {
                        if project.sure() || !front { continue }
                        // now what we weren't sure about, until something else is more important
                        let (root, asked) = (project.root.clone(), RefCell::new(None));
                        let done = project.settle(|| {
                            if let Ok(order) = orders.try_recv() { *asked.borrow_mut() = Some(order); }
                            asked.borrow().is_none() && !seen.touched(&root)
                        });
                        next = asked.into_inner();
                        match done {
                            Ok(()) if !project.sure() => continue,
                            Ok(()) if project.wrong => read(&mut project, "checked"),
                            Ok(()) => News::Sure,
                            Err(why) => { project.forget(); News::Problem(why) } // the next time from the beginning
                        }
                    } else {
                        seen.wait(&project.root);
                        let now = Seen::of(&project.root);
                        let (code, commit) = (now.code != seen.code, now.head != seen.head);
                        if !front {
                            // `seen` stays what we read: you can also change it back
                            seen.outside = now.outside;
                            if behind == (code || commit) { continue }
                            behind = !behind;
                            News::Changed(behind)
                        } else {
                            seen = now;
                            // only saved again, or changed back
                            if !code && !commit { continue }
                            if !code { match project.compare() { Ok(world) => News::Compared(Box::new(world)), Err(_) => continue } } else {
                                if !tell(News::Updating) { return }
                                compiler.stop(); // it's looking at the old code
                                unchecked = true;
                                read(&mut project, "updated")
                            }
                        }
                    }
                }
            },
        };
        if !tell(answer) || !project.sure() && !tell(News::Updating) { return }
    }
}

fn read(project: &mut Project, how: &str) -> News {
    let start = Instant::now();
    match project.read() {
        Ok(world) => { println!("{}: {how} in {:.2} s", world.map.name, start.elapsed().as_secs_f32()); News::Ready(Box::new(world)) }
        Err(problem) => { eprintln!("{problem}"); News::Problem(problem) }
    }
}

// everything of the project that's on the map: how the files look from outside, and what's in them
struct Seen { outside: u64, code: u64, head: Option<String>, files: usize, diary: Option<PathBuf>, lock: Option<PathBuf> }

impl Seen {
    fn of(root: &Path) -> Self {
        let (files, diary) = (files(root), changes::diary(root));
        // from outside first: whatever is saved from here on, we see the next time
        let outside = outside(&files, &diary);
        let mut code = DefaultHasher::new();
        for file in &files { (file, std::fs::read(file).ok()).hash(&mut code); }
        Self { outside, code: code.finish(), head: changes::head(root), files: files.len(), diary, lock: changes::lock(root) }
    }
    // Looking inside takes longer, so only when it looks different from outside
    fn touched(&self, root: &Path) -> bool { outside(&files(root), &self.diary) != self.outside }
    // An editor that saves all, or git that goes to another version, writes many files. All of them belong together
    fn wait(&self, root: &Path) {
        let (start, mut last) = (Instant::now(), outside(&files(root), &self.diary));
        while start.elapsed() < PATIENCE {
            thread::sleep(QUIET);
            let now = outside(&files(root), &self.diary);
            if now == last && !self.lock.as_ref().is_some_and(|l| l.exists()) { break }
            last = now;
        }
    }
}

// what Strata reads of it: the code, what cargo wants to know, the introduction and your notes
fn files(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![Notes::file(root)];
    found.extend(SETUP.iter().map(|name| root.join(name)));
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let (name, path) = (entry.file_name(), entry.path());
            let name = name.to_string_lossy();
            if entry.file_type().is_ok_and(|t| t.is_dir()) { if name != "target" && !name.starts_with('.') { folders.push(path); } }
            else if name.ends_with(".rs") || name == "Cargo.toml" || (folder == root && name.eq_ignore_ascii_case("readme.md")) { found.push(path); }
        }
    }
    found.sort();
    found
}

// and what git writes down for each commit
fn outside(files: &[PathBuf], diary: &Option<PathBuf>) -> u64 {
    let mut hash = DefaultHasher::new();
    for file in files.iter().chain(diary) { stamp(file, &mut hash); }
    hash.finish()
}

fn stamp(path: &Path, hash: &mut DefaultHasher) {
    path.hash(hash);
    if let Ok(about) = path.metadata() { (about.len(), about.modified().ok()).hash(hash); }
}

pub fn find_editor() -> Option<String> { EDITORS.iter().find(|(name, _)| places::program(name).is_some()).map(|(_, command)| command.to_string()) }

// Err: what to tell the user
pub fn open_editor(editor: Option<&str>, root: &Path, file: &str, line: usize) -> Result<(), String> {
    let command = editor.ok_or("No editor found. Start Strata with --editor \"code -g {file}:{line}\"")?;
    let full = root.join(file).display().to_string();
    // no shell in between, so a strange file name is only a strange file name
    let mut words = command.split_whitespace().map(|w| w.replace("{file}", &full).replace("{line}", &line.to_string()));
    let program = words.next().ok_or("--editor is empty")?;
    let mut started = Command::new(places::program(&program).unwrap_or_else(|| program.clone().into())).args(words).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        .map_err(|e| format!("Can't start {program}: {e}"))?;
    thread::spawn(move || started.wait());
    Ok(())
}
