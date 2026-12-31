#!/usr/bin/env node
// What a production JavaScript file is made of, in bytes as written and as gzip
// charges them.
//
//   NODE_PATH=<node_modules with @babel/parser> node scripts/js-size-by-origin.mjs FILE.js [--map FILE.js.map] [--program TEXT] [--top 25]
//       [--pattern NAME=REGEX ...]
//
// The gzip cost is not an estimate from compressing each part alone: the script
// decodes the file's own `gzip -9` stream and charges every bit to the bytes it
// produced (a match is shared by the bytes it copies, the code tables by the
// whole block). The parts then add up to the compressed size.
//
// Origins: with a source map (dart2js), the source of each byte: `sdk`, `package`
// (ngx_next), `app`, or `none` for what the compiler wrote by itself. Without one
// (dartforge-jsprod), `runtime+sdk` up to the first `--program TEXT`, `program` after
// it, and `end tables` for the metadata before `main`. A file that is not minified has
// the line `// The program.` there, the default.
// `--pattern` adds what every match of a regular expression costs (a construct
// the emitter repeats: named arguments, late checks, lazy types…).
// Kinds: code of functions, the strings in it, the names and signatures of
// members, and the top level by its form (strings and tables, calls, the rest).
import fs from 'node:fs';
import zlib from 'node:zlib';
import { createRequire } from 'node:module';

const { parse } = createRequire(import.meta.url)('@babel/parser');
const args = process.argv.slice(2);
const option = (name) => (args.includes(name) ? args.splice(args.indexOf(name), 2)[1] : undefined);
const mapFile = option('--map'), programText = option('--program') ?? '// The program.', top = Number(option('--top') ?? 25);
const patterns = [];
for (let p; (p = option('--pattern')) !== undefined;) patterns.push(p);
const source = fs.readFileSync(args[0]);
const text = source.toString('latin1'); // one character per byte, so offsets are bytes

/** Bits that each byte of `data` takes in its gzip stream. */
function costs(data) {
  const z = zlib.deflateRawSync(data, { level: 9 }), bits = new Float64Array(data.length);
  let at = 0, out = 0;
  const read = (n) => { let v = 0; for (let i = 0; i < n; i++, at++) v |= ((z[at >> 3] >> (at & 7)) & 1) << i; return v; };
  const table = (lengths) => {
    const count = new Array(16).fill(0), next = new Array(16).fill(0), codes = new Map();
    for (const l of lengths) if (l) count[l]++;
    for (let l = 1, code = 0; l < 16; l++) { next[l] = code; code = (code + count[l]) << 1; }
    lengths.forEach((l, symbol) => { if (l) codes.set((1 << l) | next[l]++, symbol); });
    return codes;
  };
  const symbol = (codes) => { let c = 1; for (;;) { c = (c << 1) | read(1); const s = codes.get(c); if (s !== undefined) return s; } };
  const LB = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
  const LE = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
  const DE = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
  for (let last = 0; !last;) {
    const blockAt = at, blockOut = out;
    last = read(1);
    const type = read(2);
    let literals, distances;
    if (type === 0) {
      at = (at + 7) & ~7; const n = read(16); read(16);
      for (let i = 0; i < n; i++, out++) { bits[out] += 8; at += 8; }
    } else {
      if (type === 1) {
        literals = table(Array.from({ length: 288 }, (_, i) => (i < 144 ? 8 : i < 256 ? 9 : i < 280 ? 7 : 8)));
        distances = table(new Array(30).fill(5));
      } else {
        const nl = read(5) + 257, nd = read(5) + 1, nc = read(4) + 4, lengths = new Array(19).fill(0);
        [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].slice(0, nc).forEach((s) => { lengths[s] = read(3); });
        const codes = table(lengths), all = [];
        while (all.length < nl + nd) {
          const s = symbol(codes);
          if (s < 16) all.push(s);
          else if (s === 16) { const p = all.at(-1); for (let n = 3 + read(2); n--;) all.push(p); } else for (let n = s === 17 ? 3 + read(3) : 11 + read(7); n--;) all.push(0);
        }
        literals = table(all.slice(0, nl)); distances = table(all.slice(nl));
      }
      const overhead = at - blockAt;
      for (;;) {
        const start = at, s = symbol(literals);
        if (s === 256) break;
        if (s < 256) { bits[out++] += at - start; continue; }
        const n = LB[s - 257] + read(LE[s - 257]);
        read(DE[symbol(distances)]);
        for (let i = 0; i < n; i++) bits[out++] += (at - start) / n;
      }
      for (let i = blockOut; i < out; i++) bits[i] += overhead / (out - blockOut);
    }
  }
  if (out !== data.length) throw new Error(`decoded ${out} of ${data.length} bytes`);
  return bits;
}

/** The origin of every byte, by the source map. */
function mapped(file) {
  const map = JSON.parse(fs.readFileSync(file, 'utf8')), names = ['none'], of = new Uint8Array(text.length);
  const id = (name) => (names.includes(name) ? names.indexOf(name) : names.push(name) - 1);
  const sources = map.sources.map((s) => id(/^org-dartlang-sdk|dart-sdk/.test(s) ? 'sdk' : /ngx\/lib\/|ngx_next/.test(s) ? 'package' : /pub-cache|hosted/.test(s) ? 'other packages' : 'app'));
  const B64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  let line = 0, src = 0;
  const starts = [0]; for (let i = text.indexOf('\n'); i >= 0; i = text.indexOf('\n', i + 1)) starts.push(i + 1);
  const marks = [];
  for (const segments of map.mappings.split(';')) {
    let column = 0;
    for (const segment of segments ? segments.split(',') : []) {
      const v = []; let x = 0, shift = 0;
      for (const c of segment) { const d = B64.indexOf(c); x |= (d & 31) << shift; if (d & 32) shift += 5; else { v.push(x & 1 ? -(x >> 1) : x >> 1); x = shift = 0; } }
      column += v[0]; if (v.length > 1) src += v[1];
      marks.push([starts[line] + column, v.length > 1 ? sources[src] : 0]);
    }
    line++;
  }
  marks.forEach(([from, origin], i) => of.fill(origin, from, marks[i + 1]?.[0] ?? text.length));
  return [names, of];
}

/** The origin of every byte of a `dartforge-jsprod` file, by its order. */
function ordered(body) {
  const names = ['runtime+sdk', 'program', 'end tables'], of = new Uint8Array(text.length);
  const program = text.indexOf(programText); if (program < 0) throw new Error('without --map, --program needs a text of the program');
  of.fill(1, program);
  // After the last class or function of the program there is only metadata and `main`.
  const last = body.findLast((n) => /Class|Function/.test(n.type) || (n.type === 'VariableDeclaration' && n.declarations.some((d) => /Class|Function/.test(d.init?.type ?? ''))));
  if (last) of.fill(2, last.end);
  return [names, of];
}

const KINDS = ['other', 'function code', 'strings in code', 'member names, signatures', 'top level: strings, tables', 'top level: calls', 'top level: rest'];
const kind = new Uint8Array(text.length).fill(6), functions = [], strings = new Map(), tables = [];
const tree = parse(text, { sourceType: 'script', allowReturnOutsideFunction: true, errorRecovery: true }).program;
const isFunction = (n) => /Function|ObjectMethod|ClassMethod|ClassPrivateMethod/.test(n.type);
const fill = (n, k) => kind.fill(k, n.start, n.end);
let statements = [];
function walk(n, depth, parent, wrapper = false) {
  if (!n || typeof n.type !== 'string') return;
  if (isFunction(n) && !wrapper) {
    if (!depth) { fill(n, 3); functions.push(n); }
    fill(n.body, 1); depth++;
  } else if (!depth && n.type === 'CallExpression' && !isFunction(n.callee)) fill(n, 5);
  else if (!depth && /^(ClassBody|ObjectProperty)$/.test(n.type) && parent?.type !== 'CallExpression') fill(n, 3);
  else if (!depth && n.type === 'ArrayExpression') fill(n, 4);
  if (/^(StringLiteral|TemplateLiteral|RegExpLiteral|DirectiveLiteral)$/.test(n.type)) {
    fill(n, depth ? 2 : 4);
    const s = text.slice(n.start, n.end); strings.set(s, (strings.get(s) ?? 0) + 1);
    if (n.end - n.start > 300) tables.push(n);
    return;
  }
  // `(function () { … })()`: the wrapper of the file or of a library is not a function of the program.
  const called = n.type === 'CallExpression' && isFunction(n.callee) ? n.callee : n.type === 'CallExpression' && isFunction(n.callee.object ?? {}) ? n.callee.object : null;
  if (called && !depth && called.end - called.start > text.length / 3) {
    statements = called.body.body;
    for (const s of statements) walk(s, 0, called.body);
    return;
  }
  for (const key of Object.keys(n)) {
    if (key === 'loc' || key === 'extra' || key.endsWith('Comments')) continue;
    const c = n[key];
    if (Array.isArray(c)) c.forEach((x) => walk(x, depth, n)); else if (c && typeof c === 'object') walk(c, depth, n);
  }
}
for (const s of tree.body) walk(s, 0, tree);
const cost = costs(source), total = cost.reduce((a, b) => a + b, 0);
const [origins, origin] = mapFile ? mapped(mapFile) : ordered(statements.length ? statements : tree.body);
const cells = new Map();
for (let i = 0; i < text.length; i++) {
  const key = origin[i] * 16 + kind[i], c = cells.get(key) ?? [0, 0];
  c[0]++; c[1] += cost[i]; cells.set(key, c);
}
const kb = (n) => (n / 1000).toFixed(1).padStart(7), row = (name, c) => console.log(`${name.padEnd(46)}${kb(c[0])} kB ${kb(c[1] / 8)} kB gzip`);
const sum = (test) => [...cells].filter(([k]) => test(k >> 4, k & 15)).reduce((a, [, c]) => [a[0] + c[0], a[1] + c[1]], [0, 0]);
console.log(`${args[0]}: ${text.length} bytes, ${(total / 8).toFixed(0)} bytes of gzip stream, ${functions.length} functions`);
origins.forEach((o, i) => { row(o, sum((a) => a === i)); KINDS.forEach((k, j) => { const c = sum((a, b) => a === i && b === j); if (c[0]) row(`  ${k}`, c); }); });
console.log('--- by kind'); KINDS.forEach((k, j) => { const c = sum((_, b) => b === j); if (c[0]) row(k, c); });
const of = (n) => { let b = 0; for (let i = n.start; i < n.end; i++) b += cost[i]; return b / 8; };
console.log(`--- largest strings (${strings.size} distinct, ${[...strings.values()].reduce((a, b) => a + b, 0)} in all)`);
for (const n of tables.map((t) => [of(t), t]).sort((a, b) => b[0] - a[0]).slice(0, top)) console.log(`${kb(n[1].end - n[1].start)} kB ${kb(n[0])} kB gzip  ${text.slice(n[1].start, n[1].start + 90).replace(/\n/g, '\\n')}`);
console.log('--- largest functions');
for (const [b, n] of functions.map((f) => [of(f), f]).sort((a, b) => b[0] - a[0]).slice(0, top)) console.log(`${kb(n.end - n.start)} kB ${kb(b)} kB gzip  ${origins[origin[n.start]]}  ${text.slice(Math.max(0, n.start - 24), n.start + 70).replace(/\n/g, '\\n')}`);
if (patterns.length) {
  console.log('--- patterns');
  for (const p of patterns) {
    const [name, source] = [p.slice(0, p.indexOf('=')), p.slice(p.indexOf('=') + 1)];
    let n = 0, raw = 0, bits = 0;
    for (const m of text.matchAll(new RegExp(source, 'g'))) {
      n++; raw += m[0].length;
      for (let i = m.index; i < m.index + m[0].length; i++) bits += cost[i];
    }
    console.log(`${name.padEnd(34)}${String(n).padStart(7)} times ${kb(raw)} kB ${kb(bits / 8)} kB gzip`);
  }
}
// The top level outside functions, by statement: the tables and the calls that
// register what the classes need.
{
  const rows = [];
  for (const n of statements.length ? statements : tree.body) {
    let raw = 0, bits = 0;
    for (let i = n.start; i < n.end; i++) if (kind[i] >= 4) { raw++; bits += cost[i]; }
    if (raw) rows.push([bits / 8, raw, n]);
  }
  rows.sort((a, b) => b[0] - a[0]);
  console.log(`--- top level outside functions: ${rows.length} statements`);
  for (const [b, raw, n] of rows.slice(0, top)) console.log(`${kb(raw)} kB ${kb(b)} kB gzip  ${origins[origin[n.start]]}  ${text.slice(n.start, n.start + 110).replace(/\n/g, '\\n')}`);
}

