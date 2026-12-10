// The notifications: one list, newest first, kept by the notification
// centre (the Bar's Notifications panel); a toast is how a new one shows, for
// a while, unless « Ne pas déranger » is on. Pure.
//
// 8p, from the shell (`gnos-notifications`, not the v2, which has none of
// it): a rule per application (prefs.rs `AppRule`), the urgency and the
// critical that passes « Ne pas déranger » (`toast_through`), actions that
// close the notification unless it is resident (store.rs N06), and the
// centre grouped by application (notification_centre.rs N15).

export const MAX_NOTICES = 50;
export const createNotices = () => ({ list: [], seq: 0 });

export const URGENCIES = ['low', 'normal', 'critical'];
export const RULES = ['show', 'silent', 'off'];
// the shell's grouping: a folded group previews its three newest
export const PREVIEW = 3;

// Actions as the wire sends them, paired: an empty or repeated key is dropped
// (the first wins); so is a key with no label.
export function pairActions(list = []) {
  const out = [];
  for (const a of list) {
    const [key, label] = Array.isArray(a) ? a : [a?.key, a?.label];
    if (!key || label == null || out.some(x => x.key === key)) continue;
    out.push({ key: String(key), label: String(label) });
  }
  return out;
}

// A notice: { id, app (an app id or null), title, body, icon (a Tabler name or
// null: the app's), at (ms), urgency, actions, resident }. The oldest go past
// MAX_NOTICES.
export function addNotice(N, { app = null, title, body = '', icon = null, at = Date.now(), urgency = 'normal', actions = [], resident = false }) {
  const n = { id: ++N.seq, app, title: String(title), body: String(body), icon, at,
    urgency: URGENCIES.includes(urgency) ? urgency : 'normal', actions: pairActions(actions), resident: !!resident };
  N.list.unshift(n);
  if (N.list.length > MAX_NOTICES) N.list.length = MAX_NOTICES;
  return n;
}
export function dismissNotice(N, id) {
  const i = N.list.findIndex(n => n.id === id);
  if (i < 0) return false;
  N.list.splice(i, 1);
  return true;
}
export const clearNotices = N => { N.list.length = 0; };
export const noticeById = (N, id) => N.list.find(n => n.id === id) || null;
// a new notice shows as a toast unless « Ne pas déranger » or the toasts are off
export const toastShows = ({ dnd, toasts }) => !dnd && toasts !== false;

// An application's rule; an application with no rule (or a notice of the lab
// itself, app null) is shown.
export const ruleOf = (prefs, app) => (app && RULES.includes(prefs.notifRules?.[app]) ? prefs.notifRules[app] : 'show');
// What happens to a notice as it arrives: kept (in the centre), and toasted.
// Off: not kept. Silent: kept, no toast. Show: a toast unless the toasts are
// off, or « Ne pas déranger » is on and it is not a critical that may pass.
export function admit(prefs, n) {
  const rule = ruleOf(prefs, n.app);
  if (rule === 'off') return { keep: false, toast: false, rule };
  return { keep: true, toast: rule === 'show' && toastable(prefs, n), rule };
}
export const toastable = (prefs, n) => ruleOf(prefs, n.app) === 'show' && prefs.toasts !== false
  && (!prefs.dnd || (prefs.critThroughDnd !== false && n.urgency === 'critical'));

// An action invoked: the notice closes unless it is resident. null: no such
// notice or action.
export function invokeAction(N, id, key) {
  const n = noticeById(N, id);
  if (!n || !n.actions.some(a => a.key === key)) return null;
  const closed = !n.resident && dismissNotice(N, id);
  return { id, key, app: n.app, closed };
}
// every notice of one application (a group closed at once)
export function dismissGroup(N, app) {
  const keep = N.list.filter(n => (n.app || null) !== (app || null)), gone = N.list.length - keep.length;
  N.list.splice(0, N.list.length, ...keep);
  return gone;
}
// The centre's groups: by application, in the order their newest notice came
// (newest first); each newest first, its highest urgency.
export function groupNotices(list) {
  const groups = [];
  for (const n of list) {
    const key = n.app || null;
    let g = groups.find(x => x.app === key);
    if (!g) groups.push(g = { app: key, entries: [], urgency: 'low' });
    g.entries.push(n);
    if (URGENCIES.indexOf(n.urgency) > URGENCIES.indexOf(g.urgency)) g.urgency = n.urgency;
  }
  return groups;
}

export function noticeErrors(N) {
  const e = [], seen = new Set();
  if (N.list.length > MAX_NOTICES) e.push(`${N.list.length} notices kept (at most ${MAX_NOTICES})`);
  let prev = Infinity;
  for (const n of N.list) {
    if (seen.has(n.id)) e.push(`notice ${n.id} twice`);
    seen.add(n.id);
    if (!(n.id < prev)) e.push(`notice ${n.id} out of order`);
    prev = n.id;
    if (!n.title) e.push(`notice ${n.id} has no title`);
    if (n.id > N.seq) e.push(`notice ${n.id} beyond the sequence`);
    if (!URGENCIES.includes(n.urgency)) e.push(`notice ${n.id}: urgency ${n.urgency}`);
    const keys = (n.actions || []).map(a => a.key);
    if (keys.some(k => !k) || new Set(keys).size !== keys.length) e.push(`notice ${n.id}: actions ${keys.join()}`);
  }
  return e;
}
