use std::collections::{HashMap, HashSet};

use proc_macro2::Span;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, Macro, Member, Pat, Signature, Stmt, Token};

use crate::outline::{at, At};
use crate::when::branches;

// Where does a closure run? Not where it's written: it goes into a variable, to a function, into a member, and somewhere on
// that way someone calls it. The same for an `async` block, a function that's only named, and an `async fn` nobody waits for yet.
// First every file on its own: what goes where. Then `Ways` follows one through the whole project

#[derive(Clone, Debug)]
pub enum From {
    Made(At), // a closure, an `async` block, a function's name, or the name of a function that's called
    Var(usize),
    Member(At),
    Part(At, usize), // Shop(f): the first thing in a Shop
    Result(At), // what a call gives back
    Own(At, usize), // self.0 in this function
    Through(At, Box<From>), // f.clone() is still f. Only if that's the library's `clone`
}

#[derive(Clone, Debug)]
pub enum To {
    Var(usize),
    Member(At),
    Back(At), // it's what this closure or function gives back
    Run(At, At), // called here. And its result
    Wait(At),
    Macro(String),
    Given { to: At, number: usize, dot: bool, holder: Option<Vec<To>> }, // `holder`: a library function that only keeps it, like push
}

#[derive(Default)]
pub struct Moves {
    pub list: Vec<(From, To)>,
    pub takes: HashMap<At, Vec<Vec<usize>>>, // function -> the variables of each thing you give it, without self
    pub calls: Vec<(At, At)>, // name and result
    pub waits: HashSet<At>, // names of calls with .await behind them
    pub fails: HashSet<At>, // and with a ?
    pub named: HashSet<At>, // names that are used as a value: not in a `use`
    pub slow: HashSet<At>, // names of `async fn`s: calling one only begins it
}

pub fn read(code: &syn::File, text: &str) -> Moves {
    let lines: Vec<&str> = text.lines().collect();
    let mut it = Reader { lines: &lines, found: Moves::default(), vars: 0, scopes: vec![HashMap::new()], back: Vec::new(), own: None };
    it.visit_file(code);
    it.found
}

struct Reader<'a> {
    lines: &'a [&'a str],
    found: Moves,
    vars: usize,
    scopes: Vec<HashMap<String, usize>>,
    back: Vec<Option<At>>, // where a `return` goes
    own: Option<At>, // the function we're in
}

// what's still the same thing after it, or something with it inside
const SAME: [&str; 41] = ["clone", "as_ref", "as_mut", "as_deref", "as_deref_mut", "borrow", "borrow_mut", "lock", "read", "write", "get", "get_mut", "get_ref", "take", "unwrap", "expect", "unwrap_or_default", "ok",
    "iter", "iter_mut", "into_iter", "drain", "pop", "pop_front", "pop_back", "last", "first", "values", "values_mut", "next", "rev", "cloned", "copied", "into", "by_ref", "to_owned", "into_inner", "as_pin_mut", "boxed", "fuse", "into_boxed_slice"];
const WRAPS: [&str; 7] = ["AssertUnwindSafe", "Some", "Ok", "new", "pin", "new_unchecked", "from"];
const KEEPS: [&str; 7] = ["push", "push_back", "push_front", "insert", "replace", "set", "get_or_insert"];
const CHECKS: [&str; 6] = ["map_err", "context", "with_context", "ok_or", "ok_or_else", "or_else"]; // foo().context("..")?: it's foo that fails

impl Reader<'_> {
    fn at(&self, span: Span) -> At { at(span.start(), self.lines) }
    fn go(&mut self, from: &[From], to: &To) { self.found.list.extend(from.iter().map(|f| (f.clone(), to.clone()))); }
    fn var(&self, name: &str) -> Option<usize> { self.scopes.iter().rev().find_map(|s| s.get(name)).copied() }
    fn inside<T>(&mut self, what: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(HashMap::new());
        let out = what(self);
        self.scopes.pop();
        out
    }

    // new variables, and what's in them
    fn bind(&mut self, pat: &Pat, from: &[From]) -> Vec<usize> {
        let mut found = Vec::new();
        match pat {
            Pat::Ident(p) => {
                self.vars += 1;
                if let Some(scope) = self.scopes.last_mut() { scope.insert(p.ident.to_string(), self.vars); }
                self.go(from, &To::Var(self.vars));
                found.push(self.vars);
                if let Some((_, inner)) = &p.subpat { self.bind(inner, from); }
            }
            Pat::Type(p) => return self.bind(&p.pat, from),
            Pat::Reference(p) => return self.bind(&p.pat, from),
            Pat::Paren(p) => return self.bind(&p.pat, from),
            Pat::Or(p) => if let Some(first) = p.cases.first() { return self.bind(first, from) },
            Pat::Slice(p) => for one in &p.elems { found.extend(self.bind(one, from)); },
            Pat::Tuple(p) => for one in &p.elems { found.extend(self.bind(one, &[])); }, // can't tell which is which
            Pat::TupleStruct(p) => {
                let Some(name) = p.path.segments.last().map(|s| &s.ident) else { return found };
                let place = self.at(name.span());
                for (i, one) in p.elems.iter().enumerate() {
                    let from = if name == "Some" || name == "Ok" { from.to_vec() } else { vec![From::Part(place, i)] };
                    found.extend(self.bind(one, &from));
                }
            }
            Pat::Struct(p) => for f in &p.fields { let from = From::Member(self.at(f.member.span())); found.extend(self.bind(&f.pat, &[from])); },
            _ => {}
        }
        found
    }

    fn kept_in(&self, e: &Expr) -> Vec<To> {
        match e {
            Expr::Path(p) => p.path.get_ident().and_then(|i| self.var(&i.to_string())).map(To::Var).into_iter().collect(),
            Expr::Field(f) => vec![To::Member(self.at(f.member.span()))],
            Expr::Paren(p) => self.kept_in(&p.expr),
            Expr::Reference(r) => self.kept_in(&r.expr),
            Expr::Unary(u) => self.kept_in(&u.expr),
            Expr::Index(i) => self.kept_in(&i.expr),
            Expr::MethodCall(m) if SAME.contains(&m.method.to_string().as_str()) => self.kept_in(&m.receiver),
            _ => Vec::new(),
        }
    }

    fn block(&mut self, block: &Block) -> Vec<From> {
        self.inside(|it| {
            let mut last = Vec::new();
            for stmt in &block.stmts {
                last = Vec::new();
                match stmt {
                    Stmt::Local(local) => {
                        let Some(init) = &local.init else { it.bind(&local.pat, &[]); continue };
                        // let (a, b) = (c, d)
                        if let (Pat::Tuple(p), Expr::Tuple(t)) = (&local.pat, &*init.expr) && p.elems.len() == t.elems.len() {
                            let values: Vec<Vec<From>> = t.elems.iter().map(|e| it.value(e)).collect();
                            for (one, from) in p.elems.iter().zip(values) { it.bind(one, &from); }
                            continue;
                        }
                        let from = it.value(&init.expr);
                        if let Some((_, other)) = &init.diverge { it.value(other); }
                        it.bind(&local.pat, &from);
                    }
                    Stmt::Expr(e, end) => { let from = it.value(e); if end.is_none() { last = from; } }
                    Stmt::Macro(m) => { let from = it.words(&m.mac); if m.semi_token.is_none() { last = from; } }
                    Stmt::Item(item) => it.visit_item(item),
                }
            }
            last
        })
    }

    // the functions of a project start with nothing around them
    fn function(&mut self, sig: &Signature, block: Option<&Block>) {
        let name = self.at(sig.ident.span());
        let old = (std::mem::replace(&mut self.scopes, vec![HashMap::new()]), std::mem::replace(&mut self.back, vec![Some(name)]), self.own.replace(name));
        let takes = sig.inputs.iter().filter_map(|a| if let syn::FnArg::Typed(t) = a { Some(self.bind(&t.pat, &[])) } else { None }).collect();
        self.found.takes.insert(name, takes);
        if sig.asyncness.is_some() { self.found.slow.insert(name); }
        if let Some(block) = block { let from = self.block(block); self.go(&from, &To::Back(name)); }
        (self.scopes, self.back, self.own) = old;
    }

    // foo().await.context("..")?: the name of `foo`
    fn call_of(&self, e: &Expr) -> Option<At> {
        match e {
            Expr::Call(c) => match &*c.func { Expr::Path(p) => p.path.segments.last().map(|s| self.at(s.ident.span())), _ => None },
            Expr::MethodCall(m) if CHECKS.contains(&m.method.to_string().as_str()) => self.call_of(&m.receiver).or(Some(self.at(m.method.span()))),
            Expr::MethodCall(m) => Some(self.at(m.method.span())),
            Expr::Await(a) => self.call_of(&a.base),
            Expr::Paren(p) => self.call_of(&p.expr),
            _ => None,
        }
    }

    // goes through all of it, and gives back what it can be
    fn value(&mut self, e: &Expr) -> Vec<From> {
        match e {
            Expr::Closure(c) => {
                let name = self.at(c.or1_token.span);
                self.back.push(Some(name));
                let from = self.inside(|it| { for p in &c.inputs { it.bind(p, &[]); } it.value(&c.body) });
                self.back.pop();
                self.go(&from, &To::Back(name));
                vec![From::Made(name)]
            }
            Expr::Async(a) => {
                self.back.push(None);
                self.block(&a.block);
                self.back.pop();
                vec![From::Made(self.at(a.async_token.span))]
            }
            Expr::Path(p) => {
                if let Some(var) = p.path.get_ident().and_then(|i| self.var(&i.to_string())) { return vec![From::Var(var)] }
                let Some(name) = p.path.segments.last().map(|s| self.at(s.ident.span())) else { return Vec::new() };
                self.found.named.insert(name);
                vec![From::Made(name)]
            }
            Expr::Paren(p) => self.value(&p.expr),
            Expr::Group(p) => self.value(&p.expr),
            Expr::Reference(r) => self.value(&r.expr),
            Expr::Cast(c) => self.value(&c.expr),
            Expr::Try(t) => { if let Some(name) = self.call_of(&t.expr) { self.found.fails.insert(name); } self.value(&t.expr) }
            Expr::Unary(u) => self.value(&u.expr),
            Expr::Index(i) => { self.value(&i.index); self.value(&i.expr) }
            Expr::Block(b) => self.block(&b.block),
            Expr::Unsafe(b) => self.block(&b.block),
            Expr::Field(f) => {
                self.value(&f.base);
                match &f.member {
                    Member::Named(_) => vec![From::Member(self.at(f.member.span()))],
                    Member::Unnamed(i) if matches!(&*f.base, Expr::Path(p) if p.path.is_ident("self")) => self.own.map(|name| From::Own(name, i.index as usize)).into_iter().collect(),
                    Member::Unnamed(_) => Vec::new(),
                }
            }
            Expr::Array(a) => a.elems.iter().flat_map(|e| self.value(e)).collect(),
            Expr::Let(l) => { let from = self.value(&l.expr); self.bind(&l.pat, &from); Vec::new() }
            Expr::If(i) => {
                let mut from = self.inside(|it| { it.value(&i.cond); it.block(&i.then_branch) });
                if let Some((_, other)) = &i.else_branch { from.extend(self.value(other)); }
                from
            }
            Expr::While(w) => { self.inside(|it| { it.value(&w.cond); it.block(&w.body) }); Vec::new() }
            Expr::ForLoop(f) => {
                let from = self.value(&f.expr);
                self.inside(|it| { it.bind(&f.pat, &from); it.block(&f.body) });
                Vec::new()
            }
            Expr::Match(m) => {
                let from = self.value(&m.expr);
                m.arms.iter().flat_map(|arm| self.inside(|it| { it.bind(&arm.pat, &from); if let Some((_, guard)) = &arm.guard { it.value(guard); } it.value(&arm.body) })).collect()
            }
            Expr::Assign(a) => { let from = self.value(&a.right); self.value(&a.left); for to in self.kept_in(&a.left) { self.go(&from, &to); } Vec::new() }
            Expr::Return(r) => {
                let from = r.expr.as_ref().map(|e| self.value(e)).unwrap_or_default();
                if let Some(Some(name)) = self.back.last().copied() { self.go(&from, &To::Back(name)); }
                Vec::new()
            }
            Expr::Struct(s) => {
                for f in &s.fields { let from = self.value(&f.expr); let to = To::Member(self.at(f.member.span())); self.go(&from, &to); }
                if let Some(rest) = &s.rest { self.value(rest); }
                Vec::new()
            }
            Expr::Await(a) => {
                let from = self.value(&a.base);
                if let Some(name) = self.call_of(&a.base) { self.found.waits.insert(name); }
                let place = self.at(a.await_token.span);
                self.go(&from, &To::Wait(place));
                Vec::new()
            }
            Expr::Call(c) => {
                let result = self.at(c.paren_token.span.open());
                // a name that isn't a variable: a function, or a type like Shop(f)
                let name = match &*c.func { Expr::Path(p) if p.path.get_ident().is_none_or(|i| self.var(&i.to_string()).is_none()) => p.path.segments.last().map(|s| &s.ident), _ => None };
                let Some(name) = name else {
                    let (from, start) = (self.value(&c.func), self.at(c.func.span()));
                    self.go(&from, &To::Run(start, result));
                    for one in &c.args { self.value(one); }
                    return vec![From::Result(result)];
                };
                let to = self.at(name.span());
                let wraps = WRAPS.iter().any(|w| name == w);
                let mut out = vec![From::Result(result), From::Made(to)];
                for (number, one) in c.args.iter().enumerate() {
                    let from = self.value(one);
                    self.go(&from, &To::Given { to, number, dot: false, holder: wraps.then(Vec::new) });
                    if wraps && number == 0 { out.extend(from.into_iter().map(|f| From::Through(to, Box::new(f)))); }
                }
                self.found.calls.push((to, result));
                out
            }
            Expr::MethodCall(m) => {
                let from = self.value(&m.receiver);
                let (name, to, result) = (m.method.to_string(), self.at(m.method.span()), self.at(m.paren_token.span.open()));
                if name == "poll" { self.go(&from, &To::Wait(to)); }
                let holder = KEEPS.contains(&name.as_str()).then(|| self.kept_in(&m.receiver));
                for (number, one) in m.args.iter().enumerate() {
                    let from = self.value(one);
                    self.go(&from, &To::Given { to, number, dot: true, holder: holder.clone() });
                }
                self.found.calls.push((to, result));
                let mut out = vec![From::Result(result), From::Made(to)];
                if SAME.contains(&name.as_str()) { out.extend(from.into_iter().map(|f| From::Through(to, Box::new(f)))); }
                out
            }
            Expr::Macro(m) => self.words(&m.mac),
            _ => { visit::visit_expr(self, e); Vec::new() }
        }
    }

    fn words(&mut self, m: &Macro) -> Vec<From> {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        let place = m.path.segments.last().map_or((0, 0), |s| self.at(s.ident.span()));
        if name == "select" {
            for (head, body) in branches(m.tokens.clone()) {
                self.inside(|it| {
                    // value = future, if ..
                    let part = |input: syn::parse::ParseStream| {
                        let pat = Pat::parse_multi(input)?;
                        input.parse::<Token![=]>()?;
                        let e: Expr = input.parse()?;
                        input.parse::<proc_macro2::TokenStream>()?;
                        Ok((pat, e))
                    };
                    if let Ok((pat, e)) = part.parse2(head) {
                        let from = it.value(&e);
                        if let Some(name) = it.call_of(&e) { it.found.waits.insert(name); }
                        it.go(&from, &To::Wait(place));
                        it.bind(&pat, &[]);
                    }
                    if let Ok(e) = syn::parse2::<Expr>(body) { it.value(&e); }
                });
            }
            return Vec::new();
        }
        if let Ok(list) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(m.tokens.clone()) {
            let from: Vec<From> = list.iter().flat_map(|e| self.value(e)).collect();
            if name == "join" || name == "try_join" {
                for one in &list { if let Some(name) = self.call_of(one) { self.found.waits.insert(name); } }
                self.go(&from, &To::Wait(place));
            }
            if name == "vec" || name == "pin" { return from }
            // what a macro makes of it, we can't see
            if list.iter().any(|e| matches!(e, Expr::Closure(_) | Expr::Async(_))) { self.go(&from, &To::Macro(name)); }
            return Vec::new();
        }
        if let Ok(stmts) = Block::parse_within.parse2(m.tokens.clone()) { self.block(&Block { brace_token: Default::default(), stmts }); }
        Vec::new()
    }
}

impl<'ast> Visit<'ast> for Reader<'_> {
    fn visit_expr(&mut self, e: &'ast Expr) { self.value(e); }
    fn visit_block(&mut self, b: &'ast Block) { self.block(b); }
    fn visit_macro(&mut self, m: &'ast Macro) { self.words(m); }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) { self.function(&f.sig, Some(&f.block)); }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) { self.function(&f.sig, Some(&f.block)); }
    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) { self.function(&f.sig, f.default.as_ref()); }
}

// --- through the whole project

pub type Thing = (usize, Option<usize>); // a tile, or a member of it
type Spot = (usize, At); // a file, and a place in it

// what the map knows about the names
pub trait Names {
    fn leads(&self, spot: Spot) -> Option<Thing>; // where this name leads, in the project
    fn outside(&self, spot: Spot) -> Option<String>; // or in a library: what that does with it
    fn function(&self, spot: Spot) -> Option<Thing>; // the function with its name here
    fn is_function(&self, thing: Thing) -> bool;
    fn has_self(&self, thing: Thing) -> bool;
    fn part(&self, thing: Thing, number: usize) -> Option<Thing>; // the first thing in a Shop(f)
    fn owner(&self, thing: Thing) -> Option<Thing>; // the type this function belongs to
    fn same(&self, thing: Thing) -> Vec<Thing>; // for a function of a trait: the ones of the types that have it
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Node { Made(Spot), Var(usize, usize), Member(Thing), Back(Spot), Gives(Thing), Result(Spot) }

enum Out { Go(Node), Run(Spot, Spot), Wait(Spot), Library(String) }

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Fate { pub runs: Vec<Spot>, results: Vec<Spot>, pub waits: Vec<Spot>, pub library: Vec<String> }

pub struct Ways { out: HashMap<Node, Vec<Out>>, known: HashMap<Spot, Fate>, busy: HashSet<Spot> }

const FAR: usize = 3000; // places to look at for one closure

impl Ways {
    pub fn new(files: &[&Moves], names: &dyn Names) -> Self {
        let mut it = Self { out: HashMap::new(), known: HashMap::new(), busy: HashSet::new() };
        let mut takes: HashMap<Thing, (usize, &Vec<Vec<usize>>)> = HashMap::new();
        for (file, moves) in files.iter().enumerate() {
            for (&name, list) in &moves.takes { if let Some(thing) = names.function((file, name)) { takes.insert(thing, (file, list)); } }
        }
        for (file, moves) in files.iter().enumerate() {
            for (from, to) in &moves.list {
                let Some(from) = source(file, from, names) else { continue };
                let mut out = Vec::new();
                target(file, to, names, &takes, &mut out);
                it.out.entry(from).or_default().extend(out);
            }
            for &(name, result) in &moves.calls {
                let Some(thing) = names.leads((file, name)).filter(|&t| names.is_function(t)) else { continue };
                for one in std::iter::once(thing).chain(names.same(thing)) { it.out.entry(Node::Gives(one)).or_default().push(Out::Go(Node::Result((file, result)))); }
            }
        }
        it
    }

    // who runs what's made here, or waits for it
    pub fn follow(&mut self, made: Spot) -> Fate {
        if let Some(fate) = self.known.get(&made) { return fate.clone() }
        if self.busy.len() > 12 || !self.busy.insert(made) { return Fate::default() } // it goes around in a circle
        let mut fate = Fate::default();
        let mut seen = HashSet::from([Node::Made(made)]);
        let mut todo = vec![Node::Made(made)];
        while let Some(node) = todo.pop() {
            if seen.len() > FAR { break }
            let mut next = Vec::new();
            for out in self.out.get(&node).into_iter().flatten() {
                match out {
                    Out::Go(to) => next.push(*to),
                    Out::Run(place, result) => if !fate.runs.contains(place) { fate.runs.push(*place); fate.results.push(*result); },
                    Out::Wait(place) => if !fate.waits.contains(place) { fate.waits.push(*place); },
                    Out::Library(words) => if !fate.library.contains(words) { fate.library.push(words.clone()); },
                }
            }
            // given back by a closure: it comes out where that one is called
            if let Node::Back(maker) = node { next.extend(self.follow(maker).results.into_iter().map(Node::Result)); }
            todo.extend(next.into_iter().filter(|&n| seen.insert(n)));
        }
        self.busy.remove(&made);
        // halfway through a circle: not the whole answer
        if self.busy.is_empty() { self.known.insert(made, fate.clone()); }
        fate
    }
}

fn source(file: usize, from: &From, names: &dyn Names) -> Option<Node> {
    Some(match from {
        From::Made(at) => Node::Made((file, *at)),
        From::Var(var) => Node::Var(file, *var),
        From::Member(at) => Node::Member(names.leads((file, *at)).filter(|t| t.1.is_some() && !names.is_function(*t))?),
        From::Part(at, number) => Node::Member(names.part(names.leads((file, *at))?, *number)?),
        From::Result(at) => Node::Result((file, *at)),
        From::Own(name, number) => Node::Member(names.part(names.owner(names.function((file, *name))?)?, *number)?),
        From::Through(at, inner) => { if names.leads((file, *at)).is_some() { return None } source(file, inner, names)? }
    })
}

fn target(file: usize, to: &To, names: &dyn Names, takes: &HashMap<Thing, (usize, &Vec<Vec<usize>>)>, out: &mut Vec<Out>) {
    match to {
        To::Var(var) => out.push(Out::Go(Node::Var(file, *var))),
        To::Member(at) => if let Some(thing) = names.leads((file, *at)).filter(|t| t.1.is_some()) { out.push(Out::Go(Node::Member(thing))); },
        To::Back(at) => out.push(Out::Go(names.function((file, *at)).map_or(Node::Back((file, *at)), Node::Gives))),
        To::Run(place, result) => out.push(Out::Run((file, *place), (file, *result))),
        To::Wait(place) => out.push(Out::Wait((file, *place))),
        To::Macro(name) => out.push(Out::Library(format!("where the macro {name}! puts it"))),
        To::Given { to, number, dot, holder } => match names.leads((file, *to)) {
            Some(thing) if names.is_function(thing) => {
                // Shop::open(shop, f): the first one is self
                let Some(number) = number.checked_sub(usize::from(!dot && names.has_self(thing))) else { return };
                for one in std::iter::once(thing).chain(names.same(thing)) {
                    let Some((file, list)) = takes.get(&one) else { continue };
                    out.extend(list.get(number).into_iter().flatten().map(|&var| Out::Go(Node::Var(*file, var))));
                }
            }
            Some(thing) => if let Some(part) = names.part(thing, *number) { out.push(Out::Go(Node::Member(part))); },
            None => match holder {
                Some(holder) => for to in holder { target(file, to, names, takes, out); },
                None => if let Some(words) = names.outside((file, *to)) { out.push(Out::Library(words)); },
            },
        },
    }
}

// What a library does with a closure you give it. Only for the ones everybody uses, from their own documentation.
// `path`: "core/option.rs", the package and the file it's in
pub fn library(path: &str, name: &str) -> String {
    let (package, file) = path.split_once('/').unwrap_or((path, ""));
    let std = matches!(package, "core" | "alloc" | "std");
    let words = match (package, file, name) {
        ("std", _, "spawn" | "spawn_unchecked") if file.starts_with("thread") => "on another thread",
        ("std", _, "scope" | "with" | "with_borrow" | "with_borrow_mut") if file.starts_with("thread") => "right there",
        ("std", _, "catch_unwind") => "right there",
        ("core", "option.rs" | "result.rs" | "bool.rs" | "bool/mod.rs", _) => "right there, once or not at all",
        ("core", "iter/traits/iterator.rs", "map" | "filter" | "filter_map" | "flat_map" | "take_while" | "skip_while" | "map_while" | "inspect" | "scan") => "for each one, but only when someone asks for the next",
        ("core", "iter/traits/iterator.rs" | "iter/traits/double_ended.rs", _) => "right there, for the ones it looks at",
        ("core", _, "from_fn" | "successors" | "repeat_with") if file.starts_with("iter/") => "each time someone asks for the next",
        (_, _, "sort_by" | "sort_by_key" | "sort_unstable_by" | "sort_unstable_by_key" | "sort_by_cached_key" | "retain" | "retain_mut" | "dedup_by" | "dedup_by_key" | "binary_search_by" | "binary_search_by_key" | "partition_point" | "or_insert_with" | "or_insert_with_key" | "and_modify") if std => "right there",
        ("core" | "std", _, "call_once" | "get_or_init" | "get_or_try_init") => "right there, the first time",
        ("tokio", _, "spawn" | "spawn_local" | "spawn_on") => "in another task",
        ("tokio", _, "spawn_blocking") => "on another thread",
        ("tokio", _, "block_on") => "right there, and it waits",
        _ if std => return format!("when {name} wants to, in the standard library"),
        _ => return format!("when {name} wants to, in the library {package}"),
    };
    words.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    // one file, and names that lead to what's called the same. Functions are (1000 + byte, None), members (byte, Some(0))
    struct Text<'a> { text: &'a str }
    impl Text<'_> {
        fn word(&self, at: At) -> &str { self.text[at.1..].split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap() }
        fn find(&self, start: &str, word: &str) -> Option<usize> { let all = format!("{start}{word}"); self.text.match_indices(&all).map(|m| m.0 + start.len()).find(|&at| self.word((0, at)) == word) }
    }
    impl Names for Text<'_> {
        fn leads(&self, (_, at): Spot) -> Option<Thing> {
            let word = self.word(at);
            self.find("fn ", word).map(|at| (1000 + at, None)).or_else(|| self.find("let_", word).map(|at| (at, Some(0)))).or_else(|| self.find("struct ", word).map(|at| (at, None)))
        }
        fn outside(&self, (_, at): Spot) -> Option<String> { Some(self.word(at).to_string()) }
        fn function(&self, (_, at): Spot) -> Option<Thing> { self.text[..at.1].ends_with("fn ").then_some((1000 + at.1, None)) }
        fn is_function(&self, thing: Thing) -> bool { thing.0 >= 1000 }
        fn has_self(&self, thing: Thing) -> bool { thing.0 >= 1000 && self.text[thing.0 - 1000..].split(')').next().unwrap().contains("self") }
        fn part(&self, thing: Thing, _: usize) -> Option<Thing> { Some((thing.0, Some(0))) }
        fn owner(&self, _: Thing) -> Option<Thing> { self.find("struct ", "Shop").map(|at| (at, None)) }
        fn same(&self, _: Thing) -> Vec<Thing> { Vec::new() }
    }

    // where the thing that starts at ¤ ends up
    fn fate(code: &str) -> String {
        let made = code.find('¤').unwrap();
        let text = code.replacen('¤', "", 1);
        let names = Text { text: &text };
        let moves = read(&syn::parse_file(&text).unwrap(), &text);
        let fate = Ways::new(&[&moves], &names).follow((0, (0, made)));
        let show = |word: &str, list: &[Spot]| list.iter().map(|s| format!("{word} {}", text[s.1.1..].chars().take(6).collect::<String>())).collect::<Vec<_>>();
        [show("run", &fate.runs), show("wait", &fate.waits), fate.library.iter().map(|l| format!("library {l}")).collect()].concat().join(", ")
    }

    #[test]
    fn follows_a_closure() {
        for (code, expected) in [
            ("fn f() { let a = ¤|| 1; let b = a; b(2); }", "run b(2); "),
            ("fn f() { go(1, ¤|| 1); } fn go(a: u8, b: F) { b(3); }", "run b(3); "),
            ("fn f() { x.go(¤|| 1); } fn go(&self, b: F) { b(3); }", "run b(3); "),
            ("fn f() { X::go(x, ¤|| 1); } fn go(&self, b: F) { b(3); }", "run b(3); "),
            ("fn f() { list.each(¤|| 1); }", "library each"),
            ("fn f() { go(Box::new(¤|| 1)); } fn go(b: F) { if a { let c = b.clone(); c(3) } }", "run c(3) }"),
            ("fn f() { let a = 1; { let a = ¤|| 1; } a(2); }", ""), // another a
            ("fn f() { let mut l = Vec::new(); l.push(¤|| 1); for one in &l { one(1); } }", "run one(1)"),
            ("fn f() { go(¤|| 1); } fn go(b: F) { go(b); }", ""), // around in a circle
            ("fn f() { go(¤|| 1); } fn go(b: F) { on(b); } fn on(c: F) { std::spawn(move || c(4)); }", "run c(4));"),
            ("struct Shop(F); fn f() { Shop(¤|| 1); } fn g(s: S) { let Shop(h) = s; h(1); }", "run h(1); "),
            ("struct Shop(F); fn f() { Shop(¤|| 1); } fn g(&self) { (self.0)(1); }", "run (self."),
            ("fn f() { test!(name, ¤|| 1); }", "library where the macro test! puts it"),
        ] { assert_eq!(fate(code), expected, "{code}"); }
    }

    #[test]
    fn follows_it_into_members_and_back() {
        let shop = "fn let_shop() {} "; // `shop` is a member here
        assert_eq!(fate(&format!("{shop}fn f() {{ A {{ shop: ¤|| 1 }}; }} fn g(&self) {{ (self.shop)(5); }}")), "run (self.");
        // given back by a closure that's kept, like the walkers in ripgrep
        assert_eq!(fate(&format!("{shop}fn f() {{ A {{ shop: || {{ let a = 1; Box::new(¤|| 2) }} }}; }} fn g(&self) {{ let v = (self.shop)(); v(7); }}")), "run v(7); ");
        assert_eq!(fate("fn f() { let v = make(); v(8); } fn make() -> F { ¤|| 1 }"), "run v(8); ");
        assert_eq!(fate(&format!("{shop}fn f() {{ A {{ shop: ¤work }}; }} fn work() {{}} fn g(&self) {{ (self.shop)(5); }}")), "run (self.");
    }

    #[test]
    fn knows_who_waits() {
        assert_eq!(fate("fn f() { let a = ¤async { 1 }; a.await; }"), "wait await;");
        assert_eq!(fate("async fn g() {} fn f() { let a = ¤g(); join!(a, b); }"), "wait join!(");
        assert_eq!(fate("fn f() { select! { a = ¤g() => {} _ = b => {} } }"), "wait select");
        assert_eq!(fate("fn f() { tokio::spawn(¤async { 1 }); }"), "library spawn");
        let moves = read(&syn::parse_file("fn f() { a().b().await?; c().context(1)?; d(); }").unwrap(), "fn f() { a().b().await?; c().context(1)?; d(); }");
        assert_eq!((moves.waits, moves.fails), (HashSet::from([(0, 13)]), HashSet::from([(0, 13), (0, 25)])));
    }
}
