use std::cell::OnceCell;

use indexmap::IndexSet;

use crate::code::{colorize, Part};
use crate::data::{Kind, Map};
use crate::graph::Graph;

// one version of the project: the map, who leads to what, and what takes a while to work out
pub struct World {
    pub map: Map,
    pub graph: Graph,
    parts: Vec<OnceCell<Vec<Vec<Part>>>>,
    about: Vec<OnceCell<About>>,
}

// what you see of a function that's too far away for its code
pub struct About { pub args: Vec<String>, pub gives: String, pub says: String, pub calls: String, pub shape: Vec<(usize, usize)> }

impl World {
    pub fn new(map: Map) -> Self {
        Self { graph: Graph::new(&map), parts: map.tiles.iter().map(|_| OnceCell::new()).collect(), about: map.tiles.iter().map(|_| OnceCell::new()).collect(), map }
    }

    // before the first one is read
    pub fn nothing() -> Self {
        Self::new(Map { name: "Strata".into(), ..Map::default() })
    }

    pub fn parts(&self, tile: usize) -> &[Vec<Part>] { self.parts[tile].get_or_init(|| colorize(&self.map.tiles[tile], &self.map)) }

    pub fn about(&self, id: usize) -> &About {
        self.about[id].get_or_init(|| {
            let tile = &self.map.tiles[id];
            let calls: IndexSet<&str> = tile.calls().into_iter().filter(|(_, l)| l.to != id && l.by == crate::data::By::Call).map(|(_, l)| self.map.tiles[l.to].name.as_str()).collect();
            let says = tile.sentence();
            About {
                args: if tile.kind == Kind::Fn { args_of(&tile.signature) } else { Vec::new() },
                gives: if tile.gives.is_empty() { String::new() } else { format!(" → {}", tile.gives) },
                says: if says.starts_with('→') { String::new() } else { says },
                calls: calls.into_iter().collect::<Vec<_>>().join(", "),
                shape: tile.code.iter().map(|l| (l.chars().take_while(|c| c.is_whitespace()).count(), l.trim().chars().count())).collect(),
            }
        })
    }
}

// "(&mut self, a: Vec<(u8, u8)>, b: &mut B) -> C": what's between the first ( and its ), without self
fn args_of(signature: &str) -> Vec<String> {
    let (mut args, mut one, mut deep) = (Vec::new(), String::new(), 0);
    let start = signature.find('(').map_or(0, |at| at + 1);
    for c in signature[start..].chars() {
        if c == ')' && deep == 0 { break }
        if "([{<".contains(c) { deep += 1; }
        if ")]}>".contains(c) { deep -= 1; }
        if c == ',' && deep == 0 { args.push(std::mem::take(&mut one)); } else { one.push(c); }
    }
    args.push(one);
    let own = |a: &str| {
        let a = a.strip_prefix('&').unwrap_or(a);
        let a = if a.starts_with('\'') { a.split_once(' ').map_or(a, |(_, rest)| rest) } else { a };
        a.strip_prefix("mut ").unwrap_or(a) == "self"
    };
    args.iter().map(|a| a.trim().to_string()).filter(|a| !a.is_empty() && !own(a)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn splits_what_it_takes() {
        assert_eq!(super::args_of("(&'a mut self, a: Vec<(u8, u8)>, b: &mut B) -> C"), ["a: Vec<(u8, u8)>", "b: &mut B"]);
        assert!(super::args_of("()").is_empty() && super::args_of("").is_empty() && super::args_of("(mut self)").is_empty());
    }
}
