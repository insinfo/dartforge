"""The programs of RegExp against the Dart VM, with two native compilers: executable (--optimize) and JIT; then the size of hello."""
import concurrent.futures, os, subprocess, sys, time
P = os.path.abspath(sys.argv[1]); O = '/tmp/re100-out'; os.makedirs(O, exist_ok=True); bad = 0
def run(cmd, limit, **k):
    try: r = subprocess.run(cmd, capture_output=True, text=True, errors='replace', timeout=limit, stdin=subprocess.DEVNULL, **k); return r.returncode, r.stdout, r.stderr
    except subprocess.TimeoutExpired: return 'timeout', '', ''
def tool(b, *a, limit=900): return run([f'/tmp/{b}/target/release/dartforge', *a], limit, cwd=P, env=dict(os.environ, DARTFORGE_NATIVE_CACHE=f'/tmp/cache-{b}', DARTFORGE_NATIVE_SDK=f'/tmp/{b}/native_sdk'))
files = sorted(f for f in os.listdir(P) if f.endswith('.dart') and f != 'v8_regexp_utils.dart')
def one(j):
    b, f = j; n = f[:-5]; vm = VM[f]; r = []
    c = tool(b, 'aot', f, f'{O}/{b}-{n}', '--optimize')
    if c[0] != 0: r.append(f'{b} {n}: NOT COMPILED {c[0]} {c[2][-200:]}')
    else:
        t = time.time(); g = run([f'{O}/{b}-{n}'], 120); t = time.time() - t; os.remove(f'{O}/{b}-{n}')
        if g[:2] != vm[:2]: r.append(f'{b} {n}: executable DIFFERENT exit {g[0]} for {vm[0]}: {g[2][:200]}')
        elif t > 5: r.append(f'{b} {n}: same, slow {t:.0f} s')
    g = tool(b, 'run', f, limit=300)
    if g[:2] != vm[:2]: r.append(f'{b} {n}: JIT DIFFERENT exit {g[0]} for {vm[0]}: {g[2][-200:]}')
    return r
with concurrent.futures.ThreadPoolExecutor(4) as e:
    VM = dict(zip(files, e.map(lambda f: run(['dart', f], 300, cwd=P), files)))
    print('VM', len(VM), 'programs, exits', {k: sum(v[0] == k for v in VM.values()) for k in {v[0] for v in VM.values()}}, flush=True)
    for b in ('n51', 'n51v'):
        # One at a time first: the cache of the SDK is made once.
        n = 0
        for r in [one((b, files[0]))] + list(e.map(one, [(b, f) for f in files[1:]])):
            n += not any('same, slow' not in x for x in r)
            for x in r: print(x, flush=True)
        print(f'RE100 {b}: {n} equal of {len(files)}, executable and JIT', flush=True); bad |= n != len(files)
open(P + '/hello.dart', 'w').write('void main() => print("hello");\n')
for b in ('base', 'n51', 'n51v'):
    c = tool(b, 'aot', 'hello.dart', f'{O}/hello-{b}', '--optimize'); print('SIZE', b, c[0], os.path.getsize(f'{O}/hello-{b}') if c[0] == 0 else c[2][-300:], flush=True)
sys.exit(bad)
