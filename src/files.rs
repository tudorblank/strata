use std::path::{Path, PathBuf};
use std::process::Command;

use syn::{Expr, Item, Lit, Meta};

// one file of the project, read and understood
pub struct File {
    pub path: String, // from the project's folder
    pub text: String,
    pub code: syn::File,
    pub parent: Option<String>, // the file with its `mod` line
    pub open: bool, // and that says `pub mod`
}

// every file, found the way the compiler does it: from main.rs or lib.rs, following each `mod`.
// So a file nobody mentions isn't on the map
pub fn find(root: &Path) -> Result<Vec<File>, String> {
    let mut found = Vec::new();
    for start in starts(root)? { follow(root, &start, None, true, &mut found)?; }
    found.sort_by(|a: &File, b: &File| a.path.cmp(&b.path));
    Ok(found)
}

// cargo knows where each program and library of the project begins
fn starts(root: &Path) -> Result<Vec<PathBuf>, String> {
    let run = Command::new("cargo").args(["metadata", "--no-deps", "--offline", "--format-version", "1"]).current_dir(root).output()
        .map_err(|e| format!("can't start cargo: {e}"))?;
    if !run.status.success() {
        let said = String::from_utf8_lossy(&run.stderr);
        return Err(format!("Cargo.toml: {}", said.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")));
    }
    let about: serde_json::Value = serde_json::from_slice(&run.stdout).map_err(|e| format!("can't understand cargo: {e}"))?;
    let list = |value: &serde_json::Value, name: &str| value[name].as_array().cloned().unwrap_or_default();
    Ok(list(&about, "packages").iter().flat_map(|package| list(package, "targets"))
        .filter_map(|target| target["src_path"].as_str().map(PathBuf::from)).collect())
}

fn follow(root: &Path, full: &Path, parent: Option<&str>, open: bool, found: &mut Vec<File>) -> Result<(), String> {
    let Some(path) = full.strip_prefix(root).ok().and_then(|p| p.to_str()).map(String::from) else { return Ok(()) };
    if found.iter().any(|f| f.path == path) { return Ok(()) }
    let text = std::fs::read_to_string(full).map_err(|e| format!("can't read {path}: {e}"))?;
    let code = syn::parse_file(&text).map_err(|e| format!("{path}, line {}: {e}", e.span().start().line))?;

    let here = full.parent().unwrap_or(root);
    // the modules of a.rs are in a/, those of main.rs and mod.rs are next to it
    let inside = if parent.is_none() || full.ends_with("mod.rs") { here.to_path_buf() } else { full.with_extension("") };
    let mut next = Vec::new();
    modules(&code.items, here, &inside, &mut next);
    found.push(File { path: path.clone(), text, code, parent: parent.map(String::from), open });
    for (file, open) in next { follow(root, &file, Some(&path), open, found)?; }
    Ok(())
}

fn modules(items: &[Item], here: &Path, inside: &Path, out: &mut Vec<(PathBuf, bool)>) {
    for item in items {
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
        let places = [told.unwrap_or_else(|| inside.join(format!("{name}.rs"))), inside.join(name).join("mod.rs")];
        // not there: it's for another system, and switched off here
        let open = !matches!(module.vis, syn::Visibility::Inherited);
        out.extend(places.into_iter().find(|p| p.is_file()).map(|p| (p, open)));
    }
}
