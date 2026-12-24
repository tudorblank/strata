use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

const SILENT: Duration = Duration::from_secs(180); // longer than this without a word: it's stuck
const TRIES: usize = 8;

// rust-analyzer, kept running. What it worked out stays in its memory, so after a save it only
// looks again at what's different. It speaks the same language as with an editor
pub struct RustAnalyzer {
    process: Child,
    input: ChildStdin,
    output: Receiver<Value>,
    root: PathBuf,
    asked: u64,
    known: HashMap<String, String>, // path -> the text it has
    edits: u64,
    pub words: Vec<String>, // what the kinds of names are called
    pub mutable: u32,       // the bit of "this can change something"
    pub comment: u32,       // and of "this is in a comment"
}

impl RustAnalyzer {
    pub fn start(root: &Path, work: &Path, careful: bool) -> Result<Self, String> {
        let program = program();
        let mut process = Command::new(&program)
            .current_dir(root)
            .env("CARGO_TARGET_DIR", work.join("target")) // never in the way of the project's own build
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
            process, input, output: receive, root: root.to_path_buf(), asked: 0,
            known: HashMap::new(), edits: 0, words: Vec::new(), mutable: 0, comment: 0,
        };
        let hello = it.ask("initialize", vec![json!({
            "processId": null,
            "rootUri": address(root),
            "capabilities": {
                "general": { "positionEncodings": ["utf-8"] }, // columns in bytes, like the rest of Strata
                "experimental": { "serverStatusNotification": true },
            },
            // build.rs and #[derive] are programs, and they run while it reads
            "initializationOptions": { "checkOnSave": false, "cargo": { "buildScripts": { "enable": !careful } }, "procMacro": { "enable": !careful } },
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
            let said = self.output.recv_timeout(SILENT).map_err(|_| "rust-analyzer stopped answering")?;
            if said["method"] != "experimental/serverStatus" || said["params"]["quiescent"] != true { continue }
            if said["params"]["health"] == "error" {
                return Err(format!("rust-analyzer: {}", said["params"]["message"].as_str().unwrap_or("something is wrong")));
            }
            return Ok(());
        }
    }

    // gives it the files as they are now. True: something was different
    pub fn update<'a>(&mut self, files: impl Iterator<Item = (&'a str, &'a str)>) -> Result<(), String> {
        let mut gone = std::mem::take(&mut self.known);
        for (path, text) in files {
            self.edits += 1;
            let uri = address(&self.root.join(path));
            match gone.remove(path) {
                None => self.tell("textDocument/didOpen", json!({ "textDocument": { "uri": uri, "languageId": "rust", "version": self.edits, "text": text } }))?,
                Some(old) if old != text => self.tell("textDocument/didChange", json!({ "textDocument": { "uri": uri, "version": self.edits }, "contentChanges": [{ "text": text }] }))?,
                Some(_) => {}
            }
            self.known.insert(path.to_string(), text.to_string());
        }
        for path in gone.keys() {
            self.tell("textDocument/didClose", json!({ "textDocument": { "uri": address(&self.root.join(path)) } }))?;
        }
        Ok(())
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
        let full = PathBuf::from(plain(uri.strip_prefix("file://")?));
        full.strip_prefix(&self.root).ok()?.to_str().map(String::from)
    }

    // many questions at once, the answers in the same order. No answer: null
    pub fn ask(&mut self, what: &str, about: Vec<Value>) -> Result<Vec<Value>, String> {
        let mut answers = vec![Value::Null; about.len()];
        let mut open: Vec<usize> = (0..about.len()).collect();
        for _ in 0..TRIES {
            open = self.ask_once(what, &about, &open, &mut answers)?;
            if open.is_empty() { break }
            thread::sleep(Duration::from_millis(80)); // it was still busy with a change
        }
        Ok(answers)
    }

    // -> what has to be asked again
    fn ask_once(&mut self, what: &str, about: &[Value], open: &[usize], answers: &mut [Value]) -> Result<Vec<usize>, String> {
        let first = self.asked + 1;
        self.asked += open.len() as u64;
        let Self { input, output, process, .. } = self;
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
                let Ok(said) = output.recv_timeout(SILENT) else {
                    let _ = process.kill(); // or the one that asks would wait forever
                    return Err("rust-analyzer stopped answering".to_string());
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

// the one in strata/bin, else the installed one
fn program() -> PathBuf {
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("bin/rust-analyzer");
    if ours.is_file() { ours } else { "rust-analyzer".into() }
}

fn address(path: &Path) -> String {
    let mut out = String::from("file://");
    for &byte in path.as_os_str().as_encoded_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-_.~".contains(&byte) { out.push(byte as char) } else { out += &format!("%{byte:02X}") }
    }
    out
}

// the other way: %20 is a space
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_go_both_ways() {
        let path = "/home/me/my code/é+(1)%.rs";
        let there = address(Path::new(path));
        assert!(there.is_ascii() && !there.contains(' '));
        assert_eq!(plain(there.strip_prefix("file://").unwrap()), path);
        assert_eq!(plain("50%"), "50%");
    }
}
