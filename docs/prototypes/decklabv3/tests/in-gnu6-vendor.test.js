// in.gnu6's extrusion, embedded under src/vendor/in-gnu6: the bytes are the
// ones the lock names (tools/vendor-in-gnu6.mjs wrote them), nothing else
// lives there, and each file says where it comes from.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';

const DIR = new URL('../src/vendor/in-gnu6/', import.meta.url);
const lock = JSON.parse(readFileSync(new URL('lock.json', DIR), 'utf8'));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');

test('every embedded file is the one the lock names, at the lock\'s commit', () => {
  assert.match(lock.commit, /^[0-9a-f]{40}$/);
  const names = Object.keys(lock.files);
  assert.ok(names.length >= 2);
  for (const name of names) {
    const text = readFileSync(new URL(name, DIR), 'utf8');
    assert.equal(sha256(text), lock.files[name].sha256, `${name}: edited by hand? re-vendor instead`);
    assert.ok(text.startsWith(`// in.gnu6 ${lock.files[name].source} at ${lock.commit},`), `${name}: provenance header`);
  }
});

test('nothing else lives beside them', () => {
  assert.deepEqual(readdirSync(DIR).sort(), [...Object.keys(lock.files), 'lock.json'].sort());
});

test('the embedded files import only each other', () => {
  for (const name of Object.keys(lock.files)) {
    for (const line of readFileSync(new URL(name, DIR), 'utf8').split('\n').filter(l => /^\s*import\b/.test(l))) {
      const spec = line.match(/from '([^']+)';$/)?.[1];
      assert.ok(spec && spec.startsWith('./') && spec.slice(2) in lock.files, `${name}: ${line}`);
    }
  }
});
