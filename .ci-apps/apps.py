"""The six applications (showcase, forms, router, extras, diag, loads) and
synth1000 with the base and the new compiler, in -O1..-O4 with SSA off and on,
byte by byte. A difference is printed as the statements that changed."""
import concurrent.futures, hashlib, os, re, shutil, subprocess, sys, tempfile
A, BIN = os.environ['APPS'], os.environ['BIN']; TMP = tempfile.mkdtemp()
APPS = {**{a: (a, 'main') for a in ('showcase', 'forms', 'router', 'extras', 'synth1000')}, 'diag': ('bench', 'diag'), 'loads': ('bench', 'loads')}
def compile_(side, a, l, s):
    d = tempfile.mkdtemp(dir=TMP); folder, main = APPS[a]
    r = subprocess.run([f'{BIN}/{side}', f'-O{l}', '--jobs=2', '-Dngx.prod=true', *(['-Dngx.locale=fr'] if a == 'extras' else []),
        '--packages', '.dart_tool/package_config.json', '-o', d + '/main.js', f'web/{main}.dart'],
        capture_output=True, text=True, env=dict(os.environ, DARTFORGE_JSPROD_SSA=s), cwd=f'{A}/a/{folder}')
    if r.returncode or not os.path.getsize(d + '/main.js'): raise RuntimeError(f'{side}: exit {r.returncode} {r.stderr[-400:]}')
    out = {f: open(f'{d}/{f}', 'rb').read() for f in sorted(os.listdir(d))}; shutil.rmtree(d); return out
def changes(x, y):
    d = tempfile.mkdtemp(dir=TMP); text = []
    for f in sorted(set(x) | set(y)):
        if x.get(f) == y.get(f): continue
        for n, b in (('x', x), ('y', y)): open(f'{d}/{n}', 'w').write(re.sub(r'([;{}])', r'\1\n', b.get(f, b'').decode('utf-8', 'replace')))
        text += [f'  {f}: {len(x.get(f, b""))} -> {len(y.get(f, b""))} bytes'] + ['  ' + t[:300] for t in subprocess.run(['diff', f'{d}/x', f'{d}/y'], capture_output=True, text=True).stdout.splitlines()[:30]]
    return '\n'.join(text)
def one(job):
    a, l, s = job; n = f'{a} -O{l} ssa{s}'
    try:
        x, y = compile_('base', a, l, s), compile_('new', a, l, s)
        h = hashlib.sha256(b''.join(y.values())).hexdigest()[:16]
        t = f'{n}: {"equal" if x == y else "DIFFERENT"} files {len(y)} bytes {sum(map(len, y.values()))} sha256 {h}'
        return x == y, t if x == y else t + '\n' + changes(x, y)
    except Exception as e: return False, f'{n}: FAILED {e}'
jobs = [(a, l, s) for a in APPS for l in (1, 2, 3, 4) for s in ('0', '1') if a != 'synth1000' or l in (2, 4)]; bad = 0
with concurrent.futures.ThreadPoolExecutor(3) as e:
    for ok, t in e.map(one, jobs): bad += not ok; print(t, flush=True)
print(f'APPS {len(jobs)} configurations, {bad} different or failed'); sys.exit(bool(bad))
