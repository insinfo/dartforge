"""no158 against work in production, statement by statement: the programs of
.ci-jsx/j158-list.txt (-O1..-O4 SSA 0, -O2 and -O4 SSA 1) and the six
applications (-O1..-O4, SSA 0 and 1). Each output is split after `;`, `{` and
`}`; the report gives the statements removed and added, the gzip sizes, and
the diff (bytes-out/)."""
import concurrent.futures, difflib, gzip, os, re, shutil, subprocess, tempfile
BINS = {'no158': os.environ['NO158_BIN'], 'work': os.environ['WORK_BIN']}
ROOT = os.getcwd(); CORPUS = ROOT + '/corpus/js'; TMP = tempfile.mkdtemp(); OUT = ROOT + '/bytes-out'
os.makedirs(OUT, exist_ok=True)
def run(cmd, cwd, env=None):
    try:
        return subprocess.run(cmd, cwd=cwd, capture_output=True, timeout=300, env=dict(os.environ, **(env or {}))).returncode
    except subprocess.TimeoutExpired:
        return 'timeout'
def js(d):
    return b''.join(open(os.path.join(d, n), 'rb').read() for n in sorted(os.listdir(d)) if n.endswith('.js'))
def statements(b):
    return re.split(r'(?<=[;{}])', b.decode('utf-8', 'replace'))
def report(name, a, b):
    sa, sb = statements(a), statements(b)
    lines = list(difflib.unified_diff(sa, sb, 'no158', 'work', n=1, lineterm=''))
    removed = sum(1 for l in lines if l.startswith('-') and not l.startswith('---'))
    added = sum(1 for l in lines if l.startswith('+') and not l.startswith('+++'))
    open(f'{OUT}/{name}.diff', 'w').write('\n'.join(l[:600] for l in lines) + '\n')
    ga, gb = len(gzip.compress(a, 9)), len(gzip.compress(b, 9))
    return f'-{removed} +{added} statements, bytes {len(a)} -> {len(b)} ({len(b) - len(a):+}), gzip {ga} -> {gb} ({gb - ga:+})'
CONFIGS = [(f'O{l}', '0') for l in (1, 2, 3, 4)] + [('O2', '1'), ('O4', '1')]
def one(entry):
    cwd = CORPUS if entry.endswith('.dart') else CORPUS + '/' + entry
    src = entry if entry.endswith('.dart') else 'main.dart'
    out = []
    for level, ssa in CONFIGS:
        got = {}
        for side, bin_ in BINS.items():
            d = tempfile.mkdtemp(dir=TMP)
            code = run([bin_ + '/dartforge-jsprod', f'-{level}', src, '-o', d + '/main.js'], cwd,
                       {'DARTFORGE_JSPROD_SSA': ssa, 'DARTFORGE_JSPROD_SSA_VERIFY': ssa})
            got[side] = (code, js(d)); shutil.rmtree(d, ignore_errors=True)
        tag = f'{level}-ssa{ssa}'
        if got['no158'] != got['work']:
            out.append(f'{tag}: exit {got["no158"][0]} {got["work"][0]}, ' + report(f'{entry}-{tag}', got['no158'][1], got['work'][1]))
    return entry, out
entries = open(ROOT + '/.ci-jsx/j158-list.txt').read().split()
with concurrent.futures.ThreadPoolExecutor(4) as ex:
    for entry, out in ex.map(one, entries):
        for o in out: print(f'J158 {entry} {o}', flush=True)
        if not out: print(f'J158 {entry}: equal', flush=True)
A = os.environ.get('APPS')
if A:
    def app(job):
        a, l, s = job; got = {}
        for side, bin_ in BINS.items():
            d = tempfile.mkdtemp(dir=TMP)
            code = run([bin_ + '/dartforge-jsprod', f'-O{l}', '--jobs=2', '-Dngx.prod=true', *(['-Dngx.locale=fr'] if a == 'extras' else []),
                        '--packages', '.dart_tool/package_config.json', '-o', d + '/main.js', 'web/main.dart'], f'{A}/a/{a}', {'DARTFORGE_JSPROD_SSA': s})
            got[side] = (code, js(d)); shutil.rmtree(d, ignore_errors=True)
        tag = f'app-{a}-O{l}-ssa{s}'
        if got['no158'] == got['work']: return f'{tag}: equal'
        return f'{tag}: exit {got["no158"][0]} {got["work"][0]}, ' + report(tag, got['no158'][1], got['work'][1])
    jobs = [(a, l, s) for a in ('showcase', 'forms', 'router', 'extras', 'synth100', 'synth1000') for l in (1, 2, 3, 4) for s in ('0', '1')]
    with concurrent.futures.ThreadPoolExecutor(2) as ex:
        for t in ex.map(app, jobs): print(t, flush=True)
print('BYTES158-DONE')
