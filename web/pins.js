import { colorize } from './code.js';
import { el, fullName } from './panel.js';

const MOST = 8;

// functions you keep on screen while you go on: next to the map, always up to date
export class Pins {
  constructor(root, actions) { this.root = root; this.actions = actions; this.keys = []; }

  has(key) { return this.keys.includes(key); }
  toggle(key) {
    this.keys = this.has(key) ? this.keys.filter(k => k !== key) : [key, ...this.keys].slice(0, MOST);
    this.save(); this.show(this.map);
  }
  save() { try { localStorage.setItem('strata pins ' + this.map.name, JSON.stringify(this.keys)); } catch { /* only this page remembers */ } }

  show(map) {
    if (!this.map) try { this.keys = JSON.parse(localStorage.getItem('strata pins ' + map.name)) ?? []; } catch { /* none */ }
    this.map = map;
    // a test can be hidden for a moment: it comes back with its key
    const boxes = this.keys.map(key => this.actions.find(key)).filter(Boolean);
    this.root.hidden = !boxes.length;
    document.body.classList.toggle('pinned', boxes.length > 0);
    this.root.replaceChildren(...boxes.map(({ tile }) => this.card(tile)));
  }

  card(tile) {
    const { go, pin, peek, hidePeek } = this.actions;
    const file = this.map.files[tile.file];
    const code = el('pre');
    colorize(tile, this.map.tiles).forEach((parts, n) => {
      const line = el('span', { className: tile.changed.includes(n) ? 'new' : '' });
      for (const [, text, color, link] of parts) {
        const to = link && this.map.tiles[link[3]];
        const part = el(to?.box ? 'a' : 'span', { className: 'c' + color, textContent: text });
        if (to?.box) {
          part.onclick = () => go(to, link[4], link[6]);
          part.onmouseenter = e => { this.timer = setTimeout(() => peek(to, link[4], e.clientX, e.clientY), 220); };
          part.onmouseleave = () => { clearTimeout(this.timer); hidePeek(); };
        }
        line.append(part);
      }
      code.append(line, '\n');
    });
    return el('section', {},
      el('header', {}, el('button', { className: tile.kind, textContent: fullName(tile), onclick: () => go(tile) }), el('small', { textContent: `${file.folder}/${file.name}` }),
        el('button', { textContent: '×', title: 'Close', onclick: () => pin(tile) })), code);
  }
}
