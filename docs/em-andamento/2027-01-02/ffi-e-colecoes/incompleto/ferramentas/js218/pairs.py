"""pairs.py OUT FIRST BASE...: the paired ratio of FIRST to each BASE, with and without the pairs of a busy machine.
The rule (01/01, set before looking at the numbers): a pair, from the start of its first program to the end of its
second, is out when the processes from outside that strays.log names used more than half a core in it, all added up,
or when it crosses a command of this session that did not go through the queue."""
import json, os, re, statistics as st, sys, time
from datetime import datetime
H = os.path.dirname(os.path.realpath(__file__)); YEAR = time.strftime('%Y')
src = open(os.path.join(H, 'clean.py')).read()
T = re.search(r"^T = '(.*)'", src, re.M)[1]; LOG = os.path.join(H, '../../tmp-tools/strays.log')
at = lambda day, clock: datetime.strptime(f'{YEAR}-{day} {clock}', '%Y-%m-%d %H:%M:%S').timestamp()
strays = []
for l in open(LOG, errors='replace'):
    m = re.match(r'(\d\d-\d\d) (\d\d:\d\d:\d\d) ([\d.]+)s \d+ (.*)', l)
    if m: t = at(m[1], m[2]); strays.append((t - 3, t, float(m[3])))
began, mine = {}, []
for l in open(T, errors='replace'):
    try: r = json.loads(l)
    except ValueError: continue
    c = r.get('message', {}).get('content')
    if not isinstance(c, list) or 'timestamp' not in r: continue
    t = datetime.fromisoformat(r['timestamp'].replace('Z', '+00:00')).timestamp()
    for b in c:
        if b.get('type') == 'tool_use' and b.get('name') == 'Bash': began[b['id']] = (t, b['input'].get('command', ''))
        elif b.get('type') == 'tool_result' and b.get('tool_use_id') in began:
            s, cmd = began.pop(b['tool_use_id'])
            mine.append((s, min(t, s + 2) if re.search(r'quick\.py|heavy\.py', cmd) and '--help' not in cmd else t))
def busy(a, b):
    used = sum(s * max(0, min(b, e) - max(a, f)) / (e - f) for f, e, s in strays)
    return used / (b - a) > .5
x, A, B = sys.argv[1], sys.argv[2], sys.argv[3:]
day = time.strftime('%m-%d', time.localtime(os.path.getmtime(x))); R = {}
for l in open(x): r = json.loads(l); R.setdefault(r['round'], {})[r['name']] = r
kinds = sorted({n.rsplit('-', 1)[0] for v in R.values() for n in v})
for kind in kinds:
    for base in B:
        ps = [(v[f'{kind}-{A}'], v[f'{kind}-{base}']) for v in R.values() if f'{kind}-{A}' in v and f'{kind}-{base}' in v]
        if not ps: continue
        out = {'busy': 0, 'mine': 0}; keep = []
        for p in ps:
            a, b = min(at(day, r['start']) for r in p), max(at(day, r['end']) for r in p) + 1
            own = any(s < b and e > a for s, e in mine); full = busy(a, b)
            out['mine'] += own; out['busy'] += full
            if not own and not full: keep.append(p)
        print(f'\n{x} {kind}: {A} / {base}: {len(ps)} pairs, busy {out["busy"]}, mine {out["mine"]}, kept {len(keep)}')
        for t in ps[0][0]['scores']:
            def line(q):
                if not q: return '%27s' % 'none'
                v = [(a['scores'][t], b['scores'][t]) for a, b in q if b['scores'].get(t)]
                if not v: return '%27s' % 'none'
                return '%7.2f %7.2f %6.3f %2d/%2d' % (st.median(a for a, _ in v), st.median(b for _, b in v), st.median(a / b for a, b in v), sum(a > b for a, b in v), len(v))
            k, e = line(keep), line(ps)
            m = [float(re.sub(r'.*?([\d.]+)\s+\d+/.*', r'\1', q)) if 'none' not in q else None for q in (k, e)]
            flag = '  DISAGREE' if None not in m and (m[0] > 1.03) != (m[1] > 1.03) else ''
            print(f'  {t:18} kept {k}   all {e}{flag}')
