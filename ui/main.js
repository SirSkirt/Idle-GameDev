// Asks Rust for the current state a few times a second and draws it.
import { html, render } from './vendor/preact-htm.js';
import { call } from './backend.js';
import { App } from './app.js';

const TICK_MS = 250;
const ui = { view: null, sheet: null, toasts: [], fatal: null };
let lastLog = null, toastId = 0, backTrap = false;

const draw = () => render(html`<${App} ui=${ui} game=${game} />`, document.getElementById('app'));

function toast(text, tone = 'info') {
  const id = ++toastId;
  ui.toasts = [...ui.toasts.slice(-2), { id, text, tone }];
  setTimeout(() => { ui.toasts = ui.toasts.filter((t) => t.id !== id); draw(); }, 3500);
}

/** Take a fresh view from Rust. Returns true if the action behind it was allowed. */
function show(view) {
  const newest = view.log.at(-1)?.id ?? 0;
  // Skip what the player just did themselves (ownFrom), and what the away summary already lists.
  if (lastLog !== null && !view.away) view.log.filter((l) => l.id > lastLog && !(l.id > view.ownFrom)).forEach((l) => toast(l.text, l.tone));
  lastLog = newest;
  if (view.error) toast(view.error, 'bad');
  ui.view = view;
  ui.fatal = null;
  draw();
  return !view.error;
}
async function send(command, args) {
  try {
    return show(await call(command, args));
  } catch (e) {
    ui.fatal = String(e?.message ?? e);
    draw();
    return false;
  }
}

/** What the screens can do. Rules live in Rust; this only passes requests along. */
const game = {
  act: (type, args = {}) => send('act', { action: { type, ...args } }),
  /** For actions that start an activity: close the menu so the player sees it happen. */
  async start(type, args) { if (await game.act(type, args)) game.open(null); },
  open(sheet) {
    // Lets Android's back button close a menu instead of the app.
    if (sheet && !backTrap) { history.pushState(null, ''); backTrap = true; }
    ui.sheet = sheet;
    draw();
  },
  dismissAway: () => send('dismiss_away'),
  exportSave: () => call('export_save'),
  async importSave(text) { lastLog = null; if (await send('import_save', { text })) { game.open(null); toast('Save loaded.', 'good'); } },
  async reset() { lastLog = null; if (await send('reset_game')) game.open(null); },
};
addEventListener('popstate', () => { backTrap = false; ui.sheet = null; draw(); });

// Reading a menu stops the clock, unless the character is busy (Rust decides).
const tick = () => send('tick', { paused: !!(ui.sheet || ui.view?.away) });

async function loop() {
  if (!document.hidden) await tick();
  setTimeout(loop, TICK_MS);
}
// Come back to an up-to-date screen without waiting for the next tick.
document.addEventListener('visibilitychange', () => { if (!document.hidden) tick(); });
if (/Android/.test(navigator.userAgent)) document.documentElement.classList.add('android');
loop();
