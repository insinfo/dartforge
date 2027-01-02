#!/usr/bin/env python3
# gen.py: c.dart with 32 function texts, and the forms written by hand (hand/FORM.TEXTS.js; every file prints `name(RunTime): v ns` and @@DONE)
import os, re
js = ['(x ^ K) >>> 0', 'x + K', 'x - K', '(x | K) >>> 0', '(x & K) >>> 0', 'K - x', 'x + K + 1', '(x ^ (K + 1)) >>> 0']
js += [f'x + K + {i}' if i % 2 else f'(x ^ (K + {i})) >>> 0' for i in range(8, 32)]
dart = [t.replace('K', 'k').replace(' >>> 0', '') for t in js]
dart = [re.sub(r'^\((.*)\)$', r'\1', t) if t.count('(') == 1 else t for t in dart]
s = open('c.dart').read()
body = '\n'.join(f"  {i if i < 31 else '_'} => (x) => {t}," for i, t in enumerate(dart))
s = re.sub(r'switch \(kind\) \{\n.*?\n\};', lambda m: 'switch (kind) {\n' + body + '\n};', s, flags=re.S)
s = s.replace('for (var i = 0; i < 8; i++) texts', 'for (var i = 0; i < (texts > 8 ? 32 : 8); i++) texts').replace('of 2, 3, 4 and 8 texts', 'of 2, 3, 4, 8 and 32 texts')
open('c32.dart', 'w').write(s)
loop = 'let s = 0, f; const m = fs.length - 1; for (let i = 0; i < n; i++) s = (s + %s) & 16777215; return s;'
def form(name, texts):
    used = max(texts, 1)
    if name == 'plain':
        pre = "const R = Symbol('rti'), T = { kind: 1 }; const fn = (f, t) => { f[R] = t; return f; };"
        mk = [f'fn((x) => {t.replace("K", "k")}, T)' for t in js]; call = 'fs[i & m](i)'
    elif name == 'classes':
        pre = '\n'.join(f'class C{i} {{ constructor(k) {{ this.k = k; }} $1(x) {{ return {t.replace("K", "this.k")}; }} }}' for i, t in enumerate(js))
        mk = [f'new C{i}(k)' for i in range(32)]; call = 'fs[i & m].$1(i)'
    else:
        # the group has the texts that reach the call, and no other
        pre = 'class K { constructor(t, k) { this.t = t; this.k = k; } }\n' + '\n'.join(f'function f{i}(f, x) {{ return {t.replace("K", "f.k")}; }}' for i, t in enumerate(js))
        mk = [f'new K({i}, k)' for i in range(32)]
        if name == 'tagswitch':
            pre += '\nfunction call(f, x) { switch (f.t) { ' + ' '.join(f'case {i}: return f{i}(f, x);' for i in range(used - 1)) + f' default: return f{used - 1}(f, x); }} }}'
            call = 'call(fs[i & m], i)'
        else:
            e = f'f{used - 1}(f, i)'
            for i in reversed(range(used - 1)): e = f'f.t === {i} ? f{i}(f, i) : {e}'
            call = f'(f = fs[i & m], {e})'
    mk = '\n'.join(f'  {"case %d" % i if i < 31 else "default"}: return {t};' for i, t in enumerate(mk))
    return f"""(function () {{ 'use strict';
{pre}
const make = (kind, k) => {{ switch (kind) {{
{mk}
}} }};
function run(fs, n) {{ {loop % call} }}
function create(n) {{ for (let i = 0; i < n; i++) keep[i & 63] = make(0, i); }}
const texts = {texts}, one = make(0, 5), fs = [], keep = new Array(64).fill(null);
for (let i = 0; i < (texts > 8 ? 32 : 8); i++) fs.push(texts === 0 ? one : make(i % texts, i + 1));
let best = 1e9, c = 1e9, check = 0;
for (let r = 0; r < 8; r++) {{ const a = performance.now(); check ^= run(fs, 2e7); best = Math.min(best, (performance.now() - a) / 20); }}
for (let r = 0; r < 8; r++) {{ const a = performance.now(); create(3e6); c = Math.min(c, (performance.now() - a) / 3); }}
console.log('call(RunTime): ' + best.toFixed(3) + ' ns'); console.log('create(RunTime): ' + c.toFixed(3) + ' ns'); console.log('check ' + check); console.log('@@DONE');
}})();
"""
os.makedirs('hand', exist_ok=True)
for name in ('plain', 'classes', 'tagswitch', 'tagif'):
    for t in (0, 1, 2, 3, 4, 8, 32): open(f'hand/h.{name}.0.{t}.js', 'w').write(form(name, t))
