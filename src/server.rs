use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use crate::changes;
use crate::links::Reader;
use crate::map;
use crate::notes::Notes;

const PORT: u16 = 7171;
const LOOK: Duration = Duration::from_millis(200); // how often we look for saved files
const MANY: usize = 1000; // files
const WAIT: Duration = Duration::from_secs(20);

// what can open a file at a line, first one found
const EDITORS: [(&str, &str); 7] = [
    ("code", "code -g {file}:{line}"), ("codium", "codium -g {file}:{line}"), ("zed", "zed {file}:{line}"), ("zeditor", "zeditor {file}:{line}"),
    ("rustrover", "rustrover --line {line} {file}"), ("subl", "subl {file}:{line}"), ("kate", "kate -l {line} {file}"),
];

// what the page asks for
#[derive(Default)]
struct Now {
    version: u64, // goes up when anything below changes
    map: Arc<String>,
    files: HashSet<String>, // the ones on the map: nothing else can be asked for
    problem: String, // empty: the map is up to date
    reading: bool,
    size: usize, // how many files, more or less
}

#[derive(Default)]
struct Shared {
    root: PathBuf,
    editor: Option<String>,
    now: Mutex<Now>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Now> { self.now.lock().unwrap_or_else(|broken| broken.into_inner()) }

    fn set(&self, change: impl FnOnce(&mut Now)) {
        let mut now = self.lock();
        change(&mut now);
        now.version += 1;
        self.changed.notify_all();
    }
}

pub fn run(root: PathBuf, open: bool, editor: Option<String>, mut reader: Reader) -> Result<(), String> {
    // only this computer can reach it
    let listener = (PORT..PORT + 20).find_map(|port| TcpListener::bind(("127.0.0.1", port)).ok())
        .ok_or("no free port")?;
    let address = format!("http://{}", listener.local_addr().map_err(|e| e.to_string())?);
    println!("the map is at {address}\nit follows every save. Ctrl+C stops it");

    let editor = editor.or_else(|| EDITORS.iter().find(|(name, _)| installed(name)).map(|(_, command)| command.to_string()));
    let shared = Arc::new(Shared { root, editor, ..Default::default() });
    let watcher = shared.clone();
    thread::spawn(move || watch(&watcher.root, &watcher, &mut reader));

    if open {
        // no browser to open? The address is printed
        let _ = Command::new("xdg-open").arg(&address).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    }
    for stream in listener.incoming().flatten() {
        let shared = shared.clone();
        thread::spawn(move || { let _ = answer(stream, &shared); }); // it hung up: nothing to do
    }
    Ok(())
}

// reads the project again after every save
fn watch(root: &Path, shared: &Shared, reader: &mut Reader) {
    let mut last = None;
    loop {
        let (seen, files) = fingerprint(root);
        if last != Some(seen) {
            shared.set(|now| { now.reading = true; now.size = files; });
            if last.is_none() && files > MANY { println!("{files} files: this can take minutes, and a lot of memory. One part of it is faster"); }
            let start = Instant::now();
            let built = map::build(root, reader).and_then(|map| Ok((map.json()?, map.paths())));
            shared.set(|now| {
                now.reading = false;
                match built {
                    Ok((json, files)) => {
                        println!("read in {:.1} s", start.elapsed().as_secs_f32());
                        now.map = Arc::new(json);
                        now.files = files;
                        now.problem.clear();
                    }
                    // keep showing the last good one
                    Err(problem) => {
                        eprintln!("{problem}");
                        now.problem = problem;
                    }
                }
            });
            last = Some(seen);
        }
        thread::sleep(LOOK);
    }
}

// different when a file was saved, added or removed, or something was committed
fn fingerprint(root: &Path) -> (u64, usize) {
    let mut hash = DefaultHasher::new();
    let mut files = 0;
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path.is_dir() {
                if name != "target" && !name.starts_with('.') && !path.is_symlink() { folders.push(path); }
            } else if name.ends_with(".rs") || name == "Cargo.toml" {
                stamp(&path, &mut hash);
                files += 1;
            }
        }
    }
    stamp(&root.join(".git/logs/HEAD"), &mut hash);
    stamp(&Notes::file(root), &mut hash);
    (hash.finish(), files)
}

fn stamp(path: &Path, hash: &mut DefaultHasher) {
    path.hash(hash);
    if let Ok(about) = path.metadata() { (about.len(), about.modified().ok()).hash(hash); }
}

fn answer(mut stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    stream.set_read_timeout(Some(WAIT))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let (mut host, mut ours) = (String::new(), false);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() { break }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("host") { host = value.trim().to_string(); }
            // another page can send us something, but a browser won't let it add this
            if name.eq_ignore_ascii_case("x-strata") { ours = true; }
        }
    }
    // a page from the internet can't read your code through its own address
    if !host.starts_with("127.0.0.1:") && !host.starts_with("localhost:") {
        return send(&mut stream, "403 Forbidden", "text/plain", b"");
    }

    let path = first.split_whitespace().nth(1).unwrap_or("/");
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let page: (&str, &str) = match path {
        "/" => ("text/html", include_str!("../web/index.html")),
        "/style.css" => ("text/css", include_str!("../web/style.css")),
        "/steps.js" => ("text/javascript", include_str!("../web/steps.js")),
        "/graph.js" => ("text/javascript", include_str!("../web/graph.js")),
        "/code.js" => ("text/javascript", include_str!("../web/code.js")),
        "/layout.js" => ("text/javascript", include_str!("../web/layout.js")),
        "/view.js" => ("text/javascript", include_str!("../web/view.js")),
        "/pins.js" => ("text/javascript", include_str!("../web/pins.js")),
        "/tour.js" => ("text/javascript", include_str!("../web/tour.js")),
        "/panel.js" => ("text/javascript", include_str!("../web/panel.js")),
        "/main.js" => ("text/javascript", include_str!("../web/main.js")),
        "/map.json" => {
            let map = shared.lock().map.clone();
            return send(&mut stream, "200 OK", "application/json", map.as_bytes());
        }
        // the commits that wrote some lines
        "/story" if ours => {
            let Some((file, [first, last])) = place(query, shared) else { return send(&mut stream, "400 Bad Request", "text/plain", b"") };
            let story = serde_json::json!(changes::story(&shared.root, &file, first, last)).to_string();
            return send(&mut stream, "200 OK", "application/json", story.as_bytes());
        }
        "/open" if ours => {
            let Some((file, [line, _])) = place(query, shared) else { return send(&mut stream, "400 Bad Request", "text/plain", b"") };
            let said = open_editor(shared, &file, line).err().unwrap_or_default();
            return send(&mut stream, "200 OK", "text/plain", said.as_bytes());
        }
        // answers when something is newer than what the page has
        "/news" => {
            let have = query.strip_prefix("have=").and_then(|n| n.parse().ok()).unwrap_or(0);
            let now = shared.lock();
            let (now, _) = shared.changed.wait_timeout_while(now, WAIT, |now| now.version == have)
                .unwrap_or_else(|broken| broken.into_inner());
            let news = serde_json::json!({
                "run": std::process::id(), "version": now.version, "ready": !now.map.is_empty(), "problem": now.problem, "reading": now.reading, "size": now.size, "many": now.size > MANY,
            }).to_string();
            drop(now);
            return send(&mut stream, "200 OK", "application/json", news.as_bytes());
        }
        _ => return send(&mut stream, "404 Not Found", "text/plain", b"not here"),
    };
    send(&mut stream, "200 OK", page.0, page.1.as_bytes())
}

// ?src/main.rs&12&20 -> a file of the map, and two numbers
fn place(query: &str, shared: &Shared) -> Option<(String, [usize; 2])> {
    let mut parts = query.split('&');
    let file = parts.next()?;
    let file = shared.lock().files.iter().find(|f| in_address(f) == file)?.clone();
    Some((file, [parts.next()?.parse().ok()?, parts.next()?.parse().ok()?]))
}

// like encodeURIComponent on the page
fn in_address(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

// Err: what to tell the user
fn open_editor(shared: &Shared, file: &str, line: usize) -> Result<(), String> {
    let command = shared.editor.as_ref().ok_or("No editor found. Start Strata with --editor \"code -g {file}:{line}\"")?;
    let full = shared.root.join(file).display().to_string();
    // no shell in between, so a strange file name is only a strange file name
    let mut words = command.split_whitespace().map(|w| w.replace("{file}", &full).replace("{line}", &line.to_string()));
    let program = words.next().ok_or("--editor is empty")?;
    let mut started = Command::new(&program).args(words).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        .map_err(|e| format!("Can't start {program}: {e}"))?;
    thread::spawn(move || started.wait());
    Ok(())
}

fn installed(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|all| std::env::split_paths(&all).any(|folder| folder.join(program).is_file()))
}

fn send(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(body)
}
