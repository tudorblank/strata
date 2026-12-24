import { colorize } from './code.js';
import { BORROW, CHANGE, CRASH, INDEX, LEND, MAKE, MAY, PASS, READ, SHARE, WEAK, tileOf } from './graph.js';

export const el = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
// Cart.total, Order::Paid, Order::Paid.by, Animal::talk
export const memberName = ({ member, parent, name }) => parent.tile.name
  + (member.inside != null ? '::' + parent.members[member.inside].name : '') + (member.kind === 'field' ? '.' : '::') + name;
export const fullName = tile => (tile.owner && tile.owner !== tile.name ? tile.owner + '::' : '') + tile.name;
const TYPES = ['struct', 'enum', 'union', 'trait'];
const KINDS = { struct: 'struct', enum: 'enum', trait: 'trait: what several types have in common', fn: 'function', const: 'constant', static: 'global value', type: 'type name', impl: 'small impl', macro: 'macro', field: 'member', variant: 'variant' };

// the right side: what's selected, and everything one step away from it
export class Panel {
  constructor(root, actions) { this.root = root; this.actions = actions; }

  show(map, plan, box, links, mode, data) {
    this.map = map;
    const what = [box, mode?.kind, map]; // the same thing again: don't jump to the top
    const views = { down: 'steps', up: 'steps', holds: 'holds', way: 'way', impact: 'impact', text: 'text', list: 'unused', arrow: 'arrow' };
    const rows = mode ? this[views[mode.kind]](box, mode, data) : !box ? this.intro(plan) : box.member ? this.member(box, links) : box.tile ? this.tile(box.tile, links) : this.box(box, plan);
    this.root.replaceChildren(...rows.flat(3).filter(Boolean));
    if (!this.what?.every((w, i) => w === what[i])) this.root.scrollTop = 0;
    this.what = what;
  }

  // buttons for what you can ask about the selected thing
  tools(...list) { return el('div', { className: 'tools' }, ...list.filter(Boolean).map(([text, title, onclick, key]) => el('button', { title, onclick }, el('span', { textContent: text }), key ? el('kbd', { textContent: key }) : ''))); }

  // a long list starts short, and the rest is only made when you ask for it
  long(list, most = 12, make = row => row) {
    const rows = part => part.flatMap(make);
    if (list.length <= most + 2) return rows(list);
    const more = el('button', { className: 'row more', textContent: `${list.length - most} more`, onclick: () => more.replaceWith(...rows(list.slice(most))) });
    return [...rows(list.slice(0, most)), more];
  }

  back(text = 'Back to normal') { return el('button', { className: 'wide on', textContent: text, title: 'Esc', onclick: () => this.actions.mode(null) }); }

  wayTo(box) {
    const { actions } = this, from = actions.key(box);
    actions.pick(`Find a way from ${nameOf(box)} to…`, { fits: to => to !== box && (to.tile || to.member) && to.kind !== 'file', picked: to => actions.mode({ kind: 'way', from, to: actions.key(to) }) });
  }
  wayFrom(box) {
    const { actions } = this, to = actions.key(box);
    actions.pick(`Find a way to ${nameOf(box)}, from which function?`, { fits: from => from !== box && (from.tile?.kind === 'fn' || from.member?.kind === 'fn'), picked: from => actions.mode({ kind: 'way', from: actions.key(from), to }) });
  }

  // --- the special views

  // everything that leads here, or that this one sets off
  steps(box, { kind, how }, { steps, starts, direct, changed }) {
    const up = kind === 'up', far = [...steps].map(([step, n]) => [step, n + (direct ? 1 : 0)]).filter(([, n]) => n);
    const what = how ? 'can change it' : up ? 'can lead here' : 'it can set off';
    const total = far.length;
    const field = box.member?.kind === 'field';
    return [
      el('h1', { className: 'code', textContent: nameOf(box) }),
      el('p', { textContent: `${up ? `Everything that ${what}` : `Everything ${what}`}: ${count(total, 'function')}` }),
      this.back(),
      field && up && this.actions.changes(box) > 0 && el('button', { className: 'wide', textContent: how ? 'Show everything that uses it' : 'Only what can change it', onclick: () => this.actions.look({ kind, how: how ? null : [CHANGE, MAY] }) }),
      !total && el('p', { className: 'dim', textContent: up ? 'Nothing in the project calls it.' : 'It calls nothing in the project.' }),
      ...(starts?.length && total ? [el('h2', {}, 'It can start at', el('b', { textContent: starts.length })), ...this.long(starts.map(step => this.step(step)), 6)] : []),
      ...(changed?.length ? [el('h2', { className: 'members' }, 'It can end up changing', el('b', { textContent: changed.length })), ...this.long(changed.map(m => this.memberRow(m, nameOf(m), () => this.actions.mode({ kind: 'way', from: this.actions.key(box), to: this.actions.key(m), how: [CHANGE, MAY] }))), 8)] : []),
      el('p', { className: 'dim', textContent: 'It’s what can happen, not what always happens. What a library calls back isn’t in the code, only in the notes.' }),
    ];
  }

  // what a type holds, and who holds it
  holds(box, mode, { inside, above }) {
    const { tile } = box;
    return [
      el('h1', { className: 'code', textContent: nameOf(box) }),
      el('p', { textContent: `${count(inside, 'type')} inside it, ${above ? `${count(above, 'type')} above it` : 'and nothing keeps one'}` }),
      this.back(),
      el('p', { className: 'dim', textContent: 'A solid line owns it: when the one above goes, this goes too. A dashed one shares it or only borrows it.' }),
      ...this.sections(box).slice(0, 1 + tile.members.length),
    ];
  }

  // from one thing to another, step by step, with the line that takes you there
  way(box, mode, { a, b, found, all, lines, back, canChange }) {
    const { actions, map } = this, title = [el('h1', { className: 'code', textContent: nameOf(a) }), el('p', {}, 'to ', el('span', { className: b.member?.kind ?? b.tile.kind, textContent: nameOf(b) })), this.back()];
    const only = canChange && el('button', { className: 'wide', textContent: mode.how ? 'Show every way to it' : 'Only ways that change it', onclick: () => actions.look({ ...mode, how: mode.how ? null : [CHANGE, MAY] }) });
    if (!found) return [...title, only,
      el('p', { textContent: mode.how ? 'No way from there that changes it.' : 'No way from the one to the other.' }),
      back && el('button', { className: 'wide', textContent: 'There is one the other way around', onclick: () => actions.look({ kind: 'way', from: mode.to, to: mode.from }) }),
      el('p', { className: 'dim', textContent: 'What a library calls back isn’t in the code. A note can add it: A::b -> C::d = why.' })];
    return [...title, only,
      el('p', { textContent: `The shortest way: ${count(found.way.length - (b.tile?.kind === 'fn' ? 1 : 0), 'step')}` }),
      found.on.size > found.way.length && el('button', { className: 'wide', textContent: all ? 'Only light up the shortest' : `Light up every way (${found.on.size} functions)`, onclick: () => actions.look({ ...mode, all: !all }) }),
      found.on.size > found.way.length && el('h2', {}, 'On some way', el('b', { textContent: found.on.size })),
      ...(found.on.size > found.way.length ? this.ladder(found.on) : [])];
  }

  // what a change can reach
  impact(box, mode, { changed, steps, tests }) {
    return [
      el('h1', { textContent: 'What your change can affect' }),
      el('p', { className: 'dim', textContent: `Changed ${this.map.since}, and everything that leads to it.` }),
      this.back(),
      el('h2', { className: 'changed' }, 'Changed', el('b', { textContent: changed.length })), ...this.long(changed.map(t => this.row(t))),
      steps.size > 0 && el('p', { textContent: `${count(steps.size, 'function')} can feel it.` }),
      !steps.size && el('p', { textContent: 'Nothing else depends on it.' }),
      ...this.testList(tests, 'No test gets to it.'),
    ];
  }

  testList(tests, none = null) {
    if (!tests.length) return none ? [el('h2', {}, 'Tests that reach it', el('b', { textContent: '0' })), el('p', { className: 'dim', textContent: none })] : [];
    return [el('h2', {}, 'Tests that reach it', el('b', { textContent: tests.length })), ...this.long(tests.map(t => this.row(t)), 5)];
  }

  text(box, { text }, { found }) {
    return [
      el('h1', { textContent: `“${text}”` }),
      el('p', { className: 'dim', textContent: `${count(found.reduce((sum, [, hits]) => sum + hits.length, 0), 'time')} in ${count(found.length, 'piece')} of code` }),
      this.back(),
      ...this.long(found, 30, ([tile, hits]) => [this.row(tile), ...this.lines(tile, hits.map(h => h[0]), null, hits)]),
    ];
  }

  unused(box, { which }, { list, pairs, crash }) {
    if (crash) {
      const part = (title, kind, about) => {
        const some = crash.map(t => [t, t.fails.filter(f => f[3] === kind)]).filter(([, f]) => f.length);
        return some.length ? [el('h2', { className: kind === CRASH ? 'bad' : '' }, title, el('b', { textContent: some.reduce((n, [, f]) => n + f.length, 0) })), el('p', { className: 'dim', textContent: about }),
          ...this.long(some, 14, ([t, f]) => [this.row(t), ...this.lines(t, f.map(x => x[0]), null, f.map(([l, a, b]) => [l, a, b - a]))])] : [];
      };
      return [el('h1', { textContent: 'Where it can crash' }), this.back(),
        ...part('Stops the program', CRASH, 'If it ever gets there: unwrap, expect, panic! and assert!. In a constant it only stops the compiler.'),
        ...part('Stops if there’s no such place', INDEX, 'list[i] with an i that’s too big.'),
        ...part('Gives the problem to its caller', PASS, 'The ? sign. Nothing crashes here.')];
    }
    if (pairs) return [
      el('h1', { textContent: 'Folders that use each other' }),
      el('p', { className: 'dim', textContent: 'Neither can be understood, or used, without the other. Click one to see why.' }), this.back(),
      ...pairs.flatMap(two => [el('h2', {}, `${two[0].from} and ${two[0].to}`), ...two.map(a => this.arrowRow(a))]),
    ];
    return [
      el('h1', { textContent: which === 'none' ? 'Nothing uses these' : 'Only tests use these' }),
      el('p', { className: 'dim', textContent: 'A hint, not a verdict: a macro or a library can still use them, and what you just wrote may be waiting for its first use.' }), this.back(),
      ...this.long(list, 60, ({ tile, member }) => member == null ? this.row(this.map.tiles[tile]) : this.memberRow(this.map.tiles[tile].box.members[member], nameOf(this.map.tiles[tile].box.members[member]))),
    ];
  }

  arrowRow({ from, to, times }) {
    return el('button', { className: 'row', onclick: () => this.actions.mode({ kind: 'arrow', from, to }) }, el('span', { textContent: `${from} → ${to}` }), el('small', { textContent: count(times, 'time') }));
  }

  // the lines behind an arrow
  arrow(box, mode, { a, b, hit, found }) {
    const rule = this.map.broken.find(r => r.from === a.name && r.to === b.name);
    return [
      el('h1', { className: a.kind === 'folder' ? '' : 'code' }, `${nameOf(a)} → ${nameOf(b)}`),
      el('p', { className: 'dim', textContent: `${count(found.reduce((sum, [, lines]) => sum + lines.length, 0), 'time')} in ${count(found.length, 'piece')} of code` }),
      rule && el('p', { className: 'bad', textContent: `This breaks a rule. ${rule.why}` }),
      this.back(),
      ...this.long(found, 25, ([tile, lines]) => [this.row(tile), ...this.lines(tile, lines, hit)]),
    ];
  }

  // --- the usual ones

  row(tile, small) {
    const file = this.map.files[tile.file];
    const name = el('span', { className: tile.kind + (tile.changed.length + tile.removed.length ? ' fresh' : ''), textContent: fullName(tile) });
    const row = el('button', { className: 'row', onclick: () => this.actions.go(tile) }, name, el('small', { textContent: small ?? `${file.folder}/${file.name}` }));
    row.onmouseenter = () => this.actions.point(tile);
    row.onmouseleave = () => this.actions.point(null);
    return row;
  }

  // a step of a way: a function, or one function of a trait
  step(step, small) {
    const tile = this.map.tiles[tileOf(step)], dot = step.indexOf('.'), number = +step.slice(dot + 1);
    const row = dot < 0 ? this.row(tile, small) : this.memberRow(tile.box.members[number], memberName(tile.box.members[number]));
    if (dot >= 0) row.lastChild.textContent = small ?? 'any of its types';
    return row;
  }

  // steps, and how far each is
  ladder(steps) {
    return this.long([...steps].sort((a, b) => a[1] - b[1]), 40, ([step, far]) => {
      const row = this.step(step);
      row.prepend(el('i', { textContent: far }));
      return row;
    });
  }

  // a member: its name, its type, how often it's used
  memberRow(box, name = box.name, onclick = () => this.actions.go(box.parent.tile, box.member.from[0], box.number)) {
    const { member, parent } = box, uses = this.actions.uses(box);
    const text = el('span', {}, el('span', { className: member.kind, textContent: name }));
    if (member.ty) text.append(el('span', { className: 'kind', textContent: ': ' + member.ty }));
    const row = el('button', { className: 'row' + (member.inside != null ? ' inner' : ''), title: member.ty, onclick },
      text, el('small', { textContent: member.kind === 'variant' ? this.made(box) : uses ? `${uses}×` : member.at ? 'unused' : '' }));
    row.onmouseenter = () => this.actions.point(parent.tile, box.number);
    row.onmouseleave = () => this.actions.point(null);
    return row;
  }

  // a variant: does anything make it, and does anything look for it?
  made({ parent, number }) {
    const users = this.actions.users(parent.tile).filter(u => u[2] === number), real = users.filter(u => !this.map.tiles[u[0]].test);
    const makes = real.filter(u => u[3] === MAKE).length, checks = real.length - makes;
    if (!makes) return users.some(u => u[3] === MAKE) ? 'only tests make it' : 'nothing makes it';
    return `made ${makes}×, checked ${checks}×`;
  }

  // what a type is made of, then what it can do
  sections(type) {
    const rows = [], tiles = [];
    const walk = b => b.tile ? tiles.push(b) : b.children.forEach(walk);
    walk(type);
    for (const box of tiles.filter(b => b.members.length)) {
      const top = box.members.filter(m => m.member.inside == null).length;
      rows.push(el('h2', { className: 'members' }, box.tile.kind === 'trait' ? 'What each one has to have' : 'Members', el('b', { textContent: top })), ...box.members.map(m => this.memberRow(m)));
    }
    // like `const` in C++: does it only look, or can it change the thing?
    const main = tiles.find(b => TYPES.includes(b.tile.kind))?.tile, groups = new Map(GROUPS.map(([key]) => [key, []]));
    for (const { tile } of tiles.filter(b => b.tile.kind === 'fn')) groups.get(this.grouped(tile, main)).push(tile);
    for (const [key, title] of GROUPS) {
      const list = groups.get(key);
      if (list.length) rows.push(el('h2', { className: 'functions' }, title, el('b', { textContent: list.length })), ...list.map(t => this.row(t, traitOf(t) ?? (t.gives && !['Self', main?.name].includes(t.gives) ? `→ ${t.gives}` : ''))));
    }
    const rest = tiles.map(b => b.tile).filter(t => ['const', 'static', 'type'].includes(t.kind));
    return [...rows, ...this.list('Constants and names', rest)];
  }

  grouped(tile, main) {
    if (this.actions.sneaky(tile)) return 'inside';
    if (tile.takes) return tile.takes;
    return new RegExp(`\\b(Self|${main?.name ?? 'Self'})\\b`).test(tile.gives) ? 'new' : '';
  }

  // who has one, and how
  owned(tile) {
    const list = this.actions.owners(tile), row = ([who, member, how, many]) => {
      const box = this.map.tiles[who].box.members[member], one = this.memberRow(box, memberName(box));
      one.lastChild.textContent = [SHARED[how], many && 'many'].filter(Boolean).join(', ');
      return one;
    };
    const group = (title, fits) => { const part = list.filter(([, , how]) => fits(how)); return part.length ? [el('h2', {}, title, el('b', { textContent: part.length })), ...this.long(part, 8, row)] : []; };
    return [...group('Held by', how => how !== BORROW && how !== LEND), ...group('Borrowed by', how => how === BORROW || how === LEND)];
  }

  // which traits it has: from the project, from a library, and from #[derive]
  traits(tile) {
    const blocks = this.map.tiles.filter(t => t.of === tile.id && traitOf(t)), seen = new Set(), rows = [];
    for (const one of blocks) {
      const name = traitOf(one);
      if (seen.has(name)) continue;
      seen.add(name);
      const from = this.map.arrows.find(a => a.why === 'implemented by' && blocks.some(b => b.id === a.to && traitOf(b) === name));
      const trait = from && this.map.tiles[from.from];
      if (trait?.box) rows.push(this.row(trait)); else rows.push(el('p', { className: 'plain' }, el('span', { textContent: name }), el('small', { textContent: 'from a library' })));
    }
    if (!rows.length && !tile.derives.length) return [];
    return [el('h2', {}, 'Traits it has', el('b', { textContent: rows.length + tile.derives.length })), ...rows, tile.derives.length > 0 && el('p', { className: 'dim', textContent: `derived: ${tile.derives.join(', ')}` })];
  }

  // `impl App` can be in any file, and a type can have another name: `type Row = Line<Cell>`. What it gets there, file by file
  elsewhere(tile) {
    const files = new Map();
    for (const t of this.map.tiles) {
      if (t.of !== tile.id || (t.file === tile.file && t.owner === tile.name) || !t.box || t.kind !== 'fn') continue;
      if (!files.has(t.file)) files.set(t.file, []);
      files.get(t.file).push(t);
    }
    const all = [...files.values()], total = all.reduce((sum, list) => sum + list.length, 0);
    if (!total) return [];
    return [el('h2', { className: 'functions' }, 'And in other places', el('b', { textContent: total })), ...this.long([...files], 12, ([file, list]) => {
      const { folder, name } = this.map.files[file];
      return el('details', { className: 'spread' }, el('summary', {}, el('span', { textContent: `${folder}/${name}` }), el('small', { textContent: count(list.length, 'function') })), ...list.map(t => this.row(t, traitOf(t) ?? '')));
    })];
  }

  // for a trait: the types that have it, and where those are made. That's how you add one
  havers(tile) {
    const parts = this.map.arrows.filter(a => a.from === tile.id && a.why === 'implemented by').map(a => this.map.tiles[a.to]);
    const types = [...new Set(parts.map(p => this.map.tiles[p.of]))].filter(t => t?.box);
    if (!types.length) return this.list('Implemented by', parts.filter(p => p.box));
    const makers = new Set(this.map.tiles.filter(t => t.kind === 'fn' && !t.takes && types.some(type => type.id === t.of) && this.grouped(t, this.map.tiles[t.of]) === 'new').map(t => t.id));
    const made = this.map.tiles.filter(t => t.box && !t.test && !makers.has(t.id)).map(t => [t, t.links.filter(l => makers.has(l[3]) && l[5]).map(l => l[0])]).filter(([, lines]) => lines.length);
    return [...this.list('Types that have it', types), ...(made.length ? [el('h2', {}, 'Where they’re made'), ...this.long(made, 6, ([t, lines]) => [this.row(t), ...this.lines(t, lines, l => makers.has(l[3]))])] : [])];
  }

  // where a function can stop halfway
  stops(tile) {
    const group = (title, kind) => { const list = tile.fails.filter(f => f[3] === kind); return list.length ? [el('h2', { className: kind === CRASH ? 'bad' : '' }, title, el('b', { textContent: list.length })), ...this.long([...new Set(list.map(f => f[0]))], 6, line => this.lines(tile, [line], null, list.map(([l, a, b]) => [l, a, b - a])))] : []; };
    return [...group('Can crash here', CRASH), ...group('Gives up here, and says so', PASS)];
  }

  list(title, tiles, small = () => undefined) {
    if (!tiles.length) return [];
    return [el('h2', {}, title, el('b', { textContent: tiles.length })), ...tiles.map(t => this.row(t, small(t)))];
  }

  plain(name, small, box, fresh) {
    const row = el('button', { className: 'row', onclick: () => this.actions.goBox(box) },
      el('span', { textContent: name, className: fresh ? 'fresh' : '' }), el('small', { textContent: small }));
    return row;
  }

  // to pick up where you stopped
  places() {
    const list = this.actions.places();
    if (!list.length) return [];
    return [el('h2', {}, 'Where you were'), ...this.long(list, 5, ({ box, line }) => {
      if (box.member) return this.memberRow(box, memberName(box));
      const { tile } = box;
      return line != null && line < tile.code.length && tile.code[line].trim() ? [this.row(tile), ...this.lines(tile, [line])] : this.row(tile);
    })];
  }

  intro(plan) {
    const shown = this.map.tiles.filter(t => t.box), changed = shown.filter(t => t.changed.length + t.removed.length), { gone, tours, broken } = this.map;
    const look = (text, which) => el('button', { className: 'row', onclick: () => this.actions.mode({ kind: 'list', which }) }, el('span', { textContent: text }));
    return [
      el('h1', { textContent: this.map.name }),
      this.map.about && el('p', { textContent: this.map.about }),
      el('p', { className: 'dim', textContent: 'Arrows go from who uses something to what it uses. Zoom in until you can read the code, and click any colored name to go to it.' }),
      el('p', { className: 'legend' }, ...[['fn', 'function'], ['struct', 'type'], ['field', 'member'], ['const', 'constant']].map(([c, text]) => el('span', { className: c, textContent: text }))),
      ...this.places(),
      ...(broken.length ? [el('h2', { className: 'bad' }, 'Broken rules', el('b', { textContent: broken.length })), ...broken.flatMap(r => [this.arrowRow({ ...r, times: plan.arrows.find(a => a.from === r.from && a.to === r.to)?.times ?? 0 }), el('p', { className: 'dim under', textContent: r.why })])] : []),
      ...(tours.length ? [el('h2', {}, 'Tours'), ...tours.map(t => el('button', { className: 'row', onclick: () => this.actions.tour(t) }, el('span', { textContent: t.name }), el('small', { textContent: count(t.steps.length, 'stop') })))] : []),
      el('h2', {}, `Changed ${this.map.since}`, el('b', { textContent: changed.length })),
      ...(changed.length ? this.long(changed.map(t => this.row(t))) : [el('p', { className: 'dim', textContent: 'Nothing inside a function or a type.' })]),
      changed.some(t => !t.test) && el('button', { className: 'wide', textContent: 'What can this affect?', onclick: () => this.actions.mode({ kind: 'impact' }) }),
      ...(gone.length ? [el('h2', {}, 'Gone', el('b', { textContent: gone.length })), ...this.long(gone.map(g => el('details', {}, el('summary', {}, el('span', { className: g.kind, textContent: (g.owner && g.owner !== g.name ? g.owner + '::' : '') + g.name }), el('small', { textContent: g.path.split('/').pop() })), el('pre', { className: 'old', textContent: g.code.join('\n') }))))] : []),
      el('h2', {}, 'Folders'),
      ...plan.folders.map(f => this.plain(f.name, count(f.children.length, 'file'), f, f.fresh)),
      el('h2', {}, 'Look closer'),
      look('Where it can crash', 'crash'), look('What nothing uses', 'none'), look('What only tests use', 'onlyTests'), look('Folders that use each other', 'both'),
      el('h2', {}, 'Moving around'),
      el('dl', {}, ...[['Wheel', 'zoom'], ['Drag', 'move'], ['Click', 'go there'], ['Rest on a name', 'peek at its code'], ['Click an arrow', 'the lines behind it'], ['Backspace', 'back'], ['Shift Backspace', 'forward'], ['F', 'the whole map'], ['/', 'search names and code'], ['T', 'tests'], ['Esc', 'let go'],
        ['U', 'what leads here'], ['D', 'what it sets off'], ['W', 'a way to something'], ['P', 'keep it open'], ['E', 'open in your editor']]
        .flatMap(([key, what]) => [el('dt', { textContent: key }), el('dd', { textContent: what })])),
      ...(this.map.problems.length ? [el('h2', {}, 'Notes to fix'), ...this.map.problems.map(p => el('p', { className: 'dim', textContent: p }))] : []),
      ...(this.map.left.length ? [el('h2', {}, 'Not on the map'), ...this.long(this.map.left, 4, text => el('p', { className: 'dim', title: text, textContent: text.length > 260 ? text.slice(0, 260) + ' …' : text }))] : []),
      el('h2', {}, 'The map'),
      el('p', { className: 'dim', textContent: 'Everything stays in its place when the code changes. After a while that leaves holes.' }),
      el('button', { className: 'wide', textContent: 'Tidy up the map', onclick: () => this.actions.tidy() }),
    ];
  }

  box(box, plan) {
    if (box.kind === 'type') {
      const all = [], walk = b => b.tile ? all.push(b.tile) : b.children.forEach(walk);
      walk(box);
      const main = all.find(t => TYPES.includes(t.kind));
      if (main) return this.tile(main, this.actions.links(main));
      const home = this.map.tiles[all.find(t => t.of != null)?.of];
      return [el('h1', { textContent: box.name, className: 'code' }), el('p', { className: 'dim', textContent: 'These are the functions it gets in this file.' }), ...(home?.box ? this.list('The type itself', [home]) : [el('p', { className: 'dim', textContent: 'The type itself isn’t defined in this project.' })]), ...this.sections(box)];
    }
    const rows = [el('h1', { textContent: box.name, className: box.kind === 'type' ? 'code' : '' })];
    if (box.note) rows.push(el('p', { textContent: box.note }));
    if (box.kind === 'folder') {
      const folder = name => plan.folders.find(f => f.name === name);
      const arrows = (title, list, key) => list.length ? [el('h2', {}, title),
        ...list.sort((a, b) => b.times - a.times).map(a => this.plain(a[key], count(a.times, 'time'), folder(a[key])))] : [];
      rows.push(...arrows('Uses', plan.arrows.filter(a => a.from === box.name), 'to'));
      rows.push(...arrows('Used by', plan.arrows.filter(a => a.to === box.name), 'from'));
      const open = this.map.tiles.filter(t => t.box && t.open && !t.test && this.map.files[t.file].folder === box.name && (!t.owner || t.owner === t.name) && t.kind !== 'impl');
      if (open.length) rows.push(el('h2', {}, 'What it shows the others', el('b', { textContent: open.length })), ...this.long(open.sort((a, b) => TYPES.includes(b.kind) - TYPES.includes(a.kind)), 10, t => this.row(t, KINDS[t.kind]?.split(':')[0] ?? t.kind)));
      rows.push(el('h2', {}, 'Files'), ...box.children.map(f => this.plain(f.name, count(f.tiles.length, 'piece'), f, f.fresh)));
    } else {
      const tiles = [];
      const walk = b => b.tile ? tiles.push(b.tile) : b.children.forEach(walk);
      walk(box);
      if (box.kind === 'file') rows.push(el('p', { className: 'dim', textContent: box.file.path }));
      rows.push(...this.list('Inside', tiles, t => `line ${t.line}`));
    }
    return rows;
  }

  // the types a function uses, each with the members it touches
  touched(links) {
    const types = [...new Set([...links.uses, ...[...links.members.keys()].map(id => this.map.tiles[id]).filter(t => t.kind !== 'trait')])];
    return [el('h2', {}, 'Uses', el('b', { textContent: types.length })), ...types.flatMap(type => [
      this.row(type), ...[...links.members.get(type.id) ?? []].map(m => {
        const row = this.memberRow(m, (m.member.inside != null ? m.parent.members[m.member.inside].name + '.' : '') + m.name);
        row.className = 'row inner';
        row.lastChild.remove();
        return row;
      })])];
  }

  place(tile, line = 0) {
    const where = `${this.map.files[tile.file].path}:${tile.line + line}`;
    const copy = el('button', { className: 'copy', textContent: 'copy', onclick: e => { navigator.clipboard?.writeText(where); e.currentTarget.textContent = 'copied'; } });
    return el('div', { className: 'place' }, el('button', { className: 'row', title: 'Open in your editor (E)', onclick: () => this.actions.open(tile, line) }, el('span', { className: 'dim', textContent: where })), copy);
  }

  // what was there before, and what's there now
  diff(tile) {
    if (!tile.changed.length && !tile.removed.length) return [];
    if (tile.changed.length === tile.code.length && !tile.removed.length) return [el('h2', { className: 'changed' }, `Changed ${this.map.since}`), el('p', { className: 'dim', textContent: 'All of it is new.' })];
    const pre = el('pre', { className: 'diff' }), add = (sign, text, className) => pre.append(el('span', { className, textContent: `${sign} ${text}\n` }));
    const lines = [...new Set([...tile.changed, ...tile.removed.map(r => r[0])])].sort((a, b) => a - b);
    lines.forEach((n, i) => {
      if (i && lines[i - 1] < n - 1) pre.append(el('span', { className: 'dim', textContent: '  ⋯\n' }));
      for (const [at, text] of tile.removed) if (at === n) text.forEach(line => add('−', line, 'old'));
      if (tile.changed.includes(n)) add('+', tile.code[n], 'new');
    });
    return [el('h2', { className: 'changed' }, `Changed ${this.map.since}`), pre];
  }

  // which commits wrote it: often the only place that says why
  story(tile) {
    const rows = el('div');
    this.actions.story(tile).then(list => {
      if (!list.length) return;
      rows.append(el('h2', {}, 'Commits that wrote it', el('b', { textContent: list.length })), ...this.long(list.map(([when, title]) => el('p', { className: 'commit', title }, el('span', { textContent: title }), el('small', { textContent: ago(when) }))), 5));
    });
    return rows;
  }

  // where a member is used: first by its own type's functions, then by everyone else
  member(box, uses) {
    const { member, parent } = box, { tile } = parent;
    const [first] = member.from, [last] = member.to;
    let above = first;
    while (/^\s*\/\//.test(tile.code[above - 1] ?? '') && above - 1 >= tile.code.findIndex(l => l.includes(tile.name))) above--;
    const comment = [...tile.code.slice(above, first), tile.code[last].slice(member.to[1])].map(l => /\/\/[/!]? ?(.*)/.exec(l)?.[1] ?? '').join(' ').trim();
    const { actions } = this, inner = parent.members.filter(m => m.member.inside === box.number);
    const total = this.actions.uses(box);
    const types = [...new Set(tile.links.filter(l => l[6] == null && l[0] >= first && l[0] <= last && (l[0] > first || l[1] >= member.from[1]) && (l[0] < last || l[2] <= member.to[1])).map(l => l[3]))]
      .map(id => this.map.tiles[id]).filter(t => t.box);
    const impls = this.map.arrows.filter(a => a.from === tile.id && a.member === box.number && a.why === 'implemented by').map(a => this.map.tiles[a.to]).filter(t => t.box);
    const fits = l => l[3] === tile.id && l[6] === box.number, field = member.kind === 'field';
    // its own type first
    const all = [...uses].sort(([a], [b]) => (b === tile || b.of === tile.id) - (a === tile || a.of === tile.id));
    const group = (title, hows, className) => {
      const list = all.map(([user, list]) => [user, list.filter(([, how]) => !hows || hows.includes(how)).map(([line]) => line).sort((a, b) => a - b)]).filter(([, lines]) => lines.length);
      if (!list.length) return [];
      return [el('h2', { className }, title, el('b', { textContent: list.reduce((n, [, lines]) => n + lines.length, 0) })),
        ...this.long(list.map(([user, lines]) => [this.row(user, user === tile || user.of === tile.id ? 'itself' : undefined), ...this.lines(user, lines, l => fits(l) && (!hows || hows.includes(l[7])))]), 12)];
    };
    const groups = field ? [group('Changed by', [CHANGE], 'in'), group('Can be changed by', [MAY], 'in'), group('Made by', [MAKE]), group('Read by', [READ])]
      : member.kind === 'variant' ? [group('Made by', [MAKE], 'in'), group('Checked by', [READ])] : [group('Used by', null)];
    return [
      el('h1', { className: 'code' }, el('button', { className: 'of', textContent: memberName(box).slice(0, -box.name.length), onclick: () => this.actions.go(tile) }), el('span', { className: member.kind, textContent: box.name })),
      el('p', { className: 'dim', textContent: (member.kind === 'fn' ? 'function every type with this trait has' : KINDS[member.kind] ?? member.kind) + (member.ty ? `, ${member.ty}` : '') }),
      this.place(tile, first),
      comment && el('p', { textContent: comment }),
      total > 0 && this.tools(
        field && actions.changes(box) > 0 && ['What can change it', 'Everything that can end up here', () => actions.mode({ kind: 'up', how: [CHANGE, MAY] })],
        [member.kind === 'fn' ? 'What leads here' : 'What can use it', 'Everything that can end up here', () => actions.mode({ kind: 'up' }), 'U'],
        ['A way here from…', 'Pick a function', () => this.wayFrom(box)],
        member.kind === 'fn' && ['What it sets off', 'Everything that can happen after it', () => actions.mode({ kind: 'down' }), 'D']),
      field && total > 0 && el('p', { className: 'dim', textContent: actions.changes(box) ? 'A solid arrow changes or makes it, a dashed one only reads.' : 'Nothing changes it once it’s made.' }),
      ...(inner.length ? [el('h2', { className: 'members' }, 'Members', el('b', { textContent: inner.length })), ...inner.map(m => this.memberRow(m))] : []),
      ...this.list(member.kind === 'field' ? 'Its type' : 'Types in it', types),
      ...this.list('Implemented by', impls),
      !member.at && el('p', { className: 'dim', textContent: `It has no name. Only uses like “.${box.name}” are listed, not the ones by position: see who uses ${tile.name}.` }),
      member.at && !total && el('p', { className: 'dim', textContent: this.actions.tests() ? 'Nothing uses it.' : 'Nothing uses it, except maybe tests. Press T to see them.' }),
      ...groups.flat(),
    ];
  }

  // some lines of a function. `isHit`: which links in them to mark. Or `places`: [line, column, length]
  lines(tile, lines, isHit, places = []) {
    return [...new Set(lines)].map(line => {
      const code = el('span', { className: 'line' }), text = colorize(tile, this.map.tiles)[line];
      const here = places.filter(p => p[0] === line);
      // a long line starts a bit before the use, so you always see it
      const hitAt = here[0]?.[1] ?? text.find(p => p[3] && isHit?.(p[3]))?.[0] ?? 0, indent = /^\s*/.exec(tile.code[line])[0].length;
      const start = hitAt - indent > 24 ? hitAt - 16 : indent;
      if (start > indent) code.append(el('span', { className: 'c3', textContent: '…' }));
      for (const [at, part, color, link] of text) {
        // cut where a marked place starts and ends
        const cuts = [start, at + part.length, ...here.flatMap(([, from, long]) => [from, from + long])].filter(c => c > at && c <= at + part.length).sort((a, b) => a - b);
        let from = at;
        for (const to of cuts) {
          const marked = (link && isHit?.(link)) || here.some(([, a, long]) => from >= a && from < a + long);
          const strong = marked && (link?.[7] === CHANGE || link?.[7] === MAY);
          if (from >= start && to > from) code.append(el('span', { className: `c${color}${marked ? strong ? ' hit strong' : ' hit' : ''}`, textContent: part.slice(from - at, to - at) }));
          from = to;
        }
      }
      const row = el('button', { className: 'row inner', title: tile.code[line].trim(), onclick: () => this.actions.go(tile, line) }, code, el('small', { textContent: tile.line + line }));
      row.onmouseenter = () => this.actions.point(tile);
      row.onmouseleave = () => this.actions.point(null);
      return row;
    });
  }

  tile(tile, links) {
    const { actions } = this, { box } = tile, isFn = tile.kind === 'fn', isType = TYPES.includes(tile.kind);
    const used = links.calledBy.length + links.usedBy.length + links.through.length + links.notedBy.length > 0;
    // its first paragraph. The rest is in the code
    const lines = tile.code.slice(0, tile.code.findIndex(l => !l.startsWith('//'))).map(l => l.replace(/^\/\/[/!]? ?/, ''));
    const comment = lines.slice(0, lines.includes('') ? lines.indexOf('') : lines.length).join(' ');
    const folder = this.map.files[tile.file].folder, own = t => t === tile || t.of === tile.id;
    const holders = new Set(actions.owners(tile).map(o => o[0]));
    // what it is, in one line
    const inside = actions.sneaky(tile);
    const kind = inside ? `takes &self, but ${inside} can change without &mut` : isFn && tile.takes ? { '&self': `only looks at its ${tile.owner}`, '&mut self': `can change its ${tile.owner}`, self: `uses up its ${tile.owner}` }[tile.takes] : KINDS[tile.kind] ?? tile.kind;
    const trait = traitOf(tile), open = isFn || tile.test ? null : tile.open ? 'open to every folder' : `only inside ${folder}`;
    return [
      el('h1', { className: 'code', textContent: fullName(tile) }),
      el('p', { className: 'dim', textContent: [kind, trait && `from ${trait}`, open].filter(Boolean).join(', ') }),
      this.place(tile),
      comment && el('p', { textContent: comment }),
      tile.note && el('p', { className: 'note', textContent: tile.note }),
      tile.derives.includes('Copy') && el('p', { className: 'dim', textContent: 'Copy: whoever gets one gets their own.' }),
      this.tools(
        isType && tile.kind !== 'trait' && (tile.holds.length || holders.size) && ['What it holds', 'What’s inside it, and who has one', () => actions.mode({ kind: 'holds' }), 'D'],
        used && [isFn ? 'What leads here' : 'What can use it', 'Everything that can end up here', () => actions.mode({ kind: 'up' }), 'U'],
        isFn && (links.calls.length || links.notes.length) && ['What it sets off', 'Everything that can happen after it', () => actions.mode({ kind: 'down' }), 'D'],
        used && ['A way here from…', 'Pick a function', () => this.wayFrom(box)],
        isFn && links.calls.length && ['A way to…', 'Pick a function, a type or a member', () => this.wayTo(box), 'W'],
        [actions.pinned(tile) ? 'Close it on the side' : 'Keep it open', 'Next to the map, while you go on', () => { actions.pin(tile); actions.look(null); }, 'P']),
      ...this.diff(tile),
      ...(isType ? this.owned(tile) : []),
      ...(isType && tile.kind !== 'trait' ? this.traits(tile) : []),
      ...(isType ? this.sections(box.parent.kind === 'block' ? box.parent.parent : box.parent.kind === 'type' ? box.parent : box) : []),
      ...(isType ? this.elsewhere(tile) : []),
      ...(tile.kind === 'trait' ? this.havers(tile) : []),
      ...this.stops(tile),
      ...this.list('Calls', links.calls),
      ...links.notes.map(([t, why]) => [el('h2', {}, why), this.row(t)]).flat(),
      ...(links.members.size && !tile.members.length ? this.touched(links) : this.list('Uses', links.uses)),
      ...this.list('Called by', links.calledBy),
      ...links.notedBy.flatMap(([t, why]) => [el('h2', {}, why), this.row(t, 'comes from here')]),
      ...links.through.flatMap(([member, tiles]) => this.list(`Called through ${memberName(member)}`, tiles)),
      ...this.list(isType ? 'Also used by' : 'Used by', isType ? links.usedBy.filter(t => !own(t) && !holders.has(t.id)) : links.usedBy),
      !tile.test && isFn && this.testList(links.tests),
      this.story(tile),
    ];
  }
}

// how a type's functions are grouped, in this order
const GROUPS = [['new', 'Makes one'], ['&mut self', 'Can change it'], ['inside', 'Could change something inside, even with &self'], ['&self', 'Only looks at it'], ['self', 'Uses it up'], ['', 'Without one']];
const SHARED = { [SHARE]: 'shared', [BORROW]: 'only looks', [LEND]: 'can change it', [WEAK]: 'doesn’t keep it' };
// "impl Animal for Dog" -> Animal
const traitOf = tile => {
  const head = tile.block ?? tile.code.find(l => /^(unsafe )?impl\b/.test(l)) ?? '';
  return / for /.test(head) ? head.replace(/^(unsafe )?impl(<.*?>)?\s+/, '').split(' for ')[0] : null;
};

const count = (n, what) => `${n} ${what}${n === 1 ? '' : 's'}`;
export const nameOf = box => box.tile ? fullName(box.tile) : box.member ? memberName(box) : box.name;

function ago(seconds) {
  const days = Math.floor((Date.now() / 1000 - seconds) / 86400);
  if (days < 1) return 'today';
  if (days < 45) return count(days, 'day') + ' ago';
  return days < 700 ? count(Math.round(days / 30), 'month') + ' ago' : count(Math.round(days / 365), 'year') + ' ago';
}

// a small window with the code of what's under the mouse
export function peek(root, map, tile, line, x, y) {
  const file = map.files[tile.file];
  const from = Math.max(0, Math.min(line - 6, tile.code.length - 16)), shown = tile.code.length > 16 ? from : 0;
  const pre = el('pre');
  colorize(tile, map.tiles).slice(shown, shown + 16).forEach((parts, i) => {
    pre.append(el('span', { className: shown + i === line && tile.members.length ? 'here' : '' }, ...parts.map(([, text, color]) => el('span', { className: 'c' + color, textContent: text })), '\n'));
  });
  const more = tile.code.length - shown - 16;
  root.replaceChildren(...[el('div', { textContent: `${file.folder}/${file.name}:${tile.line}${more > 0 ? `, ${count(more, 'more line')}` : ''}` }), tile.note && el('p', { textContent: tile.note }), pre].filter(Boolean));
  put(root, x, y);
}

// the lines that were here before
export function peekOld(root, lines, x, y) {
  root.replaceChildren(el('div', { textContent: 'Taken away here' }), el('pre', { className: 'old', textContent: lines.slice(0, 16).join('\n') }));
  put(root, x, y);
}

function put(root, x, y) {
  root.hidden = false;
  const { width, height } = root.getBoundingClientRect();
  root.style.left = Math.max(8, Math.min(x, innerWidth - width - 8)) + 'px';
  root.style.top = (y + 24 + height < innerHeight ? y + 24 : Math.max(44, y - height - 16)) + 'px';
}
