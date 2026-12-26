use std::collections::BTreeMap;
use std::sync::Arc;

use crate::changes::Since;
use crate::intro::Part;
use crate::shelf::Late;

// the map: everything Strata knows about a project. `map.rs` makes it, and nothing changes it after that

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Struct, Enum, Union, Trait, Fn, Const, Static, Type, Impl, Macro, Field, Variant }

impl Kind {
    pub fn is_type(self) -> bool { matches!(self, Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait) }
    pub fn word(self) -> &'static str {
        match self {
            Kind::Struct => "struct", Kind::Enum => "enum", Kind::Union => "union", Kind::Trait => "trait", Kind::Fn => "fn", Kind::Const => "const",
            Kind::Static => "static", Kind::Type => "type", Kind::Impl => "impl", Kind::Macro => "macro", Kind::Field => "field", Kind::Variant => "variant",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Kind::Trait => "trait: what several types have in common", Kind::Fn => "function", Kind::Const => "constant", Kind::Static => "global value",
            Kind::Type => "type name", Kind::Impl => "small impl", Kind::Field => "member", other => other.word(),
        }
    }
}

// how a member is used, see uses.rs
pub const READ: u8 = 0;
pub const MAY: u8 = 1;
pub const CHANGE: u8 = 2;
pub const MAKE: u8 = 3;
// how a member has something, see holds.rs
pub const OWN: u8 = 0;
pub const BORROW: u8 = 2;
pub const LEND: u8 = 3;
// where a function can stop, see fails.rs
pub const PASS: u8 = 0;
pub const CRASH: u8 = 1;
pub const INDEX: u8 = 2;

#[derive(Clone, Default, Debug)]
pub struct Map {
    pub name: String,
    pub about: String, // what Cargo.toml says it is
    pub since: String,
    pub files: Vec<File>,
    pub tiles: Vec<Tile>,
    pub folders: BTreeMap<String, String>, // name -> what it's for
    pub arrows: Vec<Arrow>,
    pub gone: Vec<Gone>,
    pub paths: Vec<Path>,
    pub choices: Choices,
    pub tours: Vec<Tour>,
    pub broken: Vec<Broken>,
    pub problems: Vec<String>, // for whoever keeps the notes
    pub laters: Vec<Later>,
    pub left: Vec<String>, // what isn't on the map, and why
    pub off: Vec<(String, Vec<String>)>, // files that are switched off here: why, and which ones
    pub pages: Vec<Page>,
    pub begin: Begin,
}

// What the project says about itself, in its own words. `folder`: what it's about, none is the whole project.
// `file`: whose words, if it's on the map. `home`: it speaks for the whole folder
#[derive(Clone, Debug)]
pub struct Page { pub folder: Option<String>, pub file: Option<usize>, pub home: bool, pub path: String, pub lines: usize, pub parts: Vec<Part> }

// where you could start to read
#[derive(Clone, Default, Debug)]
pub struct Begin {
    pub programs: Vec<usize>, // each `main`
    pub examples: Vec<usize>,
    pub gives: Vec<(String, Vec<Place>)>, // a library, and what others can use of it
}

// `name`: inside its folder
#[derive(Clone, Debug)]
pub struct File { pub path: String, pub folder: String, pub name: String, pub note: String,
    pub late: Option<Arc<Late>>, // something in it can't be read right now, so that's still how it was
}

// one piece of code. All places are a line of it and a column in that line, both from 0. Columns count letters
#[derive(Clone, Debug)]
pub struct Tile {
    pub file: usize,
    pub kind: Kind,
    pub name: String,
    pub owner: Option<String>,
    pub of: Option<usize>, // that type's tile, if it's the project's
    pub block: Option<String>,
    pub test: bool, // or a benchmark, or an example of a program: not a part of what it does
    pub off: bool, // not for this system, or an extra feature: nobody looked at what it uses
    pub why: String, // it's off
    pub gray: Vec<(usize, usize, String)>, // only these lines are: the first and the last, and why
    pub line: usize, // from 1, like editors
    pub late: bool, // it can't be read right now, so this is how it was
    pub note: String,
    pub code: Vec<String>, // never empty
    pub changed: Vec<usize>,
    pub removed: Vec<(usize, Vec<String>)>, // what used to be above this line
    pub turn: Option<Turn>, // what's different about it. None: nothing
    pub members: Vec<Member>,
    pub links: Vec<Link>,
    pub whens: Vec<When>,
    pub open: bool, // can other folders use it
    pub takes: &'static str, // "&self", "&mut self", "self", or nothing
    pub signature: String,
    pub gives: String,
    pub derives: Vec<String>,
    pub fails: Vec<Halt>,
    pub holds: Vec<Hold>,
}

// this member has that type
#[derive(Clone, Copy, Debug)]
pub struct Hold { pub member: usize, pub to: usize, pub how: u8, pub many: bool, pub maybe: bool }

// a name in the code that leads somewhere: to a tile, or a member of it, and to the line where that starts
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Link {
    pub line: usize, pub start: usize, pub end: usize, pub to: usize, pub target: usize, pub member: Option<usize>, pub how: Option<u8>,
    pub call: bool, // false: only its name, to pass it on
    pub by: By,
    pub when: Option<usize>, // of the tile's `whens`: the closest one around it
    pub later: Option<usize>, // of the map's `laters`: when it's only named, or begun and nobody waits for it there
    pub waits: bool, // with .await behind it
    pub fails: bool, // and a ?
    pub done: (usize, usize), // where all it needs is there. Only to put calls in the order they run, see calls.rs
}

// what makes it run: a call, a value that's waited for, or an error that has to become another one
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum By { Call, Await, Try }

// a part of a function that doesn't always run. `up`: the one it's in
#[derive(Clone, Debug)]
pub struct When { pub word: &'static str, pub what: String, pub line: usize, pub up: Option<usize>,
    pub group: Option<(usize, usize)>, // the `if` or `match` it's one side of
    pub later: Option<usize>, // a closure: of the map's `laters`
}

// Something that doesn't run where it's written: which lines run it, or wait for it, and what a library does with it.
// Both empty: we lost it
#[derive(Clone, Default, Debug)]
pub struct Later { pub runs: Vec<(usize, usize)>, pub library: String }

// where a function can stop halfway
#[derive(Clone, Copy, Debug)]
pub struct Halt { pub line: usize, pub from: usize, pub to: usize, pub kind: u8, pub when: Option<usize> }

impl When {
    // something that has to be true. A loop without a condition or a closure only says where it is
    pub fn decides(&self) -> bool { !self.is_later() && !self.word.starts_with("again") }
    // a closure, an `async` block or a function in here: it doesn't run by getting there
    pub fn is_later(&self) -> bool { self.word.starts_with("in ") }
}

impl Link {
    pub fn changes(&self) -> bool { matches!(self.how, Some(CHANGE | MAY)) }
}

#[derive(Clone, Debug)]
pub struct Member {
    pub kind: Kind,
    pub name: String,
    pub ty: String,
    pub inside: Option<usize>, // the variant it's in
    pub at: Option<(usize, usize)>,
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub off: bool,
    pub takes: &'static str,
}

// one that isn't a name in the code. `member`: of `from`
#[derive(Clone, Debug)]
pub struct Arrow { pub from: usize, pub member: Option<usize>, pub to: usize, pub why: String }

pub const IMPLEMENTS: &str = "implemented by";

impl Arrow {
    pub fn implements(&self) -> bool { self.why == IMPLEMENTS }
}

// a function or a type that was there before. `like`: a new one that looks a lot like it, and how much in percent
#[derive(Clone, Debug)]
pub struct Gone { pub kind: Kind, pub name: String, pub owner: Option<String>, pub path: String, pub code: Vec<String>, pub like: Option<(usize, usize)> }

// what's different about a piece of code, see compare.rs. `mark`: the same number as long as it's the same code
#[derive(Clone, PartialEq, Debug)]
pub struct Turn { pub how: How, pub also: Vec<String>, pub mark: u64 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    New,
    Shape,   // a function takes or gives something else, a type is made of something else
    Inside,  // only what's in it
    Unknown, // we can't read the old version
    Moved,   // the same code in another place, or with another name
    Looks,   // only comments and layout
}
impl How {
    pub const ALL: [How; 6] = [How::New, How::Shape, How::Inside, How::Unknown, How::Moved, How::Looks];
    // it still does the same
    pub fn quiet(self) -> bool { matches!(self, How::Moved | How::Looks) }
    pub fn of_many(self) -> &'static str {
        match self {
            How::New => "New", How::Shape => "Takes, gives or is made of something else", How::Inside => "Only the inside is different", How::Unknown => "Different, but the old version can’t be read",
            How::Moved => "Only moved or renamed", How::Looks => "Only comments or layout",
        }
    }
}
impl Turn {
    // new, can crash now
    pub fn words(&self, kind: Kind) -> String {
        let how = match (self.how, kind) {
            (How::New, _) => "new",
            (How::Shape, Kind::Fn) => "takes or gives something else now",
            (How::Shape, Kind::Trait) => "asks for something else now",
            (How::Shape, _) => "is made of something else now",
            (How::Inside, Kind::Const | Kind::Static) => "another value",
            (How::Inside, _) => "only the inside is different",
            (How::Unknown, _) => "different, but the old version can’t be read",
            (How::Moved, _) => "the same code",
            (How::Looks, _) => "only its comments or layout are different",
        };
        std::iter::once(how).chain(self.also.iter().map(String::as_str)).collect::<Vec<_>>().join(", ")
    }
}

// a folder that uses another one now, or doesn't anymore. Not `sure`: all of it is in new lines, but we never saw the old version
#[derive(Clone, PartialEq, Debug)]
pub struct Path { pub from: String, pub to: String, pub times: usize, pub here: bool, pub sure: bool }

// what the map can be compared with
#[derive(Clone, Default, Debug)]
pub struct Choices {
    pub since: Since, // what it's compared with now
    pub git: bool,
    pub main: Option<String>, // what the main branch is called, if this isn't exactly it
    pub looked: Option<u64>, // when that was, in seconds since 1970
    pub undo: Option<u64>, // and the time before
    pub trouble: String,
    pub hidden: Vec<String>, // files that changed, but aren't on the map
}

#[derive(Clone, Debug)]
pub struct Tour { pub name: String, pub steps: Vec<Stop> }

#[derive(Clone, Debug)]
pub struct Stop { pub place: Place, pub text: String }

// what a note can point at
#[derive(Clone, Debug)]
pub enum Place { Folder(String), File(usize), Tile(usize), Member(usize, usize) }

// a folder that uses one it shouldn't
#[derive(Clone, Debug)]
pub struct Broken { pub from: String, pub to: String, pub why: String }

impl Map {
    // after this, every number leads to something, so nothing has to check it again
    // Lines as they are in the files. That's only different below something that can't be read right now
    pub fn with_saved_lines(mut self) -> Self {
        for tile in &mut self.tiles { if let Some(late) = &self.files[tile.file].late { tile.line = late.saved(tile.line - 1) + 1; } }
        self
    }

    pub fn checked(mut self) -> Self {
        let map = &mut self;
        for tile in &mut map.tiles { if tile.code.is_empty() { tile.code.push(String::new()); } }
        let (tiles, files, laters) = (map.tiles.len(), map.files.len(), map.laters.len());
        let members: Vec<usize> = map.tiles.iter().map(|t| t.members.len()).collect();
        let is = |tile: usize, member: Option<usize>| tile < tiles && member.is_none_or(|m| m < members[tile]);
        for tile in &mut map.tiles {
            let (lines, own) = (tile.code.len(), tile.members.len());
            tile.of = tile.of.filter(|&of| of < tiles);
            tile.links.retain(|l| l.line < lines && is(l.to, l.member));
            let whens = tile.whens.len();
            for l in &mut tile.links { l.when = l.when.filter(|&w| w < whens); l.later = l.later.filter(|&n| n < laters); }
            for (i, w) in tile.whens.iter_mut().enumerate() { w.up = w.up.filter(|&up| up < i); w.line = w.line.min(lines - 1); w.later = w.later.filter(|&l| l < laters); } // always outwards, so it ends
            tile.fails.retain(|f| f.line < lines && f.when.is_none_or(|w| w < whens));
            tile.holds.retain(|h| h.member < own && h.to < tiles);
            tile.changed.retain(|&l| l < lines);
            tile.gray.retain(|g| g.0 <= g.1 && g.1 < lines);
            tile.removed.retain(|r| r.0 <= lines);
            for m in &mut tile.members {
                m.from.0 = m.from.0.min(lines - 1);
                m.to.0 = m.to.0.clamp(m.from.0, lines - 1);
                m.inside = m.inside.filter(|&i| i < own);
                m.at = m.at.filter(|at| at.0 < lines);
            }
        }
        for later in &mut map.laters { later.runs.retain(|r| map.tiles.get(r.0).is_some_and(|t| r.1 < t.code.len())); }
        map.arrows.retain(|a| is(a.from, a.member) && a.to < tiles);
        for gone in &mut map.gone { gone.like = gone.like.filter(|l| l.0 < tiles); }
        for tour in &mut map.tours {
            tour.steps.retain(|s| match s.place { Place::File(f) => f < files, Place::Tile(t) => is(t, None), Place::Member(t, m) => is(t, Some(m)), Place::Folder(_) => true });
        }
        map.tours.retain(|t| !t.steps.is_empty());
        for page in &mut map.pages { page.file = page.file.filter(|&f| f < files); }
        for list in [&mut map.begin.programs, &mut map.begin.examples] { list.retain(|&t| t < tiles); }
        for (_, list) in &mut map.begin.gives { list.retain(|p| match *p { Place::File(f) => f < files, Place::Tile(t) => t < tiles, Place::Member(..) => false, Place::Folder(_) => true }); }
        self
    }

    // Cart::add
    pub fn full(&self, tile: usize) -> String {
        let t = &self.tiles[tile];
        match &t.owner { Some(owner) if *owner != t.name => format!("{owner}::{}", t.name), _ => t.name.clone() }
    }

    // Cart.total, Order::Paid, Order::Paid.by, Animal::talk
    pub fn member(&self, tile: usize, number: usize) -> String { self.before_member(tile, number) + &self.tiles[tile].members[number].name }
    pub fn before_member(&self, tile: usize, number: usize) -> String {
        let t = &self.tiles[tile];
        let m = &t.members[number];
        let variant = m.inside.map(|i| format!("::{}", t.members[i].name)).unwrap_or_default();
        format!("{}{variant}{}", t.name, if m.kind == Kind::Field { "." } else { "::" })
    }

    // shop/cart.rs
    pub fn place(&self, tile: usize) -> String { let f = &self.files[self.tiles[tile].file]; format!("{}/{}", f.folder, f.name) }
}

impl Tile {
    // different, and it matters
    pub fn fresh(&self) -> bool { self.turn.as_ref().is_some_and(|t| !t.how.quiet()) }

    // what it calls, in the order it runs
    pub fn calls(&self) -> Vec<(usize, &Link)> {
        let mut list: Vec<(usize, &Link)> = self.links.iter().enumerate().filter(|(_, l)| l.call).collect();
        list.sort_by_key(|(_, l)| (l.done, l.line, l.start));
        list
    }

    // what has to be true before this one is used, from the outside in
    pub fn needs(&self, link: &Link) -> Vec<&When> { self.around(link.when).into_iter().map(|w| &self.whens[w]).collect() }
    fn around(&self, when: Option<usize>) -> Vec<usize> {
        let mut list: Vec<usize> = std::iter::successors(when, |&w| self.whens[w].up).collect();
        list.reverse();
        list
    }
    // the closure or `async` block it's in
    pub fn closure(&self, link: &Link) -> Option<usize> { self.closure_of(link.when) }
    pub fn closure_of(&self, when: Option<usize>) -> Option<usize> { self.around(when).into_iter().rev().find(|&w| self.whens[w].is_later()) }

    // What can stop this function before it gets to that one, and does it always come past there?
    pub fn stops(&self, link: &Link) -> Vec<(&Halt, bool)> {
        let way = self.around(link.when);
        self.fails.iter().filter(|f| (f.line, f.from) < link.done).filter_map(|f| {
            let own = self.around(f.when);
            let same = own.iter().zip(&way).take_while(|(a, b)| a == b).count();
            let Some(&first) = own.get(same) else { return Some((f, true)) };
            let other = way.get(same).and_then(|&w| self.whens[w].group);
            // in another closure, or on the other side of an `if`
            let away = own[same..].iter().any(|&w| self.whens[w].is_later()) || (other.is_some() && other == self.whens[first].group);
            (!away).then_some((f, false))
        }).collect()
    }

    // a condition in words that stay the same when lines move
    pub fn sign(&self, when: &When) -> String { format!("{} {}\n{}", when.word, when.what, self.code[when.line].trim()) }

    // the comment above it, without the slashes
    pub fn comment(&self) -> Vec<&str> {
        self.code.iter().take_while(|l| l.starts_with("//")).map(|l| {
            let l = &l[2..];
            let l = l.strip_prefix(['/', '!']).unwrap_or(l);
            l.strip_prefix(' ').unwrap_or(l)
        }).collect()
    }

    // what it's for, in one sentence
    pub fn sentence(&self) -> String {
        if !self.note.is_empty() { return self.note.clone() }
        // all of it is a comment? Then the last line isn't a part of it
        let mut lines = self.comment();
        if lines.len() == self.code.len() { lines.pop(); }
        let all = lines.join(" ");
        let letters: Vec<(usize, char)> = all.char_indices().collect();
        let end = letters.iter().enumerate().find(|&(i, &(_, c))| matches!(c, '.' | '!' | '?') && letters.get(i + 1).is_none_or(|n| n.1 == ' ')).map_or(all.len(), |(_, &(at, c))| at + c.len_utf8());
        let first = &all[..end];
        let first = first.strip_suffix(['.', ':']).unwrap_or(first);
        if !first.is_empty() { first.to_string() } else if !self.gives.is_empty() { format!("→ {}", self.gives) } else { String::new() }
    }

    // "impl Animal for Dog" -> Animal
    pub fn of_trait(&self) -> Option<String> {
        let head = match &self.block { Some(block) => block.as_str(), None => self.code.iter().find(|l| starts_impl(l))? };
        if !head.contains(" for ") { return None }
        let head = head.strip_prefix("unsafe ").unwrap_or(head);
        let head = head.strip_prefix("impl").unwrap_or(head);
        // impl<T: Into<U>> : up to the > that's followed by a space
        let head = if head.starts_with('<') { head.find("> ").map_or(head, |at| &head[at + 1..]) } else { head };
        head.trim_start().split(" for ").next().map(String::from)
    }

    // the line with the type's own name
    pub fn own_line(&self) -> usize { self.code.iter().position(|l| { let l = l.trim_start(); !l.starts_with("//") && !l.starts_with("#[") }).unwrap_or(usize::MAX) }

    pub fn is_test(&self) -> bool {
        self.kind == Kind::Fn && self.code.iter().any(|l| l.trim_start().strip_prefix("#[").is_some_and(|l| {
            let name: &str = l.split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').next().unwrap_or_default();
            name.rsplit("::").next() == Some("test") // tokio has one with #[test::tokio::test]
        }))
    }
}

fn starts_impl(line: &str) -> bool {
    let line = line.strip_prefix("unsafe ").unwrap_or(line);
    line.strip_prefix("impl").is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}
// the same, but anywhere on the left
pub fn has_impl(line: &str) -> bool { let line = line.trim_start(); line.strip_prefix("unsafe ").unwrap_or(line).starts_with("impl") }

pub fn count(n: usize, what: &str) -> String { format!("{n} {what}{}", if n == 1 { "" } else { "s" }) }

// is this word in there, not as a part of a longer one?
pub fn has_word(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    !word.is_empty() && text.match_indices(word).any(|(at, _)| !part(text[..at].chars().next_back()) && !part(text[at + word.len()..].chars().next()))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn tile(code: &str, block: Option<&str>) -> Tile {
        Tile {
            file: 0, kind: Kind::Fn, name: "a".into(), owner: None, of: None, block: block.map(String::from), test: false, off: false, why: String::new(), gray: Vec::new(), line: 1, note: String::new(), code: code.lines().map(String::from).collect(),
            changed: Vec::new(), removed: Vec::new(), turn: None, members: Vec::new(), links: Vec::new(), whens: Vec::new(), late: false, open: false, takes: "", signature: String::new(), gives: "u8".into(), derives: Vec::new(), fails: Vec::new(), holds: Vec::new(),
        }
    }

    #[test]
    fn says_what_its_for() {
        assert_eq!(tile("/// Adds one, i.e. more. And then\n/// the rest\nfn a() {}", None).sentence(), "Adds one, i.e");
        assert_eq!(tile("// Adds one:\nfn a() {}", None).sentence(), "Adds one");
        assert_eq!(tile("fn a() {}", None).sentence(), "→ u8");
    }

    #[test]
    fn finds_the_trait() {
        assert_eq!(tile("", Some("impl<T: Into<U>> Animal<T> for Dog")).of_trait().as_deref(), Some("Animal<T>"));
        assert_eq!(tile("", Some("unsafe impl Send for Dog")).of_trait().as_deref(), Some("Send"));
        assert_eq!(tile("", Some("impl Dog")).of_trait(), None);
        assert_eq!(tile("impl Drop for Dog {}", None).of_trait().as_deref(), Some("Drop"));
    }

    #[test]
    fn knows_a_test() {
        assert!(tile("#[test]\nfn a() {}", None).is_test());
        assert!(tile("  #[tokio::test(flavor = \"x\")]\nfn a() {}", None).is_test());
        assert!(tile("#[test::tokio::test(crate = \"x\")]\nfn a() {}", None).is_test());
        assert!(!tile("#[tested]\nfn a() {}", None).is_test());
    }

    #[test]
    fn words_are_whole() {
        assert!(has_word("Vec<Cart>", "Cart") && !has_word("Vec<Carts>", "Cart") && !has_word("", "Cart"));
    }

    #[test]
    fn what_can_stop_it_before() {
        // 0: a()?;  1: if x { b()? } else { c() }  2: list.map(|y| d(y)?);  3: go()
        let mut t = tile("a\nb c\nd\ngo", None);
        let when = |word, group| When { word, what: String::new(), line: 0, up: None, group, later: None };
        t.whens = vec![when("if", Some((1, 0))), when("unless", Some((1, 0))), when("in a closure given to", None)];
        let halt = |line, when| Halt { line, from: 0, to: 1, kind: PASS, when };
        t.fails = vec![halt(0, None), halt(1, Some(0)), halt(2, Some(2)), halt(9, None)];
        let link = |line, when| Link { line, start: 5, end: 6, to: 0, target: 0, member: None, how: None, call: true, by: By::Call, when, later: None, waits: false, fails: false, done: (line, 6) };
        let stops = |line, when| t.stops(&link(line, when)).into_iter().map(|(h, sure)| (h.line, sure)).collect::<Vec<_>>();
        assert_eq!(stops(3, None), [(0, true), (1, false)]); // not the one in the closure, and nothing behind it
        assert_eq!(stops(1, Some(1)), [(0, true)]); // the other side of the `if`
        assert_eq!(stops(1, Some(0)), [(0, true), (1, true)]);
        assert_eq!(stops(2, Some(2)), [(0, true), (1, false), (2, true)]);
    }
}
