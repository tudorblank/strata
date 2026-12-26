use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use quote::ToTokens;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{BinOp, Block, Expr, Macro, Pat, Stmt, Token};

use crate::outline::{at, At};

// When does a piece of code run? Only if .., for each .., or in a closure that someone else gets.
// Everything between `from` and `to` needs it. They're inside each other, never half
#[derive(Debug)]
pub struct Place { pub from: At, pub to: At, pub word: &'static str, pub what: String, pub at: At,
    pub group: Option<At>, // the `if` or `match` it's one side of: only one of those runs
}

pub fn read(code: &syn::File, text: &str) -> Vec<Place> {
    let lines: Vec<&str> = text.lines().collect();
    let mut it = Finder { lines: &lines, found: Vec::new(), given: None, deep: 0 };
    it.visit_file(code);
    it.found
}

struct Finder<'a> {
    lines: &'a [&'a str],
    found: Vec<Place>,
    given: Option<String>, // who gets the closure we're about to see
    deep: usize, // how many blocks we're in
}

type Say = (&'static str, String);
const ELSE: &str = "anything else";

impl Finder<'_> {
    fn spot(&self, span: Span) -> (At, At) { (at(span.start(), self.lines), at(span.end(), self.lines)) }
    fn note(&mut self, (from, to): (At, At), (word, what): Say, written: Span) {
        let at = at(written.start(), self.lines);
        if from < to { self.found.push(Place { from, to, word, what, at, group: None }); }
    }
    // the last one is one side of this
    fn side(&mut self, of: Span) { let at = at(of.start(), self.lines); if let Some(last) = self.found.last_mut() { last.group = Some(at); } }
    fn within(&mut self, code: &impl Spanned, say: Say, written: Span) { let place = self.spot(code.span()); self.note(place, say, written); }

    // what's given to a function. A closure or an `async` block in there runs when that one wants to
    fn give(&mut self, to: &str, what: &Expr) {
        self.given = matches!(what, Expr::Closure(_) | Expr::Async(_)).then(|| to.to_string());
        self.visit_expr(what);
        self.given = None;
    }

    // after `if a { return }` the rest of the block only runs unless a
    fn left_before(&self, stmt: &Stmt) -> Vec<(Say, Span)> {
        match stmt {
            Stmt::Local(local) => match &local.init {
                Some(init) if init.diverge.is_some() => vec![(("if", is(&init.expr, &local.pat)), init.expr.span())],
                Some(init) => stays(&init.expr),
                None => Vec::new(),
            },
            Stmt::Expr(e, _) => stays(e),
            _ => Vec::new(),
        }
    }

    // the first one that's ready
    fn select(&mut self, words: TokenStream) {
        for (head, body) in branches(words) {
            let words: Vec<TokenTree> = body.clone().into_iter().collect();
            let (Some(first), Some(last)) = (words.first(), words.last()) else { continue };
            let place = (at(first.span().start(), self.lines), at(last.span().end(), self.lines));
            self.note(place, ("if this is ready first:", short(head.span(), &head)), head.span());
            if let Ok(e) = syn::parse2::<Expr>(body) { self.visit_expr(&e); }
        }
    }
}

// select! { value = future => code, .. } -> what's before and after each =>
pub fn branches(words: TokenStream) -> Vec<(TokenStream, TokenStream)> {
    let words: Vec<TokenTree> = words.into_iter().collect();
    let sign = |i: usize, c: char| matches!(words.get(i), Some(TokenTree::Punct(p)) if p.as_char() == c);
    let part = |from: usize, to: usize| words.get(from..to).unwrap_or_default().iter().cloned().collect();
    let (mut i, mut start, mut found) = (0, 0, Vec::new());
    while i < words.len() {
        if start == i && sign(i + 1, ';') { i += 2; start = i; continue } // biased;
        if !(sign(i, '=') && sign(i + 1, '>')) { i += 1; continue }
        let mut end = i + 2;
        if matches!(words.get(end), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace) { end += 1; } else { while end < words.len() && !sign(end, ',') { end += 1; } }
        found.push((part(start, i), part(i + 2, end)));
        i = end + usize::from(sign(end, ','));
        start = i;
    }
    found
}

impl<'ast> Visit<'ast> for Finder<'_> {
    fn visit_expr(&mut self, e: &'ast Expr) {
        let given = self.given.take();
        match e {
            Expr::If(i) => {
                self.visit_expr(&i.cond);
                self.within(&i.then_branch, ("if", words(&i.cond)), i.cond.span());
                self.side(i.if_token.span);
                self.visit_block(&i.then_branch);
                if let Some((_, other)) = &i.else_branch {
                    self.within(other, ("unless", words(&i.cond)), i.cond.span());
                    self.side(i.if_token.span);
                    self.visit_expr(other);
                }
            }
            Expr::Match(m) => {
                self.visit_expr(&m.expr);
                for arm in &m.arms {
                    let what = if m.arms.len() > 1 && any(&arm.pat) { format!("{} is {ELSE}", text(&m.expr)) } else { is(&m.expr, &arm.pat) };
                    if let Some((_, guard)) = &arm.guard { self.within(guard, ("if", what.clone()), arm.pat.span()); self.visit_expr(guard); }
                    let what = match &arm.guard { Some((_, guard)) => format!("{what} and {}", words(guard)), None => what };
                    if m.arms.len() > 1 || arm.guard.is_some() { self.within(&arm.body, ("if", what), arm.pat.span()); self.side(m.match_token.span); }
                    self.visit_expr(&arm.body);
                }
            }
            Expr::ForLoop(f) => {
                self.visit_expr(&f.expr);
                self.within(&f.body, ("for each", format!("{} in {}", text(&f.pat), text(&f.expr))), f.for_token.span);
                self.visit_block(&f.body);
            }
            Expr::While(w) => {
                self.visit_expr(&w.cond);
                self.within(&w.body, ("while", words(&w.cond)), w.cond.span());
                self.visit_block(&w.body);
            }
            Expr::Loop(l) => {
                self.within(&l.body, ("again and again, in a loop", String::new()), l.loop_token.span);
                self.visit_block(&l.body);
            }
            Expr::Binary(b) if matches!(b.op, BinOp::And(_) | BinOp::Or(_)) => {
                self.visit_expr(&b.left);
                self.within(&b.right, (if matches!(b.op, BinOp::And(_)) { "if" } else { "unless" }, words(&b.left)), b.left.span());
                self.visit_expr(&b.right);
            }
            Expr::Closure(c) => {
                self.within(&c.body, given.map_or(("in a closure", String::new()), |to| ("in a closure given to", to)), c.or1_token.span);
                // |x| async { .. }: one of the two is enough
                if let Expr::Async(a) = &*c.body { self.visit_block(&a.block); } else { self.visit_expr(&c.body); }
            }
            Expr::Async(a) => {
                self.within(&a.block, given.map_or(("in an async block", String::new()), |to| ("in an async block given to", to)), a.async_token.span);
                self.visit_block(&a.block);
            }
            Expr::Call(c) => {
                self.visit_expr(&c.func);
                let to = match &*c.func {
                    Expr::Path(p) => { let names: Vec<String> = p.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).collect(); names.into_iter().rev().collect::<Vec<_>>().join("::") }
                    other => text(other),
                };
                for one in &c.args { self.give(&to, one); }
            }
            Expr::MethodCall(m) => {
                self.visit_expr(&m.receiver);
                for one in &m.args { self.give(&m.method.to_string(), one); }
            }
            Expr::Try(t) => {
                self.visit_expr(&t.expr);
                self.within(&t.question_token, ("if this fails", String::new()), t.question_token.span());
            }
            _ => visit::visit_expr(self, e),
        }
    }

    fn visit_block(&mut self, block: &'ast Block) {
        self.deep += 1;
        let end = at(block.brace_token.span.close().start(), self.lines);
        for stmt in &block.stmts {
            if let Stmt::Local(local) = stmt && let Some(init) = &local.init && let Some((_, other)) = &init.diverge {
                self.visit_expr(&init.expr);
                self.within(other, ("unless", is(&init.expr, &local.pat)), init.expr.span());
                self.visit_expr(other);
            } else { self.visit_stmt(stmt); }
            let after = at(stmt.span().end(), self.lines);
            for (say, written) in self.left_before(stmt) { self.note((after, end), say, written); }
        }
        self.deep -= 1;
    }

    // a function in a function: running the outer one doesn't run it
    fn visit_item(&mut self, item: &'ast syn::Item) {
        let deep = std::mem::take(&mut self.deep);
        if let syn::Item::Fn(f) = item && deep > 0 { self.within(&f.block, ("in the function inside it,", f.sig.ident.to_string()), f.sig.ident.span()); }
        visit::visit_item(self, item);
        self.deep = deep;
    }

    // only loose words in here: read them the way most macros do
    fn visit_macro(&mut self, m: &'ast Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "select") { self.select(m.tokens.clone()); }
        else if let Ok(list) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(m.tokens.clone()) {
            let name = m.path.segments.last().map(|s| format!("{}!", s.ident)).unwrap_or_default();
            for one in &list { self.give(&name, one); }
        }
        else if let Ok(list) = Block::parse_within.parse2(m.tokens.clone()) { for one in &list { self.visit_stmt(one); } }
    }
}

// Does it stop here, if some of it leaves? -> what has to be true to come past it
fn stays(e: &Expr) -> Vec<(Say, Span)> {
    match e {
        Expr::If(i) => {
            let say = |word| (( word, words(&i.cond)), i.cond.span());
            let other = i.else_branch.as_ref().map(|(_, other)| &**other);
            match (leaves_block(&i.then_branch), other) {
                (true, Some(other)) if leaves(other) => Vec::new(), // nothing comes after it
                (true, other) => std::iter::once(say("unless")).chain(other.into_iter().flat_map(stays)).collect(),
                (false, Some(other)) if leaves(other) => vec![say("if")],
                _ => Vec::new(),
            }
        }
        Expr::Match(m) => {
            let (gone, here): (Vec<&syn::Arm>, Vec<&syn::Arm>) = m.arms.iter().partition(|a| leaves(&a.body));
            if gone.is_empty() || here.is_empty() { return Vec::new() }
            let say = |list: &[&syn::Arm]| {
                let all: Vec<String> = list.iter().map(|a| { let pat = if any(&a.pat) { ELSE.into() } else { text(&a.pat) }; match &a.guard { Some((_, g)) => format!("{pat} and {}", words(g)), None => pat } }).collect();
                format!("{} is {}", text(&m.expr), all.join(" or "))
            };
            vec![(if here.len() <= gone.len() { ("if", say(&here)) } else { ("unless", say(&gone)) }, m.expr.span())]
        }
        _ => Vec::new(),
    }
}

// does it always go somewhere else at its end?
fn leaves(e: &Expr) -> bool {
    match e {
        Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => true,
        Expr::Block(b) => leaves_block(&b.block),
        Expr::Unsafe(b) => leaves_block(&b.block),
        Expr::If(i) => leaves_block(&i.then_branch) && i.else_branch.as_ref().is_some_and(|(_, other)| leaves(other)),
        Expr::Match(m) => !m.arms.is_empty() && m.arms.iter().all(|a| leaves(&a.body)),
        Expr::Macro(m) => leaves_macro(&m.mac),
        Expr::Call(c) => matches!(&*c.func, Expr::Path(p) if p.path.segments.len() > 1 && p.path.segments.iter().rev().take(2).map(|s| s.ident.to_string()).eq(["exit", "process"])),
        _ => false,
    }
}
fn leaves_block(block: &Block) -> bool {
    match block.stmts.last() { Some(Stmt::Expr(e, _)) => leaves(e), Some(Stmt::Macro(m)) => leaves_macro(&m.mac), _ => false }
}
fn leaves_macro(m: &Macro) -> bool { m.path.segments.last().is_some_and(|s| ["panic", "unreachable", "todo", "unimplemented", "bail"].iter().any(|name| s.ident == name)) }

// `_`, or only a name: that takes everything
fn any(pat: &Pat) -> bool { matches!(pat, Pat::Wild(_)) || matches!(pat, Pat::Ident(p) if p.subpat.is_none() && p.ident.to_string().starts_with(|c: char| c.is_lowercase() || c == '_')) }

// if let Some(a) = b && c: "b is Some(a) and c"
fn words(e: &Expr) -> String {
    match e {
        Expr::Let(l) => is(&l.expr, &l.pat),
        Expr::Binary(b) if matches!(b.op, BinOp::And(_)) && has_let(e) => format!("{} and {}", words(&b.left), words(&b.right)),
        _ => text(e),
    }
}
fn has_let(e: &Expr) -> bool { match e { Expr::Let(_) => true, Expr::Binary(b) => has_let(&b.left) || has_let(&b.right), _ => false } }
fn is(e: &Expr, pat: &Pat) -> String { format!("{} is {}", text(e), text(pat)) }

fn text(code: &(impl Spanned + ToTokens)) -> String { short(code.span(), code) }
// as it's written, on one line
fn short(span: Span, code: &impl ToTokens) -> String {
    let all = span.source_text().unwrap_or_else(|| code.to_token_stream().to_string()).split_whitespace().collect::<Vec<_>>().join(" ");
    if all.chars().count() > 160 { all.chars().take(158).chain(" …".chars()).collect() } else { all }
}

#[cfg(test)]
mod tests {
    // what has to be true before X() runs, from the outside in
    fn when(body: &str) -> String {
        let text = format!("fn f() {{ {body} }}");
        let at = (0, text.find("X()").unwrap());
        let mut found: Vec<_> = super::read(&syn::parse_file(&text).unwrap(), &text).into_iter().filter(|p| p.from <= at && at < p.to).collect();
        found.sort_by_key(|p| (p.from, std::cmp::Reverse(p.to)));
        found.into_iter().map(|p| format!("{} {}", p.word, p.what).trim().to_string()).collect::<Vec<_>>().join(" | ")
    }

    #[test]
    fn says_what_it_needs() {
        for (code, expected) in [
            ("X();", ""), ("if X() {}", ""), ("match X() { _ => 1 }", ""),
            ("if a.b() { X() }", "if a.b()"), ("if a { } else { X() }", "unless a"),
            ("if a {} else if b { X() }", "unless a | if b"),
            ("if let Some(x) = y { X() }", "if y is Some(x)"), ("if let Some(x) = y && x > 1 { X() }", "if y is Some(x) and x > 1"),
            ("match a { B(c) => X(), _ => {} }", "if a is B(c)"), ("match a { B => {} _ => X() }", "if a is anything else"), ("match a { B if c => X(), d => {} }", "if a is B and c"),
            ("for a in b { X() }", "for each a in b"), ("for a in X() {}", ""), ("while a { X() }", "while a"), ("loop { X() }", "again and again, in a loop"),
            ("a && X();", "if a"), ("a || X();", "unless a"),
            ("a.map(|b| X());", "in a closure given to map"), ("std::thread::spawn(move || X());", "in a closure given to thread::spawn"), ("let a = || X();", "in a closure"),
            ("spawn(async move { X() });", "in an async block given to spawn"), ("a(|| async { X() });", "in a closure given to a"), ("a(b(|| 1), X());", ""),
            ("m!(a, || X());", "in a closure given to m!"),
            ("fn g() { X() }", "in the function inside it, g"),
            ("println!(\"{}\", if a { X() } else { 1 });", "if a"), ("m! { if a { X(); } b(); }", "if a"),
        ] { assert_eq!(when(code), expected, "{code}"); }
    }

    #[test]
    fn knows_what_left_before() {
        for (code, expected) in [
            ("if a { return } X();", "unless a"), ("if a { b(); } X();", ""), ("if a { return } else { return } X();", ""),
            ("if a { return 1; } else if b { panic!() } X();", "unless a | unless b"), ("if a { c } else { return } X();", "if a"),
            ("let Some(a) = b else { return }; X();", "if b is Some(a)"), ("let Some(a) = b else { X() };", "unless b is Some(a)"),
            ("let a = match b { Some(c) => c, None => return }; X();", "if b is Some(c)"), ("match a { B => continue, C => 1, D => 2 }; X();", "unless a is B"),
            ("for a in b { if c { continue } X() }", "for each a in b | unless c"), ("{ if a { return } } X();", ""), ("if a { std::process::exit(1) } X();", "unless a"),
        ] { assert_eq!(when(code), expected, "{code}"); }
    }

    #[test]
    fn looks_into_select() {
        assert_eq!(when("tokio::select! { biased; a = b() => { if c { X() } } _ = d() => {} }"), "if this is ready first: a = b() | if c");
        assert_eq!(when("select! { a = b() => c(), _ = d(), if e => X(), }"), "if this is ready first: _ = d(), if e");
        assert_eq!(when("select! { a = X() => c() }"), "");
    }
}
