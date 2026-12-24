mod changes;
mod fails;
mod files;
mod holds;
mod links;
mod map;
mod notes;
mod outline;
mod rust_analyzer;
mod server;
mod uses;

use std::path::PathBuf;
use std::process::ExitCode;

const HELP: &str = "strata [project folder] [--no-open] [--print] [--careful] [--editor \"code -g {file}:{line}\"]
  --no-open  don't open the browser
  --print    only print the folders and the arrows between them
  --careful  don't run the project's build.rs and macros. What they write isn't on the map then
  --editor   what opens a line of code. Without it, Strata looks for one you have";

fn main() -> ExitCode {
    let mut folder = None;
    let (mut open, mut print, mut editor) = (true, false, None);
    let mut reader = links::Reader::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-open" => open = false,
            "--print" => print = true,
            "--careful" => reader.careful = true,
            "--editor" => match args.next() {
                Some(command) => editor = Some(command),
                None => return fail(HELP),
            },
            _ if arg.starts_with('-') => return fail(HELP),
            _ if folder.is_some() => return fail(HELP),
            _ => folder = Some(PathBuf::from(arg)),
        }
    }
    // somewhere inside a project is fine too, like with cargo
    let folder = folder.unwrap_or_else(|| ".".into());
    let full = folder.canonicalize().unwrap_or_default();
    let Some(root) = full.ancestors().find(|f| f.join("Cargo.toml").is_file()).map(PathBuf::from) else {
        return fail(&format!("no Cargo.toml in {} or above it\n\n{HELP}", folder.display()));
    };

    let done = if print { map::build(&root, &mut reader).map(|map| map.print()) } else { server::run(root, open, editor, reader) };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => fail(&problem),
    }
}

fn fail(text: &str) -> ExitCode {
    eprintln!("{text}");
    ExitCode::FAILURE
}
