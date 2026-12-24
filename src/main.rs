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

const HELP: &str = "strata <project folder> [--no-open] [--print] [--editor \"code -g {file}:{line}\"]
  --no-open  don't open the browser
  --print    only print the folders and the arrows between them
  --editor   what opens a line of code. Without it, Strata looks for one you have";

fn main() -> ExitCode {
    let mut folder = None;
    let (mut open, mut print, mut editor) = (true, false, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-open" => open = false,
            "--print" => print = true,
            "--editor" => match args.next() {
                Some(command) => editor = Some(command),
                None => return fail(HELP),
            },
            _ if arg.starts_with('-') => return fail(HELP),
            _ => folder = Some(PathBuf::from(arg)),
        }
    }
    let Some(folder) = folder else { return fail(HELP) };
    let root = match folder.canonicalize() {
        Ok(root) if root.join("Cargo.toml").is_file() => root,
        _ => return fail(&format!("no Cargo.toml in {}", folder.display())),
    };

    let done = if print { map::build(&root, &mut Default::default()).map(|map| map.print()) } else { server::run(root, open, editor) };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => fail(&problem),
    }
}

fn fail(text: &str) -> ExitCode {
    eprintln!("{text}");
    ExitCode::FAILURE
}
