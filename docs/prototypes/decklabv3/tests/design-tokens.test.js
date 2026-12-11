import test from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const template = readFileSync(new URL('../template.html', import.meta.url), 'utf8');
const css = template.match(/<style>([\s\S]*?)<\/style>/)?.[1] || '';

test('the page CSS gets its fixed colors and radii from render tokens', () => {
  assert.doesNotMatch(css, /#[\da-f]{3,8}\b|rgba?\(/i, 'fixed color literal outside tokens.js');
  assert.doesNotMatch(css, /border-radius\s*:\s*[\d.]/i, 'fixed radius outside tokens.js');
  const source = new URL('../src/', import.meta.url).pathname;
  const files = dir => readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
    const file = join(dir, entry.name);
    return entry.isDirectory() ? files(file) : file.endsWith('.js') && !file.endsWith('/render/tokens.js') ? [file] : [];
  });
  for (const file of files(source)) {
    const text = readFileSync(file, 'utf8');
    assert.doesNotMatch(text, /#[\da-f]{3,8}\b|rgba?\(/i, file);
  }
});

test('component states have no CSS transition or added outline', () => {
  assert.doesNotMatch(css, /\btransition\s*:/i);
  assert.doesNotMatch(css, /\boutline\s*:\s*(?!none\b)[^;]+;/i);
  assert.match(css, /:focus-visible[^{}]*\{[^}]*box-shadow:\s*inset 0 0 0 2px var\(--primary\)/);
});
