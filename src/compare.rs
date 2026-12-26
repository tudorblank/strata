use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::changes::{Changes, Texts};
use crate::data::{Gone, How, Kind, Map, Path, Tile, Turn};
use crate::fails::Fail;
use crate::files;
use crate::outline::{self, Open, Piece};

// Which piece of code was which before, and what's different about it. Both versions are cut into pieces, and the pieces
// find each other: by name first, then by what's in them

// one piece, before or now
struct One {
    piece: Piece,
    path: String,
    lines: Vec<String>,
    words: Vec<u64>, // what the compiler reads: no comments, no layout
    bare: Vec<u64>,  // the same, whatever it's called and whatever its type is called
    block: Option<Vec<u64>>, // the `impl` it's in
    sign: Vec<u64>,  // of a function: what it takes and gives. Of a type: what it's made of
}

const PLENTY: usize = 12; // words. With less than that, two functions are the same by accident
const LIKE: usize = 75; // percent
const PAIRS: usize = 100_000; // more to compare than this takes too long

pub fn compare(map: &mut Map, changes: &Changes, texts: &Texts) {
    map.since = changes.since.clone();
    let at: HashMap<(&str, usize), usize> = map.tiles.iter().enumerate().map(|(id, t)| ((map.files[t.file].path.as_str(), t.line), id)).collect();
    let (mut before, mut now, mut turns, mut lost) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut lineage: HashMap<&str, &str> = HashMap::new(); // a file's path now -> before
    for file in &changes.files {
        let new = file.now.as_deref();
        let text = new.map(|path| (path, texts.get(path).map_or("", String::as_str)));
        // the old version was broken: only its lines can be compared
        let Some(old) = file.before.as_deref().map_or(Some(Vec::new()), |path| pieces(path, &file.text)) else {
            if let Some((path, text)) = text { lost.push((path, by_lines(&owned(&file.text), &owned(text)))); }
            continue
        };
        if let (Some(old), Some(new)) = (file.before.as_deref(), new) { lineage.insert(new, old); }
        before.extend(old);
        if let Some((path, text)) = text { now.extend(pieces(path, text).unwrap_or_default()); } // also what's switched off here: it isn't gone
    }

    let (mut pairs, mut names) = pair(&before, &now, &lineage, &HashMap::new());
    // a type with another name: its functions belong to that one now
    let other: HashMap<&str, &str> = names.iter().enumerate().filter_map(|(n, o)| Some((&before[(*o)?].piece, &now[n].piece))).filter(|(o, _)| group(o.kind) == Kind::Struct).map(|(o, n)| (o.name.as_str(), n.name.as_str())).collect();
    if !other.is_empty() { (pairs, names) = pair(&before, &now, &lineage, &other); }
    let mut found: HashSet<usize> = pairs.iter().chain(&names).flatten().copied().collect();
    let likes = alike(&before, &now, &found, |n| pairs[n].or(names[n]).is_some());
    for (n, one) in now.iter().enumerate() {
        let Some(&id) = at.get(&(one.path.as_str(), one.piece.first + 1)) else { continue };
        let old = pairs[n].or(names[n]).map(|o| &before[o]);
        if let Some(turn) = turn(old, one, lineage.get(one.path.as_str()).copied(), likes.get(&n).map(|&(o, much)| (&before[o], much))) { turns.push((id, turn, old.map(|o| by_lines(&o.lines, &one.lines)))); }
    }
    let ids: HashMap<usize, usize> = likes.iter().filter_map(|(&n, &(o, _))| Some((o, *at.get(&(now[n].path.as_str(), now[n].piece.first + 1))?))).collect();
    let much: HashMap<usize, usize> = likes.values().copied().collect();
    // a small `impl` was one box, and now it's a few: it only grew
    let blocks: HashSet<(&str, &str)> = now.iter().filter_map(|one| Some((one.piece.block.as_deref()?, one.piece.owner.as_deref()?))).collect();
    let grew = |one: &One| one.piece.kind == Kind::Impl && blocks.iter().any(|(block, owner)| one.piece.owner.as_deref() == Some(owner) && block.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == one.piece.name));
    let gone = before.into_iter().enumerate().filter(|(o, one)| found.insert(*o) && !grew(one)).map(|(o, one)| Gone {
        kind: one.piece.kind, name: one.piece.name, owner: one.piece.owner, path: one.path, code: one.lines, like: ids.get(&o).copied().zip(much.get(&o).copied()),
    }).collect();
    drop(at);
    map.gone = gone;

    for (id, turn, lines) in turns {
        let tile = &mut map.tiles[id];
        (tile.changed, tile.removed) = lines.unwrap_or_else(|| ((0..tile.code.len()).collect(), Vec::new()));
        tile.turn = Some(turn);
    }
    for (path, (changed, removed)) in lost {
        let changed: BTreeSet<usize> = changed.into_iter().collect();
        for tile in map.tiles.iter_mut().filter(|t| map.files[t.file].path == path) {
            let (first, last) = (tile.line - 1, tile.line - 1 + tile.code.len());
            tile.changed = changed.range(first..last).map(|l| l - first).collect();
            tile.removed = removed.iter().filter(|r| r.0 > first && r.0 < last).map(|r| (r.0 - first, r.1.clone())).collect();
            if tile.changed.is_empty() && tile.removed.is_empty() { continue }
            tile.turn = Some(Turn { how: How::Unknown, also: Vec::new(), mark: mark(tile.kind, &tile.name, tile.owner.as_deref(), &words(&tile.code.join("\n"))) });
        }
    }
}

// how often each folder uses another. Tests don't count
pub type Uses = BTreeMap<String, BTreeMap<String, usize>>;
pub fn uses(map: &Map) -> Uses {
    let mut count = Uses::new();
    each_use(map, |from, to, _| *count.entry(from.into()).or_default().entry(to.into()).or_default() += 1);
    count
}
fn each_use(map: &Map, mut tell: impl FnMut(&str, &str, bool)) {
    let folder = |tile: &Tile| map.files[tile.file].folder.as_str();
    for a in map.tiles.iter().filter(|a| !a.test) {
        let changed: HashSet<usize> = a.changed.iter().copied().collect();
        for link in &a.links {
            let b = &map.tiles[link.to];
            if !b.test && folder(a) != folder(b) { tell(folder(a), folder(b), changed.contains(&link.line)); }
        }
    }
}

// Folders that use another one now, or don't anymore. `old`: how it was. None: Strata never read that version. Then we
// only know which arrows are in new lines and nowhere else
pub fn paths(map: &Map, old: Option<&Uses>) -> Vec<Path> {
    let now = uses(map);
    let mut out = Vec::new();
    let flat = |all: &Uses| -> Vec<(String, String, usize)> { all.iter().flat_map(|(from, list)| list.iter().map(move |(to, n)| (from.clone(), to.clone(), *n))).collect() };
    let has = |all: &Uses, from: &str, to: &str| all.get(from).is_some_and(|list| list.contains_key(to));
    if let Some(old) = old {
        out.extend(flat(&now).into_iter().filter(|(from, to, _)| !has(old, from, to)).map(|(from, to, times)| Path { from, to, times, here: true, sure: true }));
        out.extend(flat(old).into_iter().filter(|(from, to, _)| !has(&now, from, to)).map(|(from, to, times)| Path { from, to, times, here: false, sure: true }));
    } else {
        let mut before: HashSet<(String, String)> = HashSet::new();
        each_use(map, |from, to, new| if !new { before.insert((from.into(), to.into())); });
        out.extend(flat(&now).into_iter().filter(|(from, to, _)| !before.contains(&(from.clone(), to.clone()))).map(|(from, to, times)| Path { from, to, times, here: true, sure: false }));
    }
    out
}

fn owned(text: &str) -> Vec<String> { text.lines().map(|l| l.trim_end().to_string()).collect() }

// a file as pieces. None: it can't be read
fn pieces(path: &str, text: &str) -> Option<Vec<One>> {
    let code = files::parse(text).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    Some(outline::read(&code, text).into_iter().map(|piece| {
        let own = lines.get(piece.first..=piece.last).unwrap_or_default();
        let indent = own.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
        let own: Vec<String> = own.iter().map(|l| l.get(indent..).unwrap_or("").trim_end().to_string()).collect();
        let (words, name, owner) = (words(&own.join("\n")), hash(&piece.name), piece.owner.as_deref().map(hash));
        let bare = words.iter().map(|&w| if w == name { 0 } else if Some(w) == owner { 1 } else { w }).collect();
        let sign = if piece.kind == Kind::Fn { self::words(&piece.signature.text) } else { made_of(&piece) };
        let block = piece.block.as_deref().map(self::words);
        One { path: path.to_string(), lines: own, block, words, bare, sign, piece }
    }).collect())
}

// its members and their types. A trait: what it asks for
fn made_of(piece: &Piece) -> Vec<u64> { piece.members.iter().flat_map(|m| [m.kind as u64, hash(&m.name), hash(&m.ty), m.inside.map_or(0, |i| i as u64 + 1)]).collect() }

type Key<'a> = (Kind, &'a str, Option<&'a str>);

// a constant that became a static is still the same thing, and so is a struct that became an enum
fn group(kind: Kind) -> Kind { match kind { Kind::Static => Kind::Const, Kind::Enum | Kind::Union | Kind::Type => Kind::Struct, other => other } }
fn key<'a>(one: &'a One, other: &HashMap<&str, &'a str>) -> Key<'a> {
    let owner = one.piece.owner.as_deref().filter(|o| *o != one.piece.name);
    (group(one.piece.kind), one.piece.name.as_str(), owner.map(|o| other.get(o).copied().unwrap_or(o)))
}

// for each piece of now: which one it was. And in the second list: the same, but with another name. `other`: types with a new name
fn pair<'a>(before: &'a [One], now: &'a [One], lineage: &HashMap<&str, &str>, other: &HashMap<&str, &'a str>) -> (Vec<Option<usize>>, Vec<Option<usize>>) {
    let mut free: HashMap<Key, Vec<usize>> = HashMap::new();
    for (o, one) in before.iter().enumerate() { free.entry(key(one, other)).or_default().push(o); }
    let mut pairs = vec![None; now.len()];
    let here = |o: &One, n: &One| lineage.get(n.path.as_str()) == Some(&o.path.as_str());
    // The surest first. A type can have three times `from`, and two files can have a `run`
    let rules: [&dyn Fn(&One, &One) -> bool; 6] = [
        &|o, n| here(o, n) && o.block == n.block && o.words == n.words,
        &|o, n| here(o, n) && o.words == n.words,
        &|o, n| o.words == n.words,
        &|o, n| here(o, n) && o.block == n.block,
        &|o, n| here(o, n),
        // in another file, and different too. The same name isn't enough: every file can have a `run`
        &|o, n| same(&grams(&o.words), &grams(&n.words)) >= if o.piece.owner.is_some() { 30 } else { 50 },
    ];
    for rule in rules {
        for (n, one) in now.iter().enumerate().filter(|(n, _)| pairs[*n].is_none()).collect::<Vec<_>>() {
            let Some(list) = free.get_mut(&key(one, &HashMap::new())) else { continue };
            if let Some(at) = list.iter().position(|&o| rule(&before[o], one)) { pairs[n] = Some(list.remove(at)); }
        }
    }
    // Another name, and nothing else. Only when there's one it can be
    let found: HashSet<usize> = pairs.iter().flatten().copied().collect();
    let mut twins: HashMap<(Kind, &[u64]), (Vec<usize>, Vec<usize>)> = HashMap::new();
    for (o, one) in before.iter().enumerate().filter(|(o, one)| !found.contains(o) && one.bare.len() >= PLENTY) { twins.entry((group(one.piece.kind), &one.bare)).or_default().0.push(o); }
    for (n, one) in now.iter().enumerate().filter(|(n, _)| pairs[*n].is_none()) { if let Some(twin) = twins.get_mut(&(group(one.piece.kind), one.bare.as_slice())) { twin.1.push(n); } }
    let mut names = vec![None; now.len()];
    for (old, new) in twins.values() { if let ([o], [n]) = (old.as_slice(), new.as_slice()) { names[*n] = Some(*o); } }
    (pairs, names)
}

// what's new and looks a lot like something that's gone: which one, and how much in percent. A guess
fn alike(before: &[One], now: &[One], found: &HashSet<usize>, known: impl Fn(usize) -> bool) -> HashMap<usize, (usize, usize)> {
    let big = |one: &One| one.bare.len() >= PLENTY * 2;
    let old: Vec<(usize, Vec<u64>)> = before.iter().enumerate().filter(|(o, one)| !found.contains(o) && big(one)).map(|(o, one)| (o, grams(&one.bare))).collect();
    let new: Vec<(usize, Vec<u64>)> = now.iter().enumerate().filter(|(n, one)| !known(*n) && big(one)).map(|(n, one)| (n, grams(&one.bare))).collect();
    if old.len() * new.len() > PAIRS { return HashMap::new() }
    let mut all: Vec<(usize, usize, usize)> = Vec::new();
    for (n, b) in &new {
        for (o, a) in old.iter().filter(|(o, a)| group(before[*o].piece.kind) == group(now[*n].piece.kind) && a.len() * 2 > b.len() && b.len() * 2 > a.len()) {
            let much = same(a, b);
            if much >= LIKE { all.push((much, *n, *o)); }
        }
    }
    all.sort_by_key(|&(much, n, o)| (std::cmp::Reverse(much), n, o));
    let (mut out, mut taken) = (HashMap::new(), HashSet::new());
    for (much, n, o) in all { if !out.contains_key(&n) && taken.insert(o) { out.insert(n, (o, much)); } }
    out
}

// what's different. None: nothing
fn turn(old: Option<&One>, new: &One, from: Option<&str>, like: Option<(&One, usize)>) -> Option<Turn> {
    let p = &new.piece;
    let mark = mark(p.kind, &p.name, p.owner.as_deref(), &new.words);
    let full = |one: &One| match &one.piece.owner { Some(owner) if *owner != one.piece.name => format!("{owner}::{}", one.piece.name), _ => one.piece.name.clone() };
    let mut also = Vec::new();
    let crash = |piece: &Piece| piece.fails.iter().filter(|f| f.fail == Fail::Crash).count();
    let Some(old) = old else {
        if let Some((one, much)) = like { also.push(format!("looks like it was {}: {much} % the same", full(one))); }
        if crash(p) > 0 { also.push("can crash".into()); }
        return Some(Turn { how: How::New, also, mark })
    };
    let o = &old.piece;
    if (&o.name, &o.owner) != (&p.name, &p.owner) { also.push(format!("was {}", full(old))); }
    if from != Some(old.path.as_str()) { also.push(format!("moved from {}", old.path)); }
    else if old.block != new.block { also.push(match &o.block { Some(block) => format!("moved from {block}"), None => "moved into an impl".into() }); }
    let quiet = old.bare == new.bare;
    if quiet {
        if also.is_empty() && old.lines == new.lines { return None }
        let how = if also.is_empty() { How::Looks } else { How::Moved };
        return Some(Turn { how, also, mark })
    }
    if o.kind != p.kind { also.push(format!("was a {}", o.kind.word())); }
    match (crash(o), crash(p)) {
        (0, 1..) => also.push("can crash now".into()),
        (1.., 0) => also.push("can’t crash here anymore".into()),
        (a, b) if b > a => also.push(format!("can crash in {} now, not {a}", if b == 1 { "1 place".into() } else { format!("{b} places") })),
        _ => {}
    }
    match (o.open, p.open) {
        (a, b) if a == b => {}
        (Open::No, _) | (Open::Near, Open::Yes) => also.push("more code can use it now".into()),
        _ => also.push("less code can use it now".into()),
    }
    Some(Turn { how: if old.sign != new.sign { How::Shape } else { How::Inside }, also, mark })
}

// the same number for the same code, on every computer and in every version of Strata. With other layout or comments
// it stays the same, and in another file too
fn mark(kind: Kind, name: &str, owner: Option<&str>, words: &[u64]) -> u64 {
    let start = [hash(group(kind).word()), hash(name), hash(owner.unwrap_or_default())];
    start.iter().chain(words).fold(SEED, |all, word| word.to_le_bytes().iter().fold(all, |h, &b| step(h, b)))
}
const SEED: u64 = 0xCBF2_9CE4_8422_2325;
fn step(hash: u64, byte: u8) -> u64 { (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3) }
fn hash(text: &str) -> u64 { text.bytes().fold(SEED, step) }

// The words the compiler reads. Comments and layout aren't in here, and neither is what rustfmt adds when it breaks a
// line: a comma behind the last one, braces around a single expression, and the ; of a last `return a;`
fn words(text: &str) -> Vec<u64> {
    let Ok(code) = text.parse::<TokenStream>() else { return text.split_whitespace().map(hash).collect() };
    let mut out = Vec::new();
    collect(code.into_iter().collect(), &mut out);
    out
}
const BEFORE: [&str; 12] = ["return", "in", "match", "if", "while", "let", "else", "move", "mut", "ref", "break", "as"]; // what can be in front of a tuple
fn collect(list: Vec<TokenTree>, out: &mut Vec<u64>) {
    let is = |at: usize, sign: char| matches!(list.get(at), Some(TokenTree::Punct(p)) if p.as_char() == sign);
    let behind = |at: usize, sign: char| at > 0 && is(at - 1, sign);
    let block = |at: usize| matches!(list.get(at), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace);
    let comma = hash(",");
    let (mut at, mut bounds) = (0, false); // behind `where`
    while let Some(tree) = list.get(at) {
        // /// is written as #[doc = "..."] in here
        let hash_sign = if is(at, '#') { Some(at + 1 + usize::from(is(at + 1, '!'))) } else { None };
        if let Some(end) = hash_sign && let Some(TokenTree::Group(g)) = list.get(end) && g.delimiter() == Delimiter::Bracket {
            let mut inner = g.stream().into_iter();
            if matches!(inner.next(), Some(TokenTree::Ident(i)) if i == "doc") && matches!(inner.next(), Some(TokenTree::Punct(p)) if p.as_char() == '=') { at = end + 1; continue }
        }
        match tree {
            TokenTree::Group(g) => {
                let arm = behind(at, '>') && at > 1 && behind(at - 1, '=');
                let mut inner: Vec<TokenTree> = g.stream().into_iter().collect();
                if g.delimiter() == Delimiter::Brace && leaves(&inner) { inner.pop(); }
                let single = g.delimiter() == Delimiter::Brace && !inner.is_empty() && !inner.iter().any(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ';'));
                bounds &= g.delimiter() != Delimiter::Brace;
                // => { a } is => a, and |x| { a } is |x| a
                if single && (arm || behind(at, '|')) { collect(inner, out); } else {
                    let (open, close) = match g.delimiter() { Delimiter::Parenthesis => ("(", ")"), Delimiter::Brace => ("{", "}"), Delimiter::Bracket => ("[", "]"), Delimiter::None => ("", "") };
                    out.push(hash(open));
                    let start = out.len();
                    let commas = inner.iter().filter(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ',')).count();
                    collect(inner, out);
                    // (a,) isn't (a). But f(a,) is f(a)
                    let only = g.delimiter() == Delimiter::Parenthesis && !called(&list, at) && commas == 1;
                    if out.len() > start && out.last() == Some(&comma) && !only { out.pop(); }
                    out.push(hash(close));
                }
                // a block doesn't need a comma behind it
                if arm && g.delimiter() == Delimiter::Brace && !is(at + 1, ',') { out.push(comma); }
            }
            // a type that ends in one: <A, B,>. And where A: B, {
            TokenTree::Punct(p) if p.as_char() == ',' && (is(at + 1, '>') || (bounds && (block(at + 1) || is(at + 1, ';')))) => {}
            other => { bounds |= matches!(other, TokenTree::Ident(i) if i == "where"); out.push(hash(&other.to_string())); }
        }
        at += 1;
    }
}
// does it end in `return a;`? That's the same as `return a`
fn leaves(list: &[TokenTree]) -> bool {
    let is_end = |t: &TokenTree| matches!(t, TokenTree::Punct(p) if p.as_char() == ';');
    let Some((last, rest)) = list.split_last() else { return false };
    let start = rest.iter().rposition(|t| is_end(t) || matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)).map_or(0, |at| at + 1);
    is_end(last) && matches!(rest.get(start), Some(TokenTree::Ident(i)) if ["return", "break", "continue"].iter().any(|w| i == w))
}
// is this ( ) what a function gets, and not a tuple?
fn called(list: &[TokenTree], at: usize) -> bool {
    let Some(mut before) = at.checked_sub(1) else { return false };
    let sign = |at: usize| if let TokenTree::Punct(p) = &list[at] { p.as_char() } else { ' ' };
    if sign(before) == '>' {
        // f::<A>(a,): back to its <
        let mut deep = 0;
        loop {
            let arrow = before > 0 && matches!(sign(before - 1), '-' | '=');
            match sign(before) { '>' if !arrow => deep += 1, '<' => deep -= 1, _ => {} }
            if deep <= 0 { break }
            let Some(next) = before.checked_sub(1) else { return false };
            before = next;
        }
        if sign(before) != '<' || before == 0 { return false }
        return matches!(&list[before - 1], TokenTree::Ident(_)) || sign(before - 1) == ':';
    }
    match &list[before] {
        TokenTree::Ident(i) => !BEFORE.contains(&i.to_string().as_str()),
        TokenTree::Group(g) => g.delimiter() != Delimiter::Brace && !(before > 0 && sign(before - 1) == '#'),
        TokenTree::Punct(p) => matches!(p.as_char(), '!' | '?'),
        TokenTree::Literal(_) => false,
    }
}

// each two words that follow each other, in order of their number
fn grams(words: &[u64]) -> Vec<u64> {
    let mut list: Vec<u64> = words.windows(2).map(|w| w[0].rotate_left(1) ^ w[1]).collect();
    list.sort_unstable();
    list
}
// how much two of those have in common, in percent
fn same(a: &[u64], b: &[u64]) -> usize {
    let (mut i, mut j, mut both) = (0, 0, 0usize);
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        match x.cmp(y) { std::cmp::Ordering::Less => i += 1, std::cmp::Ordering::Greater => j += 1, std::cmp::Ordering::Equal => { both += 1; i += 1; j += 1; } }
    }
    (200 * both).checked_div(a.len() + b.len()).unwrap_or(100)
}

type Lines = (Vec<usize>, Vec<(usize, Vec<String>)>);
const FAR: usize = 1200; // more different lines than this, and the whole middle counts as different

// which lines are new, and which ones were there before: right above that line. The shortest list of both (Myers, 1986)
fn by_lines(old: &[String], new: &[String]) -> Lines {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    let stay = common(a, b).unwrap_or_default();
    let (mut changed, mut removed) = (Vec::new(), Vec::new());
    let (mut i, mut j) = (0, 0);
    for (x, y) in stay.into_iter().chain([(a.len(), b.len())]) {
        if x > i { removed.push((start + j, a[i..x].to_vec())); }
        changed.extend(start + j..start + y);
        (i, j) = (x + 1, y + 1);
    }
    (changed, removed)
}

type Part = (usize, usize, usize, usize); // from and to in the old text, and in the new one

// the lines that are still there, before and now. And the parts that are different
pub fn moved(old: &[String], new: &[String]) -> (Vec<(usize, usize)>, Vec<Part>) {
    let start = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let (a, b) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    let mut stay: Vec<(usize, usize)> = (0..start).map(|n| (n, n)).collect();
    stay.extend(common(a, b).unwrap_or_default().into_iter().map(|(x, y)| (start + x, start + y)));
    stay.extend((0..end).map(|n| (old.len() - end + n, new.len() - end + n)));
    let (mut i, mut j, mut parts) = (0, 0, Vec::new());
    for &(x, y) in stay.iter().chain([&(old.len(), new.len())]) {
        if x > i || y > j { parts.push((i, x, j, y)); }
        (i, j) = (x + 1, y + 1);
    }
    (stay, parts)
}

// the lines that stay, in both. None: too different
fn common(a: &[String], b: &[String]) -> Option<Vec<(usize, usize)>> {
    if a.is_empty() || b.is_empty() { return Some(Vec::new()) }
    let (n, m) = (a.len() as isize, b.len() as isize);
    let most = (a.len() + b.len()).min(FAR);
    let middle = most as isize + 1;
    let mut far = vec![0isize; 2 * most + 3]; // for each diagonal: how far we got in `a`
    let mut trace: Vec<Vec<isize>> = Vec::new();
    for d in 0..=most as isize {
        trace.push(far[(middle - d - 1) as usize..=(middle + d + 1) as usize].to_vec());
        for k in (-d..=d).step_by(2) {
            let at = (middle + k) as usize;
            let mut x = if k == -d || (k != d && far[at - 1] < far[at + 1]) { far[at + 1] } else { far[at - 1] + 1 };
            while x < n && x - k < m && x >= 0 && x - k >= 0 && a[x as usize] == b[(x - k) as usize] { x += 1; }
            far[at] = x;
            if x >= n && x - k >= m { return Some(walk_back(&trace, n, m)) }
        }
    }
    None
}
fn walk_back(trace: &[Vec<isize>], n: isize, m: isize) -> Vec<(usize, usize)> {
    let (mut x, mut y) = (n, m);
    let mut stay = Vec::new();
    for (d, far) in trace.iter().enumerate().rev() {
        let d = d as isize;
        let k = x - y;
        let get = |k: isize| far[(k + d + 1) as usize];
        let from = if k == -d || (k != d && get(k - 1) < get(k + 1)) { k + 1 } else { k - 1 };
        let px = if d == 0 { 0 } else { get(from) };
        let py = if d == 0 { 0 } else { px - from };
        while x > px && y > py { x -= 1; y -= 1; stay.push((x as usize, y as usize)); }
        (x, y) = (px, py);
    }
    stay.reverse();
    stay
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::File;

    fn text(lines: &str) -> Vec<String> { owned(lines) }

    // every new line and every old one, put back together
    fn check(old: &[String], new: &[String]) -> Lines {
        let (changed, removed) = by_lines(old, new);
        let mut back = Vec::new();
        for n in 0..=new.len() {
            for (_, lines) in removed.iter().filter(|r| r.0 == n) { back.extend(lines.clone()); }
            if n < new.len() && !changed.contains(&n) { back.push(new[n].clone()); }
        }
        assert_eq!(back, old);
        (changed, removed)
    }

    #[test]
    fn finds_the_lines() {
        assert_eq!(check(&text("a\nb\nc"), &text("a\nx\nc")), (vec![1], vec![(1, text("b"))]));
        assert_eq!(check(&text("a\nb\nc"), &text("a\nc")), (vec![], vec![(1, text("b"))]));
        assert_eq!(check(&text("a"), &text("a\nb")), (vec![1], vec![]));
        assert_eq!(check(&text("a\nb"), &text("a")), (vec![], vec![(1, text("b"))]));
        assert_eq!(check(&[], &text("a")), (vec![0], vec![]));
        assert_eq!(check(&text("1\na\n2\nb\n3"), &text("a\nx\nb")).0, [1]);
        // anything at all
        let mut state = 7u64;
        let mut next = |most: u64| { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 20) % most };
        for _ in 0..3000 {
            let (kinds, long) = (next(6) + 1, next(14));
            let mut some = || -> Vec<String> { (0..next(long + 1)).map(|_| next(kinds).to_string()).collect() };
            let (a, b) = (some(), some());
            check(&a, &b);
        }
        // far too different
        let many = |from: usize| -> Vec<String> { (from..from + 2000).map(|n| n.to_string()).collect() };
        assert_eq!(check(&many(0), &many(9000)).0.len(), 2000);
    }

    // file, before, now -> what's different, and what's gone
    fn differ(files: &[(&str, &str, &str)]) -> (Vec<String>, Vec<String>) {
        let mut map = Map::default();
        let (mut old, mut new) = (Texts::new(), Texts::new());
        for (path, before, now) in files {
            if !before.is_empty() { old.insert(path.to_string(), before.to_string()); }
            if now.is_empty() { continue }
            new.insert(path.to_string(), now.to_string());
            if path.starts_with("off") { continue } // for another system: no boxes
            map.files.push(File { path: path.to_string(), folder: "shop".into(), name: path.to_string(), note: String::new(), late: None });
            for one in pieces(path, now).unwrap() {
                map.tiles.push(Tile { file: map.files.len() - 1, kind: one.piece.kind, name: one.piece.name, owner: one.piece.owner, line: one.piece.first + 1, code: one.lines, ..crate::data::tests::tile("", None) });
            }
        }
        compare(&mut map, &Changes::from(std::path::Path::new("nowhere"), &old, &new), &new);
        let said = map.tiles.iter().enumerate().filter_map(|(id, t)| Some(format!("{}: {}", map.full(id), t.turn.as_ref()?.words(t.kind)))).collect();
        (said, map.gone.iter().map(|g| match &g.owner { Some(o) => format!("{o}::{}", g.name), None => g.name.clone() } + &g.like.map(|l| format!(" ~ {}", map.full(l.0))).unwrap_or_default()).collect())
    }

    #[test]
    fn says_what_kind_of_change_it_is() {
        let (said, gone) = differ(&[("cart.rs",
            "struct Cart { total: u32 }\nimpl Cart {\n    fn pay(&self) -> u32 { self.total }\n    fn add(&mut self, n: u32) { self.total += n; }\n    fn split(&self) -> u32 { self.total / 2 }\n    fn first(&self) -> u32 { 1 }\n    /// Old words\n    fn calm(&self) {}\n    fn same(&self) {}\n}\nconst MOST: u32 = 5;",
            "struct Cart { total: u64 }\nimpl Cart {\n    fn same(&self) {}\n    fn pay(&self, who: u8) -> u32 { self.total }\n    pub fn add(&mut self, n: u32) { self.total = self.total.checked_add(n).unwrap(); }\n    fn split(\n        &self,\n    ) -> u32 {\n        self.total / 2 // half\n    }\n    /// New words\n    fn calm(&self) {}\n    fn last(&self) {}\n}\nconst MOST: u32 = 6;")]);
        assert_eq!(said, ["Cart: is made of something else now", "Cart::pay: takes or gives something else now", "Cart::add: only the inside is different, can crash now, more code can use it now",
            "Cart::split: only its comments or layout are different", "Cart::calm: only its comments or layout are different", "Cart::last: new", "MOST: another value"]);
        assert_eq!(gone, ["Cart::first"]);
    }

    #[test]
    fn follows_what_moved() {
        let long = "let a = one(x); let b = two(a, x); if a > b { three(b) } else { four(a, b, x) }";
        let near = long.replace("three", "five");
        let (said, gone) = differ(&[
            ("a.rs", &format!("fn run() {{ a() }}\nfn walk(x: u8) {{ {long} }}\nfn big(x: u8) {{ {long} }}\nfn stay() {{ {near} }}"), &format!("fn stroll(x: u8) {{ {long} }}\nfn stay() {{ {near} }}")),
            ("b.rs", "fn run() { something(else_, entirely) }", &format!("fn run() {{ something(else_, entirely) }}\nfn big(x: u8) {{ {long} }}")),
        ]);
        assert_eq!(said, ["stroll: the same code, was walk", "big: the same code, moved from a.rs"]);
        assert_eq!(gone, ["run"]); // the other file still has one
        // almost the same: that's a guess, and what it was is still gone
        let (said, gone) = differ(&[("a.rs", &format!("fn walk(x: u8) {{ {long} }}"), &format!("fn stroll(x: u8) {{ {near} }}"))]);
        assert!(said[0].starts_with("stroll: new, looks like it was walk: "), "{said:?}");
        assert_eq!(gone, ["walk ~ stroll"]);
        // a type with another name takes its functions along, the small ones too
        let (said, gone) = differ(&[("a.rs", "struct Cart { a: u8, b: u8, c: u8, d: u8 }\nimpl Cart {\n fn a(&self) -> Cart { self.a }\n}", "struct Basket { a: u8, b: u8, c: u8, d: u8 }\nimpl Basket {\n fn a(&self) -> Basket { self.a }\n}")]);
        assert_eq!(said, ["Basket: the same code, was Cart", "Basket::a: the same code, was Cart::a"]);
        assert!(gone.is_empty());
        // switched off here, and changed: nothing is gone, unless it is
        assert_eq!(differ(&[("off.rs", "fn a() {}\nfn b() {}", "fn a() { b() }")]), (vec![], vec!["b".into()]));
        // a small impl that grew
        assert_eq!(differ(&[("a.rs", "impl Unit for Cart { type A = u8; }", "impl Unit for Cart {\n    type A = u8;\n    type B = u8;\n}")]).1, Vec::<String>::new());
        // a const that's a static now, a file with another name, and an old version that's broken
        assert_eq!(differ(&[("a.rs", "const A: u8 = 1;", "static A: u8 = 1;")]), (vec!["A: another value, was a const".into()], vec![]));
        assert_eq!(differ(&[("a.rs", "fn a() {}", ""), ("b.rs", "", "fn a() {}")]), (vec![], vec![]));
        assert_eq!(differ(&[("a.rs", "fn a() {\nfn b() {}", "fn a() {}\nfn b() {}")]), (vec!["a: different, but the old version can’t be read".into()], vec![]));
    }

    #[test]
    fn marks_stay_the_same() {
        let of = |code: &str| { let one = &pieces("a.rs", code).unwrap()[0]; mark(one.piece.kind, &one.piece.name, None, &one.words) };
        assert_eq!(of("fn a() { b(1, 2) }"), of("// more\nfn a() {\n    b(\n        1,\n        2,\n    ) // two\n}"));
        assert_ne!(of("fn a() { b(1, 2) }"), of("fn a() { b(1, 3) }"));
        assert_ne!(of("fn a() { b((1,)) }"), of("fn a() { b((1)) }"));
        // what rustfmt does to a long line
        for (short, long) in [
            ("fn a<T>(x: T) { b::<T>(c) }", "fn a<T,>(x: T,) { b::<T,>(c,) }"),
            ("fn a<T>() where T: B {}", "fn a<T>() where T: B, {}"),
            ("fn a() { b(|x| c) }", "fn a() { b(|x| { c }) }"),
            ("fn a() { match b { 1 => c, 2 => { d; } _ => e } }", "fn a() { match b { 1 => { c } 2 => { d; }, _ => { e } } }"),
            ("fn a() { if b { return c } match d { _ => return e } }", "fn a() { if b { return c; } match d { _ => { return e; } } }"),
            ("fn a() { b!(c)(d).e(f)?(g) }", "fn a() { b!(c,)(d,).e(f,)?(g,) }"),
        ] { assert_eq!(of(short), of(long), "{long}"); }
        for (one, other) in [
            ("fn a() { b(|x| c) }", "fn a() { b(|x| { c; }) }"),
            ("fn a() { match b { _ => (1,) } }", "fn a() { match b { _ => (1) } }"),
            ("fn a() { if b > (1,) {} }", "fn a() { if b > (1) {} }"),
            ("fn a() -> (u8,) { c }", "fn a() -> (u8) { c }"),
            ("fn a() { { c } }", "fn a() { c }"),
        ] { assert_ne!(of(one), of(other), "{one}"); }
        assert_ne!(of("fn a() { return (1,) }"), of("fn a() { return (1) }"));
        assert_eq!(of("fn a() { b(1, 2) }"), 5505907373964560039); // it's written down in memory/: it can't change
    }
}
