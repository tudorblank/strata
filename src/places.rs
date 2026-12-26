use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

// Files and folders are written differently on every system. In Strata a path of the project always has `/`, and only
// this file knows about the rest

// where Strata keeps its own things: notes/, memory/, bin/ and target/read/. The folder it was built in, or, when the
// program was copied to another computer, the place where programs keep things for you
pub fn home() -> PathBuf {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"));
    if built.join("Cargo.toml").is_file() { return built.to_path_buf() }
    let from = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let own = if cfg!(windows) { from("APPDATA") } else if cfg!(target_os = "macos") { from("HOME").map(|h| h.join("Library/Application Support")) } else { from("XDG_DATA_HOME").or_else(|| from("HOME").map(|h| h.join(".local/share"))) };
    own.unwrap_or_else(std::env::temp_dir).join("strata")
}

// writes a file of Strata's own. Next to it first, so it's never half a file
pub fn keep(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() { std::fs::create_dir_all(folder)?; }
    let mut new = file.as_os_str().to_owned();
    new.push(".new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, file)
}

// src/shop/cart.rs. None: it's not in this folder
pub fn within(root: &Path, path: &Path) -> Option<String> {
    let parts: Option<Vec<&str>> = path.strip_prefix(root).ok()?.iter().map(|part| part.to_str()).collect();
    Some(parts?.join("/"))
}

// the whole path, without links in it. Windows writes \\?\C:\shop then, and cargo writes C:\shop
pub fn real(path: &Path) -> std::io::Result<PathBuf> {
    let full = path.canonicalize()?;
    if !cfg!(windows) { return Ok(full) }
    let short = full.to_str().and_then(|p| p.strip_prefix(r"\\?\")).filter(|p| p.as_bytes().get(1) == Some(&b':'));
    Ok(short.map_or(full.clone(), PathBuf::from))
}

// file:///home/me/my%20shop or file:///C:/my%20shop
pub fn address(path: &Path) -> String {
    let text = path.as_os_str().as_encoded_bytes();
    let mut out = String::from(if cfg!(windows) { "file:///" } else { "file://" });
    for &byte in text {
        match byte {
            b'\\' if cfg!(windows) => out.push('/'),
            b':' if cfg!(windows) => out.push(':'),
            _ if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) => out.push(byte as char),
            _ => out += &format!("%{byte:02X}"),
        }
    }
    out
}

// and back
pub fn from_address(address: &str) -> Option<PathBuf> {
    let path = plain(address.strip_prefix("file://")?);
    Some(PathBuf::from(if cfg!(windows) { path.trim_start_matches('/') } else { &path }))
}

// %20 is a space
fn plain(address: &str) -> String {
    let mut out = Vec::new();
    let mut rest = address.as_bytes();
    while let [first, others @ ..] = rest {
        let code = others.get(..2).filter(|_| *first == b'%').and_then(|c| std::str::from_utf8(c).ok()).and_then(|c| u8::from_str_radix(c, 16).ok());
        out.push(code.unwrap_or(*first));
        rest = if code.is_some() { &others[2..] } else { others };
    }
    String::from_utf8_lossy(&out).into_owned()
}

// Where programs are. Started from a menu, a program often doesn't get what your terminal adds: cargo's own folder is one of those
pub fn path() -> OsString {
    let old = std::env::var_os("PATH").unwrap_or_default();
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let cargo = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| home.map(|h| h.join(".cargo"))).map(|c| c.join("bin"));
    let brew = ["/opt/homebrew/bin", "/usr/local/bin"].iter().filter(|_| cfg!(target_os = "macos")).map(PathBuf::from);
    let mut all: Vec<PathBuf> = std::env::split_paths(&old).collect();
    for folder in cargo.into_iter().chain(brew) { if !all.contains(&folder) { all.push(folder); } }
    std::env::join_paths(all).unwrap_or(old)
}

// an installed program. On Windows it has an ending, and VS Code's is `code.cmd`
pub fn program(name: &str) -> Option<PathBuf> {
    let endings: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat", ""] } else { &[""] };
    std::env::split_paths(&path()).find_map(|folder| endings.iter().map(|e| folder.join(format!("{name}{e}"))).find(|p| p.is_file()))
}

// Cargo writes only here, and not in the project. `lock`: a copy of its Cargo.lock. Without that cargo makes one when it isn't there, or
// when you just wrote a new library in Cargo.toml
pub fn own_target(command: &mut Command, folder: &Path, lock: &Path) {
    command.env("CARGO_TARGET_DIR", folder).env("CARGO_BUILD_BUILD_DIR", folder).env("CARGO_RESOLVER_LOCKFILE_PATH", lock);
}

// Cargo starts other programs. This way they can all be stopped together. Windows does that by itself: cargo asks for it
pub fn own_group(_command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(_command, 0);
}
// only for something that began with `own_group`
pub fn end(process: &mut Child) {
    #[cfg(unix)]
    let _ = rustix::process::kill_process_group(rustix::process::Pid::from_child(process), rustix::process::Signal::KILL);
    let _ = process.kill();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_go_both_ways() {
        let path = Path::new(if cfg!(windows) { r"C:\my code\é+(1)%.rs" } else { "/home/me/my code/é+(1)%.rs" });
        let there = address(path);
        assert!(there.is_ascii() && !there.contains(' ') && there.starts_with("file:///"));
        assert_eq!(from_address(&there).as_deref(), Some(path));
        assert_eq!(plain("50%"), "50%");
        assert_eq!(from_address("https://a"), None);
    }

    #[test]
    fn paths_always_have_the_same_line() {
        let root = Path::new("shop");
        assert_eq!(within(root, &root.join("src").join("cart.rs")).as_deref(), Some("src/cart.rs"));
        assert_eq!(within(root, root).as_deref(), Some(""));
        assert_eq!(within(root, Path::new("other/a.rs")), None);
    }

    // on Windows the letter of a disk can be written small, and what rust-analyzer says still has to fit
    #[cfg(windows)]
    #[test]
    fn disks_have_letters() {
        assert_eq!(from_address("file:///c%3A/shop/src/a.rs").and_then(|p| within(Path::new(r"C:\shop"), &p)).as_deref(), Some("src/a.rs"));
        assert!(!real(Path::new(".")).unwrap().to_str().unwrap().starts_with(r"\\?\"));
    }
}
