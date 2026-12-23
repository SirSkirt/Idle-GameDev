// The home screen and the frame around the menus.
import { html } from './vendor/preact-htm.js';
import { Scene } from './scene.js';
import { Bar, Btn, Icon, Notice, realTime, Sheet } from './parts.js';
import { SHEETS } from './sheets.js';

const Top = ({ v, game }) => html`<header>
  <div class="clock"><b>Day ${v.day}</b><span>${v.clock}</span></div>
  <div class="money" aria-label="Money">$${v.money}</div>
  <button class="round" aria-label="Settings" onClick=${() => game.open('settings')}><${Icon} name="gear" /></button>
</header>`;

const Vitals = ({ v }) => html`<section class="vitals">
  <${Bar} label="Energy" value=${v.energy} text=${Math.floor(v.energy)} tone=${v.energy < 20 ? 'bad' : 'energy'} />
  <${Bar} label="Hunger" value=${v.hunger} text=${v.hungerName} tone=${v.hungerCost > 1 ? 'bad' : 'hunger'} />
  <${Bar} label="Crash risk" value=${v.crashRisk} text="${Math.round(v.crashRisk)}%" tone=${v.crashRisk >= 60 ? 'bad' : 'risk'} />
  ${v.hungerCost > 1 && html`<p class="wide">${v.hungerName}: everything tiring costs ${Math.round((v.hungerCost - 1) * 100)}% more energy.</p>`}
  ${v.drops.map((d) => html`<p class="wide" key=${d.name + d.in}>${d.name} coming: −${d.energy} energy in ${d.in}.</p>`)}
</section>`;

const Now = ({ v, game }) => {
  const a = v.activity;
  if (!a) return html`<section class="now"><h1>${v.pastMidnight ? 'It’s past midnight. Go to bed.' : 'What next?'}</h1><p>${v.pastMidnight ? 'You’ll nod off at 2 AM.' : 'The day goes on while you decide. Opening a menu pauses it.'}</p></section>`;
  return html`<section class="now">
    <h1>${a.label}</h1>
    <div class="track" role="progressbar" aria-valuenow=${Math.round(a.progress * 100)} aria-label=${a.label}><i style=${{ width: `${a.progress * 100}%` }}></i></div>
    <div class="row"><p><b>${realTime(a.realSecondsLeft)} to go</b><br />${a.left} in the game, until ${a.endsAt}</p>
      ${a.canStop && html`<${Btn} kind="quiet" onClick=${() => game.act('stop')}>Stop<//>`}</div>
  </section>`;
};

const Goal = ({ v }) => {
  const [item] = v.computer.software, p = v.computer.project;
  if (!item.owned) return html`<section class="goal"><b>Goal: buy ${item.name}</b><span>$${Math.min(v.money, item.price)} of $${item.price}</span><div class="track"><i style=${{ width: `${Math.min(100, (v.money / item.price) * 100)}%` }}></i></div></section>`;
  const affordable = v.computer.upgrades.some((u) => !u.owned && !u.whyNot);
  const text = p ? `Goal: finish “${p.name}” and release it when you’re happy with it` : v.computer.released.length ? `Goal: start your next game${affordable ? '. You can afford an upgrade, too' : ''}` : 'Goal: start your first game on the computer';
  return html`<section class="goal"><b>${text}</b></section>`;
};

const Promise_ = ({ c, game }) => html`<section class="promise ${c.today ? 'due' : ''}">
  <div><b>You promised ${c.neighbor}: ${c.name.toLowerCase()}</b><p>Start by ${c.deadline}. $${c.pay}, ${c.time}, −${c.cost} energy.</p>${c.whyNot && html`<p class="why">${c.whyNot}</p>`}</div>
  <${Btn} disabled=${c.whyNot} onClick=${() => game.start('startPromisedJob', { commitment: c.id })}>Go now<//>
</section>`;

const Phone = ({ v, game }) => {
  const ringing = v.phone.calls.find((c) => c.status === 'ringing');
  const answer = async () => { if (await game.act('answerPhone', { call: ringing.id })) game.open('phone'); };
  return ringing && html`<button class="ringing" onClick=${answer}><${Icon} name="phone" /><span><b>Phone ringing…</b>It’s ${ringing.neighbor}. Tap to answer.</span></button>`;
};

const Actions = ({ v, game }) => {
  const left = v.chores.list.filter((c) => !c.done).length;
  const waiting = v.phone.calls.filter((c) => c.status !== 'ringing').length;
  const items = [
    ['chores', 'list', 'Go look at chores list', v.chores.paid ? 'All done, paid' : `${left} left, $${v.chores.reward} for all`],
    ['computer', 'computer', 'Use the computer', v.computer.project ? `“${v.computer.project.name}”` : v.computer.software[0].owned ? (v.computer.released.length ? 'Make your next game' : 'Make a game') : 'Browse software'],
    ['food', 'food', 'Eat', v.hungerCost > 1 ? 'You’re hungry' : 'Kitchen'],
    ['bed', 'bed', 'Rest or go to bed', v.energy < 25 ? 'You’re tired' : 'Recover energy'],
    ['phone', 'phone', 'Phone', waiting ? `${waiting} job offer${waiting > 1 ? 's' : ''} waiting` : 'No messages'],
  ];
  return html`<nav>${items.map(([sheet, icon, name, note]) => html`<button key=${sheet} class=${`${sheet} ${sheet === 'phone' && waiting ? 'alert' : ''}`} onClick=${() => game.open(sheet)}><${Icon} name=${icon} /><span><b>${name}</b>${note}</span></button>`)}</nav>`;
};

const Away = ({ v, game }) => html`<${Sheet} title="While you were away" onClose=${game.dismissAway}>
  <p><b>${v.away.passed}</b> went by. It’s day ${v.day}, ${v.clock}.</p>
  ${v.away.lines.length > 0 && html`<ul class="events">${v.away.lines.map((l) => html`<li key=${l.id} class=${l.tone}>${l.text}</li>`)}</ul>`}
  <p>${v.activity ? `Right now: ${v.activity.label[0].toLowerCase()}${v.activity.label.slice(1)}.` : 'You’re free. The clock starts again when you close this.'}</p>
  <${Btn} onClick=${game.dismissAway}>Got it<//>
<//>`;

export const App = ({ ui, game }) => {
  const v = ui.view;
  if (!v) return html`<main class="boot">${ui.fatal ? html`<${Notice} tone="bad">Couldn’t start the game: ${ui.fatal}<//>` : 'Waking up…'}</main>`;
  const Menu = SHEETS[ui.sheet];
  return html`<main>
    <div class="scene"><${Scene} v=${v} /><${Top} v=${v} game=${game} /></div>
    <div class="home">
      ${ui.fatal && html`<${Notice} tone="bad">Lost touch with the game: ${ui.fatal}<//>`}
      ${v.saveError && html`<${Notice} tone="bad">${v.saveError}<//>`}
      <${Now} v=${v} game=${game} />
      <${Phone} v=${v} game=${game} />
      <${Vitals} v=${v} />
      ${v.phone.commitments.map((c) => html`<${Promise_} key=${c.id} c=${c} game=${game} />`)}
      <${Actions} v=${v} game=${game} />
      <${Goal} v=${v} />
    </div>
    ${Menu && html`<${Menu} v=${v} game=${game} />`}
    ${v.away && html`<${Away} v=${v} game=${game} />`}
    <div class="toasts" role="status">${ui.toasts.map((t) => html`<p key=${t.id} class=${t.tone}>${t.text}</p>`)}</div>
  </main>`;
};
