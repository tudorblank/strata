// splits code into colored parts. Names that lead somewhere get the color of what they lead to;
// names from libraries stay grey, so color means "you can go there"

export const PLAIN = 0, KEYWORD = 1, TEXT = 2, COMMENT = 3, FN = 4, TYPE = 5, VALUE = 6, MEMBER = 7, CHANGES = 8;

const KEYWORDS = new Set(`as async await break const continue crate dyn else enum extern false fn for if impl in let loop
match mod move mut pub ref return self Self static struct super trait true type union unsafe use where while`.split(/\s+/));
const PART = /\/\/.*|\/\*|b?r#*"|b?"|b?'(?:\\.[^']*|[^\\'])'|'\w+|[A-Za-z_]\w*!?|\d[\w.]*|\s+|./gu;

export function kindColor(kind) {
  if (kind === 'fn' || kind === 'macro') return FN;
  return kind === 'const' || kind === 'static' ? VALUE : TYPE;
}

export const memberColor = member => member.kind === 'field' || member.kind === 'variant' ? MEMBER : kindColor(member.kind);

function linkColor(text, link, tiles) {
  const [, , , to, , call, member] = link;
  if (member != null) return memberColor(tiles[to].members[member]);
  if (call) return FN;
  return KEYWORDS.has(text) ? KEYWORD : kindColor(tiles[to].kind); // Self
}

// -> for every line, a list of [column, text, color, link or null]
export function colorize(tile, tiles) {
  if (tile.parts) return tile.parts;
  let open = null; // what ends the comment or text we're inside of
  let own = false; // is the tile's own name colored yet
  let after = '';
  let top = tile.kind === 'fn'; // still in its first lines, before the {
  tile.parts = tile.code.map((line, number) => {
    const links = tile.links.filter(l => l[0] === number);
    const members = tile.members.filter(m => m.at?.[0] === number);
    const parts = [];
    let at = 0;
    const add = (text, color, link = null) => {
      const last = parts[parts.length - 1];
      if (last && last[2] === color && !last[3] && !link) last[1] += text;
      else parts.push([at, text, color, link]);
      at += text.length;
    };
    while (at < line.length) {
      if (open) {
        const color = open === '*/' ? COMMENT : TEXT;
        let end = line.indexOf(open, at);
        while (open === '"' && end > 0 && escaped(line, end)) end = line.indexOf(open, end + 1);
        if (end < 0) { add(line.slice(at), color); break; }
        add(line.slice(at, end + open.length), color);
        open = null;
        continue;
      }
      PART.lastIndex = at;
      const text = PART.exec(line)[0];
      const link = links.find(l => l[1] === at), member = members.find(m => m.at[1] === at);
      if (member) add(text, memberColor(member));
      else if (link) add(line.slice(at, Math.max(link[2], at + 1)), linkColor(text, link, tiles), link);
      else if (text.startsWith('//')) add(text, COMMENT);
      else if (text === '/*') { add(text, COMMENT); open = '*/'; }
      else if (text.endsWith('"')) { add(text, TEXT); open = '"' + '#'.repeat(text.split('#').length - 1); }
      else if (/^b?'.*'$|^\d/.test(text)) add(text, TEXT);
      // `&mut` in a signature: it can change what you give it
      else if (text === 'mut' && top && /&('\w+ )?$/.test(line.slice(0, at))) add(text, CHANGES);
      else if (KEYWORDS.has(text)) add(text, KEYWORD);
      else if (!own && text === tile.name && after !== '') { add(text, kindColor(tile.kind)); own = true; }
      else add(text, PLAIN);
      if (KEYWORDS.has(text)) after = text;
    }
    if (/[{;]\s*$/.test(line) && after) top = false;
    return parts;
  });
  return tile.parts;
}

function escaped(line, at) {
  let slashes = 0;
  while (line[at - 1 - slashes] === '\\') slashes++;
  return slashes % 2 === 1;
}
