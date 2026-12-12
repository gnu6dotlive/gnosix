// Embeds in.gnu6's extrusion (and the analytic spring it stands on) and its
// matter law (MATTER-01/02: the sides' profile, which decklab's one shape runs) into
// src/vendor/in-gnu6/, where build.py takes it like any other module.
//
//   node tools/vendor-in-gnu6.mjs <path to an in.gnu6 checkout> <commit>
//
// The sources are read at the named commit (git show), never from a working
// tree; Node strips their types. One more transformation, declared here: each
// import specifier is rewritten to the sibling file, single-quoted, with its
// .js extension (the only import form build.py accepts). Any other import
// stops the tool. The lock (src/vendor/in-gnu6/lock.json) records the commit,
// the source bytes' hashes and the embedded bytes' hashes;
// tests/in-gnu6-vendor.test.js holds the files to it. Re-vendoring is a change
// made on purpose.

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { writeFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';

const [repo, commit] = process.argv.slice(2);
if (!repo || !commit) {
  console.error('usage: node tools/vendor-in-gnu6.mjs <in.gnu6 checkout> <commit>');
  process.exit(2);
}

const DIR = 'src/vendor/in-gnu6';
const FILES = [
  ['src/dynamics/spring-analytic.ts', 'spring-analytic.js'],
  ['src/topology/extrusion.ts', 'extrusion.js'],
  ['src/topology/matter.ts', 'matter.js'],
];
const SPECIFIERS = { '../dynamics/spring-analytic': './spring-analytic.js' };

const sha256 = text => createHash('sha256').update(text).digest('hex');
const full = execFileSync('git', ['-C', repo, 'rev-parse', '--verify', `${commit}^{commit}`], { encoding: 'utf8' }).trim();

const files = {};
for (const [source, target] of FILES) {
  const raw = execFileSync('git', ['-C', repo, 'show', `${full}:${source}`], { encoding: 'utf8' });
  const lines = stripTypeScriptTypes(raw, { mode: 'strip' }).split('\n').map((line, i) => {
    if (!/^\s*import\b/.test(line)) return line;
    const m = line.match(/^import\s+(\{[^}]*\})\s+from\s+"([^"]+)";\s*$/);
    if (!m || !(m[2] in SPECIFIERS)) throw new Error(`${source}:${i + 1}: an import the tool does not know: ${line.trim()}`);
    return `import ${m[1].replace(/\s+/g, ' ')} from '${SPECIFIERS[m[2]]}';`;
  });
  const header = `// in.gnu6 ${source} at ${full}, types stripped, imports to siblings. Do not edit: re-vendor (tools/vendor-in-gnu6.mjs).\n`;
  const embedded = header + lines.join('\n');
  writeFileSync(`${DIR}/${target}`, embedded);
  files[target] = { source, sourceSha256: sha256(raw), sha256: sha256(embedded) };
}

const lock = { component: 'in.gnu6 extrusion and matter', repository: 'in.gnu6', commit: full, files };
writeFileSync(`${DIR}/lock.json`, `${JSON.stringify(lock, null, 2)}\n`);
console.log(`in.gnu6 ${full.slice(0, 7)}: ${FILES.length} files embedded`);
