// where everything is on the map. One unit is one pixel at 100%

export const FONT = 13, LINE = 18, PAD = 12;
const TOP = PAD * 0.7; // above the first line of code
const COUNT = 44; // room on the right of a member, for how often it's used

// -> the tree of boxes: folders > files > types > impl blocks > tiles.
// `memory`: which column everything was in the last time. You remember where things are, so they stay
export function layout(map, charWidth, showTests, memory = {}) {
  memory.columns ??= {}; memory.levels ??= {};
  const files = map.files.map((file, id) => ({ kind: 'file', id, name: file.name, note: file.note, file, tiles: [] }));
  map.tiles.forEach((tile, id) => {
    tile.id = id;
    tile.box = null;
    if (!tile.test || showTests) files[tile.file].tiles.push(tile);
  });

  const folders = new Map();
  for (const file of files) {
    if (!file.tiles.length) continue;
    file.children = groups(file.tiles, charWidth, memory.columns, file.file.path);
    pack(file, 24, 26, 1.35, memory.columns, file.file.path);
    const name = file.file.folder;
    if (!folders.has(name)) folders.set(name, { kind: 'folder', name, note: map.folders[name] ?? '', children: [] });
    folders.get(name).children.push(file);
  }
  const all = [...folders.values()];
  const start = map.tiles.find(t => t.kind === 'fn' && t.name === 'main' && !t.owner);
  for (const folder of all) pack(folder, 130, 60, 1.45, memory.columns, folder.name + '/');

  const arrows = folderArrows(map, showTests);
  const size = placeFolders(all, arrows, start && map.files[start.file].folder, memory.levels);
  for (const folder of all) place(folder, folder.x, folder.y, null, charWidth);
  return { folders: all, arrows, inside: fileArrows(map), ...size };
}

// a type and its functions belong together
function groups(tiles, charWidth, columns, path) {
  const children = [], types = new Map();
  for (const tile of tiles) {
    const box = { kind: 'tile', name: tile.name, tile, ...tileSize(tile, charWidth) };
    if (!tile.owner) { children.push(box); continue; }
    let group = types.get(tile.owner);
    if (!group) {
      group = { kind: 'type', name: tile.owner, children: [], blocks: new Map() };
      types.set(tile.owner, group);
      children.push(group);
    }
    if (!tile.block && tile.kind === 'impl') { group.children.push(box); continue; }
    // what it's made of, and what it can do: never in one box
    const section = !tile.block && ['struct', 'enum', 'union', 'trait'].includes(tile.kind) ? 'members' : 'functions';
    const name = tile.block ?? (section === 'members' ? `${tile.kind} ${tile.name}` : 'impl ' + tile.owner);
    let block = group.blocks.get(section + name);
    if (!block) {
      block = { kind: 'block', section, name, children: [] };
      group.blocks.set(section + name, block);
      group.children.push(block);
    }
    block.children.push(box);
  }
  return children.map(child => {
    if (child.kind !== 'type') return child;
    // nothing but itself: no sections needed
    const [only, ...others] = child.children;
    if (!others.length && only.kind === 'tile') return only;
    if (!others.length && only.section === 'members') return only.children[0];
    for (const block of child.blocks.values()) pack(block, 10, 10, 1.2, columns, `${path}/${child.name}/${block.name}`, 28, (block.section.length + block.name.length + 3) * charWidth);
    pack(child, 16, 16, 1.3, columns, `${path}/${child.name}`);
    return child;
  });
}

function tileSize(tile, charWidth) {
  const longest = Math.max(...tile.code.map(line => line.length));
  return { w: Math.max(longest * charWidth + PAD * 2, 110) + (tile.members.length ? COUNT : 0), h: tile.code.length * LINE + TOP * 2 };
}

// top to bottom, then the next column, in the order it's written. Picks the column height
// that comes closest to the wanted shape without wasting space. Been here before? Then everything
// keeps its column, unless that got really ugly
function pack(box, gap, pad, shape, columns, key, header = 0, least = 0) {
  const list = box.children;
  const names = named(list), before = columns[key];
  // on the whole map a folder is a card, so there its shape matters more
  const care = box.kind === 'folder' ? 1.2 : 0.6;
  const tallest = Math.max(...list.map(c => c.h));
  const total = list.reduce((sum, c) => sum + c.h + gap, 0);
  let best = null;
  for (let i = 0; i <= 40; i++) {
    const limit = tallest + (total - tallest) * (i / 40) ** 2;
    const split = [[]];
    let y = 0;
    for (const child of list) {
      if (y > 0 && y + child.h > limit + 0.01) { split.push([]); y = 0; }
      split.at(-1).push(child);
      y += child.h + gap;
    }
    const tried = stack(split, gap, shape, care);
    if (!best || tried.cost < best.cost) best = tried;
  }
  if (before) {
    const split = [];
    let column = 0; // something new goes below what's written above it
    list.forEach((child, i) => { column = before[names[i]] ?? column; (split[column] ??= []).push(child); });
    const same = stack(split.filter(Boolean), gap, shape, care);
    if (same.cost < best.cost * 1.35) best = same;
  }
  columns[key] = {};
  best.split.forEach((column, number) => { for (const child of column) columns[key][names[list.indexOf(child)]] = number; });
  box.header = header || Math.min(150, Math.max(40, 0.075 * Math.sqrt(best.w * best.high)));
  box.w = best.w + pad * 2;
  box.h = best.high + box.header + pad;
  for (const [child, [x, y]] of best.spots) { child.x = x + pad; child.y = y + box.header; }
  box.columns = best.split.filter(c => c.length);
  for (const column of box.columns) { const w = Math.max(...column.map(c => c.w)); for (const child of column) widen(child, w); }
  widen(box, Math.max(best.w, least) + pad * 2);
}

// as wide as its column, and what's in it along with it: no holes next to a narrow one. A small file doesn't become
// a huge empty one: it stops at one and a half times its size
function widen(box, w) {
  if (box.kind === 'file') w = Math.min(w, box.w * 1.5);
  const more = w - box.w;
  if (more < 0.5) return;
  box.w = w;
  if (!box.columns) return;
  const widths = box.columns.map(column => Math.max(...column.map(c => c.w))), all = widths.reduce((sum, n) => sum + n, 0);
  let moved = 0;
  box.columns.forEach((column, i) => {
    const part = more * widths[i] / all;
    for (const child of column) { child.x += moved; widen(child, widths[i] + part); }
    moved += part;
  });
}

// the columns next to each other. `cost`: how much room it takes, and how odd its shape is
function stack(split, gap, shape, care) {
  const spots = new Map();
  let x = 0, high = 0;
  for (const column of split) {
    let y = 0;
    for (const child of column) { spots.set(child, [x, y]); y += child.h + gap; }
    high = Math.max(high, y - gap);
    x += Math.max(...column.map(c => c.w)) + gap;
  }
  const w = x - gap;
  return { split, spots, w, high, cost: w * high * (1 + care * Math.abs(Math.log(w / high / shape))) };
}

// a name for each, to find it again next time. Twice the same name: the second one gets a number
function named(list) {
  const times = new Map();
  return list.map(box => {
    const name = `${box.kind} ${box.section ?? ''} ${box.name}`, n = times.get(name) ?? 0;
    times.set(name, n + 1);
    return n ? `${name} ${n}` : name;
  });
}

// how often each folder uses another
// which files of a folder use each other. From file box to file box
function fileArrows(map) {
  const count = new Map(), file = tile => tile.box?.parent && fileOf(tile.box);
  for (const tile of map.tiles) for (const link of tile.links) {
    const a = file(tile), b = file(map.tiles[link[3]]);
    if (!a || !b || a === b || a.parent !== b.parent) continue;
    if (!count.has(a)) count.set(a, new Map());
    count.get(a).set(b, (count.get(a).get(b) ?? 0) + 1);
  }
  return [...count].flatMap(([from, list]) => [...list].map(([to, times]) => ({ from, to, times })));
}

export const fileOf = box => { while (box.parent && box.kind !== 'file') box = box.parent; return box; };

function folderArrows(map, showTests) {
  const count = new Map();
  const folder = tile => map.files[tile.file].folder;
  const add = (a, b) => {
    if (!showTests && (a.test || b.test) || folder(a) === folder(b)) return;
    const key = folder(a) + '\n' + folder(b);
    count.set(key, (count.get(key) ?? 0) + 1);
  };
  for (const tile of map.tiles) for (const link of tile.links) add(tile, map.tiles[link[3]]);
  return [...count].map(([key, times]) => { const [from, to] = key.split('\n'); return { from, to, times }; });
}

// a uses b, b uses c, c uses a: nobody is on top. The arrows used most decide who goes above who. One that would close
// the circle doesn't count, and neither does one that only makes a taller tower of folders that all use each other
function untangled(arrows, folders) {
  const next = new Map(folders.map(f => [f.name, []])), before = new Map(folders.map(f => [f.name, []]));
  const known = arrows.filter(a => next.has(a.from) && next.has(a.to));
  for (const a of known) next.get(a.from).push(a.to);
  const reach = name => { const seen = new Set([name]); for (const at of seen) for (const n of next.get(at)) seen.add(n); return seen; };
  const all = new Map(folders.map(f => [f.name, reach(f.name)]));
  const circle = a => all.get(a.to).has(a.from);
  for (const list of next.values()) list.length = 0;

  const add = a => { next.get(a.from).push(a.to); before.get(a.to).push(a.from); return a; };
  // how many are below it, or above it
  const deep = (name, ways, seen = new Map()) => {
    if (!seen.has(name)) seen.set(name, Math.max(0, ...ways.get(name).map(n => 1 + deep(n, ways, seen))));
    return seen.get(name);
  };
  const kept = known.filter(a => !circle(a)).map(add);
  const seen = new Map(), most = Math.max(Math.ceil(Math.sqrt(folders.length * 1.5)) - 1, ...folders.map(f => deep(f.name, next, seen)));
  for (const a of known.filter(circle).sort((a, b) => b.times - a.times)) {
    if (reach(a.to).has(a.from) || deep(a.from, before) + 1 + deep(a.to, next) > most) continue;
    kept.push(add(a));
  }
  return kept;
}

// who uses others goes above who is used, so the map reads from top to bottom
function placeFolders(folders, arrows, start, before) {
  // how many steps from where the program starts
  const steps = new Map(start ? [[start, 0]] : []);
  for (const [name, step] of steps) {
    for (const a of arrows) if (a.from === name && !steps.has(a.to)) steps.set(a.to, step + 1);
  }
  const step = name => steps.get(name) ?? 0;
  // two that use each other: the one closer to the start goes above. The same? Then the one that uses more
  const above = (a, b) => step(a.from) - step(a.to) || b.times - a.times || (a.from < a.to ? -1 : 1);
  const strong = untangled(arrows.filter(a => !arrows.some(b => b.from === a.to && b.to === a.from && above(a, b) > 0)), folders);
  const row = new Map(folders.map(f => [f.name, 0]));
  for (let round = 0; round < folders.length; round++) {
    for (const { from, to } of strong) {
      if (row.has(from) && row.has(to) && row.get(to) <= row.get(from) && row.get(from) + 1 < folders.length) row.set(to, row.get(from) + 1);
    }
  }
  for (const { name } of folders) before[name] = before[name] ?? row.get(name); // where it was
  for (const { name } of folders) row.set(name, before[name]);
  const rows = [];
  for (const folder of folders) (rows[row.get(folder.name)] ??= []).push(folder);
  // a very long row makes everything tiny: it goes on below
  const most = Math.max(6, Math.ceil(Math.sqrt(folders.length * 2)));
  const used = rows.filter(Boolean).flatMap(list => {
    const parts = Math.ceil(list.length / most), size = Math.ceil(list.length / parts);
    return Array.from({ length: parts }, (_, i) => list.slice(i * size, (i + 1) * size));
  });

  // A small folder still needs room for its name. It doesn't just get a bigger box: what's in it grows along, so a box
  // always fits its contents. Bigger boxes make the map bigger, so a few rounds. It never settles? Then they get less
  const wide = list => list.reduce((sum, f) => sum + f.w + gap, -gap);
  const high = list => Math.max(...list.map(f => f.h));
  const own = new Map(folders.map(f => [f, [f.w, f.h]]));
  let gap = 0, width = 0, height = 0;
  for (let part = 1, settled = false; !settled && part > 0.05; part *= 0.85) {
    for (const [f, [w, h]] of own) { f.w = w; f.h = h; }
    gap = 0;
    for (let round = 0, before = 0; round < 14 && !settled; round++) {
      width = Math.max(...used.map(wide));
      height = used.reduce((sum, list) => sum + high(list) + gap, -gap);
      const screen = Math.max(width, height * 1.4);
      settled = screen < before * 1.02;
      before = screen;
      gap = screen * 0.034 * part;
      for (const [f, [w, h]] of own) {
        const least = [screen * 0.15 * part, screen * 0.072 * part], a = least[0] / w, b = least[1] / h;
        f.k = Math.max(1, Math.min(Math.max(a, b), 1.6 * Math.min(a, b))); // a very long one doesn't have to be as wide as the others
        f.w = Math.max(w * f.k, least[0] * 0.7); f.h = Math.max(h * f.k, least[1] * 0.7);
      }
    }
  }
  for (const [f, [w, h]] of own) f.shift = [(f.w - w * f.k) / 2, (f.h - h * f.k) / 2];
  width = Math.max(...used.map(wide));
  let y = 0;
  for (const list of used) {
    let x = (width - wide(list)) / 2;
    for (const folder of list) { folder.x = x; folder.y = y + (high(list) - folder.h) / 2; x += folder.w + gap; }
    y += high(list) + gap;
  }
  return { w: width, h: y - gap };
}

// from "inside its parent" to "on the map". `k`: how much bigger everything in this folder is drawn
function place(box, x, y, parent, charWidth) {
  box.x = x; box.y = y; box.parent = parent;
  if (parent) { box.k = parent.k; box.w *= box.k; box.h *= box.k; }
  if (box.header) box.header *= box.k;
  if (box.tile) {
    box.tile.box = box;
    box.fresh = box.tile.changed.length + box.tile.removed.length > 0;
    box.members = memberBoxes(box, charWidth);
    // far enough in to read its name
    box.legible = Math.max(5 / (0.75 * box.h), (box.name.length * 3.05 + 6) / box.w);
    return;
  }
  const [right, down] = box.shift ?? [0, 0];
  for (const child of box.children) place(child, x + right + child.x * box.k, y + down + child.y * box.k, box, charWidth);
  box.fresh = box.children.some(c => c.fresh);
  box.legible = Math.max(10 / box.h, (box.name.length * 4.2 + 20) / box.w);
  // it opens when you can read the names of most of what's inside, not at a fixed size
  const names = box.children.flatMap(c => c.kind === 'block' ? c.children : [c]).map(c => c.legible).sort((a, b) => a - b);
  const usual = (box.kind === 'file' ? 262 : 106) / Math.sqrt(box.w * box.h);
  box.opens = Math.min(usual * 1.5, Math.max(usual * 0.75, names[Math.floor(names.length * 0.6)]));
}

// a member gets the whole row, unless it shares its line with others: struct Id(u32), Pan { by: f32 }
function memberBoxes(box, charWidth) {
  const { members } = box.tile, { k } = box;
  const shares = m => m.inside != null || m.from[0] === ownLine(box.tile) || members.some(o => o !== m && o.inside == null && o.from[0] <= m.to[0] && o.to[0] >= m.from[0]);
  return members.map((member, number) => {
    const row = !shares(member), one = member.from[0] === member.to[0];
    return {
      kind: 'member', name: member.name, member, number, row, parent: box,
      x: box.x + (row || !one ? 0 : PAD + member.from[1] * charWidth - 3) * k, k,
      w: row || !one ? box.w : ((member.to[1] - member.from[1]) * charWidth + 6) * k,
      y: box.y + (TOP + member.from[0] * LINE) * k,
      h: (member.to[0] - member.from[0] + 1) * LINE * k,
    };
  });
}

// the line with the type's own name
const ownLine = tile => tile.code.findIndex(line => !/^\s*(\/\/|#\[)/.test(line));

// one line of a tile, to point an arrow at
export const spot = (tile, line) => ({ kind: 'spot', parent: tile.box, x: tile.box.x, w: tile.box.w, k: tile.box.k, y: tile.box.y + (TOP + line * LINE) * tile.box.k, h: LINE * tile.box.k });
