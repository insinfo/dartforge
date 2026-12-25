"""Simulated answers: what a public run writes, in the log and in the folder."""
import importlib.util, io, contextlib, os, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); os.chdir(H)
os.environ['FUZZ_PUBLIC'] = '1'; os.environ.setdefault('SUITE', next(p for p in (H + '/../run-language-suite.py', H + '/../../scripts/run-language-suite.py') if os.path.exists(p)))
sp = importlib.util.spec_from_file_location('fuzz', 'fuzz.py'); f = importlib.util.module_from_spec(sp); sp.loader.exec_module(f)
OK = lambda t, c=0, e='': ('ok', c, t, e); n = {}
A = {  # seed: {target: answers in order}; the default is 'same'
 9001: {}, 9002: {'vm': [('ok', -11, '', '===== CRASH ===== SECRET2')]}, 9003: {'aot': [OK('ours3')]},
 9004: {'aot': [OK('ours4')], 'exe': [OK('SECRET4')]}, 9005: {'aot': [OK('ours5')], 'vm': [OK('same'), OK('SECRET5')]},
 9006: {'aot': [OK('ours6')], 'exe': [('ok', -6, '', 'SECRET6')]}, 9007: {'aot': [OK('ours7')], 'exe': [('compile', 254, '', 'SECRET7')]},
 9008: {'aot': 'raise'}, 9009: {'vm': [('time', -999, '', '')]}, 9010: {'dart2js-O2': [('compile', 253, '', 'SECRET10')]},
 9011: {'dev': [OK('ours11')], 'exe': [OK('SECRET11')]}, 9012: {'dev': [OK('ours12')]}, 9013: {'dev': [OK('ours13')], 'dart2js-O2': [OK('same'), OK('SECRET13')]}}
def target(name, source, d):
    s = int(os.path.basename(source)[:-5]); a = A[s].get(name, [OK('same')])
    if a == 'raise': raise OSError(source)
    k = (s, name, web); n[k] = n.get(k, 0) + 1; return a[min(n[k], len(a)) - 1]
f.target = target
def generate(first, count, out, *flags):
    for s in range(first, first + count): open(f'{out}/{s}.dart', 'w').write(f'// {s}\n')
f.generate = generate; bad = 0
for web, want in (('no', {'9003'}), ('yes', {'9012'})):
    out = tempfile.mkdtemp() + '/report'; b = io.StringIO()
    with contextlib.redirect_stdout(b), contextlib.redirect_stderr(b): f.main(['run', '9001', '13', '--out', out, '--web', web, '--jobs', '2'])
    t = b.getvalue() + ''.join(p + '\n' + open(os.path.join(r, p)).read() for r, _, ps in os.walk(out) for p in ps)
    named = {str(s) for s in A if str(s) in t}; ok = named == want and 'SECRET' not in t and 'CRASH' not in t; bad += not ok
    print(b.getvalue()); print('web', web, 'seeds named', named, 'files', sorted(p for _, _, ps in os.walk(out) for p in ps), 'OK' if ok else 'BAD')
sys.exit(bad)
