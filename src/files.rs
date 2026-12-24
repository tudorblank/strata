use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use proc_macro2::TokenTree;
use serde_json::Value;
use syn::{Attribute, Expr, Item, Lit, MacroDelimiter, Meta};

// one file of the project, read and understood
pub struct File {
    pub path: String, // from the project's folder
    pub text: String,
    pub code: syn::File,
    pub parent: Option<String>, // the file with its `mod` line
    pub open: bool, // and that says `pub mod`
    pub folder: String, // on the map: "shop", or "egui/style" when there are several packages
    pub short: String, // and its name in there
    pub inside: String, // from where its package's code starts: "shop/cart.rs"
    pub about: String, // what it says about itself
}

#[derive(Default)]
pub struct Project {
    pub files: Vec<File>,
    pub about: String, // what the project is, says Cargo.toml
    pub abouts: BTreeMap<String, String>, // folder -> what its code or Cargo.toml says about it
    pub broken: Vec<(String, String)>, // file, and why we can't read it
    pub left: Vec<String>, // files next to the others that no `mod` leads to
    pub next: Vec<(String, String)>, // packages it uses outside this folder, and the folder that has both
}

// one Cargo.toml
struct Package {
    folder: String, // from the project's folder, "" is the project itself
    name: String,
    about: String,
    starts: Vec<PathBuf>, // main.rs, lib.rs, every example and test
    code: Vec<PathBuf>, // the folders its library and programs start in
    program: bool, // has a main.rs
}

// every file, found the way the compiler does it: from main.rs or lib.rs, following each `mod`.
// So a file nobody mentions isn't on the map
pub fn find(root: &Path) -> Result<Project, String> {
    let mut it = Project::default();
    let packages = packages(root, &mut it.next)?;
    for start in packages.iter().flat_map(|p| &p.starts) { follow(root, start, None, true, String::new(), &mut it)?; }
    if it.files.is_empty() {
        return Err(it.broken.first().map_or("there's no Rust code here".into(), |(_, why)| why.clone()));
    }
    it.files.sort_by(|a, b| a.path.cmp(&b.path));

    it.about = packages.iter().find(|p| p.folder.is_empty()).map(|p| p.about.clone()).unwrap_or_default();
    let labels = labels(&packages, &it.files);
    for file in &mut it.files {
        let Some(at) = home(&packages, &file.path) else { continue };
        let (package, full) = (&packages[at], root.join(&file.path));
        // from src/. Not in there, like tests/a.rs? Then from its package
        let inside = package.code.iter().filter_map(|c| full.strip_prefix(c).ok()).max_by_key(|p| p.components().count());
        let out = inside.is_none();
        let inside = inside.or_else(|| full.strip_prefix(root.join(&package.folder)).ok()).map_or(file.path.clone(), |p| p.to_string_lossy().into_owned());
        (file.folder, file.short) = split(&inside, &labels[at], packages.len() > 1);
        file.inside = if out { file.path.clone() } else { inside };
        // what a folder is for is in its mod.rs, or in shop.rs next to shop/
        let (name, last) = file.inside.split_once('/').unwrap_or((file.inside.trim_end_matches(".rs"), "mod.rs"));
        if out || last != "mod.rs" { continue }
        let root_file = matches!(file.inside.as_str(), "lib.rs" | "main.rs");
        let folder = if root_file { labels[at].clone() } else { split(&format!("{name}/mod.rs"), &labels[at], packages.len() > 1).0 };
        if !file.about.is_empty() { it.abouts.entry(folder).or_insert_with(|| file.about.clone()); }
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
fn packages(root: &Path, next: &mut Vec<(String, String)>) -> Result<Vec<Package>, String> {
    let run = Command::new("cargo").args(["metadata", "--no-deps", "--offline", "--format-version", "1"]).current_dir(root).output()
        .map_err(|e| format!("can't start cargo: {e}"))?;
    if !run.status.success() {
        let said = String::from_utf8_lossy(&run.stderr);
        return Err(format!("Cargo.toml: {}", said.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")));
    }
    let about: Value = serde_json::from_slice(&run.stdout).map_err(|e| format!("can't understand cargo: {e}"))?;
    let list = |value: &Value, name: &str| value[name].as_array().cloned().unwrap_or_default();
    let mut found = Vec::new();
    for package in list(&about, "packages") {
        // one of a bigger project, next to the folder we look at
        let Some(folder) = package["manifest_path"].as_str().and_then(|p| Path::new(p).parent()?.strip_prefix(root).ok()) else { continue };
        let mut it = Package {
            folder: folder.to_string_lossy().into_owned(), name: package["name"].as_str().unwrap_or_default().into(),
            about: sentence(package["description"].as_str().unwrap_or_default()), starts: Vec::new(), code: Vec::new(), program: false,
        };
        for used in list(&package, "dependencies") {
            let Some(there) = used["path"].as_str().map(Path::new).filter(|p| !p.starts_with(root)) else { continue };
            let Some(both) = root.ancestors().find(|a| there.starts_with(a) && a.join("Cargo.toml").is_file()) else { continue };
            let one = (used["name"].as_str().unwrap_or_default().to_string(), both.to_string_lossy().into_owned());
            if !next.contains(&one) { next.push(one); }
        }
        for target in list(&package, "targets") {
            let Some(start) = target["src_path"].as_str().map(PathBuf::from) else { continue };
            let side = list(&target, "kind").iter().any(|k| matches!(k.as_str(), Some("example" | "test" | "bench" | "custom-build")));
            if let Some(folder) = start.parent().filter(|_| !side) {
                it.program |= start.ends_with("main.rs");
                it.code.push(folder.to_path_buf());
            }
            it.starts.push(start);
        }
        // src/bin/ is in src/
        let all = it.code.clone();
        it.code.retain(|c| !all.iter().any(|other| other != c && c.starts_with(other)));
        found.push(it);
    }
    Ok(found)
}

fn follow(root: &Path, full: &Path, parent: Option<&str>, open: bool, about: String, it: &mut Project) -> Result<(), String> {
    // a link to a file somewhere else in the project: it's the same file
    let real = full.canonicalize().ok().filter(|p| p.starts_with(root));
    let full = real.as_deref().unwrap_or(full);
    let Some(path) = full.strip_prefix(root).ok().and_then(|p| p.to_str()).map(String::from) else { return Ok(()) };
    if it.files.iter().any(|f| f.path == path) || it.broken.iter().any(|(p, _)| *p == path) { return Ok(()) }
    let text = std::fs::read_to_string(full).map_err(|e| format!("can't read {path}: {e}"))?;
    let mut code = match syn::parse_file(&text) {
        Ok(code) => code,
        Err(e) => {
            let why = format!("{path}, line {}: {e}", e.span().start().line);
            it.broken.push((path, why));
            return Ok(());
        }
    };
    code.items = unwrapped(code.items);

    let here = full.parent().unwrap_or(root);
    // the modules of a.rs are in a/, those of main.rs and mod.rs are next to it
    let inside = if parent.is_none() || full.ends_with("mod.rs") { here.to_path_buf() } else { full.with_extension("") };
    let mut next = Vec::new();
    modules(&code.items, here, &inside, &mut next);
    let own = says(&code.attrs);
    let about = if own.is_empty() { about } else { own };
    it.files.push(File { path: path.clone(), text, code, parent: parent.map(String::from), open, folder: String::new(), short: String::new(), inside: String::new(), about });
    for (file, open, about) in next { follow(root, &file, Some(&path), open, about, it)?; }
    Ok(())
}

// cfg_net! { pub mod tcp; fn a() {} } only says when the code counts. What's in it is code like any other
fn unwrapped(items: Vec<Item>) -> Vec<Item> {
    let mut out = Vec::new();
    for mut item in items {
        if let Item::Macro(one) = &item && one.ident.is_none() && matches!(one.mac.delimiter, MacroDelimiter::Brace(_)) {
            let inner = syn::parse2::<syn::File>(one.mac.tokens.clone()).map(|f| f.items).unwrap_or_default();
            if !inner.is_empty() && !inner.iter().any(|i| matches!(i, Item::Verbatim(_))) { out.extend(unwrapped(inner)); continue }
        }
        if let Item::Mod(module) = &mut item && let Some((_, inner)) = &mut module.content { *inner = unwrapped(std::mem::take(inner)); }
        out.push(item);
    }
    out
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
            } else if name.ends_with(".rs") && let Some(path) = path.strip_prefix(root).ok().and_then(|p| p.to_str()) && !known.contains(path) {
                left.push(path.to_string());
            }
        }
    }
    left.sort();
    left
}

// the first sentence of the comments that describe something: //! and ///
fn says(attrs: &[Attribute]) -> String {
    let mut text = String::new();
    for attr in attrs {
        let Meta::NameValue(pair) = &attr.meta else { continue };
        let Expr::Lit(value) = &pair.value else { continue };
        if let (true, Lit::Str(line)) = (pair.path.is_ident("doc"), &value.lit) { text.push_str(&line.value()); text.push('\n'); }
    }
    sentence(&text)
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

fn modules(items: &[Item], here: &Path, inside: &Path, out: &mut Vec<(PathBuf, bool, String)>) {
    for item in items {
        // a macro that writes `mod` lines: we don't know where it's used, but it's nearly always here
        if let Item::Macro(one) = item && one.ident.is_some() {
            let words: Vec<String> = one.mac.tokens.clone().into_iter().flat_map(flat).collect();
            for part in words.windows(3).filter(|w| w[0] == "mod" && w[2] == ";") {
                out.extend(spot(inside, &part[1], None).or_else(|| spot(here, &part[1], None)).map(|p| (p, true, String::new())));
            }
        }
        let Item::Mod(module) = item else { continue };
        let name = module.ident.to_string();
        let name = name.trim_start_matches("r#");
        if let Some((_, inner)) = &module.content {
            modules(inner, &inside.join(name), &inside.join(name), out);
            continue;
        }
        // #[path = "other.rs"]
        let told = module.attrs.iter().find_map(|a| match &a.meta {
            Meta::NameValue(pair) if pair.path.is_ident("path") => match &pair.value {
                Expr::Lit(value) => match &value.lit { Lit::Str(path) => Some(here.join(path.value())), _ => None },
                _ => None,
            },
            _ => None,
        });
        let open = !matches!(module.vis, syn::Visibility::Inherited);
        out.extend(spot(inside, name, told).map(|p| (p, open, says(&module.attrs))));
    }
}

// not there: it's for another system, and switched off here
fn spot(inside: &Path, name: &str, told: Option<PathBuf>) -> Option<PathBuf> {
    let places = [told.unwrap_or_else(|| inside.join(format!("{name}.rs"))), inside.join(name).join("mod.rs")];
    places.into_iter().find(|p| p.is_file())
}

fn flat(token: TokenTree) -> Vec<String> {
    match token {
        TokenTree::Group(group) => group.stream().into_iter().flat_map(flat).collect(),
        other => vec![other.to_string()],
    }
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
        let mut found = Vec::new();
        modules(&syn::parse_file("macro_rules! m { () => { mod files; } }").unwrap().items, Path::new("src"), Path::new("src"), &mut found);
        assert_eq!(found.len(), 1);
    }
}
