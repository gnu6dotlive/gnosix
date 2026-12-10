// The notifications: one list, newest first, kept by the notification
// centre (the Bar's Notifications panel); a toast is how a new one shows, for
// a while, unless « Ne pas déranger » is on. Pure.

export const MAX_NOTICES = 50;
export const createNotices = () => ({ list: [], seq: 0 });

// A notice: { id, app (an app id or null), title, body, icon (a Tabler name or
// null: the app's), at (ms) }. The oldest go past MAX_NOTICES.
export function addNotice(N, { app = null, title, body = '', icon = null, at = Date.now() }) {
  const n = { id: ++N.seq, app, title: String(title), body: String(body), icon, at };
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
  }
  return e;
}
