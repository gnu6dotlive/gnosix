// Identifiers derived from the state, never from a module counter (review v3 ·
// 01, defects 1 and 2). A fresh id is one past the largest numeric suffix among
// the ids already taken with that prefix, so a restored state can never be
// overwritten, and there is nothing to reset after a reload.

export function freshId(prefix, taken) {
  let max = 0;
  for (const id of taken) {
    const s = String(id);
    if (!s.startsWith(prefix)) continue;
    const n = Number(s.slice(prefix.length));
    if (Number.isInteger(n) && n > max) max = n;
  }
  return prefix + (max + 1);
}
