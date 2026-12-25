"""Instructions per operation (cachegrind) of each tool's --optimize
executables: the difference between a long and a short run of one program, so
the start is not in it. Also the start itself and the sizes."""
import os, re, subprocess, sys, time
T = sys.argv[1:]; os.chdir('/tmp/cost')
def refs(cmd):
    r = subprocess.run(['valgrind', '--tool=cachegrind', '--cache-sim=no', '--cachegrind-out-file=/dev/null'] + cmd, capture_output=True, text=True)
    m = re.search(r'I\s+refs:\s+([\d,]+)', r.stderr)
    if not m or r.returncode: print(cmd, r.returncode, r.stderr[-1500:]); sys.exit(1)
    return int(m.group(1).replace(',', '')), r.stdout.strip()
for t in T:
    print(t, 'sizes', *(f'{p}{o or " plain"} {os.path.getsize(f"{t}/{p}{o}")}' for p in ('hello', 'finally', 'events') for o in ('', '--optimize')), 'server', os.path.getsize(f'{t}/server'), flush=True)
print('hello', *(f'{t} {refs([f"{t}/hello--optimize"])[0]}' for t in T), flush=True)
J = [('finally', 'plain', 200000), ('finally', 'throw', 20000)] + [('events', k, n) for k, n in (('run', 50000), ('burst', 50000), ('many', 50000), ('cancel', 50000), ('cancel2', 50000), ('future', 50000), ('await', 50000), ('timeout', 20000), ('self', 20000), ('ping', 5000))]
for p, k, n in J:
    out = []; seen = set()
    for t in T:
        low = lambda m: min(refs([f'{t}/{p}--optimize', k, str(m)]) for _ in range(7 if k == 'ping' else 1)) # two isolates wait for each other
        a, _ = low(n); b, text = low(3 * n); out.append((b - a) / (2 * n)); seen.add(text)
    print(f'{k:8}', *(f'{t} {v:.1f}' for t, v in zip(T, out)), 'per operation', 'same output' if len(seen) == 1 else 'OUTPUTS DIFFER', *(f'{v / out[0] - 1:+.2%}' for v in out[1:]), flush=True)
for path, c in (('/', 1), ('/', 64), ('/json', 64)):
    out = []
    for t in T:
        got = []
        for n in (1000, 5000):
            s = subprocess.Popen(['valgrind', '--tool=cachegrind', '--cache-sim=no', '--cachegrind-out-file=/dev/null', f'{t}/server', '0'], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            u = 'http://127.0.0.1:' + s.stdout.readline().split()[1]
            q = subprocess.run(['ab', '-q', '-k', '-l', '-s', '120', '-c', str(c), '-n', str(n), u + path], capture_output=True, text=True).stdout
            assert re.search(r'Failed requests:\s+0\b', q), q
            subprocess.run(['curl', '-s', u + '/quit'], capture_output=True); e = s.communicate(timeout=60)[1]
            got.append(int(re.search(r'I\s+refs:\s+([\d,]+)', e).group(1).replace(',', '')))
        out.append((got[1] - got[0]) / 4000)
    print(f'http {path} c={c}', *(f'{t} {v:.0f}' for t, v in zip(T, out)), 'per request', *(f'{v / out[0] - 1:+.2%}' for v in out[1:]), flush=True)
# The spread of the counts of 'ping' alone, tool by tool.
for t in T: print('ping counts', t, sorted(refs([f'{t}/events--optimize', 'ping', '15000'])[0] for _ in range(7)), flush=True)
print('COST-DONE')
