// The Bar: its reveal on hover (BAR-03A), its envelope of module panels
// (decision B, then Q-04 B: one envelope whose content follows the module
// hovered or clicked; no tabs anywhere), and its
// part of the one shape. The reveal is a motion: it moves the matter through a
// band on the rail's side of the profile, never through a reservation (which
// would be a topology transaction every frame).
import { moduleEntity } from '../tx/tx.js';
import { icon } from '../icons.js';
import { blockContributor } from '../topology/profile.js';
import { getLang } from './i18n.js';
import { appIcon, appColor, appName } from './seed.js';
import { groupNotices, PREVIEW } from '../notify/notify.js';

// the modules that open a panel in the envelope, and the panel's name
export const ENVELOPE_TABS = [
  ['session', 'Session', () => icon('cube')],
  ['workspaces', 'Espaces', () => icon('layout-grid')],
  ['clock', 'Agenda', () => icon('calendar')],
  ['status', 'Réglages rapides', () => icon('adjustments')],
  ['notifs', 'Notifications', () => icon('bell')],
];
export const ENVELOPE_PAD = 12;

const btn = (id, label, ic, extra = '') => `<button type="button" class="eb" data-entity="${id}" tabindex="-1" ${extra}>${ic}<span>${label}</span></button>`;

// The envelope's content: the panel of the module it was opened from. The
// module is a disclosure button (aria-expanded, aria-controls); there is no
// tablist (Q-04 B).
export function envelopeHTML(env, { wm, scene, output, prefs, notices }) {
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
    const st = moduleEntity(scene, output, 'status')?.state || {};
    const sw = (k, label, on, ic) => `<button type="button" class="eb sw" role="switch" aria-checked="${!!on}" data-entity="${id(k)}" data-action="status.${k}" tabindex="-1">${ic}<span>${label}</span><i aria-hidden="true"></i></button>`;
    const ib = (k, label, ic) => `<button type="button" class="eb ib" data-entity="${id(k)}" data-action="status.${k}" tabindex="-1" aria-label="${label}">${ic}</button>`;
    body = sw('wifi', st.wifi ? `Wi-Fi · ${st.wifi}` : 'Wi-Fi', !!st.wifi, icon('wifi')) + sw('bt', 'Bluetooth', st.bt, icon('bluetooth'))
      + `<div class="vol">${icon('volume')}<span class="lbl">Volume</span>${ib('voldown', 'Baisser le volume', icon('minus'))}<span class="val" aria-live="polite">${st.volume} %</span>${ib('volup', 'Monter le volume', icon('plus'))}</div>`;
  } else {
    // the notification centre (8p, the shell's N15): « Ne pas déranger »,
    // clear all, then the groups by application; a folded group previews its
    // newest three, an unfolded one lists all with their actions
    const list = notices?.list || [], loc = getLang() === 'en' ? 'en-GB' : 'fr-FR', open = new Set(env.state?.open || []);
    const entry = (n, acts) => `<li class="nn${n.urgency === 'critical' ? ' crit' : ''}">${noticeMark(n)}<span class="tx" id="${id('n' + n.id)}"><b>${esc(n.title)}</b>${n.body ? `<small>${esc(n.body)}</small>` : ''}`
      + (acts && n.actions.length ? `<span class="nacts">${n.actions.map(a => `<button type="button" class="eb na" data-entity="${id('a' + n.id + '.' + a.key)}" data-nact="${n.id}:${a.key}" tabindex="-1">${esc(a.label)}</button>`).join('')}</span>` : '')
      + `</span><time>${new Date(n.at).toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' })}</time>`
      + `<button type="button" class="eb ib" data-entity="${id('del' + n.id)}" data-action="notifs.del.${n.id}" tabindex="-1" aria-label="Effacer la notification" aria-describedby="${id('n' + n.id)}">${icon('x')}</button></li>`;
    const group = g => {
      const key = g.app || '_', unfolded = open.has(key), name = g.app ? appName(g.app) : 'Système', shown = unfolded ? g.entries : g.entries.slice(0, PREVIEW);
      return `<li class="ngroup${unfolded ? ' open' : ''}"><div class="ghead"><button type="button" class="eb gt" data-entity="${id('group.' + key)}" data-action="notifs.group.${key}" aria-expanded="${unfolded}" tabindex="-1">${unfolded ? icon('chevron-down') : icon('chevron-right')}<span>${name}</span><span class="gc">${g.entries.length}</span></button>`
        + `<button type="button" class="eb ib" data-entity="${id('gclose.' + key)}" data-action="notifs.gclose.${key}" tabindex="-1" aria-label="Effacer les notifications de ${name}">${icon('trash')}</button></div>`
        + `<ul class="nlist" aria-label="${name}">${shown.map(n => entry(n, unfolded)).join('')}</ul>${!unfolded && g.entries.length > PREVIEW ? `<p class="more">+${g.entries.length - PREVIEW}</p>` : ''}</li>`;
    };
    body = `<button type="button" class="eb sw" role="switch" aria-checked="${!!prefs.dnd}" data-entity="${id('dnd')}" data-action="notifs.dnd" tabindex="-1">${prefs.dnd ? icon('bell-off') : icon('bell')}<span>Ne pas déranger</span><i aria-hidden="true"></i></button>`
      + (list.length ? btn(id('clear'), 'Tout effacer', icon('trash'), 'data-action="notifs.clear"') + `<ul class="ngroups" aria-label="Notifications">${groupNotices(list).map(group).join('')}</ul>`
        : `<p class="empty">Aucune notification</p>`);
  }
  return `<div class="epanel" id="${env.id}.panel">${body}</div>`;
}

// The rail side's contributors: the revealed band (depth d over the whole
// side), the envelope, which starts in the frame's corner (flush: it meets
// the next side squarely) and stands `depth` deep, and a toast, a free block
// toward the other end of the side (TOAST_END from it), after the envelope
// when the two would meet.
export const TOAST_END = 48, TOAST_GAP = 40;
export function railContributors({ len, d, envelope, toast }) {
  const list = [], flush = { a: d, b: d };
  if (d > 0.01) list.push({ lo: 0, hi: len, H: () => d });
  let box = null, toastBox = null, envB = -Infinity;
  if (envelope) {
    const pad = ENVELOPE_PAD, alongLen = envelope.along + 2 * pad, depth = envelope.across + 2 * pad;
    const b = Math.min(len - 8, alongLen);
    list.push(blockContributor({ a: -40, b, top: d + depth, rc: 10 }));
    flush.a = d + depth;
    box = { a: pad, b: b - pad, bottom: d + pad, top: d + depth - pad };
    envB = b;
  }
  if (toast) {
    const pad = ENVELOPE_PAD, alongLen = toast.along + 2 * pad, depth = toast.across + 2 * pad;
    let a = len - TOAST_END - alongLen;
    if (a < envB + TOAST_GAP) a = envB + TOAST_GAP;
    const b = a + alongLen;
    // no room on this side: the toast is not drawn (the centre keeps it)
    if (b <= len - 8) {
      list.push(blockContributor({ a, b, top: d + depth, rc: 10 }));
      toastBox = { a: a + pad, b: b - pad, bottom: d + pad, top: d + depth - pad };
    }
  }
  return { list, flush, box, toastBox };
}

// A toast's face: the app's mark (or the notice's icon), its title and body.
export function toastHTML(n, tid = 'toast') {
  // its actions too (P5, the shell's toast card)
  const acts = (n.actions || []).length ? `<span class="nacts">${n.actions.map(a => `<button type="button" class="eb na" data-entity="${tid}.a${n.id}.${a.key}" data-nact="${n.id}:${a.key}" tabindex="-1">${esc(a.label)}</button>`).join('')}</span>` : '';
  return `${noticeMark(n)}<span class="tx"><b>${esc(n.title)}</b>${n.body ? `<small>${esc(n.body)}</small>` : ''}${acts}</span>`;
}
const esc = t => String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const noticeMark = n => `<span class="ti-app" aria-hidden="true" style="--app:${n.app ? appColor(n.app) : 'var(--primary)'}">${(n.icon && NOTICE_ICONS[n.icon]?.()) || (n.app ? appIcon(n.app) : icon('bell'))}</span>`;
// the icons a notice may name (literal, for the build's icon check)
export const NOTICE_ICONS = { power: () => icon('power'), keyboard: () => icon('keyboard'), cards: () => icon('cards'), 'arrow-down-to-arc': () => icon('arrow-down-to-arc'), bell: () => icon('bell'), joker: () => icon('joker'), terminal: () => icon('terminal') };
