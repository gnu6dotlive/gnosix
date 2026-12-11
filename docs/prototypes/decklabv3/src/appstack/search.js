// The AppStack's search and layout, pure (tranche 8n).
//
// Ported from the shell, not reinvented: the query grammar and the fuzzy
// score from `gnos-ux-gpui/src/product_application_search.rs`, the field's
// intent and the `@` proposal from `deck/stack_modes.rs` (operator decision
// 2026-11-12: the modes are hidden and proposed on `@`), the sections from
// `deck/stack_content.rs` (the frequent row, then A–Z under grouped letter
// headings; while searching, no heading and no empty column). The lab's
// categories are v2's four suits (`v2:src/catalog.js:4`). The last rubric,
// « ★ Jokers », is v2's too (8u, `v2:src/ui/04-panels.js:13-22`): the
// macros of the table, searched by name, never in « Tout ».
export const JOKERS = 'jokers';

// The modes, in the shell's order (U02): letter, key, label (French; the
// English comes from the i18n catalogue), the catalogue field it reads.
export const MODES = [
  ['n', 'name', 'Nom', null],
  ['c', 'categories', 'Catégorie', 'catLabel'],
  ['k', 'keywords', 'Mots-clés', 'keywords'],
  ['d', 'description', 'Description', 'description'],
  ['e', 'exec', 'Commande', 'exec'],
  ['t', 'terminal', 'Terminal', null],
  ['w', 'class', 'Classe de fenêtre', 'wmclass'],
  ['g', 'generic', 'Nom générique', 'generic'],
  ['i', 'id', 'Identifiant', 'id'],
];
const modeOf = letter => MODES.find(m => m[0] === letter) || null;
export const prefixOf = letter => (letter === 'n' ? '' : `@${letter} `);

// The query: a recognised `@x ` prefix selects a mode, else the name.
export function parseQuery(input) {
  const normalized = String(input).split(/\s+/).filter(Boolean).join(' ');
  for (const [letter] of MODES) {
    const prefix = `@${letter} `;
    if (normalized === prefix.trimEnd()) return { mode: letter, text: '' };
    if (normalized.startsWith(prefix)) return { mode: letter, text: normalized.slice(prefix.length) };
  }
  return { mode: 'n', text: normalized };
}

// What the field holds: browsing (empty), proposing (`@` and a token, no
// space yet), a search, or an unknown mode (which searches nothing: no guess).
export function fieldIntent(text) {
  const t = String(text).trimStart();
  if (!t.trim()) return { kind: 'browse' };
  if (t.startsWith('@')) {
    const after = t.slice(1), sp = after.indexOf(' ');
    if (sp < 0) return { kind: 'proposing', token: after };
    const token = after.slice(0, sp);
    return token.length === 1 && modeOf(token) ? { kind: 'search', query: parseQuery(text) } : { kind: 'unknown' };
  }
  return { kind: 'search', query: parseQuery(text) };
}

// The modes proposed for a token: the one its letter names first, then those
// whose label begins with it (`label` gives the shown, translated label).
export function propose(token, label = m => m[2]) {
  const tk = String(token).toLowerCase();
  if (!tk) return MODES.map(m => m[0]);
  const out = [];
  if (tk.length === 1 && modeOf(tk)) out.push(tk);
  for (const m of MODES) if (!out.includes(m[0]) && label(m).toLowerCase().startsWith(tk)) out.push(m[0]);
  return out;
}

// The field after a mode is chosen: while proposing, the prefix alone; on a
// query, the query in that mode (its old prefix replaced).
export function withMode(text, letter) {
  if (fieldIntent(text).kind === 'proposing') return prefixOf(letter);
  const t = String(text).trimStart(), m = t.match(/^@([a-z]) /);
  const bare = m && modeOf(m[1]) ? t.slice(3) : t;
  return prefixOf(letter) + bare;
}

// The shell's fuzzy score, term by term: exact, prefix, substring, then the
// letters in order (fewer gaps, earlier, better). null = no match.
function termScore(candidate, term) {
  if (candidate === term) return 10000;
  if (candidate.startsWith(term)) return Math.max(0, 9000 - (candidate.length - term.length));
  const at = candidate.indexOf(term);
  if (at >= 0) return Math.max(0, 8000 - at * 10 - (candidate.length - term.length));
  let cursor = 0, first = -1, last = 0;
  for (const ch of term) {
    const found = candidate.indexOf(ch, cursor);
    if (found < 0) return null;
    if (first < 0) first = found;
    last = found; cursor = found + 1;
  }
  const span = last - first + 1, gaps = Math.max(0, span - term.length);
  return Math.max(0, 5000 - gaps * 10 - first);
}
export function fuzzyScore(candidate, query) {
  const c = String(candidate ?? '').toLowerCase(), terms = String(query).toLowerCase().split(/\s+/).filter(Boolean);
  let total = 0;
  for (const t of terms) { const s = termScore(c, t); if (s == null) return null; total += s; }
  return total;
}
// A mode's field scores ten times the name, and the name still counts.
function specialized(values, name, text) {
  const primary = values.map(v => (v ? fuzzyScore(v, text) : null)).filter(v => v != null);
  const p = primary.length ? Math.max(...primary) : null, n = fuzzyScore(name, text);
  if (p != null) return p * 10 + (n ?? 0);
  return n;
}
export function searchScore(app, query) {
  if (query.mode === 't' && !app.terminal) return null;
  if (!query.text) return 0;
  if (query.mode === 'n' || query.mode === 't') return fuzzyScore(app.name, query.text);
  const field = modeOf(query.mode)[3], v = app[field];
  return specialized(Array.isArray(v) ? v : [v], app.name, query.text);
}

const byName = (a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()) || a.id.localeCompare(b.id);
export const initial = name => { const c = String(name).normalize('NFD').replace(/\p{M}/gu, '')[0]?.toUpperCase() || '#'; return /[A-Z]/.test(c) ? c : '#'; };

// What the AppStack holds. catalog: [{ id, name, cat, … }] in display
// language; opts: { text, cat ('all' or a category), hidden: Set, frequency:
// { id: launches }, cols, cats: the category order, jokers: [{ id, name }]
// in table order, id = `joker:<macro>` }.
// Returns the intent, the proposals, the rail (with counts while searching),
// the sections ({ heading, ids }) and the flat order of the tiles (the cursor's).
export function stackContent(catalog, opts) {
  const { text = '', cat = 'all', hidden = new Set(), frequency = {}, cols = 6, cats = [], jokers = [] } = opts;
  const apps = catalog.filter(a => !hidden.has(a.id));
  const intent = fieldIntent(text);
  const query = intent.kind === 'search' ? intent.query : intent.kind === 'unknown' ? null : parseQuery('');
  const searching = intent.kind === 'search';
  const scored = query ? apps.map(a => [a, searchScore(a, query)]).filter(([, s]) => s != null) : [];
  // a joker has only a name: another mode finds none (K3)
  const jscored = query && (query.mode === 'n' || !query.text) ? jokers.map(j => [j, query.text ? fuzzyScore(j.name, query.text) : 0]).filter(([, s]) => s != null) : [];
  const inCat = c => c === 'all' ? () => true : a => a.cat === c;
  // the rail: All, then the categories that hold an application (a category
  // the catalogue has none of is not offered); counts only while searching
  const present = cats.filter(c => apps.some(a => a.cat === c));
  // and « ★ Jokers » last, always (K1): with no macro it is marked empty
  const rail = ['all', ...present, JOKERS].map(c => {
    const count = c === JOKERS ? jscored.length : scored.filter(([a]) => inCat(c)(a)).length;
    if (c === JOKERS && !searching && intent.kind !== 'unknown') return { cat: c, count: null, empty: !jokers.length };
    return { cat: c, count: searching || intent.kind === 'unknown' ? count : null, empty: (searching || intent.kind === 'unknown') && !count };
  });
  const scope = rail.some(r => r.cat === cat) ? cat : 'all';
  let sections;
  if (scope === JOKERS) {
    // table order while browsing, the score while searching; no heading (K2)
    const hits = searching ? [...jscored].sort(([a, x], [b, y]) => y - x || jokers.indexOf(a) - jokers.indexOf(b)) : jscored;
    sections = [{ heading: null, ids: hits.map(([j]) => j.id) }];
  } else if (searching || intent.kind === 'unknown') {
    const hits = scored.filter(([a]) => inCat(scope)(a)).sort(([a, x], [b, y]) => y - x || byName(a, b)).map(([a]) => a.id);
    sections = [{ heading: null, ids: hits }];
  } else {
    sections = [];
    const list = apps.filter(inCat(scope)).sort(byName);
    if (scope === 'all') {
      const freq = list.filter(a => frequency[a.id] > 0).sort((a, b) => frequency[b.id] - frequency[a.id] || byName(a, b)).slice(0, cols);
      if (freq.length) sections.push({ heading: 'Fréquentes', ids: freq.map(a => a.id), frequent: true });
    }
    // consecutive letters share a heading until they fill a row
    const groups = [];
    for (const a of list) {
      const k = initial(a.name), g = groups[groups.length - 1];
      if (g && g.last !== k && g.ids.length < cols && g.ids.length + list.filter(x => initial(x.name) === k).length <= cols) { g.last = k; g.ids.push(a.id); }
      else if (g && g.last === k) g.ids.push(a.id);
      else groups.push({ first: k, last: k, ids: [a.id] });
    }
    for (const g of groups) sections.push({ heading: g.first === g.last ? g.first : `${g.first}–${g.last}`, ids: g.ids });
  }
  const order = sections.flatMap(s => s.ids);
  const proposals = intent.kind === 'proposing' ? propose(intent.token, opts.label) : [];
  return { intent: intent.kind, query, searching, rail, scope, sections, order, proposals };
}
