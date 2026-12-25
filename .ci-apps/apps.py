"""The six applications (showcase, forms, router, extras, diag, loads) and
synth1000 with the base and the new compiler, in -O1..-O4 with SSA off and on,
the bytes of each."""
import concurrent.futures, gzip, hashlib, os, re, shutil, subprocess, sys, tempfile
A, BIN = os.environ['APPS'], os.environ['BIN']; TMP = tempfile.mkdtemp()
APPS = {**{a: (a, 'main') for a in ('showcase', 'forms', 'router', 'extras', 'synth1000')}, 'diag': ('bench', 'diag'), 'loads': ('bench', 'loads')}
def compile_(side, a, l, s):
    d = tempfile.mkdtemp(dir=TMP); folder, main = APPS[a]
    r = subprocess.run([f'{BIN}/{side}', f'-O{l}', '--jobs=2', '-Dngx.prod=true', *(['-Dngx.locale=fr'] if a == 'extras' else []),
        '--packages', '.dart_tool/package_config.json', '-o', d + '/main.js', f'web/{main}.dart'],
        capture_output=True, text=True, env=dict(os.environ, DARTFORGE_JSPROD_SSA=s), cwd=f'{A}/a/{folder}')
    if r.returncode or not os.path.getsize(d + '/main.js'): raise RuntimeError(f'{side}: exit {r.returncode} {r.stderr[-400:]}')
    out = {f: open(f'{d}/{f}', 'rb').read() for f in sorted(os.listdir(d))}; shutil.rmtree(d); return out
def size(x):
    text = b''.join(x.values()); return len(text), len(gzip.compress(text, 9, mtime=0))
def one(job):
    a, l, s = job; n = f'{a} -O{l} ssa{s}'
    try:
        (p, z), (q, w) = (size(compile_(side, a, l, s)) for side in ('base', 'new'))
        return True, f'{n}: {p} -> {q} ({q - p:+}) gzip {z} -> {w} ({w - z:+})'
    except Exception as e: return False, f'{n}: FAILED {e}'
jobs = [(a, l, s) for a in APPS for l in (1, 2, 3, 4) for s in ('0', '1') if a != 'synth1000' or l in (2, 4)]; bad = 0
with concurrent.futures.ThreadPoolExecutor(3) as e:
    for ok, t in e.map(one, jobs): bad += not ok; print(t, flush=True)
print(f'APPS {len(jobs)} configurations, {bad} failed'); sys.exit(bool(bad))
