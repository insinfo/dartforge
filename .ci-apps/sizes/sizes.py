"""The bytes and gzip bytes that the type of JavaScript objects and of typed data (JS169, JS171) adds, by level, with
the size of dart2js next to them: programs with typed lists and the six applications."""
import concurrent.futures, gzip, os, shutil, subprocess, sys, tempfile
A, J, L = os.environ['APPS'], os.environ['JSPROD'], os.path.abspath(os.path.dirname(__file__)); TMP = tempfile.mkdtemp()
APPS = {**{a: (f'{A}/a/{a}', 'web/main.dart') for a in ('showcase', 'forms', 'router', 'extras')},
        'diag': (f'{A}/a/bench', 'web/diag.dart'), 'loads': (f'{A}/a/bench', 'web/loads.dart'),
        **{f[:-5]: (L, f) for f in sorted(os.listdir(L)) if f.endswith('.dart') and not f.startswith('nul')}}
def compile_(a, l, how):
    d = tempfile.mkdtemp(dir=TMP); folder, main = APPS[a]; defines = [] if folder == L else ['-Dngx.prod=true'] + (['-Dngx.locale=fr'] if a == 'extras' else [])
    packages = [] if folder == L else ['--packages', '.dart_tool/package_config.json']
    if how == 'dart2js': c = ['dart', 'compile', 'js', f'-O{l}', '--no-source-maps', *defines, *(['--packages=' + packages[1]] if packages else []), '-o', d + '/main.js', main]
    else: c = [J, f'-O{l}', '--jobs=2', *defines, *packages, '-o', d + '/main.js', main]
    r = subprocess.run(c, capture_output=True, text=True, cwd=folder, timeout=900, env=dict(os.environ, **({} if how in ('new', 'dart2js') else {'DARTFORGE_JSPROD_FOREIGN_TEXT': '0'})))
    if r.returncode or not os.path.getsize(d + '/main.js'): raise RuntimeError(f'{how}: exit {r.returncode} {(r.stderr + r.stdout)[-400:]}')
    o = [open(f'{d}/{f}', 'rb').read() for f in sorted(os.listdir(d)) if f.endswith('.js')]; shutil.rmtree(d)
    return sum(map(len, o)), sum(len(gzip.compress(v, 9)) for v in o)
def one(job):
    a, l = job
    try:
        (b, bg), (n, ng), (d, dg) = (compile_(a, l, h) for h in ('base', 'new', 'dart2js'))
        return True, f'SIZE {a} O{l} base {b} {bg} new {n} {ng} added {n - b:+} {ng - bg:+} dart2js {d} {dg}'
    except Exception as e: return False, f'SIZE {a} O{l} FAILED {e}'
bad = 0
with concurrent.futures.ThreadPoolExecutor(3) as e:
    for ok, t in e.map(one, [(a, l) for a in APPS for l in (1, 2, 3, 4)]): bad += not ok; print(t, flush=True)
print(f'SIZES-DONE bad={bad}'); sys.exit(bool(bad))
