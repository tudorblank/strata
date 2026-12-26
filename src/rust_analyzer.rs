use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::places::{self, address};

const SILENT: Duration = Duration::from_secs(180); // longer than this without a word: it's stuck
const TRIES: usize = 60;
const PAUSE: Duration = Duration::from_millis(80); // before we ask again

pub type Stop = Arc<AtomicBool>; // true: nobody wants to know anymore

// rust-analyzer, kept open: then it only has to look at what's new. It speaks the same language as with an editor.
// It needs 1 to 3 GB for each project, so whoever has it closes it when nobody looks at that project
pub struct RustAnalyzer {
    process: Child,
    input: ChildStdin,
    output: Receiver<Value>,
    root: PathBuf,
    stop: Stop,
    asked: u64,
    texts: HashMap<String, (u64, u64)>, // what it has of each file: which version, and a number made from its text
    pub words: Vec<String>, // what the kinds of names are called
    pub mutable: u32,       // the bit of "this can change something"
    pub comment: u32,       // and of "this is in a comment"
}

impl RustAnalyzer {
    pub fn start(root: &Path, work: &Path, lock: &Path, careful: bool, stop: Stop) -> Result<Self, String> {
        let program = program();
        // Cargo writes Cargo.lock when it isn't there, or when you just wrote a new library in Cargo.toml. Not in your project: in a copy
        let copy = work.join("Cargo.lock");
        if std::fs::copy(lock, &copy).is_err() { let _ = std::fs::remove_file(&copy); }
        let mut process = Command::new(&program)
            .current_dir(root)
            .env("PATH", places::path()) // it starts cargo itself
            .env("CARGO_TARGET_DIR", work.join("target")) // never in the way of the project's own build
            .env("CARGO_RESOLVER_LOCKFILE_PATH", &copy)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("can't start {}: {e}. Install rust-analyzer", program.display()))?;
        let (Some(input), Some(output)) = (process.stdin.take(), process.stdout.take()) else {
            let _ = process.kill();
            return Err("can't talk to rust-analyzer".into());
        };
        let (send, receive) = channel();
        thread::spawn(move || listen(BufReader::new(output), &send));

        let mut it = Self {
            process, input, output: receive, root: root.to_path_buf(), stop, asked: 0, texts: HashMap::new(),
            words: Vec::new(), mutable: 0, comment: 0,
        };
        let hello = it.ask("initialize", vec![json!({
            "processId": null,
            "rootUri": address(root),
            "capabilities": {
                "general": { "positionEncodings": ["utf-8"] }, // columns in bytes, like the rest of Strata
                "experimental": { "serverStatusNotification": true },
                "textDocument": { "diagnostic": {} }, // it only looks for mistakes when we ask
            },
            "initializationOptions": options(careful),
        })])?;
        let can = &hello[0]["capabilities"];
        if can["positionEncoding"] != "utf-8" { return Err("this rust-analyzer is too old".into()) }
        let list = |name: &str| -> Vec<String> {
            let names = can["semanticTokensProvider"]["legend"][name].as_array();
            names.into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect()
        };
        let bit = |name: &str| list("tokenModifiers").iter().position(|m| m == name).map_or(0, |bit| 1 << bit);
        (it.mutable, it.comment) = (bit("mutable"), bit("documentation"));
        it.words = list("tokenTypes");
        it.tell("initialized", json!({}))?;
        it.wait_until_ready()?;
        Ok(it)
    }

    fn wait_until_ready(&mut self) -> Result<(), String> {
        loop {
            let said = hear(&self.output, &self.stop)?;
            if said["method"] != "experimental/serverStatus" || said["params"]["quiescent"] != true { continue }
            if said["params"]["health"] == "error" {
                return Err(format!("rust-analyzer: {}", said["params"]["message"].as_str().unwrap_or("something is wrong")));
            }
            return Ok(());
        }
    }

    // The files exactly as we read them. It only hears about what's different
    pub fn show<'a>(&mut self, files: impl Iterator<Item = (&'a str, &'a str)>) -> Result<(), String> {
        let mut gone: Vec<String> = self.texts.keys().cloned().collect();
        gone.sort();
        for (path, text) in files {
            if let Ok(at) = gone.binary_search_by(|g| g.as_str().cmp(path)) { gone.remove(at); }
            let mut hash = DefaultHasher::new();
            text.hash(&mut hash);
            let (hash, uri) = (hash.finish(), address(&self.root.join(path)));
            match self.texts.get(path) {
                Some(&(_, has)) if has == hash => continue,
                Some(&(version, _)) => {
                    self.tell("textDocument/didChange", json!({ "textDocument": { "uri": uri, "version": version + 1 }, "contentChanges": [{ "text": text }] }))?;
                    self.texts.insert(path.to_string(), (version + 1, hash));
                }
                None => {
                    self.tell("textDocument/didOpen", json!({ "textDocument": { "uri": uri, "languageId": "rust", "version": 1, "text": text } }))?;
                    self.texts.insert(path.to_string(), (1, hash));
                }
            }
        }
        for path in gone { self.gone(&path)?; }
        Ok(())
    }

    // This file isn't there anymore. It finds that out by itself, but not at once: until then `mod shop;` could lead to the wrong one
    fn gone(&mut self, path: &str) -> Result<(), String> {
        self.texts.remove(path);
        let uri = address(&self.root.join(path));
        self.tell("textDocument/didClose", json!({ "textDocument": { "uri": uri } }))?;
        if self.root.join(path).exists() { return Ok(()) } // only nobody's file now
        self.tell("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": uri, "type": 3 }] }))?;
        for _ in 0..TRIES {
            if self.ask("textDocument/documentSymbol", vec![self.about(path, None)])?.iter().all(Value::is_null) { return Ok(()) }
            thread::sleep(PAUSE);
        }
        Err(format!("rust-analyzer still sees {path}"))
    }

    // What's switched off in these files, and why: the first line, the last one, and its words
    pub fn switched_off(&mut self, files: &[&str]) -> Result<Vec<Vec<(usize, usize, String)>>, String> {
        let said = self.ask("textDocument/diagnostic", files.iter().map(|f| self.about(f, None)).collect())?;
        Ok(said.iter().map(|about| about["items"].as_array().into_iter().flatten().filter(|d| d["code"] == "inactive_code" || d["code"] == "inactive-code").filter_map(|d| {
            let line = |at: &Value| at["line"].as_u64().map(|n| n as usize);
            let (first, end) = (line(&d["range"]["start"])?, &d["range"]["end"]);
            let last = line(end)?.saturating_sub(usize::from(end["character"] == 0)).max(first);
            Some((first, last, d["message"].as_str().unwrap_or_default().to_string()))
        }).collect()).collect())
    }

    // about one file, or one place in it
    pub fn about(&self, path: &str, place: Option<(usize, usize)>) -> Value {
        let file = json!({ "uri": address(&self.root.join(path)) });
        match place {
            Some((line, byte)) => json!({ "textDocument": file, "position": { "line": line, "character": byte } }),
            None => json!({ "textDocument": file }),
        }
    }

    // the path in the project, or None when it's in a library
    pub fn path(&self, uri: &str) -> Option<String> {
        places::within(&self.root, &places::from_address(uri)?)
    }

    // many questions at once, the answers in the same order. No answer: null
    pub fn ask(&mut self, what: &str, about: Vec<Value>) -> Result<Vec<Value>, String> {
        let mut answers = vec![Value::Null; about.len()];
        let mut open: Vec<usize> = (0..about.len()).collect();
        for _ in 0..TRIES {
            open = self.ask_once(what, &about, &open, &mut answers)?;
            if open.is_empty() { return Ok(answers) }
            thread::sleep(PAUSE); // it was still busy with a change
        }
        Err("rust-analyzer is too busy to answer".into())
    }

    // -> what has to be asked again
    fn ask_once(&mut self, what: &str, about: &[Value], open: &[usize], answers: &mut [Value]) -> Result<Vec<usize>, String> {
        let first = self.asked + 1;
        self.asked += open.len() as u64;
        let Self { input, output, process, stop, .. } = self;
        let mut again = Vec::new();
        thread::scope(|scope| {
            // on the side: it answers while we still ask
            scope.spawn(move || {
                for (id, &i) in (first..).zip(open) {
                    let message = json!({ "jsonrpc": "2.0", "id": id, "method": what, "params": about.get(i) });
                    if write(input, &message).is_err() { break }
                }
                let _ = input.flush();
            });
            let mut left = open.len();
            while left > 0 {
                let said = match hear(output, stop) {
                    Ok(said) => said,
                    Err(why) => { let _ = process.kill(); return Err(why) } // or the one that asks would wait forever
                };
                if said.get("method").is_some() { continue }
                let Some(&i) = said["id"].as_u64().and_then(|id| id.checked_sub(first)).and_then(|n| open.get(n as usize)) else { continue };
                left -= 1;
                match said["error"]["code"].as_i64() {
                    None => if let Some(place) = answers.get_mut(i) { *place = said["result"].clone(); },
                    Some(-32802..=-32800) => again.push(i), // the text changed under it
                    Some(_) => {}
                }
            }
            Ok(())
        })?;
        Ok(again)
    }

    fn tell(&mut self, what: &str, about: Value) -> Result<(), String> {
        write(&mut self.input, &json!({ "jsonrpc": "2.0", "method": what, "params": about }))
            .and_then(|_| self.input.flush()).map_err(|_| "rust-analyzer was closed".into())
    }
}

// build.rs and #[derive] are programs, and they run while it reads
// cfgs: without it, it thinks we're in miri, a program that looks for mistakes. Then normal code is switched off
fn options(careful: bool) -> Value {
    json!({ "checkOnSave": false, "cargo": { "buildScripts": { "enable": !careful }, "cfgs": ["debug_assertions"] }, "procMacro": { "enable": !careful } })
}

// the next thing it says
fn hear(from: &Receiver<Value>, stop: &Stop) -> Result<Value, String> {
    let start = Instant::now();
    loop {
        if stop.load(Relaxed) { return Err("it was closed".into()) }
        match from.recv_timeout(Duration::from_millis(100)) {
            Ok(said) => return Ok(said),
            Err(RecvTimeoutError::Timeout) if start.elapsed() < SILENT => {}
            Err(_) => return Err("rust-analyzer stopped answering".into()),
        }
    }
}

impl Drop for RustAnalyzer {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn write(to: &mut ChildStdin, message: &Value) -> std::io::Result<()> {
    let text = message.to_string();
    write!(to, "Content-Length: {}\r\n\r\n{text}", text.len())
}

fn listen(mut from: BufReader<impl Read>, to: &Sender<Value>) {
    loop {
        let mut length = 0;
        loop {
            let mut line = String::new();
            if !from.read_line(&mut line).is_ok_and(|n| n > 0) { return }
            if line.trim().is_empty() { break }
            if let Some((name, value)) = line.split_once(':') && name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
        let mut text = Vec::new();
        if from.by_ref().take(length).read_to_end(&mut text).is_err() { return }
        let Ok(message) = serde_json::from_slice(&text) else { continue };
        if to.send(message).is_err() { return }
    }
}

// the one in strata/bin or next to this program, else the installed one
fn program() -> PathBuf {
    let name = format!("rust-analyzer{}", std::env::consts::EXE_SUFFIX);
    let next = std::env::current_exe().ok().and_then(|here| Some(here.parent()?.join(&name)));
    [Some(places::home().join("bin").join(&name)), next].into_iter().flatten().find(|p| p.is_file()).unwrap_or_else(|| name.into())
}
