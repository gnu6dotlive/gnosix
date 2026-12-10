// A tiny schema checker for stored state. A snapshot is data, never authority:
// it is checked whole before anything is applied, and refused whole when one
// part is wrong (review v3 · 01, defect 9: no half-applied import).
//
// A schema is a plain value:
//   'string' | 'number' | 'boolean' | 'any'
//   { nullable: schema }       null or the schema
//   { optional: schema }       absent, or the schema (in an object)
//   { array: schema }
//   { record: schema }         an object whose every value has the schema
//   { oneOf: [values] }
//   { object: { key: schema } } extra keys are refused
//   (v, path) => error | null  a custom check

export function check(schema, value, path = '$') {
  const errors = [];
  walk(schema, value, path, errors);
  return errors;
}

function walk(s, v, path, errors) {
  if (typeof s === 'function') { const e = s(v, path); if (e) errors.push(e); return; }
  if (typeof s === 'string') {
    if (s === 'any') return;
    if (s === 'number' ? !Number.isFinite(v) : typeof v !== s) errors.push(`${path}: expected ${s}`);
    return;
  }
  if ('nullable' in s) { if (v !== null) walk(s.nullable, v, path, errors); return; }
  if ('optional' in s) { if (v !== undefined) walk(s.optional, v, path, errors); return; }
  if ('oneOf' in s) { if (!s.oneOf.includes(v)) errors.push(`${path}: not one of ${s.oneOf.join(', ')}`); return; }
  if ('array' in s) {
    if (!Array.isArray(v)) { errors.push(`${path}: expected array`); return; }
    v.forEach((x, i) => walk(s.array, x, `${path}[${i}]`, errors));
    return;
  }
  const isObj = v !== null && typeof v === 'object' && !Array.isArray(v);
  if ('record' in s) {
    if (!isObj) { errors.push(`${path}: expected object`); return; }
    for (const [k, x] of Object.entries(v)) walk(s.record, x, `${path}.${k}`, errors);
    return;
  }
  if ('object' in s) {
    if (!isObj) { errors.push(`${path}: expected object`); return; }
    for (const [k, sub] of Object.entries(s.object)) walk(sub, v[k], `${path}.${k}`, errors);
    for (const k of Object.keys(v)) if (!(k in s.object)) errors.push(`${path}.${k}: unknown key`);
    return;
  }
  errors.push(`${path}: bad schema`);
}
