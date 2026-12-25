"""Instructions per iteration of counted loops, before and after (cachegrind)."""
import re, subprocess, sys, os
def refs(cmd):
    r = subprocess.run(['valgrind', '--tool=cachegrind', '--cache-sim=no', '--cachegrind-out-file=/dev/null'] + cmd, capture_output=True, text=True)
    m = re.search(r'I\s+refs:\s+([\d,]+)', r.stderr)
    if not m or r.returncode: print(cmd, r.returncode, r.stderr[-1500:]); sys.exit(1)
    return int(m[1].replace(',', '')), r.stdout
T = ('base', 'new'); print('sizes', *(f'{t} {os.path.getsize(f"/tmp/loops-{t}")}' for t in T))
for kind, size, n in [(k, s, max(20, 200000 // s)) for k in ('sum', 'axpy', 'bytes', 'list', 'calls', 'units') for s in (1, 4, 16, 1000, 100000, 1000000)] + [('product', 4, 5000), ('product', 16, 200), ('product', 100, 5)]:
    out = []; text = set()
    for t in T:
        a, _ = refs([f'/tmp/loops-{t}', kind, str(n), str(size)]); b, o = refs([f'/tmp/loops-{t}', kind, str(3 * n), str(size)]); out.append((b - a) / (2 * n)); text.add(o)
    print(f'{kind:8} {size:8} base {out[0]:.1f} new {out[1]:.1f} per loop {out[1] - out[0]:+.1f} {out[1] / out[0] - 1:+.2%}', '' if len(text) == 1 else 'OUTPUTS DIFFER', flush=True)
print('COST-DONE')
