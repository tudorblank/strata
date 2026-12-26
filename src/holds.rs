use syn::spanned::Spanned;
use syn::{GenericArgument, PathArguments, ReturnType, Type, TypeParamBound};

use crate::outline::{at, At};

// how a member has something: `books: HashMap<Id, Arc<Book>>` shares many books
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    Own = 0,
    Share = 1,  // Arc, Rc: goes away with the last one who has it
    Borrow = 2, // &
    Change = 3, // &mut
    Weak = 4,   // knows it, but doesn't keep it
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub at: At, // the name of what's held
    pub hold: Hold,
    pub many: bool,
    pub maybe: bool, // Option
    pub any: bool, // Box<dyn Animal>: any type with this trait
}

// every name in the type of a member. Library names are in here too: nobody will find those
pub fn held(ty: &Type, lines: &[&str]) -> Vec<Held> {
    let mut found = Vec::new();
    look(ty, Hold::Own, false, false, lines, &mut found);
    found
}

const MANY: [&str; 12] = ["Vec", "VecDeque", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "BinaryHeap", "LinkedList", "IndexMap", "EnumMap", "SmallVec", "ArrayVec"];

fn look(ty: &Type, hold: Hold, many: bool, maybe: bool, lines: &[&str], out: &mut Vec<Held>) {
    // what's borrowed stays borrowed, whatever is inside
    let inside = |new: Hold| if hold == Hold::Own { new } else { hold };
    match ty {
        Type::Reference(r) => look(&r.elem, inside(if r.mutability.is_some() { Hold::Change } else { Hold::Borrow }), many, maybe, lines, out),
        Type::Ptr(p) => look(&p.elem, inside(Hold::Borrow), many, maybe, lines, out),
        Type::Array(a) => look(&a.elem, hold, true, maybe, lines, out),
        Type::Slice(s) => look(&s.elem, hold, true, maybe, lines, out),
        Type::Paren(p) => look(&p.elem, hold, many, maybe, lines, out),
        Type::Group(g) => look(&g.elem, hold, many, maybe, lines, out),
        Type::Tuple(t) => for one in &t.elems { look(one, hold, many, maybe, lines, out); },
        Type::TraitObject(o) => bounds(o.bounds.iter(), hold, many, maybe, lines, out),
        Type::ImplTrait(i) => bounds(i.bounds.iter(), hold, many, maybe, lines, out),
        Type::Path(p) => {
            let Some(last) = p.path.segments.last() else { return };
            let name = last.ident.to_string();
            if name == "PhantomData" { return } // only says so, holds nothing
            out.push(Held { at: at(last.ident.span().start(), lines), hold, many, maybe, any: false });
            let PathArguments::AngleBracketed(list) = &last.arguments else { return }; // Fn(A) -> B holds no A
            let new = match name.as_str() { "Arc" | "Rc" => inside(Hold::Share), "Weak" => inside(Hold::Weak), _ => hold };
            for one in &list.args {
                if let GenericArgument::Type(ty) = one { look(ty, new, many || MANY.contains(&name.as_str()), maybe || name == "Option", lines, out); }
            }
        }
        _ => {}
    }
}

fn bounds<'a>(list: impl Iterator<Item = &'a TypeParamBound>, hold: Hold, many: bool, maybe: bool, lines: &[&str], out: &mut Vec<Held>) {
    for bound in list {
        let TypeParamBound::Trait(t) = bound else { continue };
        if let Some(last) = t.path.segments.last() { out.push(Held { at: at(last.ident.span().start(), lines), hold, many, maybe, any: true }); }
    }
}

// what a function says about itself, before its body
#[derive(Clone, Default, Debug)]
pub struct Signature {
    pub takes: &'static str, // "&self", "&mut self", "self", or nothing
    pub text: String,        // without `pub fn`, on one line
    pub gives: String,       // what comes out
}

// what it can do with its own value: self: Pin<&mut Self> only borrows it
fn receives(ty: &Type) -> &'static str {
    match ty {
        Type::Reference(r) if r.mutability.is_some() => "&mut self",
        Type::Reference(_) => "&self",
        Type::Path(p) => {
            let Some(last) = p.path.segments.last() else { return "self" };
            if last.ident == "Arc" || last.ident == "Rc" { return "&self" } // one of many: the value itself stays
            let PathArguments::AngleBracketed(list) = &last.arguments else { return "self" };
            list.args.iter().find_map(|a| if let GenericArgument::Type(inner) = a { Some(receives(inner)) } else { None }).unwrap_or("self")
        }
        _ => "self",
    }
}

pub fn signature(sig: &syn::Signature) -> Signature {
    let takes = sig.receiver().map_or("", |me| receives(&me.ty));
    let line = |text: Option<String>| text.unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ").replace("( ", "(").replace(", )", ")");
    let text = line(sig.span().source_text());
    let gives = match &sig.output { ReturnType::Type(_, ty) => line(ty.span().source_text()), ReturnType::Default => String::new() };
    let from = text.find(&format!("fn {}", sig.ident)).map_or(0, |i| i + 3);
    Signature { takes, text: text.get(from..).unwrap_or_default().to_string(), gives }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_who_owns_what() {
        use Hold::*;
        let read = |ty: &str| {
            let parsed: Type = syn::parse_str(ty).unwrap();
            held(&parsed, &[ty]).into_iter().find(|h| ty[h.at.1..].starts_with('X')).map(|h| (h.hold, h.many, h.maybe))
        };
        for (ty, expected) in [
            ("X", (Own, false, false)), ("Box<X>", (Own, false, false)), ("Box<dyn X>", (Own, false, false)), ("Vec<X>", (Own, true, false)),
            ("[Option<X>; 4]", (Own, true, true)), ("Option<Arc<X>>", (Share, false, true)), ("HashMap<Key, Arc<X>>", (Share, true, false)),
            ("&'a X", (Borrow, false, false)), ("&'a mut X", (Change, false, false)), ("Option<&'a mut X>", (Change, false, true)),
            ("&Arc<X>", (Borrow, false, false)), ("Weak<X>", (Weak, false, false)), ("(u32, X)", (Own, false, false)), ("Arc<Mutex<X>>", (Share, false, false)),
        ] {
            assert_eq!(read(ty), Some(expected), "{ty}");
        }
        assert_eq!(read("PhantomData<X>"), None);
        assert_eq!(read("Box<dyn Fn(X) -> bool>"), None);
    }

    #[test]
    fn reads_a_signature() {
        let read = |code: &str| { let f: syn::ItemFn = syn::parse_str(code).unwrap(); let s = signature(&f.sig); (s.takes, s.text, s.gives) };
        assert_eq!(read("pub fn edit(\n    &mut self,\n    by: i32,\n) -> bool { true }"), ("&mut self", "edit(&mut self, by: i32) -> bool".into(), "bool".into()));
        assert_eq!(read("fn take(self) {}").0, "self");
        for (code, takes) in [("&Arc<Self>", "&self"), ("Arc<Self>", "&self"), ("Pin<&mut Self>", "&mut self"), ("std::pin::Pin<&Self>", "&self"), ("Pin<Arc<Self>>", "&self"),
            ("Box<Self>", "self"), ("Pin<Box<Self>>", "self"), ("Self", "self"), ("Shop<T>", "self")] {
            assert_eq!(read(&format!("fn a(self: {code}) {{}}")).0, takes, "{code}");
        }
        assert_eq!(read("fn new() -> Self { Self }"), ("", "new() -> Self".into(), "Self".into()));
    }
}
