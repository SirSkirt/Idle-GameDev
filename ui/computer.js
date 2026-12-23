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
      ${p.release.whyNot ? html`<p>${p.release.whyNot}</p>` : html`<p>If you released it today, players would probably score it around <b>${p.release.score} out of 100</b>${p.release.bugPenalty ? ` (bugs cost it ${p.release.bugPenalty})` : ''}, and you’d make about <b>$${p.release.low} to $${p.release.high}</b> over ${p.release.days} days, starting with around ${p.release.opening} sales on opening day.</p>
        <p class="hint">Opening day depends on how known and trusted you are. After that, a good game keeps selling and a bad one doesn’t.</p>
        ${releasing ? html`<p>Once it’s out, you can’t improve it any more.</p><div class="pair"><${Btn} onClick=${() => game.act('releaseGame', { project: p.id })}>Release it now<//><${Btn} kind="quiet" onClick=${() => setReleasing(false)}>Keep working<//></div>`
          : html`<${Btn} kind="quiet" onClick=${() => setReleasing(true)}>Release “${p.name}”…<//>`}`}
    </section>`;
};

const Result = ({ g }) => { const r = g.result; return html`<article class="result">
  <h3 class="title">${g.name}</h3><p>${g.summary}. Released on day ${r.day}.</p>
  <dl><div><dt>Score</dt><dd>${r.score}</dd></div><div><dt>${g.daysLeft ? 'Sales so far' : 'Sales'}</dt><dd>${r.sales}</dd></div><div><dt>Earned</dt><dd>$${r.money}</dd></div><div><dt>Popularity</dt><dd>${signed(r.popularity)}</dd></div><div><dt>Reputation</dt><dd>${signed(r.reputation)}</dd></div><div><dt>Experience</dt><dd>+${r.xp}</dd></div></dl>
  ${g.daysLeft > 0 && html`<p><b>More sales will come in over the next ${g.daysLeft} day${g.daysLeft > 1 ? 's' : ''}.</b></p>`}
  <${Reviews} g=${g} />
</article>`; };

const Reviews = ({ g }) => html`${g.result.reviews.map((w) => html`<blockquote key=${w.name}><span class="stars" aria-label="${w.stars} out of 5 stars">${'★'.repeat(w.stars)}<i>${'★'.repeat(5 - w.stars)}</i></span> ${w.text}<cite>${w.name}</cite></blockquote>`)}
  <p>Strongest: ${g.strongest.toLowerCase()}. Weakest: ${g.weakest.toLowerCase()}.${g.result.bug_penalty ? ` Bugs cost it ${g.result.bug_penalty} points.` : ' Bugs didn’t hurt it.'}</p>`;

const LastTime = ({ g }) => g && html`<${Notice}><b>Last time:</b> ${g.name} scored ${g.result.score}. Its weakest part was ${g.weakest.toLowerCase()}${g.result.bug_penalty ? `, and bugs cost it ${g.result.bug_penalty} points` : ''}.<//>`;

const Setup = ({ v, game }) => html`<p>One-time purchases. They work on every game from your next session on.</p>
  <ul class="rows">${v.computer.upgrades.map((u) => html`<li key=${u.id}>
    <div><b>${u.name}</b> <span class="price">$${u.price}</span><p><b>${u.effect}</b></p><p>${u.blurb}</p>${!u.owned && u.whyNot && html`<p class="why">${u.whyNot}</p>`}</div>
    ${u.owned ? html`<b class="owned">Owned</b>` : html`<${Btn} disabled=${u.whyNot} onClick=${() => game.act('buyUpgrade', { upgrade: u.id })}>Buy<//>`}
  </li>`)}</ul>`;

const You = ({ v }) => {
  const d = v.computer.developer, c = v.computer.career;
  const facts = [['Work speed', `${d.speed}%`], ['Testing speed', `${d.testing}%`], ['New bugs you add', `${d.newBugs}%`], ['Best any part of a game can get', d.ceiling], ['Energy per hour of work', d.sessionCost]];
  return html`<${Bar} label="Developer level ${d.level} of ${d.levelMax}" value=${d.progress * 100} text=${d.nextXp ? `${d.xp} of ${d.nextXp} XP` : `${d.xp} XP`} />
    ${d.nextPerk ? html`<p><b>Level ${d.level + 1}:</b> ${d.nextPerk}</p>` : html`<p>You’ve reached the top level.</p>`}
    <p>Every hour of development gives ${d.xpPerHour} XP. Releasing a game gives a lot more, especially a bigger or better one.</p>
    <h3>What you can do now</h3>
    <table><tbody>${facts.map(([name, value]) => html`<tr key=${name}><th scope="row">${name}</th><td>${value}</td></tr>`)}</tbody></table>
    <p class="hint">100% is a level 1 developer with no upgrades.</p>
    <h3>Your name out there</h3>
    <dl><div><dt>Popularity</dt><dd>${v.popularity}</dd></div><div><dt>Reputation</dt><dd>${v.reputation}</dd></div></dl>
    <p>Popularity is how many people know you. About ${c.audience} would look at your next game.</p>
    <p>Reputation is how much they trust you. People also judge you by the scores of your last few games${c.recentAverage == null ? ', once you have some' : ` (${c.recentAverage} on average)`}.</p>
    <table><tbody>${[['Recent scores', c.fromRecord], ['Reputation', c.fromReputation], ['Your sales, all in all', c.trust]].map(([k, n]) => html`<tr key=${k}><th scope="row">${k}</th><td>${signed(n)}%</td></tr>`)}</tbody></table>`;
};

const History = ({ v }) => {
  const c = v.computer.career, games = v.computer.released, [open, setOpen] = useState(null);
  if (!games.length) return html`<p>Nothing here yet. Every game you release gets a page, good or bad.</p>`;
  return html`<dl><div><dt>Games</dt><dd>${c.games}</dd></div><div><dt>Total sales</dt><dd>${c.sales}</dd></div><div><dt>Total earned</dt><dd>$${c.money}</dd></div><div><dt>Best score</dt><dd>${c.best}</dd></div></dl>
    ${games.map((g) => { const r = g.result, on = open === g.id; return html`<article class="record" key=${g.id}>
      <button aria-expanded=${on} onClick=${() => setOpen(on ? null : g.id)}><span class="score">${r.score}</span><span><b>${g.name}</b>${g.scope} ${g.genre.toLowerCase()}, day ${r.day}. $${r.money}${g.daysLeft ? ' so far, still selling' : ''}</span><i>${on ? 'Hide' : 'Details'}</i></button>
      ${on && html`<div class="result"><table><tbody>
        ${[['Genre', g.genre], ['Premise', g.premise], ['Focus', g.focus], ['Scope', g.scope], ['Work put in', `${g.hours}h`], ['Released', `Day ${r.day}`], ['Sales', `${r.sales} at $${g.price}`], ['Earned', `$${r.money}`], ['Popularity', signed(r.popularity)], ['Reputation', signed(r.reputation)], ['Experience', `+${r.xp} XP`], ['Bugs left in', g.bugs]].map(([k, x]) => html`<tr key=${k}><th scope="row">${k}</th><td>${x}</td></tr>`)}
      </tbody></table><${Reviews} g=${g} /></div>`}
    </article>`; })}`;
};

const TABS = [['games', 'Games'], ['setup', 'Upgrades'], ['you', 'You'], ['history', 'History']];

export const Computer = ({ v, game }) => {
  const c = v.computer, [seen, setSeen] = useState(c.released[0]?.id), [tab, setTab] = useState('games');
  const latest = c.released[0], close = () => game.open(null);
  if (latest && latest.id !== seen) return html`<${Sheet} key="result" title="It’s out!" onClose=${close}><${Result} g=${latest} /><${Btn} onClick=${() => setSeen(latest.id)}>Back to the desk<//><//>`;
  if (!c.software.some((s) => s.owned)) return html`<${Sheet} key="store" title="Computer" onClose=${close}><${Store} v=${v} game=${game} /><//>`;
  const tabs = html`<div class="tabs">${TABS.map(([id, name]) => html`<button key=${id} aria-pressed=${id === tab} onClick=${() => setTab(id)}>${name}</button>`)}</div>`;
  return html`<${Sheet} key="desk" page=${tab + (c.project?.id ?? '')} title="Computer" top=${tabs} onClose=${close}>
    ${tab === 'setup' ? html`<${Setup} v=${v} game=${game} />` : tab === 'you' ? html`<${You} v=${v} />` : tab === 'history' ? html`<${History} v=${v} />`
      : c.project ? html`<${Project} key=${c.project.id} v=${v} game=${game} />` : html`<${LastTime} g=${latest} /><${Design} v=${v} game=${game} />`}
  <//>`;
};
