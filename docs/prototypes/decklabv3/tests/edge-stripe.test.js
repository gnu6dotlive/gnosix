// gnosix.ds #1: a solid colour on one edge of an element (an accent stripe on
// the left of a selected row) is prohibited; each use was replaced by what it
// means. An underline stays allowed when it is horizontal, under the text and
// no wider than it: the lab draws those under the text alone (a text decoration, or a
// foot of the title's own box), never as a band across the whole control.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const template = readFileSync(new URL('../template.html', import.meta.url), 'utf8');
const css = template.match(/<style>([\s\S]*?)<\/style>/)?.[1] || '';
const source = new URL('../src/', import.meta.url).pathname;
const files = dir => readdirSync(dir, { withFileTypes: true }).flatMap(e => {
  const f = join(dir, e.name);
  return e.isDirectory() ? files(f) : f.endsWith('.js') ? [f] : [];
});
const texts = [['template.html', css], ...files(source).map(f => [f, readFileSync(f, 'utf8')])];

// an inset shadow pushed from one vertical edge, with no blur: a stripe
const SIDE_INSET = /inset\s+-?[1-9]\d*(?:\.\d+)?px\s+0(?:px)?\s+0(?:px)?\b/i;
// a border on one vertical side, two pixels or more: a stripe (a 1 px hairline divides, it marks nothing)
const SIDE_BORDER = /border-(?:left|right|inline-start|inline-end)\s*:\s*(?:[2-9]|\d{2,})\d*(?:\.\d+)?px/i;

test('no edge stripe in the lab: no inset side shadow, no thick side border', () => {
  for (const [name, text] of texts) {
    assert.doesNotMatch(text, SIDE_INSET, `${name}: an edge stripe (inset side shadow)`);
    assert.doesNotMatch(text, SIDE_BORDER, `${name}: an edge stripe (side border)`);
  }
});

test('a primary underline is a text decoration, never a band across the control', () => {
  assert.doesNotMatch(css, /inset\s+0\s+-?[1-9]\d*px\s+0\s+var\(--primary\)/i, 'a full-width primary underline');
  assert.match(css, /\.seg \[role=radio\]\[aria-checked=true\]\{[^}]*text-decoration:underline 2px var\(--primary\)/);
  // the group tab's title clips (ellipsis): its underline is a 2 px foot of the title's own box, as wide as the visible text
  assert.match(css, /\.gtab\[aria-selected=true\] \.tt\{[^}]*background:linear-gradient\(var\(--primary\),var\(--primary\)\) left bottom\/100% 2px no-repeat/);
});

test('the five meanings keep their replacements', () => {
  // 1 · where you are: the row of the page's matter, the bridge when it touches the page
  assert.match(css, /\.setnav \.nv\[aria-current=page\]\{background:var\(--surface-2\)/);
  assert.match(css, /\.panel\[data-join\]::before\{/);
  assert.match(css, /\.panel \.setpage\{[^}]*background:var\(--surface-2\)/);
  // 3 · among peers: the groove and its ridge
  assert.match(css, /\.epanel:has\(>\.eb\[aria-pressed\]\)\{[^}]*background:var\(--well\)/);
  // 4 · in force: one chip before the name
  assert.match(css, /#side \.preset\[aria-pressed=true\]::before\{[^}]*background:var\(--primary\)[^}]*mask:url/);
  // 5 · urgency: the chip row in the alert colour (AMD-001's mask, spaced over the height)
  assert.match(css, /\.nn\.crit::before\{[^}]*background:var\(--alert\)[^}]*mask:url\([^)]*M0 0L8 5L0 10Z[^)]*\) no-repeat space/);
});
