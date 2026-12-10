// The Bar: its reveal on hover (BAR-03A), its envelope of module panels
// (decision B: one envelope whose content changes; tabs per module), and its
// part of the one shape. The reveal is a motion: it moves the matter through a
// band on the rail's side of the profile, never through a reservation (which
// would be a topology transaction every frame).
import { icon } from '../icons.js';
import { blockContributor } from '../topology/profile.js';
import { getLang } from './i18n.js';

export const ENVELOPE_TABS = [
  ['session', 'Session', () => icon('cube')],
  ['workspaces', 'Espaces', () => icon('layout-grid')],
  ['clock', 'Agenda', () => icon('calendar')],
  ['status', 'Réglages rapides', () => icon('adjustments')],
  ['notifs', 'Notifications', () => icon('bell')],
];
export const ENVELOPE_PAD = 12;

const btn = (id, label, ic, extra = '') => `<button type="button" class="eb" data-entity="${id}" tabindex="-1" ${extra}>${ic}<span>${label}</span></button>`;

// The envelope's content: a tablist and the panel of the current tab.
export function envelopeHTML(env, { wm, scene, output, prefs }) {
  const tabs = prefs.barPanels === 'envelope' ? `<div class="tabs" role="tablist" aria-label="Panneaux de la Bar">${ENVELOPE_TABS.map(([k, label, ic]) =>
    `<button type="button" class="tab" role="tab" tabindex="-1" id="${env.id}.tab.${k}" data-entity="${env.id}.tab.${k}" data-tab="${k}" aria-selected="${env.tab === k}" aria-controls="${env.id}.panel">${ic()}<span>${label}</span></button>`).join('')}</div>` : '';
  const id = s => `${env.id}.${s}`;
  let body = '';
  if (env.tab === 'session') {
    body = [['lock', 'Verrouiller', icon('lock')], ['sleep', 'Veille', icon('moon')], ['logout', 'Fermer la session', icon('logout')], ['reboot', 'Redémarrer', icon('refresh')], ['off', 'Éteindre', icon('power')]]
      .map(([k, label, ic]) => btn(id(k), label, ic, `data-action="session.${k}"`)).join('');
  } else if (env.tab === 'workspaces') {
    const out = scene.outputs[output];
    body = [1, 2, 3, 4, 5].map(n => {
      const count = Object.values(wm.windows).filter(w => w.ws === n).length;
      const label = `Espace ${n} · ${count ? count + (count > 1 ? ' fenêtres' : ' fenêtre') : 'vide'}`;
      return btn(id('ws' + n), label, icon('layout-grid'), `data-action="ws.${n}" aria-pressed="${out.ws.active === n}"`);
    }).join('');
  } else if (env.tab === 'clock') {
    const d = new Date(), y = d.getFullYear(), m = d.getMonth(), loc = getLang() === 'en' ? 'en-GB' : 'fr-FR';
    const dow = getLang() === 'en' ? ['M', 'T', 'W', 'T', 'F', 'S', 'S'] : ['L', 'M', 'M', 'J', 'V', 'S', 'D'];
    const first = (new Date(y, m, 1).getDay() + 6) % 7, days = new Date(y, m + 1, 0).getDate();
    const cells = [];
    for (let i = 0; i < first; i++) cells.push('<span role="gridcell"></span>');
    for (let k = 1; k <= days; k++) cells.push(`<span role="gridcell"${k === d.getDate() ? ' aria-current="date" class="today"' : ''}>${k}</span>`);
    const rows = [];
    for (let i = 0; i < cells.length; i += 7) rows.push(`<div role="row">${cells.slice(i, i + 7).join('')}</div>`);
    body = `<p class="date">${d.toLocaleDateString(loc, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })}</p>
      <div class="cal" role="grid" aria-label="${d.toLocaleDateString(loc, { month: 'long', year: 'numeric' })}"><div role="row" class="dow">${dow.map(x => `<span role="columnheader">${x}</span>`).join('')}</div>${rows.join('')}</div>`;
  } else if (env.tab === 'status') {
    const st = scene.entities[`mod.${output}.status`]?.state || {};
    const sw = (k, label, on, ic) => `<button type="button" class="eb sw" role="switch" aria-checked="${!!on}" data-entity="${id(k)}" data-action="status.${k}" tabindex="-1">${ic}<span>${label}</span><i aria-hidden="true"></i></button>`;
    const ib = (k, label, ic) => `<button type="button" class="eb ib" data-entity="${id(k)}" data-action="status.${k}" tabindex="-1" aria-label="${label}">${ic}</button>`;
    body = sw('wifi', st.wifi ? `Wi-Fi · ${st.wifi}` : 'Wi-Fi', !!st.wifi, icon('wifi')) + sw('bt', 'Bluetooth', st.bt, icon('bluetooth'))
      + `<div class="vol">${icon('volume')}<span class="lbl">Volume</span>${ib('voldown', 'Baisser le volume', icon('minus'))}<span class="val" aria-live="polite">${st.volume} %</span>${ib('volup', 'Monter le volume', icon('plus'))}</div>`;
  } else {
    body = `<p class="empty">Aucune notification</p>`;
  }
  return `${tabs}<div class="panel" role="tabpanel" id="${env.id}.panel" aria-label="${ENVELOPE_TABS.find(t => t[0] === env.tab)?.[1] || ''}">${body}</div>`;
}

// The rail side's contributors: the revealed band (depth d over the whole
// side) and the envelope, which starts in the frame's corner (flush: it meets
// the next side squarely) and stands `depth` deep.
export function railContributors({ len, d, envelope }) {
  const list = [], flush = { a: d, b: d };
  if (d > 0.01) list.push({ lo: 0, hi: len, H: () => d });
  let box = null;
  if (envelope) {
    const pad = ENVELOPE_PAD, alongLen = envelope.along + 2 * pad, depth = envelope.across + 2 * pad;
    const b = Math.min(len - 8, alongLen);
    list.push(blockContributor({ a: -40, b, top: d + depth, rc: 10 }));
    flush.a = d + depth;
    box = { a: pad, b: b - pad, bottom: d + pad, top: d + depth - pad };
  }
  return { list, flush, box };
}
