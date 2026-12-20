// Methods kept by both compilers, paired by class and name, by how much larger ours is:
//   NODE_PATH=<node_modules with @babel/parser> node scripts/js-methods-against-dart2js.mjs OURS_READABLE.js DART2JS_READABLE.js [N]
// (`dartforge-jsprod --no-minify` and `dart compile js --no-minify`; docs/JS-PRODUCAO-TAMANHO.md §23.5).
import fs from 'node:fs';
import { createRequire } from 'node:module';
const { parse } = createRequire(import.meta.url)('@babel/parser');
const [oursFile, theirsFile, n = 25] = process.argv.slice(2);
const read = (f) => fs.readFileSync(f, 'latin1');
const walk = (node, visit, parent) => {
  if (!node || typeof node.type !== 'string') return;
  visit(node, parent);
  for (const k of Object.keys(node)) {
    if (k === 'loc') continue;
    const c = node[k];
    if (Array.isArray(c)) c.forEach((x) => walk(x, visit, node)); else if (c && typeof c === 'object' && c.type) walk(c, visit, node);
  }
};
const key = (k) => (k?.type === 'Identifier' ? k.name : k?.type === 'StringLiteral' ? k.value : null);
const ours = new Map(), theirs = new Map();
{ const t = read(oursFile), ast = parse(t, { errorRecovery: true });
  walk(ast.program, (node) => {
    if (/^Class(Expression|Declaration)$/.test(node.type) && node.id) for (const m of node.body.body) {
      const name = key(m.key); if (!name || m.type !== 'ClassMethod') continue;
      const k = `${node.id.name}.${m.static ? 'static ' : ''}${name}`; ours.set(k, (ours.get(k) ?? 0) + (m.end - m.start));
    }
  }); }
{ const t = read(theirsFile), ast = parse(t, { errorRecovery: true });
  walk(ast.program, (node) => {
    // A.Foo.prototype = { … }
    if (node.type === 'AssignmentExpression' && node.right.type === 'ObjectExpression' && node.left.type === 'MemberExpression' && key(node.left.property) === 'prototype') {
      const cls = key(node.left.object.property ?? node.left.object);
      for (const m of node.right.properties) {
        const name = key(m.key)?.replace(/\$\d+$/, '').replace(/^(get|set)\$/, ''); if (!name) continue;
        const k = `${cls}.${name}`; theirs.set(k, (theirs.get(k) ?? 0) + (m.end - m.start));
      }
    }
  }); }
const rows = [];
for (const [k, a] of ours) { const b = theirs.get(k); if (b) rows.push([a - b, a, b, k]); }
rows.sort((x, y) => y[0] - x[0]);
const sum = (i) => rows.reduce((s, r) => s + r[i], 0);
console.log(`paired ${rows.length} of ${ours.size} ours and ${theirs.size} theirs; ours ${sum(1)} bytes against ${sum(2)} in the paired methods`);
for (const r of rows.slice(0, n)) console.log(`${String(r[0]).padStart(6)} ${String(r[1]).padStart(6)} ${String(r[2]).padStart(6)}  ${r[3]}`);
