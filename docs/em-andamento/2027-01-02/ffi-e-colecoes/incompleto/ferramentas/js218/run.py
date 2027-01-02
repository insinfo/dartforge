"""run.py DIR ROUNDS OUT: every program of DIR (KIND-NAME.js) once in each round, in a drawn order.
run.py --report OUT FIRST BASE...: for each kind, the medians of FIRST and of each BASE, and the paired ratio of FIRST to each BASE."""
import json, os, random, re, statistics, subprocess, sys, time
if sys.argv[1] == '--report':
    R = {}
    for l in open(sys.argv[2]): r = json.loads(l); R.setdefault(r['round'], {})[r['name']] = r['scores']
    size = max(map(len, R.values())); full = [v for v in R.values() if len(v) == size]; A, B = sys.argv[3], sys.argv[4:]; print('rounds', len(full))
    for kind in sorted({n.split('-')[0] for n in full[0]}):
        have = [b for b in B if kind + '-' + b in full[0]]; print('\n%-28s%10s' % (kind, A) + ''.join('%10s' % b[:9] for b in have) + ''.join('%22s' % (A + '/' + b) for b in have))
        for t in full[0][kind + '-' + A]:
            at = lambda v, n: v[kind + '-' + n][t]
            print('  %-26s' % t + ''.join('%10.1f' % statistics.median(at(v, n) for v in full) for n in [A, *have]) + ''.join('%14.3f (%2d/%2d)' % (statistics.median(at(v, A) / at(v, b) for v in full), sum(at(v, A) > at(v, b) for v in full), len(full)) for b in have))
    sys.exit()
D, N, OUT = sys.argv[1], int(sys.argv[2]), sys.argv[3]; names = sorted(f[:-3] for f in os.listdir(D) if f.endswith('.js')); now = lambda: time.strftime('%H:%M:%S')
first = max([json.loads(l)['round'] for l in open(OUT)], default=-1) + 1 if os.path.exists(OUT) else 0
with open(OUT, 'a') as f:
    for r in range(first, first + N):
        for n in random.sample(names, len(names)):
            a = now(); t0 = time.time(); o = subprocess.run([os.environ['NODE'], '%s/%s.js' % (D, n)], capture_output=True, text=True, timeout=60).stdout; assert '@@DONE' in o, (n, o[-300:])
            f.write(json.dumps({'round': r, 'name': n, 'start': a, 'end': now(), 't0': t0, 't1': time.time(), 'scores': {m[1]: float(m[2]) for m in re.finditer(r'(\w+)\(RunTime\): ([\d.]+)', o)}}) + '\n'); f.flush()
print('done', now())
