use proc_macro2::LineColumn;
use syn::spanned::Spanned;
use syn::{Attribute, Fields, GenericArgument, Ident, ImplItem, Item, PathArguments, TraitItem, Type, Visibility};

use crate::data::Kind;
use crate::fails::{Fails, Place};
use crate::holds::{held, signature, Held, Signature};

// a place in a file: line and byte, both from 0
pub type At = (usize, usize);

// one piece of code: a function, a struct, a constant... Lines count from 0
#[derive(Clone, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub name: String,
    pub at: At, // its name
    pub owner: Option<String>, // the type it belongs to
    pub block: Option<String>, // "impl Animal for Dog"
    pub of_trait: Option<At>, // where that trait's name is written
    pub of_type: Option<At>, // where the type's name is written, in `impl App`
    pub first: usize,
    pub last: usize,
    pub test: bool,
    pub open: Open,
    pub signature: Signature, // of a function
    pub fails: Vec<Place>,
    pub derives: Vec<String>, // Clone, Copy...
    pub members: Vec<Member>, // of a struct, an enum, a union or a trait
}

// who may use it, as it's written
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Open {
    No = 0,
    Near = 1, // pub(super)
    Yes = 2,  // pub, pub(crate)
}

pub fn open(vis: &Visibility) -> Open {
    match vis {
        Visibility::Public(_) => Open::Yes,
        Visibility::Restricted(r) if r.path.is_ident("crate") => Open::Yes,
        Visibility::Restricted(_) => Open::Near,
        Visibility::Inherited => Open::No,
    }
}

// what a type is made of: a field, a variant, a field of a variant, a function every type with this trait has
#[derive(Clone, Debug)]
pub struct Member {
    pub kind: Kind,
    pub name: String, // "0", "1"... when it has none
    pub ty: String,
    pub inside: Option<usize>, // the variant it belongs to
    pub open: Open,
    pub holds: Vec<Held>,
    pub takes: &'static str, // a function of a trait: &self, &mut self
    pub at: Option<At>, // its name
    pub from: At,
    pub to: At,
}

// what's in one file, in the order it's written. `use` and `mod` lines are left out
pub fn read(code: &syn::File, text: &str) -> Vec<Piece> {
    let lines: Vec<&str> = text.lines().collect();
    let mut pieces = Vec::new();
    items(&code.items, false, &lines, &mut pieces);
    pieces
}

fn items(list: &[Item], test: bool, lines: &[&str], out: &mut Vec<Piece>) {
    for item in list {
        let (kind, name) = match item {
            Item::Fn(i) => (Kind::Fn, &i.sig.ident),
            Item::Struct(i) => (Kind::Struct, &i.ident),
            Item::Enum(i) => (Kind::Enum, &i.ident),
            Item::Union(i) => (Kind::Union, &i.ident),
            Item::Trait(i) => (Kind::Trait, &i.ident),
            Item::Type(i) => (Kind::Type, &i.ident),
            Item::Const(i) => (Kind::Const, &i.ident),
            Item::Static(i) => (Kind::Static, &i.ident),
            Item::Macro(i) => {
                let Some(name) = i.ident.as_ref().or(i.mac.path.segments.last().map(|s| &s.ident)) else { continue };
                (Kind::Macro, name)
            }
            Item::Mod(i) => {
                if let Some((_, inner)) = &i.content { items(inner, test || is_test(&i.attrs), lines, out); }
                continue;
            }
            Item::Impl(i) => {
                implementation(i, test || is_test(&i.attrs), lines, out);
                continue;
            }
            _ => continue,
        };
        let test = test || is_test(attributes(item));
        let owner = kind.is_type().then(|| name.to_string());
        let mut one = piece(kind, name, owner, item, test, lines);
        one.members = members(item, lines);
        one.open = visibility(item);
        one.derives = derives(attributes(item));
        match item {
            Item::Fn(f) => { one.signature = signature(&f.sig); one.fails = Fails::read(&f.block, lines); }
            Item::Trait(t) => for inner in &t.items {
                if let TraitItem::Fn(f) = inner && let Some(body) = &f.default { one.fails.extend(Fails::read(body, lines)); }
            },
            _ => {}
        }
        out.push(one);
    }
}

fn implementation(i: &syn::ItemImpl, test: bool, lines: &[&str], out: &mut Vec<Piece>) {
    let name = type_name(&i.self_ty, &i.generics);
    let (owner, of_type) = (name.map(|n| n.to_string()), name.map(|n| at(n.span().start(), lines)));
    let of_trait = i.trait_.as_ref().and_then(|(_, path, _)| path.segments.last()).map(|s| at(s.ident.span().start(), lines));
    let (first, last) = range(i);

    // a tiny one stays whole: impl Unit for Meter { type Number = i32; }. And one with nothing in it, however long
    if last - first < 3 || i.items.is_empty() {
        let name = match &i.trait_ {
            Some((_, path, _)) => path.segments.last().map(|s| s.ident.clone()),
            None => None,
        };
        let name = name.unwrap_or_else(|| syn::Ident::new("impl", i.impl_token.span));
        // with one function in it, it's just that function
        let (kind, name) = match &i.items[..] {
            [ImplItem::Fn(only)] => (Kind::Fn, only.sig.ident.clone()),
            _ => (Kind::Impl, name),
        };
        let mut whole = piece(kind, &name, owner, i, test, lines);
        (whole.of_trait, whole.of_type) = (of_trait, of_type);
        if let [only @ ImplItem::Fn(_)] = &i.items[..] { about(&mut whole, only, lines); }
        out.push(whole);
        return;
    }

    let header = header(i, lines);
    for inner in &i.items {
        let (kind, name) = match inner {
            ImplItem::Fn(f) => (Kind::Fn, &f.sig.ident),
            ImplItem::Const(c) => (Kind::Const, &c.ident),
            ImplItem::Type(t) => (Kind::Type, &t.ident),
            ImplItem::Macro(m) => { // it can write anything
                let Some(name) = m.mac.path.segments.last() else { continue };
                (Kind::Macro, &name.ident)
            }
            _ => continue,
        };
        let mut one = piece(kind, name, owner.clone(), inner, test, lines);
        one.block = Some(header.clone());
        (one.of_trait, one.of_type) = (of_trait, of_type);
        about(&mut one, inner, lines);
        out.push(one);
    }
}

fn about(one: &mut Piece, item: &ImplItem, lines: &[&str]) {
    one.open = match item {
        ImplItem::Fn(f) => {
            one.signature = signature(&f.sig);
            one.fails = Fails::read(&f.block, lines);
            open(&f.vis)
        }
        ImplItem::Const(c) => open(&c.vis),
        _ => Open::No,
    };
}

fn piece(kind: Kind, name: &Ident, owner: Option<String>, item: &impl Spanned, test: bool, lines: &[&str]) -> Piece {
    let (mut first, last) = range(item);
    // the comment right above belongs to it
    while first > 0 && lines.get(first - 1).is_some_and(|l| l.trim_start().starts_with("//")) { first -= 1; }
    Piece { kind, name: name.to_string(), at: at(name.span().start(), lines), owner, block: None, of_trait: None, of_type: None, first, last, test, open: Open::No, signature: Signature::default(), fails: Vec::new(), derives: Vec::new(), members: Vec::new() }
}

fn members(item: &Item, lines: &[&str]) -> Vec<Member> {
    let mut out = Vec::new();
    match item {
        Item::Struct(i) => fields(&i.fields, None, lines, &mut out),
        Item::Union(i) => fields(&Fields::Named(i.fields.clone()), None, lines, &mut out),
        Item::Enum(i) => for variant in &i.variants {
            let place = out.len();
            out.push(member(Kind::Variant, Some(&variant.ident), String::new(), None, variant, lines));
            fields(&variant.fields, Some(place), lines, &mut out);
        },
        Item::Trait(i) => for inner in &i.items {
            let (kind, name) = match inner {
                TraitItem::Fn(f) => (Kind::Fn, &f.sig.ident),
                TraitItem::Const(c) => (Kind::Const, &c.ident),
                TraitItem::Type(t) => (Kind::Type, &t.ident),
                _ => continue,
            };
            let mut one = member(kind, Some(name), String::new(), None, inner, lines);
            if let TraitItem::Fn(f) = inner { one.takes = signature(&f.sig).takes; }
            out.push(one);
        },
        _ => {}
    }
    out
}

fn fields(list: &Fields, inside: Option<usize>, lines: &[&str], out: &mut Vec<Member>) {
    for (number, field) in list.iter().enumerate() {
        let ty = field.ty.span().source_text().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
        let mut one = member(Kind::Field, field.ident.as_ref(), ty, inside, field, lines);
        if field.ident.is_none() { one.name = number.to_string(); }
        one.open = open(&field.vis);
        one.holds = held(&field.ty, lines);
        out.push(one);
    }
}

fn member(kind: Kind, name: Option<&syn::Ident>, ty: String, inside: Option<usize>, item: &impl Spanned, lines: &[&str]) -> Member {
    let span = item.span();
    Member {
        kind, ty, inside, open: Open::No, holds: Vec::new(), takes: "",
        name: name.map(|n| n.to_string()).unwrap_or_default(),
        at: name.map(|n| at(n.span().start(), lines)),
        from: at(span.start(), lines),
        to: at(span.end(), lines),
    }
}

// syn counts lines from 1, and letters instead of bytes
pub fn at(place: LineColumn, lines: &[&str]) -> At {
    let line = place.line.saturating_sub(1);
    let text = lines.get(line).copied().unwrap_or_default();
    (line, text.char_indices().nth(place.column).map_or(text.len(), |(byte, _)| byte))
}

fn range(item: &impl Spanned) -> (usize, usize) {
    let span = item.span();
    (span.start().line.saturating_sub(1), span.end().line.saturating_sub(1))
}

// everything before the `{`
fn header(i: &syn::ItemImpl, lines: &[&str]) -> String {
    let from = i.impl_token.span.start().line.saturating_sub(1);
    let to = i.brace_token.span.open().start().line;
    let text = lines.get(from..to).unwrap_or_default().join(" ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    text.split('{').next().unwrap_or_default().trim().to_string()
}

// the type that gets it. `impl Sell for Arc<Shop>` is something a Shop can do: the Arc is only how you hold it
fn type_name<'a>(ty: &'a Type, own: &syn::Generics) -> Option<&'a Ident> {
    match ty {
        Type::Path(path) => {
            let last = path.path.segments.last()?;
            let PathArguments::AngleBracketed(list) = &last.arguments else { return Some(&last.ident) };
            if !["Arc", "Rc", "Box", "Pin"].iter().any(|name| last.ident == name) { return Some(&last.ident) }
            let inner = list.args.iter().find_map(|one| match one {
                GenericArgument::Type(ty @ (Type::Path(_) | Type::Reference(_))) => type_name(ty, own),
                _ => None,
            });
            inner.filter(|name| !own.type_params().any(|t| t.ident == **name)).or(Some(&last.ident)) // Box<T>: any type
        }
        Type::Reference(to) => type_name(&to.elem, own),
        Type::TraitObject(object) => object.bounds.iter().find_map(|bound| match bound {
            syn::TypeParamBound::Trait(t) => t.path.segments.last().map(|s| &s.ident),
            _ => None,
        }),
        _ => None,
    }
}

// #[test], #[bench] or #[cfg(test)]
fn is_test(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|a| {
        a.path().is_ident("test") || a.path().is_ident("bench")
            || (a.path().is_ident("cfg") && a.parse_args::<syn::Path>().is_ok_and(|p| p.is_ident("test")))
    })
}

// #[derive(Clone, Copy)]
fn derives(attributes: &[Attribute]) -> Vec<String> {
    let mut found = Vec::new();
    for a in attributes.iter().filter(|a| a.path().is_ident("derive")) {
        let _ = a.parse_nested_meta(|one| { // written strangely: the ones before it still count
            found.extend(one.path.segments.last().map(|s| s.ident.to_string()));
            Ok(())
        });
    }
    found
}

fn visibility(item: &Item) -> Open {
    match item {
        Item::Fn(i) => open(&i.vis),
        Item::Struct(i) => open(&i.vis),
        Item::Enum(i) => open(&i.vis),
        Item::Union(i) => open(&i.vis),
        Item::Trait(i) => open(&i.vis),
        Item::Type(i) => open(&i.vis),
        Item::Const(i) => open(&i.vis),
        Item::Static(i) => open(&i.vis),
        _ => Open::No,
    }
}

fn attributes(item: &Item) -> &[Attribute] {
    match item {
        Item::Fn(i) => &i.attrs,
        Item::Struct(i) => &i.attrs,
        Item::Enum(i) => &i.attrs,
        Item::Trait(i) => &i.attrs,
        Item::Type(i) => &i.attrs,
        Item::Const(i) => &i.attrs,
        Item::Static(i) => &i.attrs,
        Item::Macro(i) => &i.attrs,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Vec<Piece> { super::read(&syn::parse_file(text).unwrap(), text) }

    const CODE: &str = "\
use std::fmt;

// how far it went
// and which way
#[derive(Clone)]
pub struct Step { by: i32 }

impl Mark for Step { type Out = i32; }

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, \"{}\", self.by)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn works() {}
}
";

    #[test]
    fn finds_every_piece() {
        let found = read(CODE);
        let short: Vec<_> = found.iter().map(|p| (p.kind, p.name.as_str(), p.first, p.last, p.test)).collect();
        assert_eq!(short, [
            (Kind::Struct, "Step", 2, 5, false), // with its comment
            (Kind::Impl, "Mark", 7, 7, false),
            (Kind::Fn, "fmt", 10, 12, false),
            (Kind::Fn, "works", 17, 18, true),
        ]);
        assert_eq!(found[2].block.as_deref(), Some("impl fmt::Display for Step"));
        assert_eq!(found[2].owner.as_deref(), Some("Step"));
    }

    #[test]
    fn knows_whose_it_is() {
        let owner = |code: &str| read(code)[0].owner.clone().unwrap_or_default();
        for (code, name) in [("impl A for B { fn a() {} }", "B"), ("impl A for Arc<B> { fn a() {} }", "B"), ("impl A for Pin<&mut x::B<u8>> { fn a() {} }", "B"), ("impl A for &B { fn a() {} }", "B"),
            ("impl<T: A> A for Box<T> { fn a() {} }", "Box"), ("impl A for Vec<B> { fn a() {} }", "Vec"), ("impl A for Box<dyn C> { fn a() {} }", "Box")] {
            assert_eq!(owner(code), name, "{code}");
        }
        assert_eq!(read("impl B {\n\n    make! { a }\n}")[0].kind, Kind::Macro); // we can't look inside, but it's there
        assert!(read("#[bench]\nfn a() {}")[0].test);
    }

    #[test]
    fn finds_every_member() {
        let code = "struct Id(pub u32, /* é */ Vec<u8>);\nenum Do {\n    Pay { by: f32 },\n    Wait,\n}\ntrait Animal {\n    fn talk(&self);\n}\n";
        let found: Vec<_> = read(code).into_iter().flat_map(|p| p.members).collect();
        let short: Vec<_> = found.iter().map(|m| (m.kind, m.name.as_str(), m.ty.as_str(), m.inside, m.at)).collect();
        assert_eq!(short, [
            (Kind::Field, "0", "u32", None, None),
            (Kind::Field, "1", "Vec<u8>", None, None),
            (Kind::Variant, "Pay", "", None, Some((2, 4))),
            (Kind::Field, "by", "f32", Some(0), Some((2, 10))), // inside Pay
            (Kind::Variant, "Wait", "", None, Some((3, 4))),
            (Kind::Fn, "talk", "", None, Some((6, 7))),
        ]);
        assert_eq!(found[1].from, (0, 28)); // é is two bytes
    }
}
