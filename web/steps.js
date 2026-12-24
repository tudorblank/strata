import { el, fullName, memberName } from './panel.js';
import { stepOf, tileOf } from './graph.js';

const ROOM = 32; // about this many cards. The rest opens when you ask for it

// Next to the map: how one thing leads to another, as a straight strip you read from top to bottom.
// What's above calls what's below, always. Between two cards is the line of code that does it.
// A step to the right means: there are several, in the order they're written.
export class Steps {
  constructor(root, actions) { this.root = root; this.actions = actions; }

  get open() { return !this.root.hidden; }

  hide() { this.root.hidden = true; document.body.classList.remove('stepping'); }

  // `above` and `below`: trees that start at `start`. See `grow`
  show(map, title, { start, above, below, same }) {
    this.map = map;
    const rows = [];
    if (above) rows.push(...this.flat(above, true).slice(0, -1));
    const at = rows.length;
    for (const row of rows) if (row.parent == null) row.parent = at;
    rows.push({ ...(start ?? {}), indent: 0, parent: null, chosen: true });
    if (below) for (const row of this.flat(below, false).slice(1)) rows.push({ ...row, parent: row.parent + at });
    if (!start) rows.splice(at, 1); // several starts: they are in the trees

    const scroll = same ? this.body?.scrollTop : null;
    this.body = el('div', { className: 'strip' });
    this.cards = rows.map(row => this.card(row));
    rows.forEach((row, i) => {
      const label = this.label(row);
      const parts = row.up ? [this.cards[i], label] : [label, this.cards[i]];
      this.body.append(...parts.filter(Boolean));
    });
    this.root.replaceChildren(el('header', {}, el('b', { textContent: title }), el('button', { textContent: '×', title: 'Back to normal (Esc)', onclick: () => this.actions.mode(null) })), this.body);
    this.root.hidden = false;
    document.body.classList.add('stepping');
    this.rows = rows;
    this.wire();
    const chosen = this.cards[rows.findIndex(r => r.chosen)];
    if (scroll != null) this.body.scrollTop = scroll;
    else if (above && chosen) this.body.scrollTop = chosen.offsetTop + chosen.offsetHeight - this.body.clientHeight + 40;
  }

  // a tree -> rows. What leads here is written the other way around: the callers first
  flat(tree, up) {
    const rows = [];
    const walk = (node, indent, parent) => {
      const at = rows.length;
      rows.push({ ...node, indent, parent, up });
      // one way on: straight down. Several: a step to the right
      const next = indent + (node.next.length > 1 ? 1 : 0);
      for (const child of node.next) walk(child, next, at);
    };
    walk(tree, 0, null);
    if (!up) return rows;
    const last = rows.length - 1;
    return rows.map(row => ({ ...row, parent: row.parent == null ? null : last - row.parent })).reverse();
  }

  label(row) {
    if (!row.why && !row.lines) return null;
    const box = el('div', { className: 'between' });
    box.style.marginLeft = `${22 * Math.min(row.indent, 9) + 34}px`;
    box.append(...(row.lines ?? [el('span', { className: 'dim', textContent: row.why })]));
    return box;
  }

  card(row) {
    const { actions } = this, box = row.box;
    const card = el('div', { className: 'card' + (row.chosen ? ' chosen' : '') + (row.again ? ' again' : ''), tabIndex: 0 });
    card.style.marginLeft = `${22 * Math.min(row.indent, 9)}px`;
    if (!box) { card.append(el('p', { textContent: row.text })); return card; }
    const tile = box.tile ?? box.parent.tile, member = box.member;
    const name = box.tile ? fullName(tile) : memberName(box), file = this.map.files[tile.file];
    const changes = (member ? member.takes : tile.takes) === '&mut self';
    card.append(el('div', {}, el('b', { className: member?.kind ?? tile.kind, textContent: name }),
      changes && !row.again ? el('i', { title: `Can change its ${tile.owner}` }) : '',
      el('small', { textContent: row.again ? 'see above or below' : `${file.folder}/${file.name}` })));
    const about = row.again ? '' : sentence(tile, member);
    if (about) card.append(el('p', { textContent: about }));
    if (row.chips?.length) card.append(el('p', { className: 'chips' }, ...row.chips.map(chip => {
      const other = chip.box.tile ?? chip.box.parent.tile;
      const one = el('button', { className: other.kind, textContent: chip.box.tile ? fullName(other) : memberName(chip.box), onclick: e => { e.stopPropagation(); actions.goBox(chip.box); } });
      one.onmouseenter = () => actions.look(chip.box, one); one.onmouseleave = () => actions.look(null);
      return one;
    })));
    if (row.more) card.append(el('button', { className: 'open', textContent: `${row.more} more ${row.up ? 'above' : 'below'}`, onclick: e => { e.stopPropagation(); actions.unfold(row.key); } }));
    card.onclick = () => actions.goBox(box);
    card.onmouseenter = () => { this.light(card); actions.look(box, card); };
    card.onmouseleave = () => { this.light(null); actions.look(null); };
    card.onfocus = () => { this.light(card); actions.point(tile); };
    return card;
  }

  // the arrows, drawn behind the cards
  wire() {
    const draw = (name, set) => { const e = document.createElementNS('http://www.w3.org/2000/svg', name); for (const k in set) e.setAttribute(k, set[k]); return e; };
    const svg = draw('svg', { width: this.body.scrollWidth, height: this.body.scrollHeight });
    this.wires = this.rows.map((row, i) => {
      if (row.parent == null) return null;
      const child = this.cards[i], parent = this.cards[row.parent];
      const middle = child.offsetTop + Math.min(20, child.offsetHeight / 2), x = parent.offsetLeft + 13;
      const beside = child.offsetLeft > parent.offsetLeft;
      const top = parent.offsetTop, bottom = top + parent.offsetHeight;
      const path = row.up
        ? beside ? `M${child.offsetLeft} ${middle}H${x + 8}Q${x} ${middle} ${x} ${middle + 8}V${top - 7}` : `M${x} ${child.offsetTop + child.offsetHeight}V${top - 7}`
        : beside ? `M${x} ${bottom}V${middle - 8}Q${x} ${middle} ${x + 8} ${middle}H${child.offsetLeft - 7}` : `M${x} ${bottom}V${child.offsetTop - 7}`;
      const [hx, hy, side] = row.up ? [x, top - 1, 0] : beside ? [child.offsetLeft - 1, middle, 1] : [x, child.offsetTop - 1, 0];
      const head = side ? `M${hx} ${hy}l-8 -4v8z` : `M${hx} ${hy}l-4 -8h8z`;
      const wire = draw('g', { class: row.dash ? 'dash' : '' });
      wire.append(draw('path', { d: path }), draw('path', { d: head, class: 'head' }));
      svg.append(wire);
      return wire;
    });
    this.body.prepend(svg);
  }

  // the way between a card and where it all starts
  light(card) {
    const on = new Set();
    for (let i = this.cards.indexOf(card); i >= 0 && !on.has(i); i = this.rows[i].parent ?? -1) on.add(i);
    this.wires.forEach((wire, i) => wire?.classList.toggle('on', on.has(i)));
    // and the same way on the map
    this.actions.trail([...on].map(i => [this.rows[i], this.rows[this.rows[i].parent]]).filter(([a, b]) => a.box && b?.box)
      .map(([a, b]) => a.up ? { from: a.box, to: b.box, out: false } : { from: b.box, to: a.box, out: true }));
  }

  // true: that key was for the strip
  key(e) {
    if (!this.open || e.altKey) return false;
    const here = this.cards.indexOf(document.activeElement);
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      const start = here >= 0 ? here : this.rows.findIndex(r => r.chosen);
      const card = this.cards[Math.min(this.cards.length - 1, Math.max(0, start + (e.key === 'ArrowDown' ? 1 : -1)))];
      card?.focus({ preventScroll: true }); card?.scrollIntoView({ block: 'nearest' });
      return true;
    }
    if (e.key === 'Enter' && here >= 0) { this.cards[here].click(); return true; }
    return false;
  }
}

// a tree of what comes next. `next(key)` -> [{ key, box, lines or why }], in order.
// The nearest ones first, until there's enough. A function that's there already isn't opened twice
export function grow(start, next, { opened = new Set(), small = () => false } = {}) {
  const root = { ...start, next: [] }, seen = new Set([start.key]), queue = [root];
  let cards = 1;
  for (const node of queue) { // grows while we walk
    const all = next(node.key), fresh = all.filter(n => !seen.has(n.key));
    node.chips = all.filter(n => small(n.key));
    const list = all.filter(n => !small(n.key));
    // a straight way on is never cut
    if (node !== root && list.length > 1 && cards + list.length > ROOM && !opened.has(node.key)) { node.more = list.length; continue; }
    for (const one of list) {
      const child = { ...one, next: [], again: seen.has(one.key) };
      node.next.push(child); cards++;
      if (child.again) continue;
      seen.add(one.key);
      if (cards < 400) queue.push(child);
    }
    if (!fresh.length && !node.next.length) node.more = 0;
  }
  return root;
}

// the first sentence of the comment above it
export function sentence(tile, member = null) {
  if (member) return member.ty || '';
  const comment = tile.code.slice(0, tile.code.findIndex(l => !l.startsWith('//'))).map(l => l.replace(/^\/\/[/!]? ?/, '')).join(' ');
  const first = /^.*?[.!?](?= |$)/.exec(comment)?.[0] ?? comment;
  return tile.note || first.replace(/[.:]$/, '') || (tile.gives ? `→ ${tile.gives}` : '');
}
