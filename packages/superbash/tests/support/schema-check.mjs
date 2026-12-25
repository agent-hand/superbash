// 試験用の小さな JSON Schema（draft-07 の一部）の検査。
// superbash.schema.json の使う keyword だけを扱い、知らない keyword は誤りにする（黙って通さない）。
// 使い方: node schema-check.mjs <schema> <file>...  → stdout に { <file>: true|false } の JSON。
import { readFileSync } from 'node:fs';

const [schemaPath, ...files] = process.argv.slice(2);
const root = JSON.parse(readFileSync(schemaPath, 'utf8'));
const ANNOTATIONS = new Set(['$schema', '$id', 'title', 'description', 'default', 'definitions']);

function typeOf(v) {
  if (v === null) return 'null';
  if (Array.isArray(v)) return 'array';
  return typeof v;
}

function deref(ref) {
  if (!ref.startsWith('#/')) throw new Error(`unsupported $ref: ${ref}`);
  return ref
    .slice(2)
    .split('/')
    .reduce((n, k) => n[k], root);
}

function valid(s, v) {
  if (s.$ref !== undefined) return valid(deref(s.$ref), v);
  const t = typeOf(v);
  for (const [k, a] of Object.entries(s)) {
    if (ANNOTATIONS.has(k)) continue;
    let ok = true;
    switch (k) {
      case 'type':
        ok = a === t || (a === 'integer' && Number.isInteger(v));
        break;
      case 'enum':
        ok = a.some((e) => JSON.stringify(e) === JSON.stringify(v));
        break;
      case 'minLength':
        ok = t !== 'string' || [...v].length >= a;
        break;
      case 'pattern':
        ok = t !== 'string' || new RegExp(a, 'u').test(v);
        break;
      case 'minItems':
        ok = t !== 'array' || v.length >= a;
        break;
      case 'items':
        ok = t !== 'array' || v.every((e) => valid(a, e));
        break;
      case 'required':
        ok = t !== 'object' || a.every((p) => Object.hasOwn(v, p));
        break;
      case 'properties':
        ok =
          t !== 'object' ||
          Object.entries(a).every(([p, sub]) => !Object.hasOwn(v, p) || valid(sub, v[p]));
        break;
      case 'additionalProperties': {
        if (t !== 'object') break;
        const known = s.properties ?? {};
        const extra = Object.keys(v).filter((p) => !Object.hasOwn(known, p));
        ok = a === false ? extra.length === 0 : extra.every((p) => valid(a, v[p]));
        break;
      }
      case 'anyOf':
        ok = a.some((sub) => valid(sub, v));
        break;
      case 'not':
        ok = !valid(a, v);
        break;
      default:
        throw new Error(`unsupported keyword: ${k}`);
    }
    if (!ok) return false;
  }
  return true;
}

const out = {};
for (const f of files) {
  let v;
  try {
    v = JSON.parse(readFileSync(f, 'utf8'));
  } catch {
    out[f] = false;
    continue;
  }
  out[f] = valid(root, v);
}
process.stdout.write(JSON.stringify(out));
