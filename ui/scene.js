// Placeholder art, all SVG. Rust says which pose; each pose below picks a spot, a stance and a prop.
import { html } from './vendor/preact-htm.js';

const POSES = {
  idle:     { x: 205, arms: 'down' },
  dishes:   { x: 322, arms: 'scrub', prop: 'bubbles' },
  sweep:    { x: 215, arms: 'broom', prop: 'broom', move: 'pace' },
  garbage:  { x: 240, arms: 'carry', prop: 'bag', move: 'walk', legs: 'walk' },
  laundry:  { x: 238, arms: 'fold', prop: 'laundry' },
  eat:      { x: 292, arms: 'eat', prop: 'bowl' },
  rest:     { x: 78, y: 192, arms: 'down', sit: true },
  computer: { x: 166, y: 209, arms: 'type', sit: true },
  sleep:    { asleep: true },
};

const SKY = [[0, '#1b2b4b'], [5, '#1b2b4b'], [6, '#f7c9a8'], [7, '#a5dbee'], [8, '#8fd3ee'], [17, '#8fd3ee'], [19, '#f59a7a'], [21, '#1b2b4b'], [24, '#1b2b4b']];
function sky(hour) {
  const i = SKY.findIndex(([h]) => h > hour);
  const [h0, a] = SKY[i - 1] ?? SKY[0], [h1, b] = SKY[i] ?? SKY[0];
  const mix = (k) => { const p = (c) => parseInt(c.slice(k, k + 2), 16); return Math.round(p(a) + (p(b) - p(a)) * ((hour - h0) / (h1 - h0))); };
  return `rgb(${mix(1)},${mix(3)},${mix(5)})`;
}
const isNight = (hour) => hour >= 20 || hour < 6;

const Head = ({ closed }) => html`<g>
  <rect x="-13" y="-22" width="27" height="25" rx="11" fill="#e8a577" />
  <path d="M-16-9c-3-15 7-21 17-20 10 0 17 6 14 15-4-3-9-4-14-4-1 5-6 9-11 9-1 3-4 4-6 0z" fill="#3b2a2a" />
  ${closed ? html`<path d="M1-8q2 2 4 0M9-8q2 2 4 0" stroke="#3b2a2a" stroke-width="1.6" fill="none" stroke-linecap="round" />`
    : html`<g class="blink"><circle cx="3" cy="-9" r="1.9" fill="#3b2a2a" /><circle cx="11" cy="-9" r="1.9" fill="#3b2a2a" /></g>`}
  <path d="M4-2q4 2 6-1" stroke="#a8593c" stroke-width="1.6" fill="none" stroke-linecap="round" />
</g>`;

const Arm = ({ cls, x }) => html`<g transform="translate(${x} -53)"><g class="arm ${cls}">
  <path d="M0 0V19" stroke="#e24a2e" stroke-width="9" stroke-linecap="round" /><circle cy="24" r="4.6" fill="#e8a577" />
</g></g>`;

const PROPS = {
  bubbles: () => html`<g class="bubbles" fill="#fff"><circle cx="26" cy="-46" r="5" /><circle cx="36" cy="-49" r="4" /><circle cx="31" cy="-55" r="3" /></g>`,
  broom: () => html`<g class="broom"><path d="M20-62 30-4" stroke="#9a6a3a" stroke-width="4" stroke-linecap="round" /><path d="M24-8h14l5 12H20z" fill="#ffd25e" /></g>`,
  bag: () => html`<g class="bag"><path d="M22-26c-14 6-12 26 2 26s18-18 4-26l3-6H19z" fill="#2c3434" /></g>`,
  laundry: () => html`<g><path d="M24-6h34l-4-20H28z" fill="#ffd25e" transform="translate(0 6)" /><path d="M30-20q8-9 12-2t10-1v5H30z" fill="#fff" /><rect class="cloth" x="10" y="-42" width="18" height="13" rx="2" fill="#8fd3ee" /></g>`,
  bowl: () => html`<path d="M9-39h20q-1 11-10 11T9-39z" fill="#fff" stroke="#c9d6d3" />`,
};

const Person = ({ pose }) => {
  const p = POSES[pose] ?? POSES.idle;
  return html`<g class="spot" style=${{ transform: `translate(${p.x}px, ${p.y ?? 226}px)` }}><g class=${p.move ?? ''}>
    ${!p.sit && html`<ellipse cy="1" rx="21" ry="4.5" fill="#000" opacity=".14" />`}
    ${p.sit
      ? html`<path d="M-3-24H17V-3" stroke="#2f4a6d" stroke-width="10" stroke-linejoin="round" stroke-linecap="round" fill="none" /><ellipse cx="20" cy="-1" rx="8" ry="4" fill="#fff" />`
      : [-6, 6].map((x, i) => html`<g transform="translate(${x} -27)"><g class="leg ${p.legs ? `walk${i}` : ''}"><path d="M0 0V22" stroke="#2f4a6d" stroke-width="10" stroke-linecap="round" /><ellipse cx="3" cy="26" rx="8" ry="4" fill="#fff" /></g></g>`)}
    <${Arm} cls="${p.arms} back" x="7" />
    <g class="breathe">
      <rect x="-13" y="-60" width="26" height="38" rx="10" fill="#ff5a3c" /><path d="M-3-60q4 9 9 0" stroke="#c93c22" stroke-width="3" fill="none" />
      <g transform="translate(0 -61)"><${Head} /></g>
    </g>
    ${p.prop && PROPS[p.prop]()}
    <${Arm} cls=${p.arms} x="-4" />
  </g></g>`;
};

const Room = ({ pose, hour, hasSoftware, owns, ringing }) => {
  const night = isNight(hour), asleep = pose === 'sleep', working = pose === 'computer';
  return html`<svg viewBox="0 0 400 250" preserveAspectRatio="xMidYMax meet" aria-hidden="true">
    <rect x="-200" y="-300" width="800" height="490" fill="#f6b89a" /><rect x="-200" y="186" width="800" height="80" fill="#c97f55" />
    <path d="M-200 186h800" stroke="#fbd3bd" stroke-width="7" /><path d="M0 206h400M0 228h400M60 190v16M190 190v16M330 190v16M120 206v22M270 206v22M40 228v30M210 228v30" stroke="#b56f48" stroke-width="1.5" />
    <g><rect x="22" y="38" width="92" height="76" rx="5" fill="#fff" /><rect x="28" y="44" width="80" height="64" fill=${sky(hour)} />
      ${night ? html`<circle cx="90" cy="60" r="8" fill="#fff3c9" /><g fill="#fff"><circle cx="42" cy="56" r="1.3" /><circle cx="60" cy="70" r="1.3" /><circle cx="52" cy="88" r="1.3" /></g>`
        : html`<g class="cloud" fill="#fff" opacity=".9"><ellipse cx="52" cy="68" rx="13" ry="5" /><ellipse cx="60" cy="63" rx="8" ry="6" /></g>`}
      <path d="M68 44v64M28 76h80" stroke="#fff" stroke-width="4" /><path d="M16 34h104l-9 82c-8-20-6-50-9-70H36c-3 20-1 50-10 70z" fill="#1f7a74" opacity=".9" /></g>
    <g><rect x="146" y="50" width="42" height="54" rx="2" fill="#12403f" /><path d="M153 92l14-22 8 12 5-6 5 16z" fill="#ffd25e" /><circle cx="176" cy="63" r="5" fill="#ff5a3c" /></g>
    <g><path d="M262 66h52" stroke="#8a5230" stroke-width="5" stroke-linecap="round" /><g><rect x="267" y="44" width="8" height="20" fill="#1f7a74" /><rect x="276" y="40" width="7" height="24" fill="#ffd25e" /><rect x="284" y="46" width="9" height="18" fill="#ff5a3c" /></g><path d="M300 64v-8h10v8zM305 56c-8-3-7-10-6-12 5 2 6 6 6 12 0-7 3-11 8-12 1 6-2 11-8 12z" fill="#2f9a6a" /></g>
    <g><path d="M8 150h10v52H8zM120 172h8v30h-8z" fill="#8a5230" /><rect x="12" y="172" width="112" height="20" rx="5" fill="#fff" /><rect x="16" y="160" width="32" height="16" rx="7" fill="#fff" stroke="#e5dccf" />
      ${asleep && html`<g transform="translate(36 176) rotate(-80)"><${Head} closed /></g>`}
      <path class=${asleep ? 'blanket' : ''} d=${asleep ? 'M44 170q30-18 80 0v20H44z' : 'M54 172h70v18H54z'} fill="#1f7a74" /><path d="M54 178h70" stroke="#2c958d" stroke-width="3" /></g>
    ${asleep && html`<g class="zzz" fill="#fff" font-family="Fredoka" font-weight="600"><text x="58" y="146" font-size="15">z</text><text x="70" y="132" font-size="20">z</text><text x="85" y="114" font-size="26">Z</text></g>`}
    <g><rect x="184" y="158" width="62" height="7" rx="2" fill="#8a5230" /><path d="M190 164v40M240 164v40" stroke="#8a5230" stroke-width="6" />
      <rect x="208" y="122" width="34" height="29" rx="3" fill=${owns('computer') ? '#12403f' : '#e8e3d6'} />${owns('workstation') && html`<path d="M194 122h12v20h-12z" fill="#0d3b2e" stroke="#12403f" stroke-width="3" /><path d="M200 143v12" stroke="#12403f" stroke-width="3" /><rect x="224" y="172" width="12" height="28" rx="2" fill="#12403f" /><path d="M227 178h6M227 183h6" stroke="#7df0a8" stroke-width="2" />`}<rect x="212" y="126" width="26" height="20" fill=${working ? '#0d3b2e' : '#25383a'} />
      ${working ? html`<g class="code" stroke="#7df0a8" stroke-width="2"><path d="M215 130h12" /><path d="M215 134.5h18" /><path d="M215 139h9" /><path d="M215 143h15" /></g>` : hasSoftware && html`<circle cx="225" cy="136" r="3" fill="#7df0a8" />`}
      <path d="M220 151h10v7h-10z" fill="#cfc8b8" /><rect x="188" y="154" width="18" height="4" rx="1" fill="#e8e3d6" />
      ${owns('desk') ? html`<path d="M167 182v18M156 203l11-5 11 5" stroke="#12403f" stroke-width="4" fill="none" stroke-linecap="round" /><rect x="152" y="175" width="29" height="9" rx="4" fill="#ff5a3c" /><rect x="149" y="142" width="9" height="38" rx="4" fill="#ff5a3c" />`
        : html`<path d="M156 202v-22h22v22" stroke="#12403f" stroke-width="5" fill="none" stroke-linejoin="round" /><path d="M156 180v-26" stroke="#12403f" stroke-width="5" stroke-linecap="round" />`}</g>
    <g><rect x="334" y="160" width="80" height="44" fill="#fff4e2" /><rect x="328" y="153" width="90" height="9" rx="2" fill="#12403f" /><path d="M364 166v36" stroke="#e5d3b8" stroke-width="2" /><circle cx="358" cy="182" r="2" fill="#12403f" /><circle cx="371" cy="182" r="2" fill="#12403f" />
      <path d="M372 153v-17q0-9-9-9t-9 8" stroke="#9fb1af" stroke-width="5" fill="none" stroke-linecap="round" /><path d="M384 153v-5h14v5zM386 148v-4h10v4z" fill="#8fd3ee" /></g>
    <g class=${ringing ? 'ring' : ''}><rect x="328" y="82" width="20" height="30" rx="4" fill="#12403f" /><path d="M332 88h12" stroke="#ffd25e" stroke-width="4" stroke-linecap="round" /><g fill="#fff"><circle cx="334" cy="98" r="1.5" /><circle cx="338" cy="98" r="1.5" /><circle cx="342" cy="98" r="1.5" /><circle cx="334" cy="104" r="1.5" /><circle cx="338" cy="104" r="1.5" /><circle cx="342" cy="104" r="1.5" /></g></g>
    ${!asleep && html`<${Person} pose=${pose} />`}
    ${night && html`<rect x="-200" y="-300" width="800" height="600" fill="#12204a" opacity=${asleep ? 0.5 : 0.28} />`}
    ${working && night && html`<circle cx="214" cy="140" r="46" fill="#7df0a8" opacity=".14" />`}
  </svg>`;
};

// The lawn really gets mown: tall grass on the right gives way as the job progresses.
const Lawn = ({ hour, progress }) => {
  const x = 48 + progress * 290;
  const tufts = Array.from({ length: 34 }, (_, i) => 14 + i * 11.5).filter((g) => g > x + 34);
  return html`<svg viewBox="0 0 400 250" preserveAspectRatio="xMidYMax meet" aria-hidden="true">
    <rect x="-200" y="-300" width="800" height="600" fill=${sky(hour)} /><g class="cloud" fill="#fff" opacity=".85"><ellipse cx="290" cy="40" rx="30" ry="9" /><ellipse cx="304" cy="31" rx="17" ry="12" /></g>
    <path d="M0 150q90-34 200-8t200-12v130H0z" fill="#5fae6c" />
    <g><path d="M40 92h104v72H40z" fill="#fff4e2" /><path d="M28 96 92 48l64 48z" fill="#ff5a3c" /><rect x="82" y="122" width="22" height="42" fill="#1f7a74" /><rect x="52" y="112" width="20" height="20" fill="#8fd3ee" stroke="#fff" stroke-width="3" /><rect x="114" y="112" width="20" height="20" fill="#8fd3ee" stroke="#fff" stroke-width="3" /></g>
    <g fill="#fff"><path d="M176 166v-26l5-6 5 6v26zM196 166v-26l5-6 5 6v26zM216 166v-26l5-6 5 6v26zM236 166v-26l5-6 5 6v26zM256 166v-26l5-6 5 6v26zM276 166v-26l5-6 5 6v26zM296 166v-26l5-6 5 6v26zM316 166v-26l5-6 5 6v26zM336 166v-26l5-6 5 6v26zM356 166v-26l5-6 5 6v26zM376 166v-26l5-6 5 6v26zM176 144h220v5H176z" /></g>
    <rect y="164" width="400" height="100" fill="#7cc576" /><rect y="164" width=${x + 30} height="100" fill="#97d88b" />
    ${tufts.map((g) => html`<path key=${g} class="tuft" d="M${g} 230q-1-16-6-22 6 4 8 14 1-14 7-19-3 10-1 27z" fill="#2f9a6a" />`)}
    <g style=${{ transform: `translate(${x}px, 0)`, transition: 'transform .25s linear' }}>
      <g transform="translate(-14 228)"><g class="breathe"><rect x="-13" y="-60" width="26" height="38" rx="10" fill="#ff5a3c" /><g transform="translate(0 -61)"><${Head} /></g></g>
        ${[-6, 6].map((l, i) => html`<g transform="translate(${l} -27)"><g class="leg walk${i}"><path d="M0 0V22" stroke="#2f4a6d" stroke-width="10" stroke-linecap="round" /><ellipse cx="3" cy="26" rx="8" ry="4" fill="#fff" /></g></g>`)}
        <path d="M-4-53 22-38" stroke="#e24a2e" stroke-width="9" stroke-linecap="round" /><circle cx="25" cy="-37" r="4.6" fill="#e8a577" /></g>
      <g class="mower"><path d="M12 191 36 218" stroke="#33403f" stroke-width="4" stroke-linecap="round" /><path d="M28 210h34l6 14H26z" fill="#ffd25e" /><rect x="38" y="202" width="14" height="9" rx="2" fill="#33403f" /><circle cx="33" cy="225" r="6" fill="#33403f" /><circle cx="61" cy="225" r="6" fill="#33403f" /></g>
    </g>
  </svg>`;
};

export const Scene = ({ v }) => {
  const pose = v.activity?.pose ?? 'idle';
  return pose === 'mow'
    ? html`<${Lawn} hour=${v.hour} progress=${v.activity.progress} />`
    : html`<${Room} pose=${pose} hour=${v.hour} hasSoftware=${v.computer.software[0].owned} owns=${(id) => v.computer.upgrades.some((u) => u.id === id && u.owned)} ringing=${v.phone.calls.some((c) => c.status === 'ringing')} />`;
};
