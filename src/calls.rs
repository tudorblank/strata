use std::collections::HashMap;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;

use crate::outline::{at, At};

// Where a function is really called, and not only named: `run(parse())` calls both, `list.map(parse)` only passes it on.
// The name -> the place where all it needs is there, so where it starts to run. In `run(parse())` that's `parse` first.
// Looks at loose words, so it works inside every macro too
pub fn read(code: &syn::File, text: &str) -> HashMap<At, At> {
    let mut found = HashMap::new();
    look(code.to_token_stream(), &text.lines().collect::<Vec<_>>(), &mut found);
    found
}

fn look(words: TokenStream, lines: &[&str], found: &mut HashMap<At, At>) {
    let words: Vec<TokenTree> = words.into_iter().collect();
    for (i, word) in words.iter().enumerate() {
        match word {
            TokenTree::Group(group) => look(group.stream(), lines, found),
            TokenTree::Ident(name) => {
                if *name == "fn" || (i > 0 && is(&words[i - 1], "fn")) { continue } // a type like fn(), or where it's written
                let Some(TokenTree::Group(given)) = words.get(after_types(&words, i + 1)) else { continue };
                if given.delimiter() != Delimiter::Parenthesis { continue }
                let end = later(given.stream()).unwrap_or_else(|| given.span_close().start());
                found.insert(at(name.span().start(), lines), at(end, lines));
            }
            _ => {}
        }
    }
}

// list.collect::<Vec<_>>(): what comes after the types
fn after_types(words: &[TokenTree], from: usize) -> usize {
    let sign = |i: usize, c: char| matches!(words.get(i), Some(TokenTree::Punct(p)) if p.as_char() == c);
    if !(sign(from, ':') && sign(from + 1, ':') && sign(from + 2, '<')) { return from }
    let mut deep = 0;
    for i in from + 2..words.len() {
        if sign(i, '<') { deep += 1; }
        if sign(i, '>') && !sign(i - 1, '-') { deep -= 1; } // Fn() -> u8
        if deep == 0 { return i + 1 }
    }
    from
}

// What's in a closure or an `async` block runs when the one that gets it wants to, so never before that one:
// spawn(async { work() }) is `spawn` first. -> where the first of those starts
fn later(given: TokenStream) -> Option<proc_macro2::LineColumn> {
    let words: Vec<TokenTree> = given.into_iter().collect();
    let starts = (0..words.len()).filter(|&i| i == 0 || is(&words[i - 1], ","));
    starts.into_iter().find(|&start| {
        let mut i = start;
        while words.get(i).is_some_and(|w| ["static", "async", "move"].iter().any(|s| is(w, s))) { i += 1; }
        match words.get(i) {
            Some(TokenTree::Punct(p)) => p.as_char() == '|',
            Some(TokenTree::Group(g)) => i > start && g.delimiter() == Delimiter::Brace,
            _ => false,
        }
    }).map(|start| words[start].span().start())
}

fn is(word: &TokenTree, what: &str) -> bool {
    match word { TokenTree::Ident(name) => *name == what, TokenTree::Punct(p) => what.len() == 1 && what.starts_with(p.as_char()), _ => false }
}

#[cfg(test)]
mod tests {
    // the names that are called, in the order they run
    fn order(body: &str) -> String {
        let text = format!("fn f() {{ {body} }}");
        let mut found: Vec<_> = super::read(&syn::parse_file(&text).unwrap(), &text).into_iter().collect();
        found.sort_by_key(|(name, end)| (*end, *name));
        let word = |from: usize| text[from..].split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
        found.into_iter().map(|(name, _)| word(name.1)).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn a_name_is_not_a_call() {
        assert_eq!(order("a(b); list.map(C::d); let t = Table { e: g::<T> };"), "a map");
        assert_eq!(order("a::<Vec<fn() -> u8>>(); x.b::<T>(1); (x.field)(2); m!(q); m![c(d)];"), "a b c");
        assert_eq!(order("strange! { x = a() => b, else => fn c() {} }"), "a");
    }

    #[test]
    fn what_runs_first() {
        assert_eq!(order("run(parse());"), "parse run");
        assert_eq!(order("a().b(c()).d();"), "a c b d");
        assert_eq!(order("spawn(async move { work(load()) }); done();"), "spawn load work done");
        assert_eq!(order("a().each(|x| b(x)).last(move || c());"), "a each b last c");
        assert_eq!(order("a(b() || c());"), "b c a"); // no closure: an `or`
    }
}
