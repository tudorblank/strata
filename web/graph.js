// who can lead to what. Only follows what the code says: what a library calls back is missing,
// unless a note tells us

export const READ = 0, MAY = 1, CHANGE = 2, MAKE = 3; // how a member is used, see src/uses.rs
export const OWN = 0, SHARE = 1, BORROW = 2, LEND = 3, WEAK = 4; // how a member has something, see src/holds.rs
export const PASS = 0, CRASH = 1, INDEX = 2; // where a function can stop, see src/fails.rs

// A step is a function: its tile's number, or "tile.member" for one function of a trait
export const stepOf = (tile, member = null) => member == null ? `${tile}` : `${tile}.${member}`;
export const tileOf = step => parseInt(step);
const memberOf = step => { const dot = step.indexOf('.'); return dot < 0 ? null : +step.slice(dot + 1); };

export class Graph {
  constructor(map) {
    this.map = map;
    this.next = new Map(); // step -> Map of step it can call -> the line where
    this.before = new Map(); // the other way around
    this.users = map.tiles.map(() => []); // tile -> [who, line, member, how, call]
    map.tiles.forEach((tile, id) => { for (const l of tile.links) this.users[l[3]].push([id, l[0], l[6], l[7], l[5]]); });
    this.owners = map.tiles.map(() => []); // tile -> who has one: [who, member, how, many, maybe]
    map.tiles.forEach((tile, id) => { for (const [member, to, ...how] of tile.holds) if (to !== id) this.owners[to].push([id, member, ...how]); });
    // `&self` promises to only look. But a Cell or a Mutex can change behind that: it doesn't need `&mut`
    this.sneaky = new Map(); // function -> the member it can change that way
    const inner = (tile, member) => tile.members[member]?.kind === 'field' && /\b(RefCell|Cell|Mutex|RwLock|Atomic[A-Z]\w*|OnceCell|OnceLock|LazyCell|LazyLock)\b/.test(tile.members[member].ty ?? '');
    const looks = map.tiles.map((t, id) => [t, id]).filter(([t]) => t.kind === 'fn' && t.takes === '&self');
    for (const [tile, id] of looks) {
      const link = tile.links.find(l => l[6] != null && map.tiles[l[3]].name === tile.owner && inner(map.tiles[l[3]], l[6]));
      if (link) this.sneaky.set(id, `${tile.owner}.${map.tiles[link[3]].members[link[6]].name}`);
    }
    // and whoever calls such a function on the same type
    for (let more = true; more;) {
      more = false;
      for (const [tile, id] of looks) {
        if (this.sneaky.has(id)) continue;
        const link = tile.links.find(l => l[5] && this.sneaky.has(l[3]) && map.tiles[l[3]].owner === tile.owner);
        if (link) { this.sneaky.set(id, this.sneaky.get(link[3])); more = true; }
      }
    }
    const todo = map.tiles.map((_, id) => stepOf(id));
    for (const step of todo) {
      if (this.next.has(step)) continue;
      const calls = this.calls(step);
      this.next.set(step, calls);
      for (const [to, line] of calls) {
        if (!this.before.has(to)) this.before.set(to, new Map());
        this.before.get(to).set(step, line);
        if (!this.next.has(to)) todo.push(to);
      }
    }
  }

  // what can run after this one. For one function of a trait: its own code, and the types that have it
  calls(step) {
    const id = tileOf(step), member = memberOf(step), tile = this.map.tiles[id], part = tile.members[member], found = new Map();
    const add = (to, line) => { if (to !== step && !found.has(to)) found.set(to, line); };
    for (const l of tile.links) {
      if (!l[5] || (part && (l[0] < part.from[0] || l[0] > part.to[0]))) continue;
      add(stepOf(l[3], this.map.tiles[l[3]].kind === 'trait' ? l[6] : null), l[0]);
    }
    for (const a of this.map.arrows) {
      if (a.from !== id) continue;
      if (a.why !== 'implemented by') { if (!part) add(stepOf(a.to), null); }
      else if (part && a.member === member) add(stepOf(a.to), null);
    }
    return found;
  }

  // everything you get to from here -> Map of step -> how many steps away
  walk(starts, back, allow = () => true) {
    const found = new Map(), ways = back ? this.before : this.next;
    for (const step of starts) if (allow(tileOf(step))) found.set(step, 0);
    for (const [step, far] of found) { // grows while we walk
      for (const to of ways.get(step)?.keys() ?? []) if (!found.has(to) && allow(tileOf(to))) found.set(to, far + 1);
    }
    return found;
  }

  // the functions that use something. `how`: which kinds of use count, for a member
  usersOf(tile, member = null, how = null) {
    const list = this.users[tile].filter(u => (member == null || u[2] === member) && (!how || how.includes(u[3])) && u[0] !== tile);
    return [...new Set(list.map(u => stepOf(u[0])))];
  }

  // where a way to this can end: the function itself, or whoever uses the type or the member
  ends(tile, member = null, how = null) {
    const { kind, members } = this.map.tiles[tile];
    if (member == null && kind === 'fn') return [stepOf(tile)];
    if (member != null && members[member].kind === 'fn') return [stepOf(tile, member)];
    return this.usersOf(tile, member, how);
  }

  // every step that's on some way from one to the other, and one of the shortest ways
  between(from, ends, allow) {
    const down = this.walk([from], false, allow), up = this.walk(ends, true, allow);
    const on = new Map([...down].filter(([step]) => up.has(step)));
    if (!on.has(from)) return null;
    const way = [from];
    while (up.get(way.at(-1)) > 0) {
      const here = way.at(-1);
      way.push([...this.next.get(here).keys()].find(to => up.get(to) === up.get(here) - 1));
    }
    return { on, way };
  }

  // what nothing uses. A hint: a library can use it, or a macro
  unused() {
    const { tiles, arrows } = this.map;
    const pointed = new Set(arrows.map(a => a.to)), none = [], onlyTests = [];
    const judge = (what, users) => {
      const real = users.filter(id => !tiles[id].test);
      if (!users.length) none.push(what); else if (!real.length) onlyTests.push(what);
    };
    tiles.forEach((tile, id) => {
      if (tile.test) return;
      const start = tile.kind === 'fn' && tile.name === 'main' && !tile.owner;
      const fromTrait = pointed.has(id) || / for /.test(tile.block ?? tile.code.find(l => /^\s*(unsafe )?impl/.test(l)) ?? '');
      const isType = ['struct', 'enum', 'union', 'trait'].includes(tile.kind);
      if (!start && !fromTrait && !['impl', 'macro'].includes(tile.kind)) {
        // its own functions don't count: they'd go with it
        judge({ tile: id, member: null }, this.users[id].map(u => u[0]).filter(u => u !== id && !(isType && tiles[u].owner === tile.name)));
      }
      tile.members.forEach((member, number) => {
        if (!member.at || member.name.startsWith('_') || !['field', 'variant'].includes(member.kind)) return;
        judge({ tile: id, member: number }, this.users[id].filter(u => u[2] === number).map(u => u[0]));
      });
    });
    return { none, onlyTests };
  }
}
