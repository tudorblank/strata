use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::files::File;
use crate::outline::At;
use crate::rust_analyzer::RustAnalyzer;

// one name in the code, and where it's defined in the project. Lines and columns from 0
pub struct Link {
    pub line: usize,
    pub from: usize, // bytes
    pub to: usize,
    pub targets: Vec<Target>, // `Self { zoom }` means two things: the variable and the member
    pub call: bool,
}

#[derive(Clone, PartialEq)]
pub struct Target {
    pub file: String,
    pub at: At,
}

// what rust-analyzer says about one file
#[derive(Default)]
pub struct Links {
    pub list: Vec<Link>,
    pub changing: HashSet<At>, // names that can change something: methods with `&mut self`, `mut` variables
    pub off: bool, // not for this system: #[cfg(target_os = "macos")] mod mac;
}

const NAMES: [&str; 12] = ["property", "method", "function", "struct", "enum", "enumMember", "union", "interface", "typeAlias", "const", "static", "macro"];
const OPERATORS: [&str; 24] = ["+", "-", "*", "/", "%", "^", "&", "|", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=", "==", "!=", "<", ">", "<=", ">="];

// asks where every name leads. Keeps rust-analyzer for the next time
#[derive(Default)]
pub struct Reader { running: Option<(RustAnalyzer, u64)> }

impl Reader {
    pub fn read(&mut self, root: &Path, files: &[File]) -> Result<HashMap<String, Links>, String> {
        // another Cargo.toml: another project, as far as rust-analyzer knows
        let setup = setup(root);
        let (mut it, setup) = match self.running.take() {
            Some((it, same)) if same == setup => (it, setup),
            _ => (RustAnalyzer::start(root, &work_folder(root)?)?, setup),
        };
        let links = read(&mut it, files)?; // failed? Then it isn't kept, and the next save starts a new one
        self.running = Some((it, setup));
        Ok(links)
    }
}

fn read(it: &mut RustAnalyzer, files: &[File]) -> Result<HashMap<String, Links>, String> {
    it.update(files.iter().map(|f| (f.path.as_str(), f.text.as_str())))?;
    let tokens = it.ask("textDocument/semanticTokens/full", files.iter().map(|f| it.about(&f.path, None)).collect())?;

    let mut found = HashMap::new();
    let (mut places, mut questions) = (Vec::new(), Vec::new());
    let (mut unknown, mut known) = (HashMap::new(), HashMap::new()); // file -> how many names
    for (file, tokens) in files.iter().zip(&tokens) {
        let links: &mut Links = found.entry(file.path.clone()).or_default();
        let lines: Vec<&str> = file.text.lines().collect();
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
            let operator = OPERATORS.contains(&text);
            if word == "unresolvedReference" { *unknown.entry(file.path.as_str()).or_insert(0) += 1; }
            if !operator && !NAMES.contains(&word) { continue }
            questions.push(it.about(&file.path, Some((line, from))));
            places.push((file.path.clone(), line, from, to, operator || word == "method" || word == "function"));
        }
    }

    let answers = it.ask("textDocument/definition", questions)?;
    for ((path, line, from, to, call), answer) in places.into_iter().zip(&answers) {
        let mut targets: Vec<Target> = Vec::new();
        if answer.as_array().is_some_and(|a| !a.is_empty()) { *known.entry(path.clone()).or_insert(0) += 1; }
        for place in answer.as_array().into_iter().flatten() {
            let Some(file) = place["uri"].as_str().and_then(|uri| it.path(uri)) else { continue }; // a library
            let start = &place["range"]["start"];
            let number = |v: &Value| v.as_u64().map(|n| n as usize);
            let (Some(l), Some(byte)) = (number(&start["line"]), number(&start["character"])) else { continue };
            let target = Target { file, at: (l, byte) };
            let itself = target.file == path && target.at == (line, from); // where it's defined
            if !itself && !targets.contains(&target) { targets.push(target); }
        }
        if targets.is_empty() { continue }
        if let Some(links) = found.get_mut(&path) { links.list.push(Link { line, from, to, targets, call }); }
    }
    for (file, times) in unknown {
        if let Some(links) = found.get_mut(file) { links.off = times > known.get(file).copied().unwrap_or(0); }
    }
    Ok(found)
}

// different when a dependency was added, or a crate
fn setup(root: &Path) -> u64 {
    let mut hash = DefaultHasher::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        std::fs::read(folder.join("Cargo.toml")).ok().hash(&mut hash);
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let skip = name == "target" || name == "src" || name.to_string_lossy().starts_with('.');
            if !skip && entry.file_type().is_ok_and(|t| t.is_dir()) { folders.push(entry.path()); }
        }
    }
    hash.finish()
}

fn work_folder(root: &Path) -> Result<PathBuf, String> {
    // two projects can have the same name
    let mut hash = DefaultHasher::new();
    root.hash(&mut hash);
    let name = format!("{}-{:x}", root.file_name().unwrap_or_default().display(), hash.finish());
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/read").join(name);
    std::fs::create_dir_all(&folder).map_err(|e| format!("can't make {}: {e}", folder.display()))?;
    Ok(folder)
}
