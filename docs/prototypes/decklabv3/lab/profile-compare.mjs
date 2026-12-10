// Draws the stepped v2 contour beside the v3 one shape, for the review:
//   node lab/profile-compare.mjs out.svg
import { writeFileSync } from 'node:fs';
import { deckProfile } from '../src/topology/material.js';
import * as PR from '../src/topology/profile.js';

const M = 6, FILLET = 24, ROUND = 8, n = 7, hovered = 1;
const cards = [];
for (let i = 0; i < n; i++) {
  const d = Math.abs(i - hovered), s = d === 0 ? 1.5 : d === 1 ? 1.22 : 1;
  const a = 24 * s, b = 34 * s, rot = (i - (n - 1) / 2) * 2.5 * Math.PI / 180;
  cards.push({ u: 140 + i * 58, v: 10 + b + (d === 0 ? 14 : d === 1 ? 6 : 0), a, b, r: 5 * s, th: -rot });
}
const W = 620, H = 190, base = 170;
const v2 = deckProfile(cards, { m: M, k: 8, fillet: FILLET });
const v3 = PR.sideProfile([PR.cardsContributor(cards, M)], { fillet: FILLET, round: ROUND, len: W });
const path = (Hf, lo, hi) => {
  let d = `M${lo} ${base}`;
  for (let u = lo; u <= hi; u += 0.5) d += ` L${u.toFixed(1)} ${(base - Math.max(0, Hf(u))).toFixed(1)}`;
  return d + ` L${hi} ${base} Z`;
};
const cardSvg = c => {
  const deg = -c.th * 180 / Math.PI;
  return `<rect x="${(c.u - c.a).toFixed(1)}" y="${(base - c.v - c.b).toFixed(1)}" width="${(2 * c.a).toFixed(1)}" height="${(2 * c.b).toFixed(1)}" rx="${c.r}" transform="rotate(${deg.toFixed(2)} ${c.u} ${base - c.v})" fill="#f3efe4" stroke="#8a8578"/>`;
};
const panel = (title, d, err, dy) => `
<g transform="translate(0 ${dy})">
  <rect width="${W}" height="${H}" fill="#14141a"/>
  <path d="${d}" fill="#2b2a33" stroke="#c2c1ff" stroke-width="1.5"/>
  ${cards.map(cardSvg).join('')}
  <line x1="0" y1="${base}" x2="${W}" y2="${base}" stroke="#55545f"/>
  <text x="12" y="22" fill="#e8e6f0" font-family="sans-serif" font-size="14" font-weight="600">${title}</text>
  <text x="12" y="40" fill="${err ? '#ff9aa2' : '#9be3b0'}" font-family="sans-serif" font-size="12">${err || 'contrôle : régulier, marge tenue'}</text>
</g>`;
const e2 = PR.regularityErrors(PR.sample(v2.H, v2.lo, v2.hi), { fillet: FILLET, round: ROUND })[0];
const e3 = [...PR.regularityErrors(v3.v, { fillet: FILLET, round: ROUND }), ...PR.marginErrors(v3.v, cards, M)][0];
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${2 * H + 10}" viewBox="0 0 ${W} ${2 * H + 10}">
${panel('v2 — smax k = 8, pieds seuls', path(v2.H, v2.lo, v2.hi), e2 && 'contrôle : ' + e2, 0)}
${panel('v3 — forme unique : fermeture 24, ouverture 8', path(v3.H, v3.lo, v3.hi), e3, H + 10)}
</svg>`;
writeFileSync(process.argv[2] || 'profile-compare.svg', svg);
