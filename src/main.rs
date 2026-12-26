mod app;
mod ask;
mod calls;
mod changes;
#[cfg(feature = "check")]
mod check;
mod code;
mod compare;
mod compiler;
mod data;
mod desk;
mod doc;
mod facts;
mod fails;
mod files;
mod fonts;
mod given;
mod gpu;
mod graph;
mod holds;
mod intro;
mod layout;
mod links;
mod looked;
mod map;
mod marks;
mod notes;
mod order;
mod outline;
mod paint;
mod panel;
mod places;
mod problems;
mod reader;
mod rust_analyzer;
mod shelf;
mod small;
mod sticky;
mod strip;
mod ui;
mod uses;
mod view;
mod when;
mod window;
mod world;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const HELP: &str = "strata [project folders] [--print] [--careful] [--editor \"code -g {file}:{line}\"]
  Without a folder it opens a window where you can choose one
  --print    only print the folders and the arrows between them
  --careful  don't run the project's build.rs and macros. What they write isn't on the map then
  --editor   what opens a line of code. Without it, Strata looks for one you have";

fn main() -> ExitCode {
    let (mut folders, mut print, mut editor) = (Vec::new(), false, None);
    let mut careful = false;
    #[cfg(feature = "check")]
    let mut checking = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--print") => print = true,
            Some("--careful") => careful = true,
            Some("--editor") => match args.next().and_then(|a| a.into_string().ok()) { Some(command) => editor = Some(command), None => return fail(HELP) },
            #[cfg(feature = "check")]
            Some("--check") => checking = true,
            Some(other) if other.starts_with('-') => return fail(HELP),
            _ => folders.push(PathBuf::from(arg)),
        }
    }
    #[cfg(feature = "check")]
    if checking { return match check::run(&folders, careful) { Ok(()) => ExitCode::SUCCESS, Err(why) => fail(&why) } }
    let done = if print {
        desk::project(folders.first().map_or(Path::new("."), PathBuf::as_path)).and_then(|root| map::build(&root, &mut Default::default(), &mut links::Reader::new(careful, Default::default()))).map(|(map, _)| map::print(&map))
    } else { window::run(&folders, editor, careful) };
    match done { Ok(()) => ExitCode::SUCCESS, Err(problem) => fail(&problem) }
}

fn fail(text: &str) -> ExitCode {
    eprintln!("{text}");
    ExitCode::FAILURE
}
