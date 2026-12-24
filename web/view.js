import { FONT, LINE, PAD, fileOf } from './layout.js';
import { sentence } from './steps.js';
import { colorize, kindColor, memberColor } from './code.js';
import { CHANGE, MAY } from './graph.js';

const COLORS = ['#A9A9A9', '#C586A8', '#C9B27C', '#8A8A8A', '#8CB4F5', '#7ACEB0', '#EE94C2', '#C5D86D', '#F09A6C'];
const OUT = '#8CB4F5', IN = '#F09A6C', FRESH = '#E8C547', GONE = '#EC7070';
const UI = 'Inter, "Inter Variable", system-ui, sans-serif';
const CODE = '"JetBrains Mono", "Cascadia Mono", ui-monospace, monospace';
const FILL = { folder: '#141414', file: '#1A1A1A', type: '#212121', members: '#2A2D20', functions: '#222831', tile: '#111111' };
const TYPES = new Set(['struct', 'enum', 'union', 'trait']);
const SECTION = { members: COLORS[7], functions: COLORS[4] };

const FADE = 140; // milliseconds
const READABLE = 9.5; // pixels. Smaller code is worse than none: you try to read it anyway
const ASIDE = 0.5; // how much is left of a name that has nothing to do with it

// "(&mut self, a: Vec<(u8, u8)>, b: &mut B) -> C": what's between the first ( and its ), without self
function argsOf(signature) {
  const args = [];
  let deep = 0, one = '';
  for (const c of signature.slice(signature.indexOf('(') + 1)) {
    if (c === ')' && deep === 0) break;
    if ('([{<'.includes(c)) deep++;
    if (')]}>'.includes(c)) deep--;
    if (c === ',' && deep === 0) { args.push(one.trim()); one = ''; } else one += c;
  }
  args.push(one.trim());
  return args.filter(a => a && !/^(&?('\w+ )?(mut )?)self$/.test(a));
}

export class View {
  constructor(canvas) {
    this.canvas = canvas;
    this.g = canvas.getContext('2d');
    this.g.font = `${FONT}px ${CODE}`;
    this.charWidth = this.g.measureText('M'.repeat(50)).width / 50;
    this.camera = { x: 0, y: 0, zoom: 1 }; // the middle of the screen, on the map
    this.plan = null;
    this.selected = null;  // a box
    this.hover = null;
    this.marks = null;     // { tile, member }: every use of it is marked in the code
    this.uses = () => 0;   // how often a member is used
    this.changes = () => 0; // and how often it's changed
    this.found = new Map(); // tile -> [line, column, length] of the text we search for
    this.spread = new Map(); // closed box -> how many of the lit tiles are in it
    this.chosenArrow = null; // { from, to }
    this.drawn = [];        // the arrows on screen, to click on
    this.pairs = null;      // folders that use each other: only their arrows
    this.below = 0;         // how much of the bottom is covered
    this.broken = [];       // rules: { from, to } between folders
    this.lit = new Map();  // tile -> how far from the selected one
    this.trail = [];       // the way you point at in the strip: { from, to, out }
    this.chips = [];        // names at the edge of the screen, for arrows that leave it
    this.lines = [];       // arrows of what's selected: { from, to, out, step }
    this.fit = 1;
    this.frame = 1; this.last = 0;
    new ResizeObserver(() => { this.resize(); this.draw(); }).observe(canvas);
    this.resize();
  }

  resize() {
    const ratio = window.devicePixelRatio || 1;
    this.w = this.canvas.clientWidth; this.h = this.canvas.clientHeight;
    this.canvas.width = Math.round(this.w * ratio); this.canvas.height = Math.round(this.h * ratio);
    this.ratio = ratio;
    if (this.plan) this.fit = this.fitZoom();
  }

  show(map, plan) { this.map = map; this.plan = plan; this.fit = this.fitZoom(); }
  fitZoom() { return Math.min((this.w - 60) / this.plan.w, (this.h - 60) / this.plan.h); }

  // --- where things are

  toMap(x, y) { const c = this.camera; return [(x - this.w / 2) / c.zoom + c.x, (y - this.h / 2) / c.zoom + c.y]; }
  toScreen(x, y) { const c = this.camera; return [(x - c.x) * c.zoom + this.w / 2, (y - c.y) * c.zoom + this.h / 2]; }

  zoomAt(x, y, factor) {
    const [mx, my] = this.toMap(x, y), c = this.camera;
    // code never gets bigger than four times its size
    const over = this.plan.folders.find(f => mx >= f.x && mx < f.x + f.w && my >= f.y && my < f.y + f.h), most = Math.max(4 / (over?.k ?? 1), this.fit * 2);
    c.zoom = Math.max(this.fit * 0.6, factor > 1 ? Math.max(c.zoom, Math.min(most, c.zoom * factor)) : c.zoom * factor);
    c.x = mx - (x - this.w / 2) / c.zoom;
    c.y = my - (y - this.h / 2) / c.zoom;
    this.keep(factor > 1);
    this.draw();
  }

  // never lost: the middle of the screen stays on the map, and zooming in never ends between two boxes
  keep(zoomed) {
    const c = this.camera, { w, h, folders } = this.plan;
    c.x = Math.min(w, Math.max(0, c.x)); c.y = Math.min(h, Math.max(0, c.y));
    if (!zoomed) return;
    // the closest folder, in there the closest file... down to the code
    for (let list = folders; list?.length;) {
      let best = null;
      for (const box of list) {
        // how far it has to come to be a fifth of the way in, or whole
        const wide = Math.min(this.w * 0.2 / c.zoom, box.w), high = Math.min(this.h * 0.2 / c.zoom, box.h);
        const left = c.x - this.w / 2 / c.zoom, right = c.x + this.w / 2 / c.zoom, top = c.y - this.h / 2 / c.zoom, bottom = c.y + this.h / 2 / c.zoom;
        const x = Math.max(0, box.x + wide - right) + Math.min(0, box.x + box.w - wide - left), y = Math.max(0, box.y + high - bottom) + Math.min(0, box.y + box.h - high - top);
        const far = Math.hypot(x, y), middle = Math.hypot(Math.max(box.x - c.x, 0, c.x - box.x - box.w), Math.max(box.y - c.y, 0, c.y - box.y - box.h));
        if (!best || far < best.far || (far === best.far && middle < best.middle)) best = { far, middle, x, y, box };
      }
      c.x += best.x; c.y += best.y;
      list = best.box.children;
    }
  }

  // how big the code in it is on screen: 1 is 100%
  scale(box) { return this.camera.zoom * box.k; }

  // is it big enough on screen to show what's inside?
  roomy(box) {
    // open already? Then it closes a bit later than it opened, so it never flickers
    const zoom = this.camera.zoom * (box.open > 0.5 ? 1.18 : 1);
    if (box.kind === 'folder') return zoom / this.fit > 1.5;
    if (box.kind === 'tile') return FONT * zoom * box.k > READABLE;
    return box.opens ? zoom > box.opens : true;
  }

  // 0: closed, only a name. 1: open, you see what's inside. In between only while it switches
  openness(box) { return box.open ?? (this.roomy(box) ? 1 : 0); }

  // one step of the switching, for every box you could see
  switching(box, now) {
    const goal = this.roomy(box) ? 1 : 0;
    const step = box.seen === this.frame - 1 ? Math.min(1, (now - this.last) / FADE) : 1; // just appeared: no fade
    const open = box.open ?? goal;
    box.open = goal > open ? Math.min(goal, open + step) : Math.max(goal, open - step);
    box.seen = this.frame;
    if (box.open !== goal) this.draw();
    if (box.children && box.open > 0) for (const child of box.children) this.switching(child, now);
  }

  // the deepest thing under the mouse, and the name in the code if there is one
  hit(x, y) {
    if (!this.plan) return {};
    const chip = this.chips.find(c => x >= c.x && x < c.x + c.w && y >= c.y && y < c.y + c.h);
    if (chip) return { chip, box: null };
    const [mx, my] = this.toMap(x, y);
    const inside = b => mx >= b.x && mx < b.x + b.w && my >= b.y && my < b.y + b.h;
    let box = this.plan.folders.find(inside);
    while (box?.children && this.openness(box) > 0.5) {
      const next = box.children.find(inside);
      if (!next) break;
      box = next;
    }
    while (box?.kind === 'block') box = box.parent;
    let link = null, member = null, removed = null;
    // arrows are behind the code and behind closed boxes
    const covered = box && (box.tile || this.openness(box) <= 0.5);
    const arrow = covered ? null : this.arrowAt(x, y);
    if (box?.tile && this.openness(box) > 0.5) {
      const line = Math.floor(((my - box.y) / box.k - PAD * 0.7) / LINE), column = ((mx - box.x) / box.k - PAD) / this.charWidth;
      if (column < 0) removed = box.tile.removed.find(r => Math.min(r[0], box.tile.code.length - 1) === line) ?? null;
      link = box.tile.links.find(l => l[0] === line && column >= l[1] && column < l[2]) ?? null;
      if (link && !this.map.tiles[link[3]].box) link = null;
      for (const m of box.members) if (inside(m) && (!member || m.w * m.h < member.w * member.h)) member = m;
    }
    return { box, link, member, removed, arrow };
  }

  // the arrow under the mouse, closest first
  arrowAt(x, y) {
    let best = null, near = 7;
    for (const { points: [p, a, b, q], from, to } of this.drawn) {
      for (let i = 0; i <= 40; i++) {
        const t = i / 40, s = 1 - t;
        const at = k => s ** 3 * p[k] + 3 * s * s * t * a[k] + 3 * s * t * t * b[k] + t ** 3 * q[k];
        const far = Math.hypot(at(0) - x, at(1) - y);
        if (far < near) { near = far; best = { from, to }; }
      }
    }
    return best;
  }

  sameArrow(a, b) {
    const same = (a, b) => a === b || (a.kind === 'spot' && b.kind === 'spot' && a.parent === b.parent && a.y === b.y);
    return !!a && !!b && same(a.from, b.from) && same(a.to, b.to);
  }

  // --- moving

  // how to look at a box so it can be read
  aim(box) {
    const camera = this.aimAt(box, this.w, this.h - this.below);
    return { ...camera, y: camera.y + this.below / 2 / camera.zoom };
  }

  aimAt(box, w, h) {
    if (!box) return { x: this.plan.w / 2, y: this.plan.h / 2, zoom: this.fit };
    if (box.member) { // the whole type, so you see who uses it
      const type = box.parent.parent.kind === 'block' ? box.parent.parent.parent : box.parent;
      return this.readable(type, 0.8, 1.15, w, h);
    }
    if (box.tile) return this.readable(box, 0.8, 1.25, w, h);
    // a small folder has empty space around its files: look at the files
    const left = Math.min(...box.children.map(c => c.x)), right = Math.max(...box.children.map(c => c.x + c.w));
    const bottom = Math.max(...box.children.map(c => c.y + c.h)), edge = (box.kind === 'folder' ? 60 : 20) * box.k;
    const wide = right - left + edge * 2, high = bottom - box.y + edge;
    let zoom = Math.min((w - 60) / wide, (h - 60) / high, 1.25 / box.k);
    if (box.kind === 'folder') zoom = Math.max(zoom, this.fit * 1.7);
    return { x: (left + right) / 2, y: box.y + high / 2, zoom };
  }

  // big enough to read. Doesn't fit? Then its top left corner
  readable(box, least, most, w, h) {
    const zoom = Math.min(most / box.k, Math.max(least / box.k, Math.min((w - 80) / box.w, (h - 80) / box.h)));
    const wide = box.w * zoom > w - 80, high = box.h * zoom > h - 80;
    return { zoom, x: wide ? box.x + (w / 2 - 40) / zoom : box.x + box.w / 2, y: high ? box.y + (h / 2 - 40) / zoom : box.y + box.h / 2 };
  }

  // so that all of these are on screen
  aimAll(boxes) {
    const aim = this.around(boxes);
    // that far out you only see files, so then those have to fit
    const files = boxes.map(box => { while (box.parent && box.kind !== 'file') box = box.parent; return box; });
    return aim.zoom * Math.min(...boxes.map(b => b.k)) < 0.4 ? this.around(files) : aim;
  }

  around(boxes) {
    const left = Math.min(...boxes.map(b => b.x)), right = Math.max(...boxes.map(b => b.x + b.w));
    const top = Math.min(...boxes.map(b => b.y)), bottom = Math.max(...boxes.map(b => b.y + b.h));
    const zoom = Math.min((this.w - 80) / (right - left), (this.h - 80) / (bottom - top), 1.25 / Math.max(...boxes.map(b => b.k)));
    return { x: (left + right) / 2, y: (top + bottom) / 2, zoom };
  }

  // out, across and in again, so you see where you're going (van Wijk's smooth zoom)
  fly(to, done) {
    cancelAnimationFrame(this.flight);
    const from = { ...this.camera };
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { this.camera = to; this.draw(); done?.(); return; }
    const w0 = this.w / from.zoom, w1 = this.w / to.zoom;
    const dx = to.x - from.x, dy = to.y - from.y, d = Math.hypot(dx, dy), rho = 1.3;
    let path, length;
    if (d < 1e-3 * w0) {
      length = Math.abs(Math.log(w1 / w0)) / rho;
      path = s => [0, w0 * Math.exp((w1 < w0 ? -1 : 1) * rho * s)];
    } else {
      const b = (w, sign) => (w1 * w1 - w0 * w0 + sign * rho ** 4 * d * d) / (2 * w * rho * rho * d);
      const r = b => Math.log(Math.sqrt(b * b + 1) - b);
      const r0 = r(b(w0, 1)), r1 = r(b(w1, -1));
      length = (r1 - r0) / rho;
      path = s => {
        const u = w0 / (rho * rho) * (Math.cosh(r0) * Math.tanh(rho * s + r0) - Math.sinh(r0));
        return [u / d, w0 * Math.cosh(r0) / Math.cosh(rho * s + r0)];
      };
    }
    const time = Math.min(480, 160 + length * 110), start = performance.now();
    const step = now => {
      const t = Math.min(1, Math.max(0, (now - start) / time)), eased = 1 - (1 - t) ** 3;
      if (t === 1) this.camera = { ...to };
      else {
        const [u, w] = path(eased * length);
        this.camera = { x: from.x + dx * u, y: from.y + dy * u, zoom: this.w / w };
      }
      this.paint();
      if (t < 1) this.flight = requestAnimationFrame(step); else done?.();
    };
    this.flight = requestAnimationFrame(step);
  }

  stop() { cancelAnimationFrame(this.flight); }

  // --- drawing. Only when something changed

  draw() {
    if (this.waiting) return;
    this.waiting = requestAnimationFrame(() => { this.waiting = 0; this.paint(); });
  }

  paint() {
    const { g } = this;
    g.setTransform(this.ratio, 0, 0, this.ratio, 0, 0);
    g.globalAlpha = 1;
    g.fillStyle = '#0E0E0E';
    g.fillRect(0, 0, this.w, this.h);
    if (!this.plan) return;
    const now = performance.now();
    this.frame++;
    for (const folder of this.plan.folders) this.switching(folder, now);
    this.last = now;
    // boxes first, then arrows, then what covers them: arrows never cross text
    this.cover = [];
    this.top = []; // and these are over everything
    this.drawn = [];
    this.chips = [];
    for (const folder of this.plan.folders) this.drawBox(folder, 1);
    this.drawArrows();
    for (const draw of this.cover) draw();
    for (const draw of this.top) draw();
    this.drawChips();
    this.nameHovered();
    g.globalAlpha = 1;
  }

  rect(box) { const [x, y] = this.toScreen(box.x, box.y), z = this.camera.zoom; return [x, y, box.w * z, box.h * z]; }

  drawBox(box, alpha) {
    const [x, y, w, h] = this.rect(box);
    if (x > this.w || y > this.h || x + w < 0 || y + h < 0 || alpha < 0.01) return;
    if (box.tile) { this.cover.push(() => this.drawTile(box, x, y, w, h, alpha)); return; }

    const open = this.openness(box);
    this.shape(box, x, y, w, h, alpha);
    if (open < 1) this.cover.push(() => {
      this.shape(box, x, y, w, h, alpha * (1 - open));
      // nothing we asked about is in here: it steps back
      const aside = this.quiet && this.spread.size && !this.spread.has(box);
      this.face(box, x, y, w, h, alpha * (1 - open) * (aside ? ASIDE : 1), open);
    });
    if (open <= 0) return;

    // its name on top
    const { g } = this, strip = box.header * this.camera.zoom, scale = this.scale(box);
    const size = box.kind === 'block' ? 12 * scale : Math.max(Math.min(22, strip * 0.5), strip >= 8.5 ? 8 : 0);
    if (size >= (box.kind === 'folder' ? 11 : 6)) {
      g.globalAlpha = alpha * open;
      g.fillStyle = SECTION[box.section] ?? '#E7E7E7';
      g.font = `600 ${size}px ${box.kind === 'folder' || box.kind === 'file' ? UI : CODE}`;
      g.textBaseline = 'middle'; g.textAlign = 'left';
      // a small folder has empty space around its files: the name goes right above them
      const left = box.kind === 'folder' ? this.toScreen(Math.min(...box.children.map(c => c.x)), 0)[0] : x + (box.kind === 'file' ? 26 : 16) * scale;
      g.fillText(box.section ?? box.name, left, y + strip / 2, w);
      if (box.section) {
        const after = left + g.measureText(box.section + ' ').width;
        g.font = `400 ${size}px ${CODE}`; g.fillStyle = '#8C8C8C';
        g.fillText(box.name, after, y + strip / 2);
      }
      if (box.note && size >= 11) {
        const after = left + g.measureText(box.name).width + 14;
        g.font = `${Math.min(13, size * 0.8)}px ${UI}`;
        g.fillStyle = '#8C8C8C';
        if (after + g.measureText(box.note).width < x + w - 12) g.fillText(box.note, after, y + strip / 2 + 1);
      }
    }
    // too small to read in there: on top of the box, always the same size
    if (box.kind === 'folder' && size < 11 && w > 40) this.top.push(() => {
      g.globalAlpha = alpha * open * (this.quiet && this.spread.size && !this.spread.has(box) ? ASIDE : 1);
      g.fillStyle = '#BDBDBD'; g.font = `600 12.5px ${UI}`; g.textAlign = 'left'; g.textBaseline = 'middle';
      g.fillText(box.name, x + 1, y - 10, w);
    });
    for (const child of box.children) this.drawBox(child, alpha * open);
  }

  shape(box, x, y, w, h, alpha) {
    const { g } = this, chosen = box === this.selected, over = box === this.hover?.box;
    const round = Math.min(8, 10 * Math.max(this.scale(box), 0.25), h / 3);
    g.globalAlpha = alpha;
    g.beginPath();
    g.roundRect(x, y, w, h, round);
    g.fillStyle = FILL[box.section ?? box.kind];
    g.fill();
    const holds = this.quiet && this.spread.has(box) && box.kind !== 'folder';
    g.strokeStyle = chosen ? '#F0F0F0' : box.fresh ? FRESH : over || holds ? '#8C8C8C' : '#303030';
    g.globalAlpha = alpha * (box.fresh && !chosen ? 0.6 : 1);
    g.lineWidth = chosen ? 2 : 1;
    if (box.kind !== 'block') g.stroke();
  }

  // a closed box: what it's called and what it's for
  face(box, x, y, w, h, alpha, open = 0) {
    const { g } = this, code = box.kind === 'type' || box.kind === 'block';
    const room = w - 20;
    if (room < 16) return;
    g.globalAlpha = alpha;
    g.textAlign = 'center'; g.textBaseline = 'middle';
    let size = { folder: 21, file: 15, type: 13, block: 12 }[box.kind];
    const font = s => `600 ${s}px ${code ? CODE : UI}`;
    g.font = font(size);
    let { name } = box;
    // tokio/runtime: the package small, on top
    const lead = box.kind === 'folder' && name.includes('/') ? name.slice(0, name.lastIndexOf('/')) : '';
    if (lead) name = name.slice(lead.length + 1);
    let wide = g.measureText(name).width;
    // no room for its folder
    if (size * room / wide < 9 && name.includes('/')) { name = name.split('/').pop(); wide = g.measureText(name).width; }
    if (wide > room) size *= room / wide;
    if (size < 7.5 || size > h) return;

    const lines = [];
    if (box.kind === 'type') {
      if (h > 44 && w > 96) lines.push(...['members', 'functions'].map(section => {
        const n = box.children.filter(b => b.section === section).flatMap(b => b.children)
          .reduce((sum, b) => sum + (section === 'members' ? b.members.filter(m => m.member.inside == null).length : 1), 0);
        return n && `${n} ${n === 1 ? section.slice(0, -1) : section}`;
      }).filter(Boolean));
    } else if (box.note) {
      g.font = `12.5px ${UI}`;
      let line = '';
      for (const word of box.note.split(' ')) {
        if (g.measureText(line + ' ' + word).width > Math.min(room, 260) && line) { lines.push(line); line = word; }
        else line = line ? line + ' ' + word : word;
      }
      lines.push(line);
      if (size * 1.4 + lines.length * 17 + (lead ? 14 : 0) > h - 12) lines.length = 0;
      lines.forEach((l, i) => { if (g.measureText(l).width > room) { while (l && g.measureText(l + '…').width > room) l = l.slice(0, -1); lines[i] = l + '…'; } });
    }
    box.told = lines.length > 0 && !lines.some(l => l.endsWith('…'));
    // and what's in it: its types, then its functions
    const names = [];
    if (box.kind === 'file' && w > 130 && h > 96) {
      const all = box.children.filter(c => c.kind === 'type' || c.tile?.kind === 'fn' || (c.tile && TYPES.has(c.tile.kind))).sort((a, b) => (b.kind === 'type') - (a.kind === 'type') || b.w * b.h - a.w * a.h);
      const most = Math.min(7, Math.floor((h - 50 - lines.length * 17) / 16));
      if (all.length && most > 0) names.push(...all.slice(0, all.length > most ? most - 1 : most).map(c => [c.name, COLORS[c.kind === 'type' ? 5 : kindColor(c.tile.kind)]]));
      if (all.length > names.length && names.length) names.push([`${all.length - names.length} more`, '#8A8A8A']);
    }
    const high = lines.length * 17 + (names.length ? names.length * 16 + 8 : 0);
    // how much of what's lit is in here
    const inside = this.spread.get(box);
    if (inside) {
      g.font = `600 11.5px ${UI}`;
      const wide = g.measureText(inside).width + 13;
      if (wide + 12 < w && h > 30) this.top.push(() => { // on its corner, so it never covers the name
        g.globalAlpha = alpha; g.font = `600 11.5px ${UI}`; g.textAlign = 'center'; g.textBaseline = 'middle';
        g.fillStyle = '#E7E7E7'; g.beginPath(); g.roundRect(x + w - wide + 5, y - 7, wide, 18, 9); g.fill();
        g.fillStyle = '#0E0E0E'; g.fillText(inside, x + w + 5 - wide / 2, y + 2.5);
      });
    }
    let top = y + h / 2 - high / 2;
    if (lead && h > 34) {
      top += 6;
      g.font = `500 11px ${UI}`; g.fillStyle = '#9B9B9B'; g.globalAlpha = alpha * (1 - open);
      g.fillText(lead, x + w / 2, top - size / 2 - 9, room); g.globalAlpha = alpha;
    }
    g.font = font(size); g.fillStyle = SECTION[box.section] ?? (code ? COLORS[5] : '#F0F0F0');
    // while it opens, the name slides to where it will be
    const goal = box.kind === 'folder' ? y - 10 : y + box.header * this.camera.zoom / 2, half = Math.min(wide, room) / 2;
    g.fillText(name, x + w / 2 + (x + half + 6 - x - w / 2) * open, top + (goal - top) * open);
    g.font = `12.5px ${UI}`; g.fillStyle = '#9B9B9B';
    top += size / 2 + 14;
    for (const line of lines) {
      if (code) g.fillStyle = SECTION[line.includes('member') ? 'members' : 'functions'];
      g.fillText(line, x + w / 2, top); top += 17;
    }
    top += 8;
    for (const [name, color] of names) {
      g.font = `11.5px ${CODE}`; g.fillStyle = color;
      g.fillText(name, x + w / 2, top, room); top += 16;
    }
  }

  drawTile(box, x, y, w, h, alpha) {
    const { g } = this, zoom = this.scale(box), tile = box.tile, open = this.openness(box);
    const step = this.lit.get(tile.id), chosen = box === this.selected, over = box === this.hover?.box;
    // looking at one thing from far away: the rest steps back
    if (this.lit.size > 1 && step === undefined) alpha *= this.quiet ? ASIDE : ASIDE + (1 - ASIDE) * open;

    g.globalAlpha = alpha;
    g.fillStyle = FILL.tile;
    g.beginPath(); g.roundRect(x, y, w, h, Math.min(6, 6 * zoom + 1, h / 3)); g.fill();
    const border = chosen ? '#F0F0F0' : step !== undefined ? this.side.get(tile.id) : box.fresh ? FRESH : over ? '#696969' : null;
    if (border) { g.strokeStyle = border; g.lineWidth = chosen ? 2 : 1.25; g.stroke(); }

    const color = COLORS[kindColor(tile.kind)];
    if (open < 1 && this.nameMembers(box, x, y, w, h, alpha * (1 - open))) { /* that said it all */ }
    else if (open < 1 && this.summary(box, x, y, w, h, alpha * (1 - open), color)) { /* and here too */ }
    else if (open < 1) { // only its name
      const size = Math.min(13, h * 0.75, (w - 6) / (tile.name.length * 0.61));
      if (size >= 7) {
        g.globalAlpha = alpha * (1 - open);
        g.font = `500 ${size}px ${CODE}`; g.fillStyle = color;
        g.textAlign = 'center'; g.textBaseline = 'middle';
        g.fillText(tile.name, x + w / 2, y + h / 2);
      } else if (h > 2) {
        g.globalAlpha = alpha * 0.45; g.fillStyle = color;
        g.fillRect(x + w * 0.15, y + h / 2 - 0.5, w * 0.7, 1);
      }
    }
    if (open <= 0) return;

    g.globalAlpha = alpha * open;
    g.save();
    g.beginPath(); g.rect(x, y, w, h); g.clip();
    g.textAlign = 'left'; g.textBaseline = 'middle';
    g.font = `${FONT * zoom}px ${CODE}`;
    const line = LINE * zoom, char = this.charWidth * zoom, left = x + PAD * zoom, top = y + PAD * 0.7 * zoom;
    const first = Math.max(0, Math.floor(-top / line)), last = Math.min(tile.code.length, Math.ceil((this.h - top) / line));
    const parts = colorize(tile, this.map.tiles);
    g.fillStyle = FRESH;
    for (const n of tile.changed) if (n >= first && n < last) {
      g.globalAlpha = alpha * open * 0.09; g.fillRect(x, top + n * line, w, line);
      g.globalAlpha = alpha * open; g.fillRect(x, top + n * line, 3 * zoom, line);
    }
    // a red edge where lines were taken away. Rest on it to read them
    g.fillStyle = GONE;
    for (const [n] of tile.removed) { g.globalAlpha = alpha * open; g.fillRect(x, top + n * line - 2.5 * zoom, 9 * zoom, 5 * zoom); }
    const found = this.found.get(tile.id) ?? [];
    g.fillStyle = '#FFFFFF';
    for (const [n, column, long] of found) if (n >= first && n < last) {
      g.globalAlpha = alpha * open * 0.22; g.beginPath(); g.roundRect(left + column * char - 2 * zoom, top + n * line + line * 0.06, long * char + 4 * zoom, line * 0.88, 3 * zoom); g.fill();
    }
    if (chosen && this.target != null) {
      g.globalAlpha = 0.1; g.fillStyle = '#FFFFFF'; g.fillRect(x, top + this.target * line, w, line); g.globalAlpha = alpha * open;
    }
    for (const m of box.members) this.drawMember(m, alpha * open);
    g.globalAlpha = alpha * open;
    for (let n = first; n < last; n++) {
      const middle = top + (n + 0.5) * line;
      for (const [column, text, color, link] of parts[n]) {
        if (link && this.marked(link[3], link[6])) {
          const changes = link[7] === CHANGE || link[7] === MAY;
          g.fillStyle = changes ? IN : COLORS[color]; g.globalAlpha = alpha * open * (changes ? 0.42 : 0.24);
          g.beginPath(); g.roundRect(left + column * char - 2 * zoom, middle - line * 0.44, text.length * char + 4 * zoom, line * 0.88, 3 * zoom); g.fill();
          g.globalAlpha = alpha * open;
        }
        g.fillStyle = COLORS[color];
        g.fillText(text, left + column * char, middle);
        if (link && over && link === this.hover.link) g.fillRect(left + column * char, middle + line * 0.36, text.length * char, Math.max(1, zoom));
      }
    }
    g.restore();
  }

  marked(tile, member) { const m = this.marks; return m && m.tile === tile && m.member === (member ?? null); }

  // a member in the code: a row with how often it's used and a dot, where its arrows end
  drawMember(box, alpha) {
    const { g } = this, zoom = this.scale(box), [x, y, w, h] = this.rect(box), { member } = box;
    const chosen = box === this.selected, over = this.marked(box.parent.tile.id, box.number), color = COLORS[memberColor(member)];
    if (y > this.h || y + h < 0) return;
    g.fillStyle = color;
    g.globalAlpha = alpha * (chosen ? 0.26 : over ? 0.18 : member.inside == null ? 0.075 : 0.05);
    const gap = Math.max(0.5, zoom);
    g.beginPath(); g.roundRect(x + (box.row ? 4 * zoom : 0), y + gap / 2, w - (box.row ? 8 * zoom : 0), h - gap, 4 * zoom); g.fill();
    if (!box.row) return;
    const uses = this.uses(box), middle = y + LINE * zoom / 2, right = x + w;
    if (!uses && !member.at) return; // no name: we can't tell
    g.globalAlpha = alpha * (uses ? 1 : 0.35);
    // full: something changes it. A ring: it stays the way it was made
    const still = member.kind === 'field' && !this.changes(box);
    g.beginPath(); g.arc(right - 13 * zoom, middle, (still ? 2.9 : 3.4) * zoom, 0, 7);
    if (still) { g.strokeStyle = color; g.lineWidth = 1.1 * zoom; g.stroke(); } else g.fill();
    g.globalAlpha = alpha * 0.75;
    const font = g.font;
    g.font = `${11 * zoom}px ${CODE}`; g.textAlign = 'right';
    g.fillText(uses, right - 21 * zoom, middle);
    g.font = font; g.textAlign = 'left';
  }

  // too far away for code, close enough for a list: the type's name, then its members.
  // As many columns as make the text biggest
  nameMembers(box, x, y, w, h, alpha) {
    const list = box.members.filter(m => m.member.inside == null).map(m => m.member);
    if (!list.length) return false;
    const { g } = this, left = x + Math.min(12, w * 0.06), room = x + w - 4 - left;
    const longest = Math.max(...list.map(m => m.name.length));
    let best = { size: 0 };
    for (let columns = 1; columns <= 4; columns++) {
      const rows = Math.ceil(list.length / columns), row = (h - 4) / (rows + 1), wide = room / columns;
      const size = Math.min(12, row * 0.8, wide / ((longest + 1.5) * 0.61));
      if (size > best.size + 0.4) best = { size, rows, row, wide };
    }
    const { size, rows, row, wide } = best;
    if (size < 7) return false;
    g.globalAlpha = alpha; g.textBaseline = 'middle'; g.textAlign = 'left';
    g.font = `600 ${size}px ${CODE}`; g.fillStyle = COLORS[kindColor(box.tile.kind)];
    g.fillText(box.name, left, y + 2 + row / 2, w - 10);
    g.font = `400 ${size}px ${CODE}`;
    list.forEach((member, i) => {
      const middle = y + 2 + (i % rows + 1.5) * row, start = left + 6 + Math.floor(i / rows) * wide;
      const name = member.name + (member.ty ? ': ' : ''), after = start + name.length * size * 0.6;
      const fits = Math.floor((start + wide - 10 - after) / (size * 0.6));
      const type = member.ty && fits > 3;
      g.fillStyle = COLORS[memberColor(member)]; g.fillText(type ? name : member.name, start, middle);
      if (type) { g.fillStyle = '#8A8A8A'; g.fillText(member.ty.length > fits ? member.ty.slice(0, fits - 1) + '…' : member.ty, after, middle); }
    });
    return true;
  }

  // too far away for code: what it's called, what it takes, what it's for and what it calls.
  // Under that the shape of the code, so you recognize it when you come closer
  summary(box, x, y, w, h, alpha, color) {
    if (w < 84 || h < 34) return false;
    const { g } = this, { tile } = box, zoom = this.scale(box), left = x + 8, room = w - 16;
    const about = this.about(tile), size = 11.5, high = 16;
    g.textAlign = 'left'; g.textBaseline = 'middle';
    const name = Math.min(13, room / (tile.name.length * 0.61));
    if (name < 7) return false;
    // the name stays on screen while you see any of it
    const top = Math.min(Math.max(y, 4), y + h - 34);
    g.globalAlpha = alpha; g.font = `600 ${name}px ${CODE}`; g.fillStyle = color;
    g.fillText(tile.name, left, top + 14);
    if (tile.takes === '&mut self') { g.fillStyle = IN; const at = left + g.measureText(tile.name).width + 9; if (at < x + w - 8) { g.beginPath(); g.arc(at, top + 14, 3, 0, 7); g.fill(); } }
    let at = top + 31;
    const wrap = (text, font, most, joint = ' ') => {
      g.font = font;
      const lines = [];
      let line = '';
      for (const word of text.split(joint)) {
        const next = line ? line + joint + word : word;
        if (line && g.measureText(next).width > room) { lines.push(line); line = word; } else line = next;
      }
      lines.push(line);
      if (lines.length > most) { lines.length = most; lines[most - 1] += ' …'; }
      return lines;
    };
    // with types if there's room for them, or only the names
    g.font = `${size}px ${CODE}`;
    const full = about.args.join(', ') + about.gives, brief = about.args.map(a => (a.includes(': &mut ') ? '&mut ' : '') + a.split(':')[0]).join(', ') + about.gives;
    const takes = about.args.some(a => g.measureText(a).width > room) || g.measureText(full).width > room * 2 ? brief : full;
    const parts = [[takes, `${size}px ${CODE}`, '#A9A9A9', 3, ', '], [about.says, `12px ${UI}`, '#C4C4C4', 3, ' '], [about.calls, `${size}px ${CODE}`, COLORS[4], 4, ', ']];
    for (const [text, font, color, most, joint] of parts) {
      if (!text) continue;
      const lines = wrap(text, font, most, joint);
      if (at + lines.length * high > y + h - 2) continue;
      g.fillStyle = color;
      for (const line of lines) {
        let text = line;
        while (text.length > 4 && g.measureText(text).width > room) text = text.slice(0, -4) + '…';
        g.fillText(text, left, at); at += high;
      }
      at += 3;
    }
    const line = LINE * zoom, char = this.charWidth * zoom;
    if (line < 2) return true;
    g.fillStyle = '#FFFFFF'; g.globalAlpha = alpha * 0.085;
    const start = y + PAD * 0.7 * zoom;
    for (let n = Math.max(0, Math.ceil((at - start) / line)); n < about.shape.length; n++) {
      const [indent, long] = about.shape[n], row = start + n * line;
      if (row > this.h) break;
      if (long > 2) g.fillRect(x + PAD * zoom + indent * char, row + line * 0.25, Math.min(long * char, w), Math.max(1, line * 0.5));
    }
    return true;
  }

  // that takes a while to work out, so only once
  about(tile) {
    if (tile.about) return tile.about;
    const names = [...new Set(tile.links.filter(l => l[5] && l[3] !== tile.id).map(l => this.map.tiles[l[3]].name))];
    const says = sentence(tile);
    return tile.about = {
      args: tile.kind === 'fn' ? argsOf(tile.signature) : [], gives: tile.gives ? ` → ${tile.gives}` : '',
      says: says.startsWith('→') ? '' : says, calls: names.join(', '),
      shape: tile.code.map(line => [line.length - line.trimStart().length, line.trim().length]),
    };
  }

  // --- arrows

  // an arrow that leaves the screen: the name of what's there, at the edge. Click it to go there.
  // Several from one file are one name
  leaving(lines) {
    const off = box => { const [x, y, w, h] = this.rect(box); return x > this.w - 6 || y > this.h - this.below - 6 || x + w < 6 || y + h < 6; };
    const groups = new Map(), stays = [];
    for (const line of lines) {
      const a = this.visible(line.from), b = this.visible(line.to), [gone, here] = [off(a), off(b)];
      if (gone === here) { if (!gone) stays.push(line); continue; } // both far away: nothing to see
      const [far, near] = gone ? [line.from, b] : [line.to, a];
      const owner = far.kind === 'spot' || far.kind === 'member' ? far.parent : far, file = fileOf(owner), key = `${file.x},${file.y},${line.out}`;
      if (!groups.has(key)) groups.set(key, { file, out: line.out, away: gone, list: [] });
      groups.get(key).list.push({ far, owner, near, line });
    }
    const sides = { left: [], right: [], top: [], bottom: [] };
    for (const group of groups.values()) {
      const one = new Set(group.list.map(l => l.owner)).size <= 1;
      const chips = one || groups.size + group.list.length <= 7 ? group.list : [{ ...group.list[0], owner: group.file, many: new Set(group.list.map(l => l.owner)).size }];
      for (const { owner, near, line, many } of chips) {
        const [nx, ny, nw, nh] = this.port(near), [ox, oy, ow, oh] = this.rect(owner);
        const cx = Math.min(this.w, Math.max(0, nx + nw / 2)), cy = Math.min(this.h - this.below, Math.max(0, ny + nh / 2)), dx = ox + ow / 2 - cx, dy = oy + oh / 2 - cy;
        const tx = dx > 0 ? (this.w - cx) / dx : dx < 0 ? -cx / dx : Infinity, ty = dy > 0 ? (this.h - this.below - cy) / dy : dy < 0 ? -cy / dy : Infinity;
        const side = tx < ty ? (dx > 0 ? 'right' : 'left') : dy > 0 ? 'bottom' : 'top';
        const text = many ? `${owner.name}  ${many}` : owner.tile?.owner && owner.tile.owner !== owner.name ? `${owner.tile.owner}::${owner.name}` : owner.name;
        const old = sides[side].find(c => c.box === owner && c.out === line.out);
        if (old) { old.lines.push({ near, line }); continue; }
        sides[side].push({ box: owner, text, out: line.out, away: group.away, at: side === 'left' || side === 'right' ? cy + dy * tx : cx + dx * ty, lines: [{ near, line }], kind: owner.tile?.kind });
      }
    }
    const { g } = this;
    g.font = `500 11.5px ${CODE}`;
    for (const [side, list] of Object.entries(sides)) {
      const flat = side === 'top' || side === 'bottom', most = flat ? 5 : 8;
      list.sort((a, b) => b.lines.length - a.lines.length);
      if (list.length > most) { const more = list.splice(most - 1); list.push({ ...more[0], box: null, text: `${more.length} more`, kind: null, lines: [], at: more[0].at }); }
      list.sort((a, b) => a.at - b.at);
      for (const chip of list) { chip.w = Math.min(230, g.measureText(chip.text).width + 18); chip.h = 21; }
      // next to each other, as close as they can be to where the arrow would leave
      const end = flat ? this.w - 8 : this.h - this.below - 8, long = c => (flat ? c.w : c.h) + 5;
      let from = 8;
      for (const chip of list) { chip.from = Math.max(from, chip.at - long(chip) / 2); from = chip.from + long(chip); }
      for (let i = list.length - 1, to = end; i >= 0; i--) { list[i].from = Math.max(8, Math.min(list[i].from, to - long(list[i]))); to = list[i].from; }
      for (const chip of list) {
        chip.x = flat ? chip.from : side === 'left' ? 8 : this.w - chip.w - 8;
        chip.y = flat ? side === 'top' ? 8 : this.h - this.below - chip.h - 8 : chip.from;
        this.chips.push(chip);
      }
    }
    return stays;
  }

  drawChips() {
    const { g } = this;
    for (const chip of this.chips) {
      const { x, y, w, h, out } = chip, over = this.hover?.chip && this.hover.chip.box === chip.box && this.hover.chip.out === out;
      g.globalAlpha = 1; g.fillStyle = over ? '#2B2B2B' : '#191919'; g.strokeStyle = out ? OUT : IN; g.lineWidth = over ? 1.75 : 1;
      g.beginPath(); g.roundRect(x, y, w, h, 6); g.fill(); g.stroke();
      g.font = `500 11.5px ${CODE}`; g.textAlign = 'left'; g.textBaseline = 'middle';
      g.fillStyle = chip.kind ? COLORS[kindColor(chip.kind)] : '#DBDBDB';
      g.fillText(chip.text, x + 9, y + h / 2 + 0.5, w - 16);
    }
  }

  // a folder with no room for what it's for
  tell(box) {
    const { g } = this, [x, y, w, h] = this.rect(box), lines = [''];
    g.globalAlpha = 1; g.font = `12.5px ${UI}`; g.textAlign = 'left'; g.textBaseline = 'middle';
    for (const word of box.note.split(' ')) {
      const next = lines.at(-1) ? lines.at(-1) + ' ' + word : word;
      if (g.measureText(next).width > 300) lines.push(word); else lines[lines.length - 1] = next;
    }
    const wide = Math.max(...lines.map(l => g.measureText(l).width)) + 20, high = lines.length * 17 + 12;
    const left = Math.max(4, Math.min(this.w - wide - 4, x + w / 2 - wide / 2)), top = y + h + high + 10 < this.h ? y + h + 6 : y - high - 6;
    g.fillStyle = '#2B2B2B'; g.beginPath(); g.roundRect(left, top, wide, high, 7); g.fill();
    g.fillStyle = '#DBDBDB'; lines.forEach((l, i) => g.fillText(l, left + 10, top + 15 + i * 17));
  }

  // a box too small for its name: you see it when you point at it
  nameHovered() {
    const { box } = this.hover ?? {}, { g } = this;
    if (!box || box.member || this.openness(box) > 0.5) return;
    if (box.kind === 'folder') { if (box.note && !box.told) this.tell(box); return; }
    const [x, y, w, h] = this.rect(box), name = box.tile?.owner && box.tile.owner !== box.name ? `${box.tile.owner}::${box.name}` : box.name;
    if (w > name.length * 8.5 + 20 && h > 22) return;
    g.globalAlpha = 1; g.font = `600 12.5px ${box.kind === 'file' ? UI : CODE}`; g.textAlign = 'left'; g.textBaseline = 'middle';
    const wide = g.measureText(name).width + 16, left = Math.max(4, Math.min(this.w - wide - 4, x + w / 2 - wide / 2)), top = y > 30 ? y - 27 : y + h + 5;
    g.fillStyle = '#2B2B2B'; g.beginPath(); g.roundRect(left, top, wide, 22, 6); g.fill();
    g.fillStyle = box.tile ? COLORS[kindColor(box.tile.kind)] : box.kind === 'file' ? '#F0F0F0' : COLORS[5];
    g.fillText(name, left + 8, top + 11.5);
  }

  // a tile, or the closed box it's hidden in
  visible(box) {
    let shown = box;
    for (let up = box.parent; up; up = up.parent) if (this.openness(up) < 0.5) shown = up;
    return shown;
  }

  drawArrows() {
    const { g } = this, folders = new Map(this.plan.folders.map(f => [f.name, f]));
    if (this.lines.length) {
      const seen = new Set(), many = this.quiet && this.lines.length > 14;
      const lines = this.quiet ? this.lines : this.leaving(this.lines);
      for (const { near, lines: list, line, x, y, w, h, out, away } of this.chips.flatMap(c => c.lines.map(l => ({ ...c, ...l })))) {
        // it starts at the part you can see
        const [nx, ny, nw, nh] = this.port(near), left = Math.max(0, nx), top = Math.max(0, ny);
        const rect = [left, top, Math.min(this.w, nx + nw) - left, Math.min(this.h, ny + nh) - top], chip = [x, y, w, h];
        const [a, b] = away ? [chip, rect] : [rect, chip];
        this.arrow(line.from, line.to, a, b, out ? OUT : IN, 0.8, 1.5, near.kind === 'spot' || near.kind === 'member', line.dash);
      }
      // solid ones first: if one of several changes something, that's what you see
      for (const { from, to, out, step, dash } of [...lines].sort((a, b) => !!a.dash - !!b.dash)) {
        const a = this.visible(from), b = this.visible(to);
        const key = `${a.x},${a.y},${b.x},${b.y}`;
        if (a === b || seen.has(key)) continue;
        seen.add(key);
        const precise = box => box.kind === 'member' || box.kind === 'spot';
        this.arrow(a, b, this.port(a), this.port(b), out ? OUT : IN, many ? 0.2 : Math.max(0.5, 0.95 - step * 0.12), many ? 1.25 : 1.75, precise(a) || precise(b), dash);
      }
      for (const { from, to, out } of this.trail) {
        const a = this.visible(from), b = this.visible(to);
        if (a !== b) this.arrow(a, b, this.port(a), this.port(b), out ? OUT : IN, 1, 2.25);
      }
      return;
    }
    this.fileArrows();
    const alpha = 1 - this.openness(this.plan.folders[0] ?? { kind: 'folder' });
    if (alpha <= 0) return;
    // too many to follow: point at a folder and only its own stand out
    const crowd = this.plan.arrows.length > 40 && !this.pairs, strong = crowd ? [...this.plan.arrows].sort((a, b) => b.times - a.times)[24].times : 0;
    const about = this.quiet ? null : this.selected?.kind === 'folder' ? this.selected : this.hover?.box?.kind === 'folder' && !this.hover.arrow ? this.hover.box : null;
    for (const { from, to, times } of this.plan.arrows) {
      const a = folders.get(from), b = folders.get(to);
      if (!a || !b) continue;
      if (this.pairs && !this.pairs.some(p => p.from === from && p.to === to)) continue;
      const mine = about && (a === about || b === about), wrong = this.broken.some(r => r.from === from && r.to === to);
      const color = wrong ? GONE : !mine ? '#8C8C8C' : a === about ? OUT : IN;
      this.arrow(a, b, this.rect(a), this.rect(b), color, alpha * (mine || wrong ? 1 : about ? crowd ? 0.06 : 0.2 : !crowd ? 0.62 : times >= strong ? 0.45 : 0.1), Math.min(4, 0.8 + Math.log2(times) * 0.35));
    }
  }

  // inside an open folder: which files use each other. Gone once you see what's in them
  fileArrows() {
    if (this.pairs) return;
    const file = this.hover?.box && !this.hover.arrow ? fileOf(this.hover.box) : null;
    const about = this.selected?.kind === 'file' ? this.selected : file?.kind === 'file' ? file : null;
    for (const { from, to, times } of this.plan.inside) {
      const open = this.openness(from.parent);
      if (open <= 0) continue;
      const mine = about && (from === about || to === about), alpha = open * (mine ? 1 : about ? 0.2 : 0.6);
      this.arrow(from, to, this.rect(from), this.rect(to), !mine ? '#8C8C8C' : from === about ? OUT : IN, alpha, Math.min(3, 0.8 + Math.log2(times) * 0.35));
    }
  }

  // a line of code or a member: arrows touch the edge of its tile, at that height
  port(box) {
    const [x, y, w, h] = this.rect(box);
    if (box.kind !== 'member' && box.kind !== 'spot') return [x, y, w, h];
    const [left, , wide] = this.rect(box.parent);
    return [left, y, wide, Math.min(h, LINE * this.scale(box))];
  }

  // leaves and arrives at the sides that face each other. `level`: only left or right, at half height
  arrow(from, to, [ax, ay, aw, ah], [bx, by, bw, bh], color, alpha, width, level = false, dash = false) {
    const { g } = this;
    const dx = bx + bw / 2 - ax - aw / 2, dy = by + bh / 2 - ay - ah / 2;
    const gapX = Math.max(bx - ax - aw, ax - bx - bw), gapY = Math.max(by - ay - ah, ay - by - bh);
    const slide = (from, size, toward) => Math.min(from + size * 0.88, Math.max(from + size * 0.12, toward));
    let p, q, c1, c2;
    if (level) {
      const [py, qy] = [ay + ah / 2, by + bh / 2];
      if (gapX > 24) {
        const right = dx >= 0 ? 1 : -1;
        p = [right > 0 ? ax + aw : ax, py]; q = [(right > 0 ? bx : bx + bw) - right * 2, qy];
        const far = Math.abs(q[0] - p[0]), bend = Math.min(Math.max(18, far * 0.45), far * 0.6) * right;
        c1 = [p[0] + bend, py]; c2 = [q[0] - bend, qy];
      } else { // above each other: around the right side
        p = [ax + aw, py]; q = [bx + bw + 2, qy];
        const out = Math.max(p[0], q[0]) + Math.min(130, 26 + Math.abs(qy - py) * 0.22);
        c1 = [out, py]; c2 = [out, qy];
      }
    } else if (gapY >= gapX) {
      const down = dy >= 0 ? 1 : -1;
      p = [slide(ax, aw, ax + aw / 2 + dx * 0.3), down > 0 ? ay + ah : ay];
      q = [slide(bx, bw, bx + bw / 2 - dx * 0.3), (down > 0 ? by : by + bh) - down * 2];
      const far = Math.abs(q[1] - p[1]), bend = Math.min(Math.max(18, far * 0.45), far * 0.6) * down;
      c1 = [p[0], p[1] + bend]; c2 = [q[0], q[1] - bend];
    } else {
      const right = dx >= 0 ? 1 : -1;
      p = [right > 0 ? ax + aw : ax, slide(ay, ah, ay + ah / 2 + dy * 0.3)];
      q = [(right > 0 ? bx : bx + bw) - right * 2, slide(by, bh, by + bh / 2 - dy * 0.3)];
      const far = Math.abs(q[0] - p[0]), bend = Math.min(Math.max(18, far * 0.45), far * 0.6) * right;
      c1 = [p[0] + bend, p[1]]; c2 = [q[0] - bend, q[1]];
    }
    const it = { from, to };
    if (this.sameArrow(it, this.chosenArrow)) { color = '#F0F0F0'; alpha = 1; width += 1; }
    else if (this.sameArrow(it, this.hover?.arrow)) { alpha = 1; width += 0.8; }
    this.drawn.push({ points: [p, c1, c2, q], from, to });
    g.globalAlpha = alpha; g.strokeStyle = g.fillStyle = color; g.lineWidth = width;
    const head = 5 + width * 1.6, angle = Math.atan2(q[1] - c2[1], q[0] - c2[0]);
    const base = [q[0] - Math.cos(angle) * head, q[1] - Math.sin(angle) * head];
    if (dash) g.setLineDash([6, 5]);
    g.beginPath(); g.moveTo(...p); g.bezierCurveTo(...c1, ...c2, ...base); g.stroke();
    g.setLineDash([]);
    g.beginPath(); g.moveTo(...q);
    for (const side of [2.65, -2.65]) g.lineTo(q[0] + Math.cos(angle + side) * head * 1.1, q[1] + Math.sin(angle + side) * head * 1.1);
    g.fill();
  }
}
