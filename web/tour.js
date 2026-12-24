import { el } from './panel.js';

// a walk through the code, written by hand in the notes: where to look, and what to know there
export class Tour {
  constructor(root, actions) { this.root = root; this.actions = actions; this.tour = null; }

  start(tour) {
    this.was ??= this.actions.camera();
    this.tour = tour; this.at = 0;
    this.go(0);
  }

  go(by) {
    this.at = Math.min(this.tour.steps.length - 1, Math.max(0, this.at + by));
    this.actions.look(this.tour.steps[this.at].place);
    this.draw();
  }

  // back to where you were before it
  leave() {
    this.actions.over();
    this.tour = null; this.root.hidden = true;
    const { was } = this; this.was = null;
    this.actions.leave(was);
  }

  // stay here: the tour is over, the place isn't
  stop() { this.actions.over(); this.tour = null; this.was = null; this.root.hidden = true; }

  // the notes or the code changed: same tour, new text
  show(map) {
    if (!this.tour) return;
    this.tour = map.tours.find(t => t.name === this.tour.name);
    if (!this.tour) { this.stop(); return; }
    this.at = Math.min(this.at, this.tour.steps.length - 1);
    this.draw();
  }

  draw() {
    const { steps, name } = this.tour, last = this.at === steps.length - 1;
    const next = el('button', { textContent: last ? 'Done' : 'Next', className: 'next', title: last ? 'Stay here' : 'Right arrow', onclick: () => last ? this.stop() : this.go(1) });
    this.root.replaceChildren(
      el('div', {}, el('b', { textContent: name }), el('small', { textContent: `${this.at + 1} of ${steps.length}` }), el('button', { textContent: '×', title: 'Leave, and go back to where you were (Esc)', onclick: () => this.leave() })),
      el('p', { textContent: steps[this.at].text }),
      el('div', {}, el('button', { textContent: 'Back', disabled: !this.at, title: 'Left arrow', onclick: () => this.go(-1) }), next));
    this.root.hidden = false;
  }

  // true: that key was for the tour
  key(e) {
    if (!this.tour || e.altKey) return false;
    if (e.key === 'ArrowRight' || e.key === ' ') { if (this.at < this.tour.steps.length - 1) this.go(1); else this.stop(); }
    else if (e.key === 'ArrowLeft') this.go(-1);
    else if (e.key === 'Escape') this.leave();
    else return false;
    return true;
  }
}
