import { layout, spot } from './layout.js';
import { View } from './view.js';
import { Panel, fullName, memberName, nameOf, peek, peekOld } from './panel.js';
import { BORROW, CHANGE, CRASH, Graph, LEND, MAKE, MAY, READ, stepOf, tileOf } from './graph.js';
import { Pins } from './pins.js';
import { Steps, grow } from './steps.js';
import { Tour } from './tour.js';

const $ = id => document.getElementById(id);
await document.fonts.ready;
const view = new View($('map'));
let map = null, plan = null, graph = null, mode = null;
const history = [], ahead = []; // where we were, and where we came back from

const actions = {
  go: (tile, line, member) => go(tile, line, member),
  goBox: box => goBox(box),
  uses: box => view.uses(box),
  changes: box => view.changes(box),
  tests: () => $('tests').checked,
  mode: next => setMode(next),
  links: tile => linksOf(tile),
  sneaky: tile => graph.sneaky.get(tile.id),
  places: () => places.map(p => ({ box: find(p.key), line: p.line })).filter(p => p.box?.tile || p.box?.member),
  users: tile => graph.users[tile.id],
  owners: tile => graph.owners[tile.id].filter(o => map.tiles[o[0]].box),
  look: next => { mode = next; light(); }, // the same view, a bit different: stay where we are
  pick: (what, done) => openSearch(what, done),
  key: box => keyOf(box),
  point: (tile, member = null) => {
    view.hover = tile?.box ? { box: view.visible(tile.box) } : null;
    mark(member != null ? { tile: tile.id, member } : null);
    view.draw();
  },
  pin: tile => pins.toggle(keyOf(tile.box)),
  pinned: tile => !!tile.box && pins.has(keyOf(tile.box)),
  tour: tour => tours.start(tour),
  tidy: () => { try { localStorage.removeItem(memoryName()); } catch { /* private window */ } memory = {}; arrange(); wholeMap(); },
  lineTo: (step, next) => graph.next.get(step).get(next),
  open: (tile, line = 0) => openEditor(tile, line),
  story,
};
const panel = new Panel($('panel'), actions);
const pins = new Pins($('pins'), { ...actions, find: key => find(key), peek: (...all) => peek($('peek'), map, ...all), hidePeek: () => hidePeek() });
const strip = new Steps($('steps'), {
  goBox: box => goBox(box),
  mode: next => setMode(next),
  unfold: key => { mode = { ...mode, opened: new Set([...mode.opened ?? [], key]) }; light(); },
  point: actions.point,
  trail: lines => { view.trail = lines; view.draw(); },
  // rest on a card: where it is on the map at once, and a moment later its code
  look: (box, card) => {
    clearTimeout(peekTimer); $('peek').hidden = true;
    const tile = box && (box.tile ?? box.parent.tile);
    actions.point(tile);
    if (!tile) return;
    const { right, top } = card.getBoundingClientRect();
    peekTimer = setTimeout(() => peek($('peek'), map, tile, box.member ? box.member.from[0] : 0, right + 8, top - 10), 450);
  },
});
const tours = new Tour($('tour'), {
  look: place => { view.below = 170; const box = placeBox(place); hidePeek(); select(box); view.fly(view.aim(box), crumbs); },
  camera: () => ({ camera: { ...view.camera }, key: view.selected && keyOf(view.selected), mode }),
  leave: was => restore(was),
  over: () => { view.below = 0; },
});

// --- choosing

function select(box, line = null) {
  view.selected = box;
  view.target = line;
  mode = null;
  if (box && (box.tile || box.member)) {
    const key = keyOf(box);
    places = [{ key, line }, ...places.filter(p => p.key !== key)].slice(0, 8);
    store(placesName(), places);
  }
  light();
  const key = box ? '#' + encodeURI(keyOf(box)) : ' ';
  window.history.replaceState(null, '', box ? key : location.pathname);
}

const keyOf = box => {
  if (box.member) return keyOf(box.parent) + '.' + memberPath(box);
  if (box.tile) return `${map.files[box.tile.file].path}/${box.tile.block ?? ''}/${fullName(box.tile)}`;
  if (box.kind === 'file') return box.file.path;
  return (box.parent ? keyOf(box.parent) + '/' : '') + box.name;
};

// Pan.by: the field `by` of the variant `Pan`
const memberPath = box => (box.member.inside != null ? box.parent.members[box.member.inside].name + '.' : '') + box.name;

// every use of a member that you can see: Map of tile -> [line, how] of each use
function usesOf({ parent, number }) {
  const found = new Map();
  for (const [id, line, member, how] of graph.users[parent.tile.id]) {
    const tile = map.tiles[id];
    if (member !== number || !tile.box) continue;
    if (!found.has(tile)) found.set(tile, []);
    found.get(tile).push([line, how]);
  }
  return found;
}

// what's one step away
function linksOf(tile) {
  const unique = list => [...new Set(list)].map(id => map.tiles[id]).filter(t => t.box && t !== tile);
  const calls = unique(tile.links.filter(l => l[5]).map(l => l[3]));
  const users = graph.users, calledBy = unique(users[tile.id].filter(u => u[4]).map(u => u[0]));
  // which members it touches, per type
  const members = new Map();
  for (const [, , , to, , , member] of tile.links) {
    if (member == null || !map.tiles[to].box || to === tile.id) continue;
    if (!members.has(to)) members.set(to, new Set());
    members.get(to).add(map.tiles[to].box.members[member]);
  }
  // it's a trait's function: whoever calls that one can end up here
  const through = map.arrows.filter(a => a.to === tile.id && a.member != null && a.why === 'implemented by')
    .map(a => [map.tiles[a.from].box?.members[a.member], unique(users[a.from].filter(u => u[2] === a.member).map(u => u[0]))])
    .filter(([member, list]) => member && list.length);
  return {
    calls, calledBy, members, through,
    uses: unique(tile.links.filter(l => !l[5]).map(l => l[3])).filter(t => !calls.includes(t)),
    usedBy: unique(users[tile.id].filter(u => !u[4]).map(u => u[0])).filter(t => !calledBy.includes(t)),
    impls: unique(map.arrows.filter(a => a.from === tile.id && a.why === 'implemented by').map(a => a.to)),
    notedBy: map.arrows.filter(a => a.to === tile.id && a.why !== 'implemented by').map(a => [map.tiles[a.from], a.why]).filter(([t]) => t.box),
    notes: map.arrows.filter(a => a.from === tile.id && a.why !== 'implemented by').map(a => [map.tiles[a.to], a.why]).filter(([t]) => t.box),
  };
}

// --- what's lit

// lights up what's connected to the selected thing, or what `mode` asks for:
//   { kind: 'down' }                       everything the selected function can set off
//   { kind: 'up', how }                    everything that can lead to it
//   { kind: 'way', from, to, how, all }    from one thing to another
//   { kind: 'impact' }                     what your change can affect
//   { kind: 'text', text }                 the code with these words
//   { kind: 'list', which }                what nothing uses, and so on
//   { kind: 'arrow', from, to }            the lines behind an arrow
function light() {
  const box = view.selected;
  Object.assign(view, { lit: new Map(), side: new Map(), lines: [], found: new Map(), quiet: !!mode, chosenArrow: null, pairs: null, trail: [] });
  mark(null);
  let links = null;
  if (!mode || mode.kind === 'arrow') links = box?.member ? lightMember(box) : box?.tile ? lightTile(box.tile) : null;
  let data = null;
  if (mode) {
    data = MODES[mode.kind]();
    if (!data) { mode = null; light(); return; } // it's about something that's gone
  }
  showStrip(data);
  view.spread = new Map();
  if (view.lit.size > 1 || mode) for (const [id, step] of view.lit) {
    if (step > 0 || mode) for (let up = map.tiles[id].box?.parent; up; up = up.parent) view.spread.set(up, (view.spread.get(up) ?? 0) + 1);
  }
  panel.show(map, plan, box, links, mode, data);
  view.draw();
  crumbs();
}

// --- the strip next to the map

const keyBox = key => stepBox(key.replace(/^type /, ''));
// a function that changes nothing and hardly calls anything: a name is enough
function small(key, deep = 0) {
  const { takes, kind } = map.tiles[tileOf(key)], next = graph.next.get(key);
  return !key.includes('.') && kind === 'fn' && takes !== '&mut self' && (next?.size ?? 0) <= 2 - deep && [...next?.keys() ?? []].every(k => k === key || (deep < 2 && small(k, deep + 1)));
}

// the line of `user` that gets to it, or the note that says why
function between(user, to, line, member = null, how = null) {
  const tile = map.tiles[tileOf(user)], target = tileOf(to);
  if (line != null) return { lines: panel.lines(tile, [line], l => l[3] === target && (member == null || l[6] === member) && (!how || how.includes(l[7]))) };
  return { why: map.arrows.find(a => a.from === tile.id && a.to === target)?.why.replace('implemented by', 'one of the types that have it') ?? '' };
}
const callers = key => [...graph.before.get(key) ?? []].filter(([k]) => seen(tileOf(k))).map(([k, line]) => ({ key: k, box: stepBox(k), ...between(k, key, line) }));
const callees = key => [...graph.next.get(key) ?? []].filter(([k]) => seen(tileOf(k))).map(([k, line]) => ({ key: k, box: stepBox(k), ...between(key, k, line) }));

// who uses a member or a type: the lines where they do
function usersFor(box, how) {
  const tile = (box.member ? box.parent : box).tile, member = box.member ? box.number : null;
  return graph.ends(tile.id, member, how).filter(k => seen(tileOf(k))).map(k => {
    const uses = map.tiles[tileOf(k)].links.filter(l => l[3] === tile.id && (member == null || l[6] === member) && (!how || how.includes(l[7])));
    const best = uses.find(l => l[7] === CHANGE || l[7] === MAY) ?? uses[0];
    return { key: k, box: stepBox(k), ...(best ? between(k, stepOf(tile.id), best[0], member, how) : {}) };
  });
}

// one row per type, with the members that hold it
function holding(list, about) {
  const found = new Map();
  for (const [id, member, how, many, maybe] of list) {
    const { name } = about(id, member), old = found.get(id);
    const words = [['', 'shared', 'only looks', 'can change it', 'doesn’t keep it'][how], many && 'many', maybe && 'or none'].filter(Boolean).join(', ');
    if (old) { if (!old.names.includes(name)) old.names.push(name); continue; }
    found.set(id, { key: `type ${id}`, box: map.tiles[id].box, names: [name], words, dash: how !== 0 });
  }
  return [...found.values()].map(f => ({ ...f, why: `${f.names.slice(0, 3).join(', ')}${f.names.length > 3 ? ` and ${f.names.length - 3} more` : ''}${f.words ? `  (${f.words})` : ''}` }));
}
const held = key => { const id = tileOf(key.slice(5)), { holds, members } = map.tiles[id];
  return holding(holds.filter(h => seen(h[1])).map(([m, to, ...how]) => [to, m, ...how]), (_, m) => members[members[m].inside ?? m]); };
const holders = key => holding(graph.owners[tileOf(key.slice(5))].filter(o => seen(o[0])), (id, m) => map.tiles[id].members[m]);

function showStrip(data) {
  const was = strip.open, box = view.selected, opened = mode?.opened, options = { opened };
  const tree = {
    down: () => ({ start: { key: startOf(box), box }, below: grow({ key: startOf(box), box }, callees, { ...options, small }) }),
    up: () => {
      const own = startOf(box), start = { key: own ?? 'start', box };
      return { start, above: grow(start, key => key === 'start' ? usersFor(box, mode.how) : callers(key), options) };
    },
    way: () => {
      if (!data.found) return null;
      const { way } = data.found, start = { key: way[0], box: stepBox(way[0]) }, to = startOf(data.b) ? null : data.b;
      const next = key => { const i = way.indexOf(key), line = i >= 0 && graph.next.get(key).get(way[i + 1]);
        if (i >= 0 && i + 1 < way.length) return [{ key: way[i + 1], box: stepBox(way[i + 1]), ...between(key, way[i + 1], line) }];
        return i >= 0 && to ? [{ key: 'end', box: to, lines: usersFor(to, mode.how).find(u => u.key === key)?.lines }] : []; };
      return { start, below: grow(start, next) };
    },
    impact: () => {
      const start = { key: 'start', text: 'What you changed' };
      const next = key => key === 'start' ? data.changed.map(t => ({ key: stepOf(t.id), box: t.box }))
        : map.tiles[tileOf(key)].kind === 'fn' || key.includes('.') ? callers(key) : usersFor(map.tiles[tileOf(key)].box, null);
      return { start, above: grow(start, next, options) };
    },
    holds: () => { const start = { key: `type ${box.tile.id}`, box }; return { start, above: grow(start, holders, options), below: grow(start, held, options) }; },
  }[mode?.kind]?.();
  if (!tree) { strip.hide(); if (was) view.resize(); return; }
  const name = box && (box.member ? memberName(box) : box.tile ? fullName(box.tile) : box.name);
  const title = { down: `What ${name} sets off, in order`, up: mode.how ? `What can change ${name}` : `What leads to ${name}`, impact: 'What your change can affect',
    way: data.a && `From ${nameOf(data.a)} to ${nameOf(data.b)}`, holds: `Who has a ${name}, and what’s in it` }[mode.kind];
  const about = `${mode.kind} ${name} ${mode.how} ${mode.to}`;
  strip.show(map, title, { ...tree, same: was && about === stripAbout });
  stripAbout = about;
  if (!was) view.resize();
}
let stripAbout = '';

const seen = id => !!map.tiles[id].box;
const lit = (id, step, color) => { if (seen(id) && !view.lit.has(id)) { view.lit.set(id, step); view.side.set(id, color); } };
const stepBox = step => { const box = map.tiles[tileOf(step)].box, dot = step.indexOf('.'); return dot < 0 ? box : box?.members[+step.slice(dot + 1)]; };

function lightMember(box) {
  const uses = usesOf(box), { tile } = box.parent;
  lit(tile.id, 0, '#696969');
  for (const [user, list] of uses) {
    if (user === tile) continue;
    lit(user.id, 1, '#F09A6C');
    // solid: something is changed or made there. Dashed: only read
    const strong = list.filter(([, how]) => how !== READ);
    view.lines.push({ from: spot(user, Math.min(...(strong.length ? strong : list).map(l => l[0]))), to: box, out: false, step: 0, dash: !strong.length });
  }
  return uses;
}

function lightTile(tile) {
  const links = linksOf(tile);
  lit(tile.id, 0, '#696969');
  const add = (from, to, out) => {
    lit((out ? to : from).id, 1, out ? '#8CB4F5' : '#F09A6C');
    // from the first line that uses it
    const link = from.links.find(l => l[3] === to.id);
    view.lines.push({ from: link ? spot(from, link[0]) : from.box, to: to.box, out, step: 0 });
  };
  for (const to of [...links.calls, ...links.impls, ...links.notes.map(n => n[0]), ...links.uses]) add(tile, to, true);
  for (const from of [...links.calledBy, ...links.usedBy]) add(from, tile, false);
  return { ...links, tests: testsOf(graph.ends(tile.id)) };
}

// the tests that get to any of these functions
const testsOf = steps => [...graph.walk(steps, true).keys()].map(tileOf).filter((id, i, all) => map.tiles[id].test && all.indexOf(id) === i && isTest(map.tiles[id])).map(id => map.tiles[id]);
const isTest = tile => tile.kind === 'fn' && tile.code.some(line => /^\s*#\[(\w+::)?test\b/.test(line));

// all of these, with every arrow between them
function lightSteps(steps, out, color = null) {
  for (const [step, far] of steps) lit(tileOf(step), far, color ?? (far === 0 ? '#F0F0F0' : out ? '#8CB4F5' : '#F09A6C'));
  for (const [step, far] of steps) for (const [to, line] of graph.next.get(step)) {
    if (!steps.has(to)) continue;
    const from = map.tiles[tileOf(step)];
    view.lines.push({ from: line == null ? stepBox(step) : spot(from, line), to: stepBox(to), out, step: Math.min(far, steps.get(to)) });
  }
}

// what's selected, as something a way can lead to
function endsOf(box, how = null) {
  if (box?.member) return graph.ends(box.parent.tile.id, box.number, box.member.kind === 'fn' ? null : how);
  return box?.tile ? graph.ends(box.tile.id) : null;
}
const startOf = box => box?.tile?.kind === 'fn' ? stepOf(box.tile.id) : box?.member?.kind === 'fn' ? stepOf(box.parent.tile.id, box.number) : null;

const MODES = {
  // what a type is made of, all the way down, and who has it
  holds() {
    const { tile } = view.selected ?? {};
    if (!tile || tile.kind === 'fn') return null;
    lit(tile.id, 0, '#F0F0F0');
    const walk = (next, out) => {
      const found = new Map([[tile.id, 0]]);
      for (const [id, far] of found) for (const [to, how] of next(id)) {
        if (!seen(to)) continue;
        view.lines.push({ from: map.tiles[id].box, to: map.tiles[to].box, out, step: 0, dash: how !== 0, turned: !out });
        if (!found.has(to)) { found.set(to, far + 1); lit(to, far + 1, out ? '#8CB4F5' : '#F09A6C'); }
      }
      return found.size - 1;
    };
    const inside = walk(id => map.tiles[id].holds.map(h => [h[1], h[2]]), true), above = walk(id => graph.owners[id].map(o => [o[0], o[2]]), false);
    for (const line of view.lines) if (line.turned) [line.from, line.to] = [line.to, line.from];
    return { inside, above };
  },
  down() {
    const start = startOf(view.selected);
    if (!start) return null;
    const steps = graph.walk([start], false, seen);
    lightSteps(steps, true);
    // the answer to "what does this end up changing?"
    const changed = new Map();
    for (const step of steps.keys()) for (const l of map.tiles[tileOf(step)].links) {
      if (l[7] !== CHANGE && l[7] !== MAY || !seen(l[3])) continue;
      const box = map.tiles[l[3]].box.members[l[6]];
      changed.set(box, (changed.get(box) ?? 0) + 1);
    }
    return { steps, changed: [...changed].sort((a, b) => b[1] - a[1]).map(c => c[0]) };
  },
  up() {
    const box = view.selected, ends = endsOf(box, mode.how);
    if (!ends) return null;
    const steps = graph.walk(ends, true, seen);
    lightSteps(steps, false);
    const what = box.member ? box.parent : box; // a type or a member: the arrows end there
    if (!startOf(box)) {
      lit(what.tile.id, 0, '#F0F0F0');
      for (const step of ends) if (seen(tileOf(step))) view.lines.push({ from: stepBox(step), to: box, out: false, step: 0 });
    }
    return { steps, starts: [...steps.keys()].filter(step => ![...graph.before.get(step)?.keys() ?? []].some(b => seen(tileOf(b)))), direct: !startOf(box) };
  },
  way() {
    const a = find(mode.from), b = find(mode.to), start = startOf(a), ends = endsOf(b, mode.how);
    if (!start || !ends) return null;
    const found = graph.between(start, ends, seen);
    const canChange = b.member?.kind === 'field' && endsOf(b, [CHANGE, MAY]).length > 0;
    if (!found) {
      const back = startOf(b) && graph.between(startOf(b), graph.ends(...(a.member ? [a.parent.tile.id, a.number] : [a.tile.id])), seen);
      for (const box of [a, b]) lit((box.member ? box.parent : box).tile.id, 0, '#F0F0F0');
      return { a, b, found: null, back: !!back, canChange };
    }
    const all = mode.all ?? found.on.size <= 14;
    lightSteps(all ? found.on : new Map(found.way.map((step, i) => [step, i])), true);
    for (const line of view.lines) line.step = 0; // all of it matters the same
    const last = map.tiles[tileOf(found.way.at(-1))];
    if (!startOf(b)) {
      const what = b.member ? b.parent : b;
      lit(what.tile.id, found.way.length, '#F0F0F0');
      for (const step of all ? ends.filter(e => found.on.has(e)) : [found.way.at(-1)]) view.lines.push({ from: stepBox(step), to: b, out: true, step: 0 });
    }
    // the lines where the last one gets to it
    const lines = startOf(b) ? [] : last.links.filter(l => l[3] === (b.member ? b.parent : b).tile.id && (!b.member || l[6] === b.number) && (!mode.how || mode.how.includes(l[7]))).map(l => l[0]);
    return { a, b, found, all, lines, canChange };
  },
  impact() {
    const changed = map.tiles.filter(t => (t.changed.length || t.removed.length) && !t.test);
    if (!changed.length) return null;
    const starts = [...new Set(changed.flatMap(t => t.kind === 'fn' ? [stepOf(t.id)] : graph.usersOf(t.id)))];
    const steps = graph.walk(starts, true, id => !map.tiles[id].test);
    for (const tile of changed) lit(tile.id, 0, '#E8C547');
    lightSteps(new Map([...steps].filter(([step]) => seen(tileOf(step)))), false);
    const own = new Set(changed.map(t => t.id));
    return { changed, steps: new Map([...steps].filter(([step]) => !own.has(tileOf(step)) && seen(tileOf(step)))), tests: testsOf(starts) };
  },
  text() {
    const found = inCode(mode.text);
    if (!found.length) return null;
    for (const [tile, hits] of found) { lit(tile.id, 1, '#DBDBDB'); view.found.set(tile.id, hits); }
    return { found };
  },
  list() {
    if (mode.which === 'both') {
      const arrows = plan.arrows, back = a => arrows.find(b => b.from === a.to && b.to === a.from);
      const pairs = arrows.filter(a => a.from < a.to && back(a)).map(a => [a, back(a)]);
      view.pairs = pairs.flat();
      return { pairs };
    }
    if (mode.which === 'crash') {
      const crash = map.tiles.filter(t => t.box && !t.test && t.fails.length);
      for (const tile of crash) lit(tile.id, 1, tile.fails.some(f => f[3] === CRASH) ? '#EC7070' : '#5E5E5E');
      return { crash };
    }
    const list = graph.unused()[mode.which].filter(({ tile }) => seen(tile));
    for (const { tile } of list) lit(tile, 1, '#DBDBDB');
    return { list };
  },
  arrow() {
    const a = find(mode.from), b = find(mode.to);
    if (!a || !b) return null;
    view.chosenArrow = view.drawn.find(d => reach(d.from) === mode.from && reach(d.to) === mode.to) ?? { from: a, to: b };
    const inside = box => { const all = new Set(), walk = c => c.tile ? all.add(c.tile.id) : c.children.forEach(walk); walk(box.member ? box.parent : box); return all; };
    const from = inside(a), to = inside(b);
    const hit = l => to.has(l[3]) && (!b.member || l[6] === b.number);
    return { a, b, hit, found: [...from].map(id => map.tiles[id]).map(tile => [tile, tile.links.filter(hit).map(l => l[0])]).filter(([, lines]) => lines.length) };
  },
};
// the end of an arrow, as something with a key: a line of code stands for its function
const reach = box => keyOf(box.kind === 'spot' ? box.parent : box);

// -> [tile, [line, column, length]...] for every piece of code with these words in it
function inCode(text) {
  const small = text.toLowerCase(), found = [];
  for (const tile of map.tiles) {
    if (!tile.box) continue;
    const hits = [];
    tile.code.forEach((line, n) => { const low = line.toLowerCase(); for (let at = low.indexOf(small); at >= 0; at = low.indexOf(small, at + small.length)) hits.push([n, at, text.length]); });
    if (hits.length) found.push([tile, hits]);
  }
  return found;
}

// back to normal, and to where you were
function leaveMode() {
  if (!mode) return;
  const stay = mode.kind === 'arrow';
  remember(); hidePeek();
  mode = null;
  light();
  if (home && !stay) view.fly(home, crumbs);
}

// another way to look, that Back can undo
let home = null; // where we were before the question
function setMode(next) {
  if (!next) { leaveMode(); return; }
  remember(); hidePeek();
  if (!mode) home = { ...view.camera };
  mode = next;
  light();
  if (!mode || mode.kind === 'arrow') return;
  if (mode.which === 'both') { view.fly(view.aim(null), crumbs); return; }
  const boxes = [...view.lit.keys()].map(id => map.tiles[id].box).filter(Boolean);
  if (boxes.length) view.fly(view.aimAll(boxes), crumbs);
}

// marks every use of one thing in the code
function mark(what) {
  const box = view.selected;
  view.marks = what ?? (box?.member ? { tile: box.parent.tile.id, member: box.number } : null);
}

// --- going places

function remember() {
  history.push(here());
  if (history.length > 200) history.shift();
  ahead.length = 0;
  buttons();
}
const here = () => ({ camera: { ...view.camera }, key: view.selected && keyOf(view.selected), mode });
const buttons = () => { $('back').disabled = !history.length; $('ahead').disabled = !ahead.length; };

function go(tile, line = null, member = null) {
  if (!tile.box && tile.test) $('tests').click(); // it was hidden
  if (!tile.box) return;
  remember(); hidePeek();
  if (member != null) select(tile.box.members[member]); else select(tile.box, line);
  view.fly(aimLine(tile, line), crumbs);
}
function goBox(box) {
  if (box?.member) { go(box.parent.tile, box.member.from[0], box.number); return; }
  remember(); hidePeek(); select(box); view.fly(view.aim(box), crumbs);
}

// a long one: make sure the line we came for is on screen
function aimLine(tile, line) {
  const to = view.aim(view.selected?.member ? view.selected : tile.box);
  if (line == null) return to;
  const y = tile.box.y + line * 18 * tile.box.k, half = view.h / 2 / to.zoom;
  if (Math.abs(y - to.y) > half - 60) to.y = y;
  return to;
}

function back() { travel(history, ahead); }
function forward() { travel(ahead, history); }
function travel(from, to) {
  if (!from.length) return;
  to.push(here());
  restore(from.pop());
  buttons();
}
function restore(was) {
  hidePeek();
  select(was.key ? find(was.key) : null);
  if (was.mode) { mode = was.mode; light(); }
  view.fly(was.camera, crumbs);
}

// where a tour stops
function placeBox({ Folder, File, Tile, Member }) {
  if (Folder != null) return plan.folders.find(f => f.name === Folder);
  if (File != null) return plan.folders.flatMap(f => f.children).find(f => f.id === File) ?? null;
  return (Tile != null ? map.tiles[Tile].box : map.tiles[Member[0]].box?.members[Member[1]]) ?? null;
}

function wholeMap() { goBox(null); }

function find(key) {
  let found = null;
  const walk = box => { if (found) return; if (keyOf(box) === key) found = box; else (box.children ?? box.members)?.forEach(walk); };
  plan.folders.forEach(walk);
  return found;
}

// the path at the top: where the middle of the screen is
function crumbs() {
  if (!plan) return;
  // what's selected, if you can see it. Or else what's in the middle
  let box = view.selected;
  const [x, y, w, h] = box ? view.rect(box) : [];
  if (!box || (!mode && (x > view.w || y > view.h || x + w < 0 || y + h < 0))) {
    box = view.hit(view.w / 2, view.h / 2).box;
    if (box?.kind === 'folder' && view.openness(box) < 0.5) box = null; // far out: you see everything
  }
  const list = [];
  for (; box; box = box.parent) if (box.kind !== 'block' && !(box.kind === 'type' && list[0]?.name === box.name)) list.unshift(box);
  const parts = [];
  for (const [i, b] of list.entries()) {
    if (i) parts.push(Object.assign(document.createElement('i'), { textContent: '/' }));
    parts.push(Object.assign(document.createElement('button'), { textContent: b.name, onclick: () => goBox(b) }));
  }
  $('where').replaceChildren(...parts);
}

// --- mouse

const canvas = $('map');
let press = null, peekTimer = 0;
const hidePeek = () => { clearTimeout(peekTimer); $('peek').hidden = true; };

canvas.addEventListener('pointerdown', e => {
  if (e.button > 2) return;
  canvas.focus({ preventScroll: true });
  canvas.setPointerCapture(e.pointerId);
  view.stop(); hidePeek();
  press = { x: e.offsetX, y: e.offsetY, moved: false, camera: { ...view.camera }, button: e.button };
  e.preventDefault();
});
canvas.addEventListener('pointermove', e => {
  if (press) {
    const dx = e.offsetX - press.x, dy = e.offsetY - press.y;
    if (!press.moved && Math.hypot(dx, dy) < 4) return;
    press.moved = true;
    canvas.style.cursor = 'grabbing';
    view.camera.x = press.camera.x - dx / view.camera.zoom;
    view.camera.y = press.camera.y - dy / view.camera.zoom;
    view.keep(false);
    view.draw(); crumbs();
    return;
  }
  const hit = view.hit(e.offsetX, e.offsetY), was = view.hover;
  canvas.style.cursor = hit.box ? 'pointer' : 'grab';
  if (hit.arrow || hit.chip?.box) canvas.style.cursor = 'pointer';
  if (hit.box === was?.box && hit.link === was?.link && hit.member === was?.member && hit.removed === was?.removed && hit.chip?.box === was?.chip?.box && (hit.arrow === was?.arrow || view.sameArrow(hit.arrow, was?.arrow))) return;
  view.hover = hit;
  mark(hit.link ? { tile: hit.link[3], member: hit.link[6] } : hit.member ? { tile: hit.box.tile.id, member: hit.member.number } : null);
  view.draw(); hidePeek();
  if (hit.link) {
    const { clientX: x, clientY: y } = e;
    peekTimer = setTimeout(() => peek($('peek'), map, map.tiles[hit.link[3]], hit.link[4], x, y), 220);
  } else if (hit.chip?.box?.tile) {
    const { clientX: x, clientY: y } = e;
    peekTimer = setTimeout(() => peek($('peek'), map, hit.chip.box.tile, 0, x, y), 220);
  } else if (hit.removed) peekOld($('peek'), hit.removed[1], e.clientX, e.clientY);
});
canvas.addEventListener('pointerup', e => {
  const click = press && !press.moved && press.button === 0;
  press = null;
  canvas.style.cursor = 'grab';
  if (!click || !plan) return;
  const { box, link, member, arrow, chip } = view.hit(e.offsetX, e.offsetY);
  if (chip) { if (chip.box) goBox(chip.box); return; }
  if (link) go(map.tiles[link[3]], link[4], link[6]);
  else if (arrow) setMode({ kind: 'arrow', from: reach(arrow.from), to: reach(arrow.to) });
  else if (member) select(member);
  else if (!box) select(null);
  else if (box.tile && view.openness(box) > 0.9) select(box); // you're already reading it
  else goBox(box);
});
canvas.addEventListener('pointercancel', () => { press = null; });
canvas.addEventListener('pointerleave', () => { if (!press) { view.hover = null; mark(null); view.draw(); hidePeek(); } });
canvas.addEventListener('wheel', e => {
  e.preventDefault();
  if (!plan) return;
  view.stop(); hidePeek();
  const lines = e.deltaMode === 1 ? 33 : 1;
  view.zoomAt(e.offsetX, e.offsetY, Math.exp(-Math.max(-240, Math.min(240, e.deltaY * lines)) * 0.0018));
  crumbs();
}, { passive: false });
addEventListener('mouseup', e => { if (e.button === 3 || e.button === 4) { e.preventDefault(); if (e.button === 3) back(); else forward(); } });

// --- keys and buttons

$('back').onclick = back;
$('ahead').onclick = forward;
$('whole').onclick = wholeMap;
$('find').onclick = () => openSearch();
$('tests').onchange = () => {
  $('tests').blur();
  if (!plan) return;
  const all = view.aim(null), whole = !view.selected && Math.abs(view.camera.zoom / all.zoom - 1) < 0.01;
  arrange();
  if (whole) { view.camera = view.aim(null); view.draw(); }
};

addEventListener('keydown', e => {
  if (!$('search').hidden) return;
  if (e.key === '/' || (e.key === 'k' && (e.ctrlKey || e.metaKey))) { e.preventDefault(); openSearch(); return; }
  if (e.ctrlKey || e.metaKey || !plan) return;
  if (tours.key(e) || strip.key(e)) { e.preventDefault(); return; }
  const box = view.selected, tile = box?.tile ?? (box?.member && box.parent.tile);
  if ((e.key === 'Backspace' && e.shiftKey) || (e.key === 'ArrowRight' && e.altKey)) { e.preventDefault(); forward(); }
  else if (e.key === 'Backspace' || (e.key === 'ArrowLeft' && e.altKey)) { e.preventDefault(); back(); }
  else if (e.altKey) return;
  else if (e.key === 'f' || e.key === 'Home') wholeMap();
  else if (e.key === 't') $('tests').click();
  else if (e.key === 'p' && tile) { actions.pin(tile); light(); }
  else if (e.key === 'e' && tile) openEditor(tile, view.target ?? (box.member ? box.member.from[0] : 0));
  else if (e.key === 'u' && endsOf(box)) setMode({ kind: 'up' });
  else if (e.key === 'd' && startOf(box)) setMode({ kind: 'down' });
  else if (e.key === 'd' && box?.tile?.members.length && box.tile.kind !== 'trait') setMode({ kind: 'holds' });
  else if (e.key === 'w' && startOf(box)) { e.preventDefault(); panel.wayTo(box); }
  else if (e.key === 'Escape') { hidePeek(); if (mode) leaveMode(); else select(null); }
});

// --- things only the computer can do

const ask = (what, tile, a, b) => fetch(`/${what}?${encodeURIComponent(map.files[tile.file].path)}&${a}&${b}`, { headers: { 'x-strata': '1' }, method: what === 'open' ? 'POST' : 'GET' });

async function openEditor(tile, line) {
  let said = 'Strata was closed';
  try { said = await (await ask('open', tile, tile.line + line, 0)).text(); } catch (error) { console.error(error); }
  if (!said) return;
  $('state').className = 'bad';
  $('state').textContent = $('state').title = said;
}

// the commits that wrote this code
const stories = new Map();
async function story(tile) {
  const key = `${tile.file} ${tile.line} ${tile.code.length}`;
  if (!stories.has(key)) stories.set(key, ask('story', tile, tile.line, tile.line + tile.code.length - 1).then(answer => answer.ok ? answer.json() : []).catch(() => []));
  return stories.get(key);
}

// --- search: names first, then the code itself

let results = [], chosen = 0, picking = null;
// `picked`: we're choosing something for this function, and not going there
function openSearch(what = 'A function, a type, a member, or words in the code…', picked = null) {
  if (!plan) return;
  picking = picked;
  $('query').placeholder = what;
  hidePeek();
  $('search').hidden = false; $('query').value = ''; $('query').focus();
  search();
}
function closeSearch() { $('search').hidden = true; picking = null; canvas.focus({ preventScroll: true }); }
function search() {
  const text = $('query').value.trim().toLowerCase();
  const boxes = [];
  const walk = box => { if (box.kind !== 'block' || (box.name.includes(' for ') && !picking)) boxes.push(box); (box.children ?? box.members)?.forEach(walk); };
  plan.folders.forEach(walk);
  // starts with it, then has it. Shorter names first
  const score = box => {
    const name = box.name.toLowerCase(), full = (box.tile ? fullName(box.tile) : box.member ? memberName(box) : name).toLowerCase();
    if (!full.includes(text)) return -1;
    // a type is what you usually mean. Then its functions, files and folders, and members last
    const kind = ['struct', 'enum', 'trait', 'union'].includes(box.tile?.kind) ? 0 : box.tile ? 100 : box.member ? 500 : 200;
    return (name === text ? 0 : name.startsWith(text) ? 1 : 2) * 1000 + kind + name.length;
  };
  const names = text ? boxes.filter(b => b.kind !== 'type' && (!picking || picking.fits(b))).map(b => [score(b), b]).filter(([s]) => s >= 0).sort((a, b) => a[0] - b[0]).slice(0, 30).map(([, b]) => b) : [];
  results = names.map(box => {
    const tile = box.tile ?? (box.member && box.parent.tile);
    return {
      name: box.tile ? fullName(box.tile) : box.member ? memberName(box) : box.name, kind: box.tile?.kind ?? box.member?.kind ?? '',
      where: box.kind === 'block' ? 'its functions' : tile ? map.files[tile.file].folder + '/' + map.files[tile.file].name : box.kind,
      go: () => goBox(box), box,
    };
  });
  const words = $('query').value.trim(), hits = words.length > 1 && !picking ? inCode(words) : [];
  if (hits.length) {
    const times = hits.reduce((sum, [, h]) => sum + h.length, 0);
    results.push({ name: `Show “${words}” on the map`, kind: 'all', where: `${times} in the code`, go: () => setMode({ kind: 'text', text: words }) });
    for (const [tile, lines] of hits.slice(0, 40)) {
      const [line] = lines[0];
      // start a bit before the words, so you always see them
      const all = tile.code[line].trim(), at = lines[0][1] - (tile.code[line].length - tile.code[line].trimStart().length);
      results.push({ name: at > 40 ? '…' + all.slice(at - 25) : all, kind: 'code', where: `${fullName(tile)}${lines.length > 1 ? `, ${lines.length}×` : ''}`, go: () => go(tile, line) });
    }
  }
  if (text && !results.length) results.push({ name: picking ? 'Nothing like that to choose' : 'Nothing with these words', kind: 'dim', where: '', go() {} });
  chosen = 0;
  $('found').replaceChildren(...results.map((result, i) => {
    const li = document.createElement('li'), name = document.createElement('span'), where = document.createElement('span');
    name.textContent = result.name; name.className = result.kind;
    where.textContent = result.where; where.className = 'dim';
    li.append(name, where);
    li.onclick = () => choose(result);
    li.onmousemove = () => { if (chosen !== i) { chosen = i; point(); } };
    return li;
  }));
  point();
}
function choose(result) { if (!result || result.kind === 'dim') return; const { picked } = picking ?? {}; closeSearch(); if (picked) picked(result.box); else result.go(); }
const point = () => [...$('found').children].forEach((li, i) => { li.classList.toggle('on', i === chosen); if (i === chosen) li.scrollIntoView({ block: 'nearest' }); });
$('query').oninput = search;
$('query').onkeydown = e => {
  if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeSearch(); }
  else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault();
    chosen = Math.max(0, Math.min(results.length - 1, chosen + (e.key === 'ArrowDown' ? 1 : -1))); point();
  } else if (e.key === 'Enter' && results[chosen]) { choose(results[chosen]); e.stopPropagation(); }
};
$('search').onclick = e => { if (e.target === $('search')) closeSearch(); };

// --- the map itself

let memory = {}, shown = null; // where everything was; the map the graph is about
const memoryName = () => 'strata ' + map.name, placesName = () => 'strata places ' + map.name;
// full, or a private window: then only this page remembers
function store(name, value) { try { localStorage.setItem(name, JSON.stringify(value)); } catch { /* fine */ } }
function stored(name) { try { return JSON.parse(localStorage.getItem(name)); } catch { return null; } }
let places = []; // the last ones you looked at, newest first

// lays everything out again, and stays where you were looking. `fresh`: a newer map
function arrange(fresh = map) {
  const old = plan && (view.selected ?? view.hit(view.w / 2, view.h / 2).box);
  const was = old && { key: keyOf(old), x: old.x, y: old.y };
  const chosenKey = view.selected && keyOf(view.selected);

  map = fresh;
  document.title = map.name;
  if (map !== shown) { graph = new Graph(map); stories.clear(); shown = map; }
  const first = !plan, count = new Map(), changes = new Map();
  const counted = (cache, box, fits) => {
    if (!cache.has(box)) cache.set(box, graph.users[box.parent.tile.id].filter(u => u[2] === box.number && fits(u[3]) && seen(u[0])).length);
    return cache.get(box);
  };
  view.uses = box => counted(count, box, () => true);
  view.changes = box => counted(changes, box, how => how === CHANGE || how === MAY);
  view.broken = map.broken;
  if (first) { memory = stored(memoryName()) ?? {}; const old = stored(placesName()); places = Array.isArray(old) ? old.filter(p => typeof p?.key === 'string') : []; }
  const tests = $('tests').checked ? 'tests' : 'code'; // two maps, so two memories
  plan = layout(map, view.charWidth, $('tests').checked, memory[tests] ??= {});
  store(memoryName(), memory);
  view.hover = null;
  view.show(map, plan);

  if (first) {
    view.selected = location.hash.length > 1 ? find(decodeURI(location.hash.slice(1))) : null;
    view.camera = view.aim(view.selected);
  } else {
    const now = was && find(was.key);
    if (now) { view.camera.x += now.x - was.x; view.camera.y += now.y - was.y; }
    view.selected = chosenKey ? find(chosenKey) : null;
  }
  light();
  pins.show(map);
  tours.show(map);
}

// waits for news, forever
async function listen() {
  let have = 0, shown = false, run = null;
  for (;;) {
    try {
      const news = await (await fetch('/news?have=' + have)).json();
      // started again, maybe a newer one: this page is from the old one
      if (run != null && news.run !== run) { location.reload(); return; }
      run = news.run;
      const state = $('state');
      state.className = news.problem ? 'bad' : '';
      state.textContent = news.reading ? news.many && !have ? `Reading ${news.size} files. This can take minutes. One part of the project is faster` : 'Reading the code…' : news.problem ? `Can't read it yet: ${news.problem}` : '';
      state.title = news.problem;
      if (news.ready && !news.reading && !news.problem && (news.version !== have || !shown)) { arrange(await (await fetch('/map.json')).json()); shown = true; }
      have = news.version;
    } catch (error) {
      console.error(error);
      $('state').className = 'bad';
      $('state').textContent = 'Strata was closed. Start it again and this page continues';
      have = 0;
      await new Promise(done => setTimeout(done, 1000));
    }
  }
}
listen();
window.strata = { view, find, go, goBox, setMode, pins, tours, get map() { return map; }, get plan() { return plan; }, get graph() { return graph; }, get mode() { return mode; } }; // for the console
