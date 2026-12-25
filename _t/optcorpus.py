#!/usr/bin/env python3
"""The Windows form of optcorpus.py: the tree is the parent folder, the compilers are BIN/base.exe and BIN/opt3.exe.
First every configuration with --legacy-browsers (syntax, and the output against the file without it, kept as a hash);
then the file without it against the one of base.exe."""
import concurrent.futures, filecmp, hashlib, os, re, shutil, subprocess, sys
W = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace('\\', '/'); TREE = os.environ['TREE']; O = os.environ['OUT'].replace('\\', '/')
NODE = 'node'; C = W + '/corpus/js'; BIN = os.environ['BIN'].replace('\\', '/')
shutil.rmtree(O, ignore_errors=True); os.makedirs(O)
programs = []
for f in sorted(os.listdir(C)):
    m = f'{C}/{f}/main.dart' if os.path.isdir(f'{C}/{f}') else f'{C}/{f}'
    if m.endswith('.dart') and os.path.isfile(m): programs.append((re.sub(r'\.dart$', '', f), m, f'{C}/{f}/.dart_tool/package_config.json'))
def compile_(which, flags, ssa, m, pkg, out):
    os.makedirs(out)
    env = dict(os.environ, DARTFORGE_JSPROD_SSA=ssa)
    p = ['--packages', pkg] if os.path.isfile(pkg) else []
    r = subprocess.run([f'{BIN}/{which}.exe', *flags, '--jobs=2', *p, m, '-o', out + '/main.js'], capture_output=True, text=True, encoding='utf-8', errors='replace', env=env, cwd=C)
    return r.returncode, '\n'.join(l for l in r.stderr.splitlines() if not l.startswith('note'))
T3 = W + '/crates/emit_js_production/tests/'
GONE = ''.join(open(T3 + f).read() for t, f in (('opt2', 'polyfills/remove.js'), ('opt3', 'regexp/refuse.js')) if TREE >= t)
def run(js, old):
    pre = (GONE if old else '') + 'globalThis.self=globalThis;' + ('delete self.globalThis;' if old else '')
    try: r = subprocess.run([NODE, '-e', pre + 'require(process.argv[1])', js], capture_output=True, text=True, encoding='utf-8', timeout=120, errors='replace')
    except subprocess.TimeoutExpired: return 'timeout'
    return r.returncode, r.stdout, re.sub(r'\S*main\.js\S*|:\d+:\d+', '', '\n'.join(l for l in r.stderr.splitlines() if not re.match(r'\s+at |.*\bmain\.js', l))[:300])
def same(a, b):
    x, y = sorted(os.listdir(a)), sorted(os.listdir(b)); return x == y and all(filecmp.cmp(f'{a}/{f}', f'{b}/{f}', False) for f in x)
def digest(d): return [(f, hashlib.sha256(open(f'{d}/{f}', 'rb').read()).hexdigest()) for f in sorted(os.listdir(d))]
KEPT = {}
def legacy(job):
    (k, m, pkg), l, s = job; d = f'{O}/{k}/O{l}s{s}'; n = f'{k} O{l} s{s}'
    b = compile_(TREE, [f'-O{l}'], s, m, pkg, d + '/opt'); c = compile_(TREE, [f'-O{l}', '--legacy-browsers'], s, m, pkg, d + '/legacy'); KEPT[n] = (b, digest(d + '/opt'))
    try:
        if b[0]: return ('refused', '') if c == b else ('legacy', f'{n}: legacy {c} but default {b}')
        if c[0]: return 'legacy', f'{n}: legacy refused: {c[1][:300]}'
        p = subprocess.run([NODE, W + '/_t/es2017.js', *[f'{d}/legacy/{f}' for f in os.listdir(d + '/legacy') if f.endswith('.js')]], capture_output=True, text=True)
        if p.returncode: return 'syntax', f'{n}: {p.stdout.strip()}'
        for _ in range(2):
            x, y = run(d + '/opt/main.js', False), run(d + '/legacy/main.js', True)
            if x == y: return 'ok', ''
        return 'run', f'{n}: output differs\n   {str(x)[-300:]}\n   {str(y)[-300:]}'
    finally: shutil.rmtree(d)
def default(job):
    (k, m, pkg), l, s = job; d = f'{O}/{k}/O{l}s{s}'; n = f'{k} O{l} s{s}'; a = compile_('base', [f'-O{l}'], s, m, pkg, d + '/base'); same = (a, digest(d + '/base')) == KEPT[n]
    if same: shutil.rmtree(d); return ('refused' if a[0] else 'ok'), ''
    return 'default', f'{n}: default output DIFFERENT {a[1][:200]} | {KEPT[n][0][1][:200]}'
jobs = [(p, l, s) for p in programs if re.match(os.environ.get('ONLY', ''), p[0]) for l in (1, 2, 3, 4) for s in ('0', '1')]; bad = 0
for name, one in (('LEGACY', legacy), ('DEFAULT', default)):
    count = {}
    with concurrent.futures.ThreadPoolExecutor(int(sys.argv[1]) if len(sys.argv) > 1 else 3) as e:
        for i, (kind, text) in enumerate(e.map(one, jobs)):
            count[kind] = count.get(kind, 0) + 1
            if text: print(text, flush=True)
            if i % 200 == 199: print(f'-- {name} {i + 1}/{len(jobs)} {count}', flush=True)
    print(f'OPTCORPUS {name} {len(programs)} programs, {len(jobs)} configurations: {count}', flush=True); bad |= bool(set(count) - {'ok', 'refused'})
sys.exit(int(bad))
