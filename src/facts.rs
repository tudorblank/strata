use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use proc_macro2::{Delimiter, LineColumn, Spacing, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Expr, Item, Lit, Meta};

use crate::outline::{self, at, At, Open, Piece};
use crate::uses::Uses;
use crate::{calls, files, given, when};

// Everything one text says by itself, without knowing the other files. It's worked out once for each text, and it's plain data:
// what the parser made is thrown away, and with it the memory it never gives back

pub struct Facts {
    pub text: String,
    pub pieces: Vec<Piece>,
    pub moves: given::Moves,
    pub uses: Uses,
    pub calls: HashMap<At, At>,
    pub whens: Vec<when::Place>,
    pub mods: Vec<Mod>,
    pub shares: Vec<Share>,
    pub about: Vec<Words>, // what it says about itself
    pub frame: Option<Frame>, // None: we can't tell
}

// a `mod` line: it leads to another file
#[derive(Debug, PartialEq)]
pub struct Mod {
    pub name: String,
    pub inside: Vec<String>, // mod a { mod b; }: a
    pub path: Option<String>, // #[path = "other.rs"]
    pub open: bool, // pub mod
    pub maybe: bool, // a macro writes it, so we don't know where it ends up
    pub about: Vec<Words>,
}

// what's given to others at the top of a file, in order
pub enum Share { Use { from: At, to: At, public: bool, stars: Vec<String> }, Mod(String) }

// a comment that describes something, or the file it's in: #![doc = include_str!("../README.md")]
#[derive(Debug, PartialEq)]
pub enum Words { Here(String), File(String) }

// All of a file, without what's inside its functions. The same frame? Then nothing in another file can lead anywhere else now
pub struct Frame { hash: u64, places: Vec<(u32, u32)> }

impl Facts {
    // Err: the line from 1, and why
    pub fn read(text: String) -> Result<Self, (usize, String)> {
        let code = files::parse(&text).map_err(|e| {
            let why = e.to_string();
            (e.span().start().line, if why == "cannot parse string into token stream" { "a bracket or a quote is missing".into() } else { why })
        })?;
        let lines: Vec<&str> = text.lines().collect();
        let mut mods = Vec::new();
        find_mods(&code.items, &[], &mut mods);
        Ok(Self {
            pieces: outline::read(&code, &text), moves: given::read(&code, &text), uses: Uses::read(&code, &text), calls: calls::read(&code, &text), whens: when::read(&code, &text),
            shares: shares(&code.items, &lines), about: words(&code.attrs), frame: Frame::read(&code, &text, &lines), mods, text,
        })
    }
}

fn find_mods(items: &[Item], inside: &[String], out: &mut Vec<Mod>) {
    for item in items {
        // a macro that writes `mod` lines: we don't know where it's used, but it's nearly always here
        if let Item::Macro(one) = item && one.ident.is_some() {
            let words: Vec<String> = one.mac.tokens.clone().into_iter().flat_map(flat).collect();
            for part in words.windows(3).filter(|w| w[0] == "mod" && w[2] == ";") {
                out.push(Mod { name: bare(&part[1]), inside: inside.to_vec(), path: None, open: true, maybe: true, about: Vec::new() });
            }
        }
        let Item::Mod(module) = item else { continue };
        let name = bare(&module.ident.to_string());
        if let Some((_, inner)) = &module.content {
            find_mods(inner, &[inside, &[name]].concat(), out);
            continue;
        }
        let path = module.attrs.iter().find_map(|a| match &a.meta {
            Meta::NameValue(pair) if pair.path.is_ident("path") => match &pair.value { Expr::Lit(value) => match &value.lit { Lit::Str(path) => Some(path.value()), _ => None }, _ => None },
            _ => None,
        });
        out.push(Mod { name, inside: inside.to_vec(), path, open: !matches!(module.vis, syn::Visibility::Inherited), maybe: false, about: words(&module.attrs) });
    }
}

fn bare(name: &str) -> String { name.trim_start_matches("r#").to_string() }

fn flat(token: TokenTree) -> Vec<String> {
    match token {
        TokenTree::Group(group) => group.stream().into_iter().flat_map(flat).collect(),
        other => vec![other.to_string()],
    }
}

fn shares(items: &[Item], lines: &[&str]) -> Vec<Share> {
    let public = |vis: &syn::Visibility| matches!(vis, syn::Visibility::Public(_));
    items.iter().filter_map(|item| match item {
        Item::Use(one) if outline::open(&one.vis) == Open::Yes => {
            let mut all = Vec::new();
            stars(&one.tree, None, &mut all);
            Some(Share::Use { from: at(one.span().start(), lines), to: at(one.span().end(), lines), public: public(&one.vis), stars: all })
        }
        Item::Mod(one) if public(&one.vis) && one.content.is_none() => Some(Share::Mod(bare(&one.ident.to_string()))),
        _ => None,
    }).collect()
}

// pub use shapes::*
fn stars(tree: &syn::UseTree, last: Option<String>, out: &mut Vec<String>) {
    match tree {
        syn::UseTree::Path(p) => stars(&p.tree, Some(p.ident.to_string()), out),
        syn::UseTree::Group(g) => for one in &g.items { stars(one, last.clone(), out); },
        syn::UseTree::Glob(_) => out.extend(last),
        _ => {}
    }
}

// the comments that describe something: //! and ///
fn words(attrs: &[Attribute]) -> Vec<Words> {
    attrs.iter().filter_map(|attr| {
        let Meta::NameValue(pair) = &attr.meta else { return None };
        if !pair.path.is_ident("doc") { return None }
        match &pair.value {
            Expr::Lit(value) => if let Lit::Str(line) = &value.lit { Some(Words::Here(line.value())) } else { None },
            Expr::Macro(one) if one.mac.path.is_ident("include_str") => one.mac.parse_body::<syn::LitStr>().ok().map(|name| Words::File(name.value())),
            _ => None,
        }
    }).collect()
}

// --- the frame

// these leave the inside of a function where it is. Any other one could make something out of it
const PLAIN: [&str; 28] = ["allow", "expect", "warn", "deny", "forbid", "cfg", "doc", "inline", "cold", "must_use", "deprecated", "test", "ignore", "should_panic", "track_caller", "no_mangle", "target_feature",
    "derive", "repr", "non_exhaustive", "automatically_derived", "rustfmt", "clippy", "main", "instrument", "async_trait", "bench", "unsafe"];

impl Frame {
    fn read(code: &syn::File, text: &str, lines: &[&str]) -> Option<Self> {
        let mut loose = Loose { found: Vec::new(), closed: 0 };
        loose.visit_file(code);
        loose.found.sort();
        let mut it = Walk { loose: &loose.found, hash: DefaultHasher::new(), places: Vec::new() };
        it.go(text.parse().ok()?);
        // letters -> bytes
        let places = it.places.iter().map(|&p| at(p, lines)).map(|(line, byte)| (line as u32, byte as u32)).collect();
        Some(Self { hash: it.hash.finish(), places })
    }

    // where every place of the old one is now. None: it isn't the same frame
    pub fn moved(&self, now: &Self) -> Option<HashMap<At, At>> {
        if self.hash != now.hash || self.places.len() != now.places.len() { return None }
        let wide = |&(line, byte): &(u32, u32)| (line as usize, byte as usize);
        Some(self.places.iter().map(wide).zip(now.places.iter().map(wide)).collect())
    }
}

type Spot = (usize, usize);
fn spot(place: LineColumn) -> Spot { (place.line, place.column) }

// The insides of functions that nobody else can see. Not those where another item is made, and not of a `const fn`: that one can
// say how long a list is, and so which type it has
struct Loose { found: Vec<(Spot, Spot)>, closed: usize }

impl Loose {
    fn body(&mut self, attrs: &[Attribute], sig: &syn::Signature, block: &syn::Block) {
        if self.closed > 0 || sig.constness.is_some() || !plain(attrs) { return }
        let mut items = Items(false);
        items.visit_block(block);
        if !items.0 { self.found.push((spot(block.brace_token.span.open().start()), spot(block.brace_token.span.close().start()))); }
    }
    fn around(&mut self, attrs: &[Attribute], go: impl FnOnce(&mut Self)) {
        let closed = usize::from(!plain(attrs));
        self.closed += closed;
        go(self);
        self.closed -= closed;
    }
}

fn plain(attrs: &[Attribute]) -> bool {
    attrs.iter().all(|a| {
        let is = |name: &syn::Ident| PLAIN.iter().any(|p| name == p);
        // #[tokio::main] and #[rustfmt::skip]
        a.path().segments.last().is_some_and(|s| is(&s.ident)) || a.path().segments.first().is_some_and(|s| is(&s.ident)) || matches!(&a.meta, Meta::List(l) if l.path.is_ident("cfg_attr"))
    })
}

impl<'ast> Visit<'ast> for Loose {
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) { self.body(&f.attrs, &f.sig, &f.block); }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) { self.body(&f.attrs, &f.sig, &f.block); }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) { if let Some(block) = &f.default { self.body(&f.attrs, &f.sig, block); } }
    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) { self.around(&i.attrs, |it| visit::visit_item_impl(it, i)); }
    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) { self.around(&i.attrs, |it| visit::visit_item_trait(it, i)); }
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) { self.around(&i.attrs, |it| visit::visit_item_mod(it, i)); }
}

struct Items(bool);
impl<'ast> Visit<'ast> for Items { fn visit_item(&mut self, _: &'ast Item) { self.0 = true; } }

struct Walk<'a> { loose: &'a [(Spot, Spot)], hash: DefaultHasher, places: Vec<LineColumn> }

impl Walk<'_> {
    fn go(&mut self, words: TokenStream) {
        let mut words = words.into_iter().peekable();
        while let Some(word) = words.next() {
            // a comment that describes something is `#[doc = ".."]` here. No name depends on it
            if let TokenTree::Punct(p) = &word && p.as_char() == '#' {
                let mut ahead = words.clone();
                let skip = match ahead.next() { Some(TokenTree::Punct(p)) if p.as_char() == '!' => { let next = ahead.next(); next.filter(describes).map(|_| 2) } next => next.filter(describes).map(|_| 1) };
                if let Some(skip) = skip { for _ in 0..skip { words.next(); } continue }
            }
            self.places.push(word.span().start());
            match word {
                TokenTree::Group(group) => {
                    (group.delimiter() as u8).hash(&mut self.hash);
                    let from = spot(group.span_open().start());
                    let body = group.delimiter() == Delimiter::Brace && self.loose.binary_search_by(|l| l.0.cmp(&from)).is_ok();
                    if !body { self.go(group.stream()); }
                    0xFFu8.hash(&mut self.hash);
                }
                TokenTree::Punct(p) => (p.as_char(), p.spacing() == Spacing::Joint).hash(&mut self.hash),
                other => other.to_string().hash(&mut self.hash),
            }
        }
    }
}
fn describes(word: &TokenTree) -> bool { matches!(word, TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket && matches!(g.stream().into_iter().next(), Some(TokenTree::Ident(i)) if i == "doc")) }

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(text: &str) -> Frame { Facts::read(text.into()).ok().and_then(|f| f.frame).unwrap() }
    fn same(a: &str, b: &str) -> bool { frame(a).moved(&frame(b)).is_some() }

    #[test]
    fn whats_inside_a_function_is_loose() {
        assert!(same("fn a() { 1; }\nstruct B;", "// new\nfn a() {\n  2 + 2;\n}\nstruct B;"));
        assert!(same("impl A { #[inline] fn a(&self) { b() } }", "impl A { #[inline] fn a(&self) {} }"));
        assert!(same("/// old\nfn a() {}", "/// new\n/// words\nfn a() {}"));
        assert!(same("cfg_net! { fn a() { 1; } }", "cfg_net! { fn a() { 2; } }"));
        assert!(same("#[tokio::test] async fn a() { 1; }", "#[tokio::test] async fn a() {}"));
        for (a, b) in [
            ("fn a() {}", "fn a(b: u8) {}"), ("fn a() {}", "fn b() {}"), ("struct A;", "struct A; struct B;"), ("use a::b;", "use a::c;"),
            ("fn a() { struct B; impl C for B {} }", "fn a() { struct B; }"), // others can see that impl
            ("const fn a() -> usize { 1 }", "const fn a() -> usize { 2 }"),
            ("#[makes_things] fn a() { 1 }", "#[makes_things] fn a() { 2 }"), ("#[makes_things] impl A { fn a() { 1 } }", "#[makes_things] impl A { fn a() { 2 } }"),
            ("const A: u8 = 1;", "const A: u8 = 2;"), ("macro_rules! a { () => { 1 } }", "macro_rules! a { () => { 2 } }"), ("cfg_net! { fn a() {} }", "cfg_rt! { fn a() {} }"),
        ] { assert!(!same(a, b), "{a} | {b}"); }
    }

    #[test]
    fn knows_where_everything_went() {
        let moved = frame("fn a() { 1; }\nstruct Bă; struct C;").moved(&frame("fn a() {\n  1;\n  2;\n}\n\n struct Bă; struct C;")).unwrap();
        assert_eq!(moved.get(&(1, 7)), Some(&(5, 8))); // Bă
        assert_eq!(moved.get(&(1, 19)), Some(&(5, 20))); // C, in bytes
        assert_eq!(moved.get(&(0, 9)), None); // the 1 is loose
    }

    #[test]
    fn finds_the_other_files() {
        let facts = Facts::read("//! Sells\npub mod a;\nmod b { #[path = \"x/c.rs\"] mod c; }\nmacro_rules! m { () => { mod files; } }\npub use a::*;".into()).ok().unwrap();
        let said: Vec<String> = facts.mods.iter().map(|m| format!("{} {:?} {:?} {} {}", m.name, m.inside, m.path, m.open, m.maybe)).collect();
        assert_eq!(said, ["a [] None true false", "c [\"b\"] Some(\"x/c.rs\") false false", "files [] None true true"]);
        assert_eq!(facts.about, [Words::Here(" Sells".into())]);
        assert!(matches!(&facts.shares[..], [Share::Mod(a), Share::Use { public: true, stars, .. }] if a == "a" && *stars == ["a"]));
    }
}
