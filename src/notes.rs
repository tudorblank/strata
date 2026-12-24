use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

// what the code can't say about itself, written by hand in strata/notes/<project>.txt:
//   gpu = Puts the pixels on screen
//   gpu/composer.rs = ...
//   Project::apply = ...
//   CanvasPanel::draw -> CanvasCallback::prepare = egui calls it later
//   never utils -> app = why not
//   tour: From the mouse to the screen
//   > Input::gate = Every event comes in here
#[derive(Default)]
pub struct Notes {
    pub texts: BTreeMap<String, String>,
    pub arrows: Vec<(String, String, String)>, // from, to, why
    pub rules: Vec<(String, String, String)>,  // this folder, may not use that one, why
    pub tours: Vec<(String, Vec<(String, String)>)>, // its name, then where to look and what to say
}

impl Notes {
    pub fn file(root: &Path) -> PathBuf {
        let name = root.file_name().unwrap_or_default().to_string_lossy();
        Path::new(env!("CARGO_MANIFEST_DIR")).join("notes").join(format!("{name}.txt"))
    }

    // no file: no notes
    pub fn read(root: &Path) -> Self { Self::parse(&std::fs::read_to_string(Self::file(root)).unwrap_or_default()) }

    fn parse(text: &str) -> Self {
        let mut notes = Self::default();
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            if let Some(name) = line.strip_prefix("tour:") {
                notes.tours.push((name.trim().into(), Vec::new()));
                continue;
            }
            let Some((what, words)) = line.split_once('=') else { continue };
            let (what, words) = (what.trim(), words.trim().to_string());
            if let Some(place) = what.strip_prefix('>') {
                if let Some((_, steps)) = notes.tours.last_mut() { steps.push((place.trim().into(), words)); }
                continue;
            }
            let arrow = what.split_once("->").map(|(from, to)| (from.trim(), to.trim()));
            match arrow {
                Some((from, to)) => match from.strip_prefix("never ") {
                    Some(from) => notes.rules.push((from.trim().into(), to.into(), words)),
                    None => notes.arrows.push((from.into(), to.into(), words)),
                },
                None => { notes.texts.insert(what.into(), words); }
            }
        }
        notes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_note() {
        let notes = Notes::parse("# no\ngpu = Draws\nA::b -> C::d = later\nnever utils -> * = plain\ntour: One\n> A::b = first, x = 1\n  > gpu = then\n");
        assert_eq!(notes.texts["gpu"], "Draws");
        assert_eq!(notes.arrows, [("A::b".into(), "C::d".into(), "later".into())]);
        assert_eq!(notes.rules, [("utils".into(), "*".into(), "plain".into())]);
        assert_eq!(notes.tours, [("One".into(), vec![("A::b".into(), "first, x = 1".into()), ("gpu".into(), "then".into())])]);
    }
}
