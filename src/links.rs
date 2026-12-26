use std::collections::hash_map::DefaultHasher;
use std::cell::LazyCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;

use serde_json::Value;

use crate::compare;
use crate::facts::Facts;
use crate::files::{File, Setup};
use crate::outline::At;
use crate::places;
use crate::rust_analyzer::{RustAnalyzer, Stop};

// one name in the code, and where it's defined in the project. Lines and columns from 0
#[derive(PartialEq)]
pub struct Link {
    pub line: usize,
    pub from: usize, // bytes
    pub to: usize,
    pub targets: Vec<Target>, // `Self { total }` means two things: the variable and the member
    pub word: Word,
}

// what kind of word leads there
#[derive(Clone, Copy, PartialEq)]
pub enum Word {
    Name,
    Function, // or a method: something that can be called
    Operator, // a + b calls `add`
    Await,    // to the `poll` that runs
    Try,      // `?`: to the `from` that makes another error of it
}

#[derive(Clone, PartialEq)]
pub struct Target {
    pub file: String,
    pub at: At,
}

// what rust-analyzer says about one file
#[derive(Default, PartialEq)]
pub struct Links {
    pub list: Vec<Link>,
    pub changing: HashSet<At>, // names that can change something: methods with `&mut self`, `mut` variables
    pub here: HashSet<At>, // names of things that count here. Switched off, or in a macro we can't follow: not in here
    pub outside: HashMap<At, String>, // functions of a library: where they are, like "core/option.rs"
    pub off: bool, // not for this system: #[cfg(target_os = "macos")] mod mac;
    pub gray: Vec<(usize, usize, String)>, // from this line to that one it's switched off, and why
}

const NAMES: [&str; 12] = ["property", "method", "function", "struct", "enum", "enumMember", "union", "interface", "typeAlias", "const", "static", "macro"];
const OPERATORS: [&str; 24] = ["+", "-", "*", "/", "%", "^", "&", "|", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "==", "!=", "<", ">", "<=", ">="];

// Knows where every name leads, and asks again only where that can be different now.
// - The inside of a function changed? Then only its own file has to be asked.
// - Something others can see changed? Then its own file is asked at once, and all others are in `doubt`: what we know of them is
//   probably still right, so that's what you see until `settle` has asked them too
#[derive(Default)]
pub struct Reader {
    careful: bool, // doesn't run the project's build.rs and macros
    stop: Stop,
    it: Option<RustAnalyzer>,
    setup: Setup,
    files: HashMap<String, Arc<Facts>>, // as they were when we asked
    links: HashMap<String, Links>,
    doubt: BTreeSet<String>,
}

const PART: usize = 120_000; // letters of code that `settle` asks about at once

// what has to be asked now, what can wait, and where names in the changed files went
#[derive(Default)]
struct Todo { ask: HashSet<String>, doubt: BTreeSet<String>, moved: HashMap<String, Moved> }
enum Moved { Surely(HashMap<At, At>), Maybe(Guess) }

impl Moved { fn now(&self, at: At) -> Option<At> { match self { _ if at == (0, 0) => Some(at), Self::Surely(m) => m.get(&at).copied(), Self::Maybe(g) => g.now(at) } } } // (0, 0) is the file itself

impl Reader {
    pub fn new(careful: bool, stop: Stop) -> Self { Self { careful, stop, ..Self::default() } }

    // rust-analyzer needs a lot of memory. What it said stays, so later only what's new has to be asked
    pub fn rest(&mut self) { self.it = None; }
    pub fn lock(&self) -> &Path { &self.setup.lock }
    pub fn careful(&self) -> bool { self.careful }
    pub fn forget(&mut self) { *self = Self::new(self.careful, self.stop.clone()); }
    pub fn sure(&self) -> bool { self.doubt.is_empty() }

    pub fn read(&mut self, root: &Path, files: &[File], setup: Setup) -> Result<&HashMap<String, Links>, String> {
        if self.setup != setup { (self.it, self.files, self.links, self.setup) = (None, HashMap::new(), HashMap::new(), setup); self.doubt.clear(); }
        let todo = self.todo(files);
        let found = if todo.ask.is_empty() { HashMap::new() } else { self.ask(root, files, &todo.ask)? };
        self.links.extend(found);
        for (path, links) in self.links.iter_mut().filter(|(path, _)| !todo.ask.contains(*path)) {
            for link in &mut links.list {
                link.targets.retain_mut(|target| {
                    let Some(moved) = todo.moved.get(&target.file).filter(|_| target.file != *path) else { return true };
                    moved.now(target.at).map(|at| target.at = at).is_some()
                });
            }
        }
        self.doubt.extend(todo.doubt);
        self.doubt.retain(|path| !todo.ask.contains(path));
        self.keep(files);
        Ok(&self.links)
    }

    fn keep(&mut self, files: &[File]) {
        self.files = files.iter().map(|f| (f.path.clone(), f.facts.clone())).collect();
        self.links.retain(|path, _| self.files.contains_key(path));
        self.doubt.retain(|path| self.files.contains_key(path));
    }

    // Asks what we weren't sure about, one part after the other, for as long as `go_on` says so. true: something was different
    pub fn settle(&mut self, root: &Path, go_on: impl Fn() -> bool) -> Result<bool, String> {
        let mut different = false;
        while !self.doubt.is_empty() && go_on() {
            let mut size = 0;
            let some: HashSet<String> = self.doubt.iter().take_while(|path| { let before = size; size += self.files.get(*path).map_or(0, |f| f.text.len()); before < PART }).cloned().collect();
            let files: Vec<(String, Arc<Facts>)> = self.files.iter().map(|(path, facts)| (path.clone(), facts.clone())).collect();
            let found = self.ask(root, &files, &some)?;
            different |= found.iter().any(|(path, links)| self.links.get(path) != Some(links));
            self.links.extend(found);
            self.doubt.retain(|path| !some.contains(path));
        }
        Ok(different)
    }

    fn todo(&self, files: &[File]) -> Todo {
        let mut todo = Todo::default();
        let mut rough = files.len() != self.files.len();
        for file in files {
            let Some(old) = self.files.get(&file.path) else { rough = true; todo.ask.insert(file.path.clone()); continue };
            if Arc::ptr_eq(old, &file.facts) || old.text == file.facts.text { continue }
            let moved = old.frame.as_ref().zip(file.facts.frame.as_ref()).and_then(|(old, now)| old.moved(now));
            rough |= moved.is_none();
            todo.ask.insert(file.path.clone());
            todo.moved.insert(file.path.clone(), moved.map_or_else(|| Moved::Maybe(Guess::new(&old.text, &file.facts.text)), Moved::Surely));
        }
        if rough { todo.doubt = files.iter().map(|f| f.path.clone()).filter(|p| !todo.ask.contains(p)).collect(); }
        // a name that leads into the inside of a function in another file. That can't be, but if it is, we ask
        else if !todo.moved.is_empty() {
            for (path, links) in self.links.iter().filter(|(path, _)| !self.doubt.contains(*path)) {
                let lost = |t: &Target| t.file != *path && todo.moved.get(&t.file).is_some_and(|m| m.now(t.at).is_none());
                if links.list.iter().flat_map(|l| &l.targets).any(lost) { todo.ask.insert(path.clone()); }
            }
        }
        todo
    }

    fn ask(&mut self, root: &Path, files: &[impl Text], which: &HashSet<String>) -> Result<HashMap<String, Links>, String> {
        let kept = self.it.is_some();
        let found = match self.ask_once(root, files, which) {
            // it was open for a long time, and something is wrong with it: once more, with a new one
            Err(_) if kept && !self.stop.load(Relaxed) => { self.it = None; self.ask_once(root, files, which) }
            found => found,
        };
        found.inspect_err(|_| self.it = None)
    }
    fn ask_once(&mut self, root: &Path, files: &[impl Text], which: &HashSet<String>) -> Result<HashMap<String, Links>, String> {
        let it = match &mut self.it { Some(it) => it, none => none.insert(RustAnalyzer::start(root, &work_folder(root)?, &self.setup.lock, self.careful, self.stop.clone())?) };
        it.show(files.iter().map(|f| (f.path(), f.text())))?;
        read(it, files, which)
    }
}

// a file and what's in it
trait Text { fn path(&self) -> &str; fn text(&self) -> &str; }
impl Text for File { fn path(&self) -> &str { &self.path } fn text(&self) -> &str { &self.facts.text } }
impl Text for (String, Arc<Facts>) { fn path(&self) -> &str { &self.0 } fn text(&self) -> &str { &self.1.text } }

// Where a name probably is after a change: on the same line, wherever that went. Or that line is different, and then it's the first
// one with that name among the new ones
struct Guess { old: Vec<String>, new: Vec<String>, stay: HashMap<usize, usize>, parts: Vec<(usize, usize, usize, usize)> }

impl Guess {
    fn new(old: &str, new: &str) -> Self {
        let lines = |text: &str| -> Vec<String> { text.lines().map(String::from).collect() };
        let (old, new) = (lines(old), lines(new));
        let (stay, parts) = compare::moved(&old, &new);
        Self { stay: stay.into_iter().collect(), parts, old, new }
    }
    fn now(&self, (line, byte): At) -> Option<At> {
        if let Some(&line) = self.stay.get(&line) { return Some((line, byte)) }
        let rest = self.old.get(line)?.get(byte..)?;
        let name = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().filter(|n| !n.is_empty())?;
        let &(.., from, to) = self.parts.iter().find(|p| p.0 <= line && line < p.1)?;
        (from..to).find_map(|n| {
            let text = self.new.get(n)?;
            text.match_indices(name).map(|(at, _)| at).find(|&at| same_name(&text[at..], name) && !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')).map(|at| (n, at))
        })
    }
}

fn read(it: &mut RustAnalyzer, all: &[impl Text], which: &HashSet<String>) -> Result<HashMap<String, Links>, String> {
    let files: Vec<_> = all.iter().filter(|f| which.contains(f.path())).collect();
    let tokens = it.ask("textDocument/semanticTokens/full", files.iter().map(|f| it.about(f.path(), None)).collect())?;

    // a file that's part of nothing: switched off
    let homes = it.ask("experimental/parentModule", files.iter().map(|f| it.about(f.path(), Some((0, 0)))).collect())?;

    let mut found = HashMap::new();
    let (mut places, mut questions) = (Vec::new(), Vec::new());
    for ((file, tokens), home) in files.iter().copied().zip(&tokens).zip(&homes) {
        let links: &mut Links = found.entry(file.path().to_string()).or_default();
        links.off = home.as_array().is_none_or(|h| h.is_empty());
        let lines: Vec<&str> = file.text().lines().collect();
        let (mut line, mut from) = (0, 0);
        let numbers: Vec<usize> = tokens["data"].as_array().into_iter().flatten().filter_map(|n| n.as_u64().map(|n| n as usize)).collect();
        for token in numbers.chunks_exact(5) {
            // each one is told from where the last one was
            let &[down, right, length, kind, about] = token else { continue };
            if down > 0 { from = 0; }
            line += down;
            from += right;
            let to = from + length;
            let word = it.words.get(kind).map_or("", String::as_str);
            if about as u32 & it.comment != 0 { continue }
            if about as u32 & it.mutable != 0 { links.changing.insert((line, from)); }

            let text = lines.get(line).and_then(|l| l.get(from..to)).unwrap_or_default();
            let word = match text {
                "await" => Word::Await,
                "?" => Word::Try,
                _ if OPERATORS.contains(&text) => Word::Operator,
                _ if word == "method" || word == "function" => Word::Function,
                _ if NAMES.contains(&word) => Word::Name,
                _ => continue,
            };
            // `self.head?`: at its start that would be about `head`
            questions.push(it.about(file.path(), Some((line, if word == Word::Try { to } else { from }))));
            places.push((file.path().to_string(), line, from, to, word));
        }
    }

    let texts: HashMap<&str, LazyCell<Vec<&str>, _>> = all.iter().map(|f| (f.path(), LazyCell::new(|| f.text().lines().collect::<Vec<_>>()))).collect();
    let answers = it.ask("textDocument/definition", questions)?;
    for ((path, line, from, to, word), answer) in places.into_iter().zip(&answers) {
        let mut targets: Vec<Target> = Vec::new();
        let mut library = None;
        for place in answer.as_array().into_iter().flatten() {
            let Some(file) = place["uri"].as_str().and_then(|uri| it.path(uri)) else { library = place["uri"].as_str(); continue };
            let start = &place["range"]["start"];
            let number = |v: &Value| v.as_u64().map(|n| n as usize);
            let (Some(l), Some(byte)) = (number(&start["line"]), number(&start["character"])) else { continue };
            let target = Target { file, at: (l, byte) };
            let itself = target.file == path && target.at == (line, from); // where it's defined
            if itself { if let Some(links) = found.get_mut(&path) { links.here.insert((line, from)); } } else if !targets.contains(&target) { targets.push(target); }
        }
        // More than one answer? A macro like #[tokio::main] puts its own calls where your last line is.
        // Then it's the one with the same name. Nobody? Then it was the one in the library
        if matches!(word, Word::Name | Word::Function) && targets.len() + usize::from(library.is_some()) > 1 {
            let word = texts.get(path.as_str()).and_then(|t| t.get(line)?.get(from..to)).unwrap_or_default();
            let same = |t: &Target| texts.get(t.file.as_str()).and_then(|x| x.get(t.at.0)?.get(t.at.1..)).is_some_and(|x| same_name(x, word));
            if library.is_some() || targets.iter().any(same) { targets.retain(same); }
        }
        if targets.is_empty() {
            if word == Word::Function && let Some(place) = library.and_then(places::from_address) && let Some(links) = found.get_mut(&path) { links.outside.insert((line, from), in_library(&place.to_string_lossy())); }
            continue;
        }
        if let Some(links) = found.get_mut(&path) { links.list.push(Link { line, from, to, targets, word }); }
    }
    // no `cfg`, nothing to switch off
    let some: Vec<&str> = files.iter().filter(|f| f.text().contains("cfg")).map(|f| f.path()).collect();
    for (path, gray) in some.iter().zip(it.switched_off(&some)?) {
        if let Some(links) = found.get_mut(*path) { links.gray = gray.into_iter().map(|(first, last, why)| (first, last, reason(&why))).collect(); }
    }
    Ok(found)
}

// "code is inactive due to #[cfg] directives: windows is disabled" -> only on Windows
// With several it doesn't say if one is enough or if it needs all of them. So then we only say how it is here
fn reason(said: &str) -> String {
    let said = said.rsplit_once("directives: ").map_or(said, |s| s.1);
    let mut out: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut rest = said;
    while !rest.is_empty() {
        // a name can have any words between its quotes
        let mut quoted = false;
        let end = rest.char_indices().find(|&(at, c)| { if c == '"' { quoted = !quoted; } !quoted && [", ", " and ", " is ", " are "].iter().any(|s| rest[at..].starts_with(s)) }).map_or(rest.len(), |f| f.0);
        names.push(name(rest[..end].trim()));
        rest = &rest[end..];
        for (sign, on) in [(" is enabled", true), (" are enabled", true), (" is disabled", false), (" are disabled", false)] {
            let Some(more) = rest.strip_prefix(sign) else { continue };
            let last = names.pop().unwrap_or_default();
            out.push(match (names.is_empty(), on) {
                (true, true) => format!("not {last}"),
                (true, false) => format!("only {last}"),
                (false, true) => format!("it’s {} and {last} here", names.join(", ")),
                (false, false) => format!("it isn’t {} or {last} here", names.join(", ")),
            });
            names.clear();
            rest = more;
        }
        rest = rest.strip_prefix(" and ").or(rest.strip_prefix(", ")).unwrap_or(if rest.starts_with(" is ") || rest.starts_with(" are ") { "" } else { rest });
    }
    if out.is_empty() || !names.is_empty() { said.to_string() } else { out.join(", and ") }
}
// target_os = "linux" -> on Linux
fn name(cfg: &str) -> String {
    let value = cfg.split_once('=').map(|(key, value)| (key.trim(), value.trim().trim_matches('"')));
    let system = |name: &str| match name { "windows" => "Windows", "unix" => "Unix", "linux" => "Linux", "macos" => "macOS", "ios" => "iOS", "android" => "Android", "freebsd" => "FreeBSD", "netbsd" => "NetBSD", "openbsd" => "OpenBSD", "wasm" => "WebAssembly", other => other }.to_string();
    match (cfg, value) {
        ("windows" | "unix", _) => format!("on {}", system(cfg)),
        (_, Some(("target_os" | "target_family" | "target_arch", value))) => format!("on {}", system(value)),
        (_, Some(("feature", value))) => format!("with the feature “{value}”"),
        ("test", _) => "in tests".into(),
        ("debug_assertions", _) => "in a debug build".into(),
        ("doc" | "docsrs", _) => "for the documentation".into(),
        _ => format!("with “{cfg}”"),
    }
}

// /../rayon-1.10.0/src/iter/mod.rs -> rayon/iter/mod.rs
fn in_library(path: &str) -> String {
    let path = path.replace('\\', "/");
    let (folder, file) = path.rsplit_once("/src/").or(path.rsplit_once('/')).unwrap_or(("", &path));
    let name = folder.rsplit('/').next().unwrap_or_default();
    let name = name.match_indices('-').find(|(at, _)| name[at + 1..].starts_with(|c: char| c.is_ascii_digit())).map_or(name, |(at, _)| &name[..at]);
    format!("{name}/{file}")
}

// does this name start here?
fn same_name(code: &str, name: &str) -> bool {
    let bare = |s: &str| s.strip_prefix("r#").unwrap_or(s).to_string();
    let (code, name) = (bare(code), bare(name));
    code.strip_prefix(name.as_str()).is_some_and(|rest| !name.is_empty() && !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

pub fn work_folder(root: &Path) -> Result<PathBuf, String> {
    // two projects can have the same name
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    let name = format!("{}-{:x}", root.file_name().unwrap_or_default().display(), hash.finish());
    let folder = places::home().join("target/read").join(name);
    std::fs::create_dir_all(&folder).map_err(|e| format!("can't make {}: {e}", folder.display()))?;
    Ok(folder)
}

#[cfg(test)]
mod tests {
    #[test]
    fn says_why_its_off() {
        let is = |said: &str| super::reason(&format!("code is inactive due to #[cfg] directives: {said}"));
        assert_eq!(is("windows is disabled"), "only on Windows");
        assert_eq!(is("feature = \"a and b\" is disabled"), "only with the feature “a and b”");
        assert_eq!(is("unix is enabled"), "not on Unix");
        assert_eq!(is("loom, target_os = \"wasi\" and feature = \"x\" are disabled"), "it isn’t with “loom”, on wasi or with the feature “x” here");
        assert_eq!(is("test is enabled and loom is disabled"), "not in tests, and only with “loom”");
        assert_eq!(is("test is enabled and loom and doc are disabled"), "not in tests, and it isn’t with “loom” or for the documentation here");
        for odd in ["", "something", "a is odd", " is ", "a, b", " and ", "\"", "ă is disabled and"] { is(odd); }
    }

    #[test]
    fn guesses_where_names_went() {
        let it = super::Guess::new("struct A;\nfn b() {}\nfn c() {}\nfn d() {}", "// new\nstruct A;\nfn bb() {}\nfn b(x: u8) {}\nfn d() {}");
        assert_eq!([(0, 7), (1, 3), (2, 3), (3, 3), (9, 9)].map(|at| it.now(at)), [Some((1, 7)), Some((3, 3)), None, Some((4, 3)), None]);
    }

    #[test]
    fn names_a_library() {
        for (path, name) in [("/a/registry/src/index-1/rayon-core-1.10.0/src/iter/mod.rs", "rayon-core/iter/mod.rs"), ("/usr/lib/rustlib/src/rust/library/core/src/option.rs", "core/option.rs"), ("C:\\a\\tokio-1.0.0+x\\src\\lib.rs", "tokio/lib.rs"), ("/a/b/lib.rs", "b/lib.rs")] { assert_eq!(super::in_library(path), name); }
    }

    #[test]
    fn knows_the_same_name() {
        for (code, name, same) in [("block_on(f)", "unwrap", false), ("unwrap(self)", "unwrap", true), ("unwrap_or(1)", "unwrap", false), ("r#type: u8", "type", true), ("a", "", false)] { assert_eq!(super::same_name(code, name), same, "{code}"); }
    }
}
