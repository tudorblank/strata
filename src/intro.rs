// Reads what a project says about itself: the comments on top of a file, and its README. Markdown goes in, and pieces come
// out that can be drawn one below the other

#[derive(Clone, PartialEq, Debug)]
pub enum Part {
    Title(String),
    Text(String), // names of code still have a ` on both sides
    Point(String), // of a list
    Code(Vec<String>),
}

impl Part {
    pub fn lines(&self) -> usize { match self { Part::Code(lines) => lines.len(), Part::Title(t) | Part::Text(t) | Part::Point(t) => t.chars().count().div_ceil(50).max(1) } }
    pub fn text(&self) -> String { match self { Part::Code(lines) => lines.join(" "), Part::Title(t) | Part::Text(t) | Part::Point(t) => t.replace('`', "") } }
}

pub fn read(text: &str) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    let mut open: Option<Part> = None; // the one we're still in
    let mut fence: Option<(String, bool)> = None; // how it ends, and is it Rust
    let mut empty = true; // the line before
    for line in text.lines() {
        let bare = line.trim();
        if let Some((end, rust)) = &fence {
            if bare.starts_with(end.as_str()) && bare.trim_matches(['`', '~']).is_empty() { fence = None; finish(&mut open, &mut out); continue }
            // `# use shop::Cart;` is only there so that the example compiles
            let hidden = *rust && (bare == "#" || bare.starts_with("# "));
            if let (false, Some(Part::Code(lines))) = (hidden, &mut open) { lines.push(line.trim_end().replace('\t', "    ")); }
            continue;
        }
        let ticks = bare.chars().take_while(|c| *c == '`' || *c == '~').count();
        if ticks >= 3 {
            finish(&mut open, &mut out);
            let kind = bare[ticks..].trim();
            let rust = kind.split(',').all(|w| matches!(w.trim(), "" | "rust" | "no_run" | "ignore" | "should_panic" | "compile_fail") || w.trim().starts_with("edition"));
            fence = Some((bare[..ticks].into(), rust));
            open = Some(Part::Code(Vec::new()));
            continue;
        }
        let was_empty = std::mem::replace(&mut empty, bare.is_empty());
        if bare.is_empty() { if !matches!(open, Some(Part::Code(_))) { finish(&mut open, &mut out); } continue }
        // far to the right, after an empty line: code
        if (line.starts_with("    ") || line.starts_with('\t')) && (matches!(open, Some(Part::Code(_))) || (was_empty && !matches!(out.last(), Some(Part::Point(_))))) {
            let line = line.strip_prefix("    ").or(line.strip_prefix('\t')).unwrap_or(line).trim_end().to_string();
            match &mut open { Some(Part::Code(lines)) => { if was_empty { lines.push(String::new()); } lines.push(line); } _ => { finish(&mut open, &mut out); open = Some(Part::Code(vec![line])); } }
            continue;
        }
        if matches!(open, Some(Part::Code(_))) { finish(&mut open, &mut out); }
        // a table: only in columns if it stays how it is
        if bare.starts_with('|') { finish(&mut open, &mut out); if let Some(Part::Code(lines)) = out.last_mut().filter(|_| !was_empty) { lines.push(bare.into()); } else { out.push(Part::Code(vec![bare.into()])); } continue }
        // a line below makes a title of it
        if bare.len() > 2 && (bare.bytes().all(|b| b == b'=') || bare.bytes().all(|b| b == b'-')) {
            if let Some(Part::Text(text)) = open.take() { out.push(Part::Title(clean(&text))); }
            continue;
        }
        let deep = bare.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&deep) && bare[deep..].starts_with(' ') { finish(&mut open, &mut out); out.push(Part::Title(clean(bare[deep..].trim().trim_end_matches('#').trim_end()))); continue }
        // [a]: https://... and pictures, and HTML
        if (bare.starts_with('[') && bare.contains("]:")) || bare.starts_with("[![") || bare.starts_with("![") || bare.starts_with("[<") || bare.starts_with('<') || bare.starts_with("***") || bare.starts_with("[!") { finish(&mut open, &mut out); continue }
        let bare = bare.trim_start_matches("> ");
        let number = bare.chars().take_while(char::is_ascii_digit).count();
        let point = ["* ", "- ", "+ "].iter().find_map(|s| bare.strip_prefix(s)).map(String::from).or_else(|| (number > 0 && bare[number..].starts_with(". ")).then(|| bare.to_string()));
        if let Some(words) = point { finish(&mut open, &mut out); open = Some(Part::Point(words)); continue }
        match &mut open { Some(Part::Text(text) | Part::Point(text)) => { text.push(' '); text.push_str(bare); } _ => open = Some(Part::Text(bare.into())) }
    }
    finish(&mut open, &mut out);
    out
}

fn finish(open: &mut Option<Part>, out: &mut Vec<Part>) {
    let part = match open.take() {
        Some(Part::Code(mut lines)) => { while lines.last().is_some_and(|l| l.trim().is_empty()) { lines.pop(); } if lines.is_empty() { return } Part::Code(lines) }
        Some(Part::Text(text)) => Part::Text(clean(&text)),
        Some(Part::Point(text)) => Part::Point(clean(&text)),
        _ => return,
    };
    if part != Part::Text(String::new()) && part != Part::Point(String::new()) { out.push(part); }
}

// [`World`](link) and **World** become `World` and World. What's between ` stays how it is
fn clean(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut code = false;
    let mut at = 0;
    // where the one that opens here ends
    let end = |from: usize, open: char, close: char| { let mut deep = 0; (from..letters.len()).find(|&i| { if letters[i] == open { deep += 1; } else if letters[i] == close { deep -= 1; } deep == 0 }) };
    let mut skip: Vec<(usize, usize)> = Vec::new(); // where a link ends, and where to go on
    while at < letters.len() {
        if let Some(&(_, on)) = skip.last().filter(|s| s.0 == at) { skip.pop(); at = on; continue }
        let c = letters[at];
        let side = |i: Option<usize>| i.and_then(|i| letters.get(i)).is_none_or(|c| c.is_whitespace());
        match c {
            '`' => { code = !code; out.push(c); }
            _ if code => out.push(c),
            '\\' if letters.get(at + 1).is_some_and(|n| n.is_ascii_punctuation()) => { at += 1; out.push(letters[at]); }
            '*' if !(side(at.checked_sub(1)) && side(Some(at + 1))) => {}
            '[' => match end(at, '[', ']') {
                Some(close) => {
                    let on = match letters.get(close + 1) { Some('(') => end(close + 1, '(', ')'), Some('[') => end(close + 1, '[', ']'), _ => None };
                    skip.push((close, on.unwrap_or(close) + 1));
                }
                None => out.push(c),
            },
            _ => out.push(c),
        }
        at += 1;
    }
    out.replace("``", "").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_of_a_text() {
        let text = |t: &str| Part::Text(t.into());
        let parts = read(" # Shop\n\n [![x](y)](z)\n A *whole* [`Cart`](a::Cart), see [the rules][r] and `a[0] * b`.\n Two lines.\n\n [r]: http://a\n\n * one\n   goes on\n * two [ odd\n\n 1. first\n\n ```rust\n # use a::b;\n let a = 1;\n\n ```\n\n End\n ---\n <p>\n");
        assert_eq!(parts, [
            Part::Title("Shop".into()), text("A whole `Cart`, see the rules and `a[0] * b`. Two lines."), Part::Point("one goes on".into()), Part::Point("two [ odd".into()), Part::Point("1. first".into()),
            Part::Code(vec![" let a = 1;".into()]), Part::Title("End".into()),
        ]);
        assert_eq!(read("Text\n\n    code\n\n    more\nEnd"), [text("Text"), Part::Code(vec!["code".into(), String::new(), "more".into()]), text("End")]);
        assert_eq!(read("| a | b |\n|---|---|\n| 1 | 2 |"), [Part::Code(vec!["| a | b |".into(), "|---|---|".into(), "| 1 | 2 |".into()])]);
    }

    // whatever somebody writes
    #[test]
    fn strange_texts() {
        for text in ["", "```", "~~~~\n```\n", "[", "]", "[a](", "[a][", "[[a](b)", "**", "*", "`", "\\", "#", "####### a", "-", "1.", "|", "ă*î*[ș](ț)`", "    ", "\t", "[a]()[b]()", "[[a]](b)(c)", "[![a](b)](c) d"] { read(text); read(&text.repeat(3)); clean(text); }
        assert_eq!(clean("[a](b) and [[c](d)](e) f"), "a and c f");
        assert_eq!(clean("2 * 3 \\* 4"), "2 * 3 * 4");
    }
}
