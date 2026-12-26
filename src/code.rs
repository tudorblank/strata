use crate::data::{Kind, Link, Map, Member, Tile};

// Splits code into colored parts. Names that lead somewhere get the color of what they lead to;
// names from libraries stay grey, so color means "you can go there"

pub const PLAIN: usize = 0;
pub const KEYWORD: usize = 1;
pub const TEXT: usize = 2;
pub const COMMENT: usize = 3;
pub const FN: usize = 4;
pub const TYPE: usize = 5;
pub const VALUE: usize = 6;
pub const MEMBER: usize = 7;
pub const CHANGES: usize = 8;

const KEYWORDS: [&str; 39] = ["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop",
    "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "union", "unsafe", "use", "where", "while"];

#[derive(Clone, PartialEq, Debug)]
pub struct Part { pub at: usize, pub text: String, pub color: usize, pub link: Option<usize> } // `link`: which one of the tile's

pub fn kind_color(kind: Kind) -> usize {
    match kind { Kind::Fn | Kind::Macro => FN, Kind::Const | Kind::Static => VALUE, _ => TYPE }
}
pub fn member_color(member: &Member) -> usize { if matches!(member.kind, Kind::Field | Kind::Variant) { MEMBER } else { kind_color(member.kind) } }

fn keyword(text: &str) -> bool { KEYWORDS.contains(&text) }

fn link_color(text: &str, link: &Link, map: &Map) -> usize {
    match link.member {
        Some(m) => member_color(&map.tiles[link.to].members[m]),
        None if link.call => FN,
        None if keyword(text) => KEYWORD, // Self
        None => kind_color(map.tiles[link.to].kind),
    }
}

// what the next word, sign or space is: how many letters it has
fn next(line: &[char]) -> usize {
    let get = |i: usize| line.get(i).copied().unwrap_or('\0');
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let run = |from: usize, fits: &dyn Fn(char) -> bool| from + line.iter().skip(from).take_while(|&&c| fits(c)).count();
    let first = get(0);
    if first == '/' && get(1) == '/' { return line.len() }
    if first == '/' && get(1) == '*' { return 2 }
    // b"..", r#".."#, br".."
    let start = usize::from(first == 'b');
    if get(start) == 'r' {
        let end = run(start + 1, &|c| c == '#');
        if get(end) == '"' { return end + 1 }
    }
    if get(start) == '"' { return start + 1 }
    if get(start) == '\'' {
        if get(start + 1) == '\\' && line.len() > start + 2 {
            if let Some(more) = line.iter().skip(start + 3).position(|&c| c == '\'') { return start + 3 + more + 1 }
        } else if line.len() > start + 2 && !matches!(get(start + 1), '\\' | '\'') && get(start + 2) == '\'' { return start + 3 }
    }
    if first == '\'' && word(get(1)) { return run(1, &word) }
    if first.is_ascii_alphabetic() || first == '_' { let end = run(1, &word); return end + usize::from(get(end) == '!') }
    if first.is_ascii_digit() { return run(1, &|c| word(c) || c == '.') }
    if first.is_whitespace() { return run(1, &char::is_whitespace) }
    1
}

// for every line, its parts
pub fn colorize(tile: &Tile, map: &Map) -> Vec<Vec<Part>> {
    let mut open: Option<Vec<char>> = None; // what ends the comment or text we're inside of
    let mut own = false; // is the tile's own name colored yet
    let mut after = false;
    let mut top = tile.kind == Kind::Fn; // still in its first lines, before the {
    tile.code.iter().enumerate().map(|(number, code)| {
        let line: Vec<char> = code.chars().collect();
        let mut parts: Vec<Part> = Vec::new();
        let mut at = 0;
        let mut add = |at: &mut usize, end: usize, color: usize, link: Option<usize>| {
            let text: String = line[*at..end].iter().collect();
            match parts.last_mut() {
                Some(last) if last.color == color && last.link.is_none() && link.is_none() => last.text += &text,
                _ => parts.push(Part { at: *at, text, color, link }),
            }
            *at = end;
        };
        while at < line.len() {
            if let Some(ending) = &open {
                let color = if ending[0] == '*' { COMMENT } else { TEXT };
                let ends = |i: usize| line[i..].starts_with(ending) && !(ending.len() == 1 && i > 0 && line[..i].iter().rev().take_while(|&&c| c == '\\').count() % 2 == 1);
                let Some(end) = (at..line.len()).find(|&i| ends(i)) else { add(&mut at, line.len(), color, None); break };
                let end = end + ending.len();
                add(&mut at, end, color, None);
                open = None;
                continue;
            }
            let end = at + next(&line[at..]).max(1);
            let text: String = line[at..end].iter().collect();
            let link = tile.links.iter().position(|l| l.line == number && l.start == at);
            if let Some(member) = tile.members.iter().find(|m| m.at == Some((number, at))) { add(&mut at, end, member_color(member), None); }
            else if let Some(link) = link {
                let l = &tile.links[link];
                let end = l.end.max(at + 1).min(line.len());
                add(&mut at, end, link_color(&text, l, map), Some(link));
            }
            else if text.starts_with("//") { add(&mut at, end, COMMENT, None); }
            else if text == "/*" { add(&mut at, end, COMMENT, None); open = Some(vec!['*', '/']); }
            else if text.ends_with('"') {
                let hashes = text.matches('#').count();
                add(&mut at, end, TEXT, None);
                open = Some(std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect());
            }
            else if (text.ends_with('\'') && text.len() > 1) || text.starts_with(|c: char| c.is_ascii_digit()) { add(&mut at, end, TEXT, None); }
            // `&mut` in a signature: it can change what you give it
            else if text == "mut" && top && after_reference(&line[..at]) { add(&mut at, end, CHANGES, None); }
            else if keyword(&text) { add(&mut at, end, KEYWORD, None); }
            else if !own && after && text == tile.name { add(&mut at, end, kind_color(tile.kind), None); own = true; }
            else { add(&mut at, end, PLAIN, None); }
            after |= keyword(&text);
        }
        if after && code.trim_end().ends_with(['{', ';']) { top = false; }
        parts
    }).collect()
}

// & or &'a, with a space behind it
fn after_reference(before: &[char]) -> bool {
    let text: String = before.iter().collect();
    if text.ends_with('&') { return true }
    let Some(text) = text.strip_suffix(' ') else { return false };
    let label = text.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
    label.len() < text.len() && label.ends_with("&'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_a_line() {
        let cut = |text: &str| { let line: Vec<char> = text.chars().collect(); let (mut at, mut out) = (0, Vec::new()); while at < line.len() { let n = next(&line[at..]); out.push(line[at..at + n].iter().collect::<String>()); at += n; } out };
        assert_eq!(cut("let a = b'x'; // y"), ["let", " ", "a", " ", "=", " ", "b'x'", ";", " ", "// y"]);
        assert_eq!(cut("r#\"a"), ["r#\"", "a"]);
        assert_eq!(cut("&'a str, '\\n', '\\'', 1.5_f32, vec![ș]"), ["&", "'a", " ", "str", ",", " ", "'\\n'", ",", " ", "'\\''", ",", " ", "1.5_f32", ",", " ", "vec!", "[", "ș", "]"]);
        assert_eq!(cut("'"), ["'"]);
        assert_eq!(cut("'\\"), ["'", "\\"]);
        assert!(after_reference(&['&', '\'', 'a', ' ']) && after_reference(&['&']) && !after_reference(&['a', ' ']));
    }
}
