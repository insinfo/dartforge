"""corpus/js without the option: BIN/opt3.exe against BIN/base.exe, byte by byte, -O1..-O4, SSA off and on."""
import concurrent.futures, os, re, shutil, subprocess, sys
BIN = os.environ['BIN']; C = os.path.abspath('corpus/js'); O = '/tmp/defcorpus'; shutil.rmtree(O, ignore_errors=True)
jobs = []
for f in sorted(os.listdir(C)):
    m = f'{C}/{f}/main.dart' if os.path.isdir(f'{C}/{f}') else f'{C}/{f}'
    if m.endswith('.dart') and os.path.isfile(m): jobs += [(re.sub(r'\.dart$', '', f), m, f'{C}/{f}/.dart_tool/package_config.json', l, s) for l in '1234' for s in '01']
def one(job):
    k, m, pkg, l, s = job; r = []
    for b in ('base', 'opt3'):
        d = f'{O}/{k}-{l}-{s}/{b}'; os.makedirs(d)
        p = subprocess.run([f'{BIN}/{b}.exe', f'-O{l}', '--jobs=1', *(['--packages', pkg] if os.path.isfile(pkg) else []), m, '-o', d + '/main.js'], capture_output=True, text=True, errors='replace', env=dict(os.environ, DARTFORGE_JSPROD_SSA=s), cwd=C)
        r.append((p.returncode, '\n'.join(l for l in p.stderr.splitlines() if not l.startswith('note')), [(f, open(f'{d}/{f}', 'rb').read()) for f in sorted(os.listdir(d))]))
    shutil.rmtree(f'{O}/{k}-{l}-{s}')
    return ('refused' if r[0][0] else 'ok') if r[0] == r[1] and (r[0][0] or r[0][2]) else f'DIFFERENT {k} -O{l} ssa{s} {r[0][:2]} {r[1][:2]}'[:400]
n = {}
with concurrent.futures.ThreadPoolExecutor(4) as e:
    for x in e.map(one, jobs):
        n[x[:9]] = n.get(x[:9], 0) + 1
        if x.startswith('DIFF'): print(x, flush=True)
print(f'DEFCORPUS {len(jobs)} configurations {n}'); sys.exit(bool(set(n) - {'ok', 'refused'}))
