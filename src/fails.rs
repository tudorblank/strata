use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{Expr, Macro, Token};

use crate::outline::{at, At};

// where a function can stop halfway
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fail {
    Pass = 0,  // `?`: gives the problem to whoever called
    Crash = 1, // unwrap, expect, panic!: the program stops, if it ever gets there
    Index = 2, // a[i]: only if there's no such place
}

#[derive(Clone, Copy, Debug)]
pub struct Place { pub at: At, pub length: usize, pub fail: Fail }

pub struct Fails<'a> { lines: &'a [&'a str], found: Vec<Place> }

impl<'a> Fails<'a> {
    pub fn read(block: &syn::Block, lines: &'a [&'a str]) -> Vec<Place> {
        let mut it = Self { lines, found: Vec::new() };
        it.visit_block(block);
        it.found.sort_by_key(|p| p.at);
        it.found
    }

    fn note(&mut self, span: proc_macro2::Span, length: usize, fail: Fail) {
        self.found.push(Place { at: at(span.start(), self.lines), length, fail });
    }
}

const CRASH: [&str; 7] = ["panic", "unreachable", "todo", "unimplemented", "assert", "assert_eq", "assert_ne"];

impl<'ast> Visit<'ast> for Fails<'_> {
    fn visit_expr(&mut self, e: &'ast Expr) {
        match e {
            Expr::Try(t) => self.note(t.question_token.span, 1, Fail::Pass),
            Expr::Index(i) => self.note(i.bracket_token.span.open(), 1, Fail::Index),
            Expr::MethodCall(m) => {
                let name = m.method.to_string();
                if matches!(name.as_str(), "unwrap" | "expect" | "unwrap_err" | "expect_err") { self.note(m.method.span(), name.len(), Fail::Crash); }
            }
            _ => {}
        }
        visit::visit_expr(self, e);
    }

    fn visit_macro(&mut self, m: &'ast Macro) {
        if let Some(last) = m.path.segments.last() {
            let name = last.ident.to_string();
            if CRASH.contains(&name.as_str()) { self.note(last.ident.span(), name.len() + 1, Fail::Crash); }
        }
        // what's in it can fail too: println!("{}", a.unwrap())
        if let Ok(list) = Punctuated::<Expr, Token![,]>::parse_terminated.parse2(m.tokens.clone()) {
            for one in &list { self.visit_expr(one); }
        }
    }

    fn visit_item(&mut self, _: &'ast syn::Item) {} // a function in a function: its own business
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_what_can_fail() {
        let read = |body: &str| {
            let block: syn::Block = syn::parse_str(body).unwrap();
            Fails::read(&block, &[body]).into_iter().map(|p| (body[p.at.1..][..p.length].to_string(), p.fail)).collect::<Vec<_>>()
        };
        let one = |text: &str, fail| vec![(text.to_string(), fail)];
        assert_eq!(read("{ a.open()?; }"), one("?", Fail::Pass));
        assert_eq!(read("{ a.unwrap(); }"), one("unwrap", Fail::Crash));
        assert_eq!(read("{ println!(\"{}\", a.expect(\"b\")); }"), one("expect", Fail::Crash));
        assert_eq!(read("{ if a { todo!() } }"), one("todo!", Fail::Crash));
        assert_eq!(read("{ b[a]; }"), one("[", Fail::Index));
        assert!(read("{ a.unwrap_or(1); let b = [1, 2]; }").is_empty());
    }
}
