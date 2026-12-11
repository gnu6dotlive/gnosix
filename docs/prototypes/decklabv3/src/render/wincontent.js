// What a window shows (the v2's `windowContent`, v2:src/ui/01-windows.js:26):
// a sample face per application, so the desktop reads as a desktop. Drawn
// once per window; hidden from assistive technology (the window's title says
// what it is, the face is decoration). Colours come from the tokens only.
import { icon } from '../icons.js';

const lines = (n, w0 = 40) => Array.from({ length: n }, (_, k) => `<i class="ln" style="width:${w0 + (k * 37 % 45)}%"></i>`).join('');
const blocks = n => Array.from({ length: n }, (_, k) => `<i class="blk" style="width:${130 + (k * 53 % 90)}px;height:${80 + (k * 37 % 60)}px"></i>`).join('');

const FACES = {
  terminal: () => `<div class="term"><span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> cargo xtask ci
ci: 41 of 41 checks passed
overall: PASS
<span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> hyprctl -j monitors | jq '.[].reserved'
[44,10,10,10]
<span class="dim">~/Projects/gnosix</span> <span class="ok">❯</span> <span class="caret">█</span></div>`,
  code: () => `<div class="code">${['<b>pub fn</b> deck_profile(cards: &amp;[Card], m: f32) -&gt; Profile {', '    <i>// every contour point keeps the margin m</i>', '    <b>let</b> spans = cards.iter().map(|c| c.inflated_span(m));', '    Profile::from_envelope(spans, m)', '}', '', '<b>impl</b> Card {', '    <b>fn</b> inflated_top(&amp;self, m: f32, u: f32) -&gt; f32 { … }', '}']
    .map((l, i) => `<div><em>${i + 1}</em>${l}</div>`).join('')}</div>`,
  files: () => `<div class="fgrid">${['Documents', 'Images', 'Musique', 'Projects', 'Téléchargements', 'Vidéos'].map(n => `<span class="dir">${icon('folder')}<small>${n}</small></span>`).join('')}${['notes.md', 'deck.json'].map(n => `<span>${icon('file')}<small>${n}</small></span>`).join('')}</div>`,
  music: () => `<div class="player"><i class="cover"></i><div><b>Ardoise</b><small>Gnosix — 26.11</small><i class="prog"><i style="width:38%"></i></i></div></div>`,
  chat: () => `<div class="chat"><p class="them">On regarde le Deck ensemble ?</p><p class="me">Oui, la main en éventail d’abord.</p><p class="them">Et la cache par app.</p></div>`,
  mail: () => `<div class="mail">${[['Atelier', 'Revue du Deck, jeudi'], ['Forge', 'Pipeline réussi sur main'], ['Notes', 'Idées pour la Bar']].map(([f, s], i) => `<p${i ? '' : ' class="unread"'}><b>${f}</b><span>${s}</span></p>`).join('')}</div>`,
  calc: () => `<div class="calc"><output>1 312</output>${['7', '8', '9', '÷', '4', '5', '6', '×', '1', '2', '3', '−', '0', ',', '=', '+'].map(k => `<span>${k}</span>`).join('')}</div>`,
  photos: () => `<div class="photos">${Array.from({ length: 8 }, (_, k) => `<i style="--k:${k}"></i>`).join('')}</div>`,
  notes: () => `<div class="page"><i class="ln h"></i>${lines(6)}</div>`,
};
export function windowFace(app) {
  return (FACES[app] || (() => `<div class="page"><i class="ln h"></i>${lines(2, 60)}${blocks(6)}${lines(1, 70)}</div>`))();
}
