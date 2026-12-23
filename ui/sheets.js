// The menus that slide up from the bottom.
import { html, useState } from './vendor/preact-htm.js';
import { Btn, Notice, Sheet } from './parts.js';
import { Computer } from './computer.js';

const Busy = ({ v }) => v.activity && html`<${Notice}>You’re busy: ${v.activity.label[0].toLowerCase()}${v.activity.label.slice(1)}. Have a look around, but you can’t start anything else yet.<//>`;

const Chores = ({ v, game }) => html`<${Sheet} title="Today’s chores" onClose=${() => game.open(null)}>
  ${v.chores.paid ? html`<${Notice} tone="good">All done. You earned today’s $${v.chores.reward}.${v.chores.automatic ? ' It’s half pay, because some got done without you.' : ''}<//>`
    : html`<${Notice}><b>Complete every chore before bed to earn today’s reward: $${v.chores.reward}.</b> Go to bed early and you get nothing for the day.${v.chores.automatic ? ` It’s usually $${v.chores.fullReward}, but some got done without you.` : ''}<//>`}
  <${Busy} v=${v} />
  <ul class="rows">${v.chores.list.map((c) => html`<li key=${c.id} class=${c.done ? 'done' : ''}>
    <div><b>${c.name}</b><p>${c.done ? 'Done' : `${c.time}${c.partial ? ' left' : ''}, −${c.cost} energy`}</p>
      ${!c.done && !v.activity && c.whyNot && html`<p class="why">${c.whyNot}</p>`}</div>
    ${!c.done && html`<${Btn} disabled=${c.whyNot} onClick=${() => game.start('startChore', { chore: c.id })}>${c.active ? 'Doing it' : c.partial ? 'Continue' : 'Start'}<//>`}
  </li>`)}</ul>
<//>`;

const Food = ({ v, game }) => html`<${Sheet} title="Kitchen" onClose=${() => game.open(null)}>
  <p>Hunger ${Math.round(v.hunger)} of 100 (${v.hungerName.toLowerCase()}). Energy ${Math.floor(v.energy)}. You have $${v.money}.</p>
  <${Busy} v=${v} />
  <ul class="rows">${v.foods.map((f) => html`<li key=${f.id}>
    <div><b>${f.name}</b> <span class="price">${f.price ? `$${f.price}` : 'Free'}</span><p>${f.blurb}</p>
      <p>${f.hunger ? `−${f.hunger} hunger, ` : ''}+${f.energy} energy, ${f.time}</p>
      ${f.drop && html`<p class="warn">Then −${f.drop.energy} energy ${f.drop.after} later. Crash risk goes to ${Math.round(f.riskAfter)}%.</p>`}
      ${f.crashes && html`<p class="why">This will make you crash. You’d go straight to bed${v.chores.paid ? '' : ', lose today’s chore money'} and wake up hungry with very little energy.</p>`}
      ${!v.activity && f.whyNot && html`<p class="why">${f.whyNot}</p>`}</div>
    <${Btn} kind=${f.crashes ? 'danger' : ''} disabled=${f.whyNot} onClick=${() => game.start('eat', { food: f.id })}>${f.crashes ? 'Eat anyway' : f.id === 'energyDrink' ? 'Drink' : 'Eat'}<//>
  </li>`)}</ul>
  <p>Junk food adds to your crash risk. At 100% you crash. It fades with time, and faster while you sleep.</p>
<//>`;

const Bed = ({ v, game }) => {
  const { rest, bed } = v;
  return html`<${Sheet} title="Rest or go to bed" onClose=${() => game.open(null)}>
    <${Busy} v=${v} />
    <ul class="rows">
      <li><div><b>Take a break</b><p>${rest.time}, ${rest.gain > 0 ? `+${rest.gain} energy` : 'passes the time'}. Resting only gets you to ${rest.cap} energy.</p>${!v.activity && rest.whyNot && html`<p class="why">${rest.whyNot}</p>`}</div>
        <${Btn} disabled=${rest.whyNot} onClick=${() => game.start('rest')}>Rest<//></li>
      <li><div><b>Go to bed</b><p>Ends the day. You’d wake at ${bed.wakes} with about ${bed.energy} energy.</p>
          ${bed.hungry && html`<p class="warn">Going to bed hungry means waking up less rested.</p>`}
          ${bed.losesChores && html`<p class="why">Your chores aren’t finished. You’d lose today’s $${v.chores.reward}.</p>`}
          ${bed.misses.map((n) => html`<p class="why" key=${n}>You’d break your promise to ${n}.</p>`)}</div>
        <${Btn} kind=${bed.losesChores || bed.misses.length ? 'danger' : ''} disabled=${bed.whyNot} onClick=${() => game.start('goToBed')}>${bed.losesChores || bed.misses.length ? 'Sleep anyway' : 'Sleep'}<//></li>
    </ul>
  <//>`;
};

const Offer = ({ c, v, game }) => html`<article class="offer">
  <h3>${c.neighbor}${c.status === 'voicemail' ? ' left a voicemail' : ''}</h3>
  <blockquote>${c.ask}</blockquote>
  <p>${c.name}: ${c.time}, −${c.cost} energy, pays $${c.pay}.${c.status === 'voicemail' ? ` Call back ${c.expires.replace(' at ', ' before ')}.` : ''}</p>
  <${Btn} disabled=${c.whyNot} onClick=${() => game.start('acceptJob', { call: c.id })}>Yes, I’ll be right over.<//>
  ${c.whyNot ? html`<p class="why">${c.whyNot}</p>` : c.interrupts && html`<p class="hint">You’ll stop ${c.interrupts}. Your progress on that is kept.</p>`}
  ${c.later && html`<${Btn} kind="quiet" disabled=${c.later.whyNot} onClick=${() => game.start('promiseLater', { call: c.id })}>I’m busy right now. Can I come over later?<//>
    <p class=${c.later.whyNot ? 'why' : 'hint'}>${c.later.whyNot ?? `You’d promise to start by ${c.later.deadline}.`}</p>`}
  <${Btn} kind="quiet" onClick=${() => game.start('declineJob', { call: c.id })}>No, sorry.<//>
</article>`;

const Phone = ({ v, game }) => {
  const { goodwill, goodwillMax } = v.phone, offers = v.phone.calls.filter((c) => c.status !== 'ringing');
  return html`<${Sheet} title="Phone" onClose=${() => game.open(null)}>
    ${offers.length ? offers.map((c) => html`<${Offer} key=${c.id} c=${c} v=${v} game=${game} />`) : html`<p>No messages. Neighbors usually call in the morning or early afternoon, while you’re at home.</p>`}
    <h3>Neighbors’ trust: ${goodwill} of ${goodwillMax}</h3>
    <p>Saying no is always fine. Breaking a promise costs 1 trust, and finishing a job earns 1 back. Below 2, nobody accepts “later”. At 0, they call less.</p>
  <//>`;
};

const SPEED_NAMES = { 1: 'Normal', 5: 'Fast', 30: 'Testing' };
const Settings = ({ v, game }) => {
  const [text, setText] = useState(''), [copied, setCopied] = useState(''), [sure, setSure] = useState(false);
  const copy = async () => {
    const save = await game.exportSave();
    try { await navigator.clipboard.writeText(save); setCopied('Copied.'); } catch { setText(save); setCopied('Couldn’t copy by itself. It’s in the box below: select it all and copy.'); }
  };
  return html`<${Sheet} title="Settings" onClose=${() => game.open(null)}>
    <h3>Game speed</h3>
    <div class="choice c3">${v.speeds.map((s) => html`<button key=${s} aria-pressed=${s === v.speed} onClick=${() => game.act('setSpeed', { speed: s })}><b>${SPEED_NAMES[s] ?? 'Speed'}</b><span>${s}×</span></button>`)}</div>
    <p>At normal speed, one second is one minute in the game, and sleep goes 8 times faster. The other speeds are there for testing.</p>
    <h3>How time works</h3>
    <p>The clock runs while the game is open, even if you’re idle. Menus pause it, unless you’re busy with something.</p>
    <p>When you close the game, whatever you started finishes at normal speed. After that, one real hour is 4 game hours, for up to 2 game days. You’ll do chores for half pay, eat oatmeal and sleep by yourself, but never spend money, take jobs or start development. Promises to neighbors wait for you.</p>
    <h3>Your save</h3>
    <p>The game saves by itself on this device. Uninstalling deletes it, so copy it first if you want to keep it.</p>
    <${Btn} kind="quiet" onClick=${copy}>Copy save<//>${copied && html`<p class="hint">${copied}</p>`}
    <label for="save-text">Paste a save to load it. This replaces your current game.</label>
    <textarea id="save-text" rows="3" value=${text} onInput=${(e) => setText(e.target.value)}></textarea>
    <${Btn} kind="quiet" disabled=${!text.trim()} onClick=${() => game.importSave(text)}>Load save<//>
    ${sure ? html`<p class="why">This deletes your whole game. There’s no undo.</p><div class="pair"><${Btn} kind="danger" onClick=${game.reset}>Delete and start over<//><${Btn} kind="quiet" onClick=${() => setSure(false)}>Keep my game<//></div>`
      : html`<${Btn} kind="quiet" onClick=${() => setSure(true)}>Start over…<//>`}
  <//>`;
};

export const SHEETS = { chores: Chores, food: Food, bed: Bed, phone: Phone, computer: Computer, settings: Settings };
