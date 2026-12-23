// Small shared pieces.
import { html, useLayoutEffect, useRef } from './vendor/preact-htm.js';

export const realTime = (seconds) => {
  const s = Math.max(0, Math.ceil(seconds)), m = Math.floor(s / 60);
  return m ? `${m}m ${String(s % 60).padStart(2, '0')}s` : `${s}s`;
};
export const signed = (n) => (n < 0 ? `−${-n}` : `+${n}`);

const ICONS = {
  gear: 'M12 8.500a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7ZM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
  list: 'M6 4h12v17H6zM9 2.500h6v3H9zM9 11l1.500 1.500L13 10M9 16h6',
  computer: 'M3 4h18v12H3zM9 20h6M12 16v4M7 8l2.500 2L7 12',
  food: 'M7 3v7M4 3v5a3 3 0 0 0 6 0V3M7 11v10M17 3c-3 2-3 8 0 10v8',
  bed: 'M3 6v13M3 16h18v3M21 16v-3a3 3 0 0 0-3-3h-8v6M6.500 10.500h.01',
  phone: 'M5 3h4l2 5-2.500 1.500a11 11 0 0 0 6 6L16 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 5a2 2 0 0 1 2-2Z',
  close: 'M6 6l12 12M18 6 6 18',
};
export const Icon = ({ name }) => html`<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d=${ICONS[name]} /></svg>`;

/** `disabled` can be the reason it's disabled. */
export const Btn = ({ children, kind = '', disabled, onClick }) => html`<button class="btn ${kind}" disabled=${!!disabled} onClick=${onClick}>${children}</button>`;
export const Notice = ({ children, tone = 'info' }) => html`<p class="notice ${tone}">${children}</p>`;

export const Bar = ({ label, value, text, tone = '' }) => html`<div class="bar ${tone}">
  <span>${label}</span><b>${text}</b>
  <div class="track" role="meter" aria-label=${label} aria-valuenow=${Math.round(value)} aria-valuemin="0" aria-valuemax="100"><i style=${{ width: `${value}%` }}></i></div>
</div>`;

/** `top` stays put above the scrolling part. A new `page` starts scrolled to the top. */
export const Sheet = ({ title, onClose, top, page, children }) => {
  const ref = useRef();
  useLayoutEffect(() => {
    ref.current.focus();
    const key = (e) => e.key === 'Escape' && onClose();
    addEventListener('keydown', key);
    return () => removeEventListener('keydown', key);
  }, []);
  return html`<div class="shade" onClick=${(e) => e.target === e.currentTarget && onClose()}>
    <div class="sheet ${top ? 'tall' : ''}" role="dialog" aria-modal="true" aria-label=${title} tabindex="-1" ref=${ref}>
      <div class="sheet-top"><h2>${title}</h2><button class="round" aria-label="Close" onClick=${onClose}><${Icon} name="close" /></button></div>
      ${top}<div class="sheet-body" key=${page}>${children}</div>
    </div>
  </div>`;
};

/** A set of big tappable options where one is picked. */
export const Choice = ({ label, options, value, onPick, columns = 1 }) => html`<fieldset>
  <legend>${label}</legend>
  <div class="choice c${columns}">${options.map((o) => html`<button type="button" key=${o.id} aria-pressed=${o.id === value} onClick=${() => onPick(o.id)}><b>${o.name}</b>${o.effect && html`<span>${o.effect}</span>`}</button>`)}</div>
</fieldset>`;
