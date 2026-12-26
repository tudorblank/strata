use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use serde_json::Value;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, ImplItem, Item, MacroDelimiter, TraitItem};

use crate::changes;
use crate::facts::{Facts, Mod, Words};
use crate::places::{self, real, within};
use crate::shelf::{Late, Shelf};

// one file of the project, read and understood
pub struct File {
    pub path: String, // from the project's folder
    pub facts: Arc<Facts>, // its text, and what that says
    pub late: Option<Arc<Late>>, // something in it can't be read right now, and is as it was before
    pub parent: Option<String>, // the file with its `mod` line
    pub open: bool, // and that says `pub mod`
    pub side: bool, // only for a test, a benchmark, an example or build.rs
    pub folder: String, // on the map: "shop", or "egui/style" when there are several packages
    pub short: String, // and its name in there
    pub inside: String, // from where its package's code starts: "shop/cart.rs"
    pub about: String, // what it says about itself, in one sentence
    pub intro: String, // and all of it, as it's written
    pub home: Option<String>, // the folder it speaks for: shop/mod.rs is about all of shop
    pub start: Option<Start>, // the compiler begins here
}

// What rust-analyzer only looks at when it starts. Something is different? Then it has to start again
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Setup { number: u64, pub lock: PathBuf } // `lock`: where Cargo.lock is, or would be

#[derive(Default)]
pub struct Project {
    pub files: Vec<File>,
    pub about: String, // what the project is, says Cargo.toml
    pub readme: String,
    pub abouts: BTreeMap<String, String>, // folder -> what its code or Cargo.toml says about it
    pub broken: Vec<(String, String)>, // file, and why we can't read it
    pub left: Vec<String>, // files next to the others that no `mod` leads to
    pub next: Vec<(String, String)>, // packages it uses outside this folder, and the folder that has both
    pub setup: Setup,
}

// one Cargo.toml
struct Package {
    folder: String, // from the project's folder, "" is the project itself
    name: String,
    about: String,
    starts: Vec<(PathBuf, Start)>,
    code: Vec<PathBuf>, // the folders its library and programs start in
    program: bool, // has a main.rs
    bins: bool, // or another program, like src/bin/shop.rs
    runs: bool, // its code runs while the others are built: macros
}

// next to Cargo.toml, and they change what the compiler does
pub const SETUP: [&str; 5] = ["Cargo.lock", ".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain"];

// where the compiler starts reading: main.rs or lib.rs, an example, or a test, a benchmark and build.rs
#[derive(Clone, Copy, PartialEq)]
pub enum Start { Program, Library, Example, Side }

// every file, found the way the compiler does it: from main.rs or lib.rs, following each `mod`.
// So a file nobody mentions isn't on the map
pub fn find(root: &Path, shelf: &mut Shelf) -> Result<Project, String> {
    let mut it = Project::default();
    let mut setup = DefaultHasher::new();
    let packages = packages(root, &mut it.next, &mut setup, &mut it.setup.lock)?;
    // No program? Then its examples are the best way in. One that only helps the tests isn't what the project is for
    let helper = |p: &Package| p.folder.split('/').any(|name| name.starts_with("test") || name.starts_with("bench"));
    let programs = packages.iter().any(|p| (p.program || p.bins) && !helper(p));
    let side = |start: Start| start == Start::Side || (start == Start::Example && programs);
    // the code itself first: a file that it shares with a test isn't a test
    for late in [false, true] {
        for (start, _) in packages.iter().flat_map(|p| &p.starts).filter(|(_, kind)| side(*kind) == late) { follow(root, start, Way { parent: None, open: true, side: late, door: true, about: String::new() }, shelf, &mut it); }
    }
    shelf.tidy();
    if it.files.iter().all(|f| f.side) { for file in &mut it.files { file.side = false; } } // there's nothing else to see
    if it.files.is_empty() {
        return Err(it.broken.first().map_or("there's no Rust code here".into(), |(_, why)| why.clone()));
    }
    for (start, kind) in packages.iter().flat_map(|p| &p.starts) {
        let path = real(start).ok().and_then(|p| within(root, &p));
        if let Some(file) = it.files.iter_mut().find(|f| Some(&f.path) == path.as_ref()) { file.start.get_or_insert(*kind); }
    }
    it.files.sort_by(|a, b| a.path.cmp(&b.path));
    for name in SETUP { std::fs::read(root.join(name)).ok().hash(&mut setup); }
    for file in it.files.iter().filter(|f| home(&packages, &f.path).is_some_and(|p| packages[p].runs)) { (&file.path, &file.facts.text).hash(&mut setup); }
    it.setup.number = setup.finish();
    it.readme = readme(root);

    it.about = packages.iter().find(|p| p.folder.is_empty()).map(|p| p.about.clone()).unwrap_or_default();
    let labels = labels(&packages, &it.files);
    for file in &mut it.files {
        let Some(at) = home(&packages, &file.path) else { continue };
        let (package, full) = (&packages[at], root.join(&file.path));
        // from src/. Not in there, like tests/a.rs? Then from its package
        let inside = package.code.iter().filter_map(|c| within(c, &full)).max_by_key(|p| p.matches('/').count());
        let out = inside.is_none();
        let inside = inside.or_else(|| within(&root.join(&package.folder), &full)).unwrap_or_else(|| file.path.clone());
        (file.folder, file.short) = split(&inside, &labels[at], packages.len() > 1);
        file.inside = if out { file.path.clone() } else { inside };
        // what a folder is for is in its mod.rs, or in shop.rs next to shop/
        let (name, last) = file.inside.split_once('/').unwrap_or((file.inside.trim_end_matches(".rs"), "mod.rs"));
        if out || last != "mod.rs" { continue }
        let root_file = matches!(file.inside.as_str(), "lib.rs" | "main.rs");
        let folder = if root_file { labels[at].clone() } else { split(&format!("{name}/mod.rs"), &labels[at], packages.len() > 1).0 };
        if !file.about.is_empty() { it.abouts.entry(folder.clone()).or_insert_with(|| file.about.clone()); }
        file.home = Some(folder);
    }
    for (package, label) in packages.iter().zip(labels) {
        if !package.about.is_empty() { it.abouts.entry(label).or_insert_with(|| package.about.clone()); }
    }
    it.left = left(root, &packages, &it);
    Ok(it)
}

// "shop/cart.rs" -> ("shop", "cart.rs"). With several packages, the package comes first
fn split(inside: &str, label: &str, several: bool) -> (String, String) {
    match inside.split_once('/') {
        Some((folder, file)) => (if several { format!("{label}/{folder}") } else { folder.to_string() }, file.to_string()),
        None => (label.to_string(), inside.to_string()),
    }
}

// the package a file is in: the closest one
fn home(packages: &[Package], path: &str) -> Option<usize> {
    let inside = |p: &Package| p.folder.is_empty() || path.strip_prefix(&p.folder).is_some_and(|rest| rest.starts_with('/'));
    (0..packages.len()).filter(|&at| inside(&packages[at])).max_by_key(|&at| packages[at].folder.len())
}

// what a package is called on the map: its folder's name, the way the project's own people see it
fn labels(packages: &[Package], files: &[File]) -> Vec<String> {
    let used: HashSet<usize> = files.iter().filter_map(|f| home(packages, &f.path)).collect();
    let short = |p: &Package| p.folder.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(&p.name).to_string();
    let mut times: HashMap<String, usize> = HashMap::new();
    for package in packages { *times.entry(short(package)).or_default() += 1; }
    packages.iter().map(|p| match short(p) {
        _ if used.len() <= 1 && packages.len() <= 1 && p.program => "main".to_string(),
        name if times[&name] > 1 => p.name.clone(),
        name => name,
    }).collect()
}

// cargo knows where each program and library of the project begins
fn packages(root: &Path, next: &mut Vec<(String, String)>, setup: &mut DefaultHasher, lock: &mut PathBuf) -> Result<Vec<Package>, String> {
    let run = Command::new(places::program("cargo").unwrap_or_else(|| "cargo".into())).env("PATH", places::path()).args(["metadata", "--no-deps", "--offline", "--format-version", "1"]).current_dir(root).output()
        .map_err(|e| format!("can't start cargo: {e}. Is Rust installed?"))?;
    if !run.status.success() {
        let said = String::from_utf8_lossy(&run.stderr);
        return Err(format!("Cargo.toml: {}", said.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")));
    }
    run.stdout.hash(setup);
    let about: Value = serde_json::from_slice(&run.stdout).map_err(|e| format!("can't understand cargo: {e}"))?;
    *lock = Path::new(about["workspace_root"].as_str().unwrap_or_default()).join("Cargo.lock");
    let list = |value: &Value, name: &str| value[name].as_array().cloned().unwrap_or_default();
    let mut found = Vec::new();
    for package in list(&about, "packages") {
        // one of a bigger project, next to the folder we look at
        let Some(folder) = package["manifest_path"].as_str().and_then(|p| within(root, Path::new(p).parent()?)) else { continue };
        let mut it = Package {
            folder, name: package["name"].as_str().unwrap_or_default().into(),
            about: sentence(package["description"].as_str().unwrap_or_default()), starts: Vec::new(), code: Vec::new(), program: false, bins: false, runs: false,
        };
        for used in list(&package, "dependencies") {
            let Some(there) = used["path"].as_str().map(Path::new).filter(|p| !p.starts_with(root)) else { continue };
            let Some(both) = root.ancestors().find(|a| there.starts_with(a) && a.join("Cargo.toml").is_file()) else { continue };
            let one = (used["name"].as_str().unwrap_or_default().to_string(), both.to_string_lossy().into_owned());
            if !next.contains(&one) { next.push(one); }
        }
        for target in list(&package, "targets") {
            let Some(start) = target["src_path"].as_str().map(PathBuf::from) else { continue };
            let kinds = list(&target, "kind");
            let is = |names: &[&str]| kinds.iter().any(|k| k.as_str().is_some_and(|k| names.contains(&k)));
            let kind = if is(&["test", "bench", "custom-build"]) { Start::Side } else if is(&["example"]) { Start::Example } else if is(&["bin"]) { Start::Program } else { Start::Library };
            it.bins |= is(&["bin"]);
            it.runs |= is(&["proc-macro"]);
            start.is_file().hash(setup);
            if is(&["custom-build"]) { std::fs::read(&start).ok().hash(setup); }
            if let Some(folder) = start.parent().filter(|_| matches!(kind, Start::Program | Start::Library)) {
                it.program |= start.ends_with("main.rs");
                it.code.push(folder.to_path_buf());
            }
            it.starts.push((start, kind));
        }
        // src/bin/ is in src/
        let all = it.code.clone();
        it.code.retain(|c| !all.iter().any(|other| other != c && c.starts_with(other)));
        found.push(it);
    }
    Ok(found)
}

// how we came to a file
struct Way<'a> { parent: Option<&'a str>, open: bool, side: bool, door: bool, about: String }

fn follow(root: &Path, full: &Path, way: Way, shelf: &mut Shelf, it: &mut Project) {
    // a link to a file somewhere else in the project: it's the same file
    let there = real(full).ok().filter(|p| p.starts_with(root));
    let full = there.as_deref().unwrap_or(full);
    let Some(path) = within(root, full) else { return };
    if it.files.iter().any(|f| f.path == path) || it.broken.iter().any(|(p, _)| *p == path) { return }
    // not there, or not text: the others still are
    let text = match std::fs::read_to_string(full) { Ok(text) => text, Err(e) => { let why = format!("{path}: {e}"); it.broken.push((path, why)); return } };
    let (facts, late) = match shelf.read(&path, text, || changes::contents(root, "HEAD", &[&path]).remove(&path)) { Ok(read) => read, Err(why) => { it.broken.push((path, why)); return } };

    let here = full.parent().unwrap_or(root);
    // the modules of a.rs are in a/, those of main.rs and mod.rs are next to it
    let inside = if way.door { here.to_path_buf() } else { full.with_extension("") };
    let own = says(&facts.about, here, root);
    let intro = if own.trim().is_empty() { way.about } else { own };
    it.files.push(File { path: path.clone(), facts: facts.clone(), late, parent: way.parent.map(String::from), open: way.open, side: way.side, folder: String::new(), short: String::new(), inside: String::new(), about: sentence(&intro), intro, home: None, start: None });
    for one in &facts.mods {
        let Some((file, door)) = leads(one, here, &inside) else { continue };
        follow(root, &file, Way { parent: Some(&path), open: one.open, side: way.side, door, about: says(&one.about, here, root) }, shelf, it);
    }
}

pub fn parse(text: &str) -> syn::Result<syn::File> {
    let mut code = syn::parse_file(text)?;
    code.items = unwrapped(code.items);
    Ok(code)
}

// cfg_net! { pub mod tcp; fn a() {} } only says when the code counts. What's in it is code like any other
fn unwrapped(items: Vec<Item>) -> Vec<Item> {
    let mut out = Vec::new();
    for mut item in items {
        if let Item::Macro(one) = &item && one.ident.is_none() && matches!(one.mac.delimiter, MacroDelimiter::Brace(_)) {
            let inner = syn::parse2::<syn::File>(one.mac.tokens.clone()).map(|f| f.items).unwrap_or_default();
            if !inner.is_empty() && !inner.iter().any(|i| matches!(i, Item::Verbatim(_))) { out.extend(unwrapped(inner)); continue }
        }
        match &mut item {
            Item::Mod(module) => if let Some((_, inner)) = &mut module.content { *inner = unwrapped(std::mem::take(inner)); },
            Item::Impl(one) => one.items = inside(std::mem::take(&mut one.items), &|i| if let ImplItem::Macro(m) = i { Some(&m.mac) } else { None }, &|i| matches!(i, ImplItem::Verbatim(_))),
            Item::Trait(one) => one.items = inside(std::mem::take(&mut one.items), &|i| if let TraitItem::Macro(m) = i { Some(&m.mac) } else { None }, &|i| matches!(i, TraitItem::Verbatim(_))),
            _ => {}
        }
        out.push(item);
    }
    out
}

// the same in an `impl` or a trait: impl Shop { cfg_net! { pub fn order() {} } }
fn inside<T: Parse>(items: Vec<T>, called: &dyn Fn(&T) -> Option<&syn::Macro>, strange: &dyn Fn(&T) -> bool) -> Vec<T> {
    let mut out = Vec::new();
    for item in items {
        let inner = called(&item).filter(|m| matches!(m.delimiter, MacroDelimiter::Brace(_))).and_then(|m| m.parse_body::<All<T>>().ok()).map_or(Vec::new(), |all| all.0);
        if inner.is_empty() || inner.iter().any(strange) { out.push(item); } else { out.extend(inside(inner, called, strange)); }
    }
    out
}

struct All<T>(Vec<T>);
impl<T: Parse> Parse for All<T> {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Attribute::parse_inner(input)?; // #![cfg(unix)]
        let mut all = Vec::new();
        while !input.is_empty() { all.push(input.parse()?); }
        Ok(Self(all))
    }
}

// files in the folders with code that nothing leads to
fn left(root: &Path, packages: &[Package], it: &Project) -> Vec<String> {
    let known: HashSet<&str> = it.files.iter().map(|f| f.path.as_str()).chain(it.broken.iter().map(|(p, _)| p.as_str())).collect();
    let mut folders: Vec<PathBuf> = packages.iter().flat_map(|p| p.code.clone()).collect();
    let mut seen = HashSet::new();
    let mut left = Vec::new();
    while let Some(folder) = folders.pop() {
        if !seen.insert(folder.clone()) { continue }
        for path in std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.path()) {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path.is_symlink() { continue }
            if path.is_dir() {
                // another package, or not code
                if name != "target" && !name.starts_with('.') && !path.join("Cargo.toml").is_file() { folders.push(path); }
            } else if name.ends_with(".rs") && let Some(path) = within(root, &path) && !known.contains(path.as_str()) {
                left.push(path);
            }
        }
    }
    left.sort();
    left
}

fn readme(root: &Path) -> String {
    let found = std::fs::read_dir(root).into_iter().flatten().flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("readme.md"));
    found.and_then(|e| std::fs::read_to_string(e.path()).ok()).unwrap_or_default()
}

// what a file says about itself, or about another one
fn says(list: &[Words], here: &Path, root: &Path) -> String {
    let mut text = String::new();
    for one in list {
        let there = match one {
            Words::Here(line) => Some(line.clone()),
            Words::File(name) => real(&here.join(name)).ok().filter(|p| p.starts_with(root)).and_then(|p| std::fs::read_to_string(p).ok()),
        };
        if let Some(words) = there { text.push_str(&words); text.push('\n'); }
    }
    text
}

// without the signs of Markdown, and without titles, pictures and links to nowhere
fn sentence(text: &str) -> String {
    let mut words = String::new();
    let mut fenced = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with("```") { fenced = !fenced; }
        let skip = fenced || ["#", "```", "[!", "<", "---", "|"].iter().any(|s| line.starts_with(s)) || (line.starts_with('[') && line.contains("]:"));
        if line.is_empty() || skip {
            if words.is_empty() { continue }
            break;
        }
        if !words.is_empty() { words.push(' '); }
        words.push_str(line);
    }
    let mut plain = String::new();
    let mut rest = words.as_str();
    // [`World`](link) -> World
    while let Some((before, after)) = rest.split_once('[') {
        plain.push_str(before);
        let Some((name, after)) = after.split_once(']') else { plain.push('['); rest = after; break };
        plain.push_str(name);
        rest = match after.chars().next() {
            Some('(') => after.split_once(')').map_or(after, |(_, r)| r),
            Some('[') => after.split_once(']').map_or(after, |(_, r)| r),
            _ => after,
        };
    }
    plain.push_str(rest);
    let plain = plain.replace(['`', '*'], "");
    // "i.e. this" isn't the end of a sentence
    let end = plain.match_indices(". ").map(|(at, _)| at).find(|&at| plain[at + 2..].starts_with(char::is_uppercase)).unwrap_or(plain.len());
    let mut first = plain[..end].trim().trim_end_matches(['.', ':']).to_string();
    if first.chars().count() > 120 {
        let cut: String = first.chars().take(116).collect();
        first = format!("{} …", cut.rsplit_once(' ').map_or(cut.as_str(), |(a, _)| a));
    }
    first
}

// where a `mod` line leads. Nowhere: it's for another system, and switched off here
// `door`: a file whose own files are next to it, like mod.rs. One that's named with #[path] is like that too
fn leads(one: &Mod, here: &Path, inside: &Path) -> Option<(PathBuf, bool)> {
    let deeper = |from: &Path| one.inside.iter().fold(from.to_path_buf(), |path, name| path.join(name));
    let is = |path: PathBuf| path.is_file().then_some(path);
    if let Some(path) = &one.path { return is(if one.inside.is_empty() { here.join(path) } else { deeper(inside).join(path) }).map(|p| (p, true)) }
    let near = |from: &Path| is(from.join(format!("{}.rs", one.name))).map(|p| (p, false)).or_else(|| is(from.join(&one.name).join("mod.rs")).map(|p| (p, true)));
    near(&deeper(inside)).or_else(|| if one.maybe { near(&here.join(one.inside.join("/"))) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sentence() {
        assert_eq!(sentence("[![x](y)](z)\n\n# Title\n\nStores [`World`](a::b) data, i.e. *all* of it. And more.\n"), "Stores World data, i.e. all of it");
        assert_eq!(sentence("A client.\n\nMore"), "A client");
        assert_eq!(sentence("[a]: http://b\n```\ncode\n```\n"), "");
        assert_eq!(sentence("Odd [ thing"), "Odd [ thing");
        assert!(sentence(&"ăîș ".repeat(60)).ends_with('…'));
    }

    #[test]
    fn paths_become_folders() {
        let split = |inside, label, several| { let (a, b) = split(inside, label, several); format!("{a} | {b}") };
        assert_eq!(split("main.rs", "main", false), "main | main.rs");
        assert_eq!(split("shop/orders/paid.rs", "main", false), "shop | orders/paid.rs");
        assert_eq!(split("ui.rs", "egui", true), "egui | ui.rs");
        assert_eq!(split("style/a.rs", "egui", true), "egui/style | a.rs");
    }

    #[test]
    fn looks_inside_macros_that_wrap_code() {
        let names = |text: &str| -> Vec<bool> { unwrapped(syn::parse_file(text).unwrap().items).iter().map(|i| matches!(i, Item::Macro(_))).collect() };
        assert_eq!(names("cfg_net! { mod a; cfg_io! { fn b() {} } }"), [false, false]);
        assert_eq!(names("bitflags! { struct A: u32 { const B = 1; } }"), [true]);
        assert_eq!(names("macro_rules! m { () => { fn a() {} } }"), [true]);
        let inner = |text: &str| -> String {
            unwrapped(syn::parse_file(text).unwrap().items).iter().flat_map(|i| match i {
                Item::Impl(i) => i.items.iter().map(|i| match i { ImplItem::Fn(f) => f.sig.ident.to_string(), ImplItem::Macro(_) => "macro".into(), _ => "?".into() }).collect::<Vec<_>>(),
                Item::Trait(i) => i.items.iter().map(|i| match i { TraitItem::Fn(f) => f.sig.ident.to_string(), TraitItem::Macro(_) => "macro".into(), _ => "?".into() }).collect(),
                _ => Vec::new(),
            }).collect::<Vec<_>>().join(" ")
        };
        assert_eq!(inner("impl A { cfg_net! { #![x] pub fn a() {} cfg_io! { fn b(&self) {} } } fn c() {} }"), "a b c");
        assert_eq!(inner("trait A { cfg_net! { fn a(); } }"), "a");
        assert_eq!(inner("impl A { getters! { size: u32 } make!(a, b); }"), "macro macro"); // only the macro knows
    }

    // the same way the compiler does it. a.rs is named with #[path], so its own files are next to it
    #[test]
    fn follows_the_mod_lines() {
        let root = std::env::temp_dir().join(format!("strata-mods-{}", std::process::id()));
        let write = |path: &str, text: &str| { let file = root.join(path); std::fs::create_dir_all(file.parent().unwrap()).unwrap(); std::fs::write(file, text).unwrap(); };
        write("Cargo.toml", "[package]\nname = \"mods\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[workspace]\n");
        write("src/main.rs", "#[path = \"x/a.rs\"] mod a;\nmod c;\n#[cfg(windows)] mod gone;\nmacro_rules! m { () => { mod files; } }\nm!();\nfn main() {}\nmod in_here { mod deep; #[path = \"other.rs\"] mod named; }");
        write("src/x/a.rs", "mod b;");
        for (path, text) in [("src/x/b.rs", ""), ("src/x/a/b.rs", "wrong"), ("src/c.rs", "mod d;"), ("src/c/d.rs", ""), ("src/files.rs", ""), ("src/in_here/deep.rs", ""), ("src/in_here/other.rs", ""), ("src/nobody.rs", "")] { write(path, text); }
        let root_now = real(&root).unwrap();
        let (mut shelf, mut found) = (Shelf::default(), Project::default());
        follow(&root_now, &root_now.join("src/main.rs"), Way { parent: None, open: true, side: false, door: true, about: String::new() }, &mut shelf, &mut found);
        let paths: Vec<&str> = found.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["src/main.rs", "src/x/a.rs", "src/x/b.rs", "src/c.rs", "src/c/d.rs", "src/files.rs", "src/in_here/deep.rs", "src/in_here/other.rs"]);
        // with cargo, if there is one: the same project again is the same setup, and another edition isn't
        if places::program("cargo").is_some() {
            let now = find(&root_now, &mut shelf).unwrap();
            assert_eq!(now.left, ["src/nobody.rs", "src/x/a/b.rs"]);
            assert_eq!(find(&root_now, &mut shelf).unwrap().setup, now.setup);
            write("Cargo.toml", "[package]\nname = \"mods\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n");
            assert_ne!(find(&root_now, &mut shelf).unwrap().setup, now.setup);
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
