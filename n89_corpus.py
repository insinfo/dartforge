# Compiles every program of both corpora with the compiler that compares the two analyses, in development and in production.
import concurrent.futures as cf, glob, os, subprocess, sys, collections
exe, tmp, dirs, modes = sys.argv[1], sys.argv[2], (sys.argv[3:] + ['native,js'])[0].split(','), (sys.argv[4:] + ['dev,prod'])[0].split(','); coerced = set(); os.makedirs(tmp, exist_ok=True)
programs = [p for d in dirs for p in sorted(glob.glob(f'corpus/{d}/*.dart') + glob.glob(f'corpus/{d}/*/main.dart'))]
def one(job):
    i, path, mode = job; out = os.path.join(tmp, f'p{i}{len(mode)}.exe'); log = out + '.asked'
    env = dict(os.environ, DARTFORGE_N89=log, DARTFORGE_NATIVE_CACHE=os.path.join(tmp, 'cache'))
    try: r = subprocess.run([exe, 'compile-native', *mode, path, '-o', out], capture_output=True, stdin=subprocess.DEVNULL, env=env, timeout=900)
    except subprocess.TimeoutExpired: return path, mode, 'timeout', '', collections.Counter()
    text = (r.stdout + r.stderr).decode('utf8', 'replace'); asked = collections.Counter()
    if os.path.exists(log):
        for l in open(log):
            a = l.split()
            if a[0] == 'coercion': coerced.add((path, l.strip())); continue
            asked[(mode[:1] == ['--optimize'], a[1])] += 1; asked['blocks'] = max(asked['blocks'], int(a[3]))
    for f in (out, log):
        try: os.remove(f)
        except OSError: pass
    return path, mode, r.returncode, text, asked
jobs = [(i, p, m) for i, p in enumerate(programs) for m in ([], ['--optimize']) if ('prod' if m else 'dev') in modes]
total, most, codes, bad = collections.Counter(), 0, collections.Counter(), []
with cf.ThreadPoolExecutor(3) as pool:
    for path, mode, code, text, asked in pool.map(one, jobs):
        most = max(most, asked.pop('blocks', 0)); total.update(asked); codes[code] += 1
        if 'panicked' in text or 'assertion' in text or code == 'timeout': bad.append(path); print('BAD', path, mode, code, text[-1500:], flush=True)
        elif code: print('refused', path, mode, code, text.strip()[:160].replace('\n', ' | '), flush=True)
print('programs', len(programs), 'jobs', len(jobs), 'codes', dict(codes), 'different', len(bad)); print('asked', dict(total), 'largest function', most, 'blocks')
print('coercions', len(coerced)); [print(*c) for c in sorted(coerced)]
sys.exit(bool(bad) or not total)
