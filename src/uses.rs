use std::collections::{HashMap, HashSet};

use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Expr, FieldPat, Macro, Pat, Path, Token, UnOp};

use crate::outline::{at, At};

// how a member is used in one place
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Read = 0,
    MayChange = 1, // we can't be sure
    Change = 2,
    Make = 3, // where the value is made: Self { total: 1 }
}

// what the code around it says
#[derive(Clone, Copy, PartialEq, Debug)]
enum Seen {
    Read,
    Change,
    Make,
    Method(At), // self.steps.push(..): depends on the method
    Given,      // passed on to something else
    Taken(At, usize), // let Self { pixels } = self: depends on what `pixels` does, until this line
}

// these change what's inside, and don't need `&mut` for it: Mutex, RefCell, Cell, atomics
const FROM_INSIDE: [&str; 24] = ["borrow_mut", "try_borrow_mut", "with_mut", "lock", "try_lock", "write", "try_write", "set", "replace", "take", "swap", "store",
    "fetch_add", "fetch_sub", "fetch_or", "fetch_and", "fetch_xor", "fetch_nand", "fetch_max", "fetch_min", "fetch_update",
    "get_or_init", "compare_exchange", "compare_exchange_weak"];

pub struct Uses {
    seen: HashMap<At, Seen>,
    pub ends: HashMap<At, At>, // `a + b`: the + -> where b ends. Only then it runs
}

impl Uses {
    pub fn read(code: &syn::File, text: &str) -> Self {
        let mut it = Finder { lines: text.lines().collect(), found: Self { seen: HashMap::new(), ends: HashMap::new() }, until: 0 };
        it.visit_file(code);
        it.found
    }

    // `ty`: the member's type. `changing`: names that can change something, from rust-analyzer.
    // None: it's in a macro we can't look into
    pub fn how(&self, place: At, ty: &str, changing: &HashSet<At>, lines: &[&str]) -> Option<How> {
        let lent = ty.starts_with('&') && ty.split_whitespace().take(2).any(|word| word.ends_with("mut"));
        Some(match *self.seen.get(&place)? {
            Seen::Read => How::Read,
            Seen::Change => How::Change,
            Seen::Make => How::Make,
            Seen::Method(method) if changing.contains(&method) => How::Change,
            Seen::Method(method) => if FROM_INSIDE.contains(&word(lines, method)) { How::MayChange } else { How::Read },
            Seen::Given => if lent { How::MayChange } else { How::Read },
            Seen::Taken(name, until) => {
                // rust-analyzer marks a variable that can change something wherever it's used
                let mut later = changing.iter().filter(|&&(line, byte)| (line, byte) >= name && line <= until);
                if later.any(|&place| word(lines, place) == word(lines, name)) { How::MayChange } else { How::Read }
            }
        })
    }

}

// the name that starts here
fn word<'a>(lines: &[&'a str], (line, byte): At) -> &'a str {
    let rest = lines.get(line).and_then(|l| l.get(byte..)).unwrap_or_default();
    rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or_default()
}

struct Finder<'a> {
    lines: Vec<&'a str>,
    found: Uses,
    until: usize, // the last line of the function we're in
}

impl Finder<'_> {
    fn note(&mut self, name: &impl Spanned, seen: Seen) {
        let place = at(name.span().start(), &self.lines);
        self.found.seen.insert(place, seen);
    }

    // Order::Paid: the last name is what counts
    fn path(&mut self, path: &Path, seen: Seen) {
        if let Some(last) = path.segments.last() { self.note(&last.ident, seen); }
    }

    // self.cart.total = 2 changes `total`, and with it `cart`
    fn place(&mut self, e: &Expr, seen: Seen) {
        match e {
            Expr::Field(f) => {
                self.note(&f.member, seen);
                // giving away `a.b` says nothing about `a`
                self.place(&f.base, if seen == Seen::Given { Seen::Read } else { seen });
            }
            Expr::Index(i) => {
                self.place(&i.expr, seen);
                self.visit_expr(&i.index); // list[self.i] = 1 only reads `i`
            }
            Expr::Paren(inner) => self.place(&inner.expr, seen),
            Expr::Group(inner) => self.place(&inner.expr, seen),
            Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => self.place(&u.expr, seen),
            Expr::Tuple(all) if seen == Seen::Change => for one in &all.elems { self.place(one, seen); }, // (a.x, a.y) = ..
            _ => self.visit_expr(e),
        }
    }

    fn give(&mut self, e: &Expr) {
        if matches!(e, Expr::Field(_)) { self.place(e, Seen::Given) } else { self.visit_expr(e) }
    }

    // x == Phase::Up looks at it, and makes nothing
    fn compare(&mut self, e: &Expr) {
        match e {
            Expr::Path(p) => self.path(&p.path, Seen::Read),
            Expr::Reference(r) => self.compare(&r.expr),
            _ => self.visit_expr(e),
        }
    }
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr(&mut self, e: &'ast Expr) {
        if let Expr::Binary(b) = e { self.found.ends.insert(at(b.op.span().start(), &self.lines), at(b.right.span().end(), &self.lines)); }
        match e {
            Expr::Field(_) | Expr::Index(_) => self.place(e, Seen::Read),
            Expr::Assign(a) => { self.place(&a.left, Seen::Change); self.give(&a.right); }
            Expr::Binary(b) if changes(&b.op) => { self.place(&b.left, Seen::Change); self.visit_expr(&b.right); }
            Expr::Binary(b) if matches!(b.op, BinOp::Eq(_) | BinOp::Ne(_) | BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_)) => {
                self.compare(&b.left);
                self.compare(&b.right);
            }
            Expr::Reference(r) if r.mutability.is_some() => self.place(&r.expr, Seen::Change),
            Expr::MethodCall(m) => {
                let method = at(m.method.span().start(), &self.lines);
                self.place(&m.receiver, Seen::Method(method));
                for given in &m.args { self.give(given); }
            }
            Expr::Call(c) => {
                self.visit_expr(&c.func);
                for given in &c.args { self.give(given); }
            }
            Expr::Path(p) => self.path(&p.path, Seen::Make),
            Expr::Struct(s) => {
                self.path(&s.path, Seen::Make);
                for field in &s.fields {
                    if field.colon_token.is_some() { self.give(&field.expr); }
                    self.note(&field.member, Seen::Make); // last: in Self { total } both are in the same place
                }
                if let Some(rest) = &s.rest { self.visit_expr(rest); }
            }
            _ => visit::visit_expr(self, e),
        }
    }

    fn visit_pat(&mut self, pat: &'ast Pat) {
        match pat {
            Pat::Struct(p) => {
                self.path(&p.path, Seen::Read);
                for field in &p.fields { self.visit_field_pat(field); }
            }
            Pat::TupleStruct(p) => {
                self.path(&p.path, Seen::Read);
                for inner in &p.elems { self.visit_pat(inner); }
            }
            Pat::Path(p) => self.path(&p.path, Seen::Read),
            Pat::Ident(p) if p.subpat.is_none() => self.note(&p.ident, Seen::Read), // could be a variant: Up =>
            _ => visit::visit_pat(self, pat),
        }
    }

    fn visit_field_pat(&mut self, field: &'ast FieldPat) {
        if field.colon_token.is_some() { self.visit_pat(&field.pat); }
        self.note(&field.member, match &*field.pat {
            Pat::Ident(p) if p.by_ref.is_some() && p.mutability.is_some() => Seen::Change,
            Pat::Ident(p) if p.mutability.is_none() => Seen::Taken(at(p.ident.span().start(), &self.lines), self.until),
            _ => Seen::Read, // `mut a`: a copy
        });
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        let outer = self.until;
        if outer == 0 { self.until = block.span().end().line; }
        visit::visit_block(self, block);
        self.until = outer;
    }

    // the compiler sees only loose words in here. Most macros take expressions, so try that
    fn visit_macro(&mut self, m: &'ast Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        if let Ok(Matches(value, pat, when)) = m.parse_body() && name.contains("matches") {
            self.visit_expr(&value);
            self.visit_pat(&pat);
            if let Some(when) = when { self.visit_expr(&when); }
        } else if let Ok(list) = m.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated) {
            for one in &list { if name.starts_with("assert") || name.starts_with("debug_assert") { self.compare(one) } else { self.visit_expr(one) } }
        } else if let Ok(Repeat(one, times)) = m.parse_body() {
            self.visit_expr(&one);
            self.visit_expr(&times);
        }
    }
}

fn changes(op: &BinOp) -> bool {
    use BinOp::*;
    matches!(op, AddAssign(_) | SubAssign(_) | MulAssign(_) | DivAssign(_) | RemAssign(_) | BitXorAssign(_) | BitAndAssign(_) | BitOrAssign(_) | ShlAssign(_) | ShrAssign(_))
}

// matches!(phase, Phase::Up | Phase::Down if quick)
struct Matches(Expr, Pat, Option<Expr>);
impl Parse for Matches {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let value = input.parse()?;
        input.parse::<Token![,]>()?;
        let pat = Pat::parse_multi_with_leading_vert(input)?;
        let when = if input.parse::<Option<Token![if]>>()?.is_some() { Some(input.parse()?) } else { None };
        input.parse::<Option<Token![,]>>()?;
        Ok(Self(value, pat, when))
    }
}

// vec![0; self.size]
struct Repeat(Expr, Expr);
impl Parse for Repeat {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let one = input.parse()?;
        input.parse::<Token![;]>()?;
        Ok(Self(one, input.parse()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // how each `x` is used, in the order it's written. `push` counts as changing, `len` doesn't
    fn uses(body: &str) -> Vec<How> { uses_of(body, "u32") }

    fn uses_of(body: &str, ty: &str) -> Vec<How> {
        let text = format!("fn f() {{ {body} }}");
        let found = Uses::read(&syn::parse_file(&text).unwrap(), &text);
        let changing = text.match_indices("push").map(|(i, _)| (0, i)).collect();
        let is_word = |i: usize| !text[i + 1..].starts_with(|c: char| c.is_alphanumeric()) && !text[..i].ends_with(|c: char| c.is_alphanumeric());
        text.match_indices('x').filter(|&(i, _)| is_word(i)).filter_map(|(i, _)| found.how((0, i), ty, &changing, &[&text])).collect()
    }

    #[test]
    fn knows_who_changes_a_member() {
        use How::*;
        for code in ["a.x = 1;", "a.x += 1;", "a.x.y = 1;", "a.x[i] = 1;", "*a.x = 1;", "f(&mut a.x);", "a.x.push(1);", "a.x[0].y.push(1);", "(a.x, b) = c;",
            "for i in &mut a.x {}", "println!(\"{}\", a.x.push(1));"] {
            assert_eq!(uses(code), [Change], "{code}");
        }
        for code in ["let b = a.x;", "f(&a.x);", "a.x.len();", "b[a.x] = 1;", "b.push(a.x);", "if a.x == 1 {}", "vec![0; a.x];", "assert_eq!(a.x, 1);", "a.x.len().y = 1;"] {
            assert_eq!(uses(code), [Read], "{code}");
        }
        assert_eq!(uses("a.x = a.x + 1;"), [Change, Read]);
        assert_eq!(uses("Self { x: 1 };"), [Make]);
        assert_eq!(uses("Self { x };"), [Make]);
        for code in ["a.x.lock();", "a.x.with_mut(f);", "a.x.compare_exchange_weak(1, 2);"] { assert_eq!(uses(code), [MayChange], "{code}"); } // a Mutex: no `&mut` needed
        assert_eq!(uses_of("f(a.x);", "&'a mut Input"), [MayChange]);
        assert_eq!(uses_of("f(a.x);", "&Input"), [Read]);
        assert!(uses("strange! { a => x };").is_empty()); // can't tell
        assert_eq!(uses_of("let Self { x } = self; pushy;", "u32")[0], Read); // another variable can, `x` can't
    }

    #[test]
    fn knows_where_a_variant_is_made() {
        use How::*;
        for code in ["let a = E::x;", "f(E::x);", "f(E::x(1));", "E::x { a: 1 };", "a = E::x;", "Some(E::x)"] { assert_eq!(uses(code), [Make], "{code}"); }
        for code in ["match a { E::x => {} }", "if a == E::x {}", "matches!(a, E::x);", "if let E::x(b) = a {}", "assert_eq!(a, E::x);", "matches!(a, E::x | E::B if c);"] {
            assert_eq!(uses(code), [Read], "{code}");
        }
    }
}
