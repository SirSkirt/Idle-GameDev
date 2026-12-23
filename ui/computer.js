// Everything on the computer: buying software, designing, developing, releasing, reading reviews.
import { html, useState } from './vendor/preact-htm.js';
import { Bar, Btn, Choice, Notice, Sheet, signed } from './parts.js';

const Store = ({ v, game }) => v.computer.software.filter((s) => !s.owned).map((s) => html`<article class="offer" key=${s.id}>
  <h3>${s.name} <span class="price">$${s.price}</span></h3>
  <p>${s.blurb}</p><p><b>Buying it unlocks game development.</b></p>
  <${Bar} label="Savings" value=${Math.min(100, (v.money / s.price) * 100)} text="$${v.money} of $${s.price}" />
  <${Btn} disabled=${v.money < s.price} onClick=${() => game.act('buySoftware', { software: s.id })}>${v.money < s.price ? `$${s.price - v.money} to go` : `Buy for $${s.price}`}<//>
  ${v.money < s.price && html`<p class="hint">Chores and neighbor jobs pay. Neither pays well.</p>`}
</article>`);

const NAMES = ['The Last Lantern', 'Goose Protocol', 'Room 0', 'Tea for the Void', 'Whisper Junction', 'Pocket Kingdom', 'Do Not Press G', 'Moth Season'];

const Design = ({ v, game }) => {
  const { genres, focuses, scopes } = v.computer.options;
  const [d, set] = useState({ name: '', genre: genres[0].id, premise: 0, focus: focuses[0].id, scope: scopes[0].id });
  const pick = (key) => (value) => set({ ...d, [key]: value });
  const genre = genres.find((g) => g.id === d.genre);
  const suggest = () => { const others = NAMES.filter((n) => n !== d.name); pick('name')(others[Math.floor(Math.random() * others.length)]); };
  return html`<h3>Design a text game</h3>
    <p>Nothing here is a wrong answer. Each choice only shifts what comes easily and what players look for.</p>
    <label for="game-name">Name</label>
    <div class="pair name"><input id="game-name" maxlength="40" autocomplete="off" placeholder="Name your game" value=${d.name} onInput=${(e) => pick('name')(e.target.value)} /><${Btn} kind="quiet" onClick=${suggest}>Suggest<//></div>
    <${Choice} label="Genre" columns=${2} options=${genres} value=${d.genre} onPick=${(id) => set({ ...d, genre: id, premise: 0 })} />
    <${Choice} label="Premise" options=${genre.premises.map((p, id) => ({ ...p, id }))} value=${d.premise} onPick=${pick('premise')} />
    <${Choice} label="Main focus" columns=${2} options=${focuses} value=${d.focus} onPick=${pick('focus')} />
    <${Choice} label="Scope" options=${scopes} value=${d.scope} onPick=${pick('scope')} />
    <${Btn} disabled=${!d.name.trim()} onClick=${() => game.act('createProject', d)}>${d.name.trim() ? `Start “${d.name.trim()}”` : 'Name it to start'}<//>`;
};

const Project = ({ v, game }) => {
  const p = v.computer.project, [task, setTask] = useState('story'), [length, setLength] = useState(0), [releasing, setReleasing] = useState(false);
  const session = p.sessions[length], chosen = p.tasks.find((t) => t.id === task);
  const outcome = (t) => {
    const { gain, bugs } = t.sessions[length], change = `${signed(bugs)} bug${Math.abs(bugs) === 1 ? '' : 's'}`;
    if (t.quality == null) return bugs ? change : p.bugs ? 'too short to clear a whole bug' : 'no bugs to fix';
    return `+${gain < 1 ? gain.toFixed(1) : Math.round(gain)}${bugs ? `, ${change}` : ''}`;
  };
  return html`<h3 class="title">${p.name}</h3>
    <p>${p.summary}. “${p.premise}.”<br />Private project, ${p.hours < 1 ? 'just started' : `${Math.round(p.hours)}h of work so far`}. Nobody’s waiting, so take your time.</p>
    <fieldset><legend>What will you work on?</legend><div class="choice">${p.tasks.map((t) => html`<button key=${t.id} aria-pressed=${t.id === task} onClick=${() => setTask(t.id)}>
      ${t.quality == null ? html`<div class="bar"><span>${t.name}</span><b>${p.bugs} known bug${p.bugs === 1 ? '' : 's'}</b></div><span>The fastest way to fix bugs. This session: ${outcome(t)}</span>`
        : html`<${Bar} label=${t.name} value=${t.quality} text=${Math.round(t.quality)} /><span>${t.status}${t.boosted ? ', your focus' : ''}.${t.fixesBugs ? ' Cleans up some bugs along the way.' : ''} This session: ${outcome(t)}</span>`}
    </button>`)}</div></fieldset>
    <fieldset><legend>For how long?</legend><div class="choice c3">${p.sessions.map((s, i) => html`<button key=${i} aria-pressed=${i === length} onClick=${() => setLength(i)}><b>${s.time}</b><span>−${s.cost} energy</span></button>`)}</div></fieldset>
    <${Btn} disabled=${session.whyNot} onClick=${() => game.start('startDev', { task, minutes: session.minutes })}>Work on ${chosen.name.toLowerCase()} for ${session.time}<//>
    ${session.whyNot && html`<p class="why">${session.whyNot}</p>`}
    <section class="release"><h3>Release</h3>
      ${p.release.whyNot ? html`<p>${p.release.whyNot}</p>` : html`<p>If you released it today, players would probably score it around <b>${p.release.score} out of 100</b>${p.release.bugPenalty ? ` (bugs cost it ${p.release.bugPenalty})` : ''} and you’d make about <b>$${p.release.low} to $${p.release.high}</b>.</p>
        ${releasing ? html`<p>Once it’s out, you can’t improve it any more.</p><div class="pair"><${Btn} onClick=${() => game.act('releaseGame', { project: p.id })}>Release it now<//><${Btn} kind="quiet" onClick=${() => setReleasing(false)}>Keep working<//></div>`
          : html`<${Btn} kind="quiet" onClick=${() => setReleasing(true)}>Release “${p.name}”…<//>`}`}
    </section>`;
};

const Result = ({ g }) => { const r = g.result; return html`<article class="result">
  <h3 class="title">${g.name}</h3><p>${g.summary}. Released on day ${r.day}.</p>
  <dl><div><dt>Score</dt><dd>${r.score}</dd></div><div><dt>Sales</dt><dd>${r.sales}</dd></div><div><dt>Earned</dt><dd>$${r.money}</dd></div><div><dt>Popularity</dt><dd>${signed(r.popularity)}</dd></div><div><dt>Reputation</dt><dd>${signed(r.reputation)}</dd></div></dl>
  ${r.reviews.map((w) => html`<blockquote key=${w.name}><span class="stars" aria-label="${w.stars} out of 5 stars">${'★'.repeat(w.stars)}<i>${'★'.repeat(5 - w.stars)}</i></span> ${w.text}<cite>${w.name}</cite></blockquote>`)}
  <p>Strongest: ${g.strongest.toLowerCase()}. Weakest: ${g.weakest.toLowerCase()}.${r.bug_penalty ? ` Bugs cost it ${r.bug_penalty} points.` : ' Bugs didn’t hurt it.'}</p>
</article>`; };

export const Computer = ({ v, game }) => {
  const c = v.computer, [seen, setSeen] = useState(c.released[0]?.id), [open, setOpen] = useState(null);
  const latest = c.released[0], fresh = latest && latest.id !== seen;
  const close = () => game.open(null);
  if (fresh) return html`<${Sheet} key="result" title="It’s out!" onClose=${close}><${Result} g=${latest} /><${Btn} onClick=${() => setSeen(latest.id)}>Back to the desk<//><//>`;
  const owned = c.software.some((s) => s.owned);
  return html`<${Sheet} key=${c.project ? 'project' : 'desk'} title="Computer" onClose=${close}>
    <${Store} v=${v} game=${game} />
    ${owned && (c.project ? html`<${Project} key=${c.project.id} v=${v} game=${game} />` : html`<${Design} v=${v} game=${game} />`)}
    ${owned && html`<section class="you"><h3>You, the developer</h3>
      <${Bar} label="Developer level" value=${c.levelProgress * 100} text="${c.level} of ${c.levelMax}" />
      <p>Every hour of work counts. Each level makes you a bit faster and raises how good any part of a game can get (now ${c.ceiling}).</p>
      <dl><div><dt>Popularity</dt><dd>${v.popularity}</dd></div><div><dt>Reputation</dt><dd>${v.reputation}</dd></div></dl>
      <p>Popularity is how many people know you. Reputation is how much they trust you. Both help sales.</p></section>`}
    ${c.released.length > 0 && html`<h3>Released games</h3><ul class="rows">${c.released.map((g) => html`<li key=${g.id} class="game">
      <div><b>${g.name}</b><p>Scored ${g.result.score}, earned $${g.result.money}</p></div><${Btn} kind="quiet" onClick=${() => setOpen(open === g.id ? null : g.id)}>${open === g.id ? 'Hide' : 'Reviews'}<//>
      ${open === g.id && html`<${Result} g=${g} />`}</li>`)}</ul>`}
  <//>`;
};
