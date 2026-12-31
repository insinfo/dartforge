"""JS177 on the six applications of apps.tar.xz (proof only).

base is this commit without .ci-j177/js177.diff, work is this commit. For each
application: the bytes (and gzip) of production at -O1..-O4 with SSA 0 and at
-O4 with SSA 1, for base and work, and those of dart2js -O4; then the native
tags each one registers at -O4: registerExtension in the readable production
text, the keys of setOrUpdateInterceptorsByTag and setOrUpdateLeafTags in
dart2js. A tag that work registers and dart2js does not is listed.
"""
import concurrent.futures, gzip, os, re, subprocess, tempfile

BASE = os.environ['BASE_BIN']
WORK = os.environ['WORK_BIN']
A = os.environ['APPS']
TMP = tempfile.mkdtemp()
APPS = ('showcase', 'forms', 'router', 'extras', 'synth100', 'synth1000')
BUILTIN = {'Boolean', 'Error', 'TypeError', 'RangeError', 'Function', 'BigInt', 'Symbol', 'Array',
           'Number', 'String', 'Object', 'Null', 'JavaScriptObject'}


def defines(a):
    return ['-Dngx.prod=true', *(['-Dngx.locale=fr'] if a == 'extras' else [])]


def prod(bin_, a, level, ssa, readable=False):
    d = tempfile.mkdtemp(dir=TMP)
    env = dict(os.environ, DARTFORGE_JSPROD_SSA=ssa)
    if readable:
        env.update(DARTFORGE_JSPROD_MANGLE='0', DARTFORGE_JSPROD_COMPRESS='0')
    r = subprocess.run([bin_ + '/dartforge-jsprod', f'-O{level}', '--jobs=2', *defines(a), '--packages',
                        '.dart_tool/package_config.json', '-o', d + '/main.js', 'web/main.dart'],
                       cwd=f'{A}/a/{a}', capture_output=True, env=env, timeout=900)
    if r.returncode:
        return None
    return open(d + '/main.js', 'rb').read()


def d2j(a):
    d = tempfile.mkdtemp(dir=TMP)
    r = subprocess.run(['dart', 'compile', 'js', '-O4', *defines(a), '--packages=.dart_tool/package_config.json',
                        '-o', d + '/main.js', 'web/main.dart'], cwd=f'{A}/a/{a}', capture_output=True, timeout=900)
    if r.returncode:
        return None
    return open(d + '/main.js', 'rb').read()


def size(b):
    return 'failed' if b is None else f'{len(b)} ({len(gzip.compress(b, 9))} gz)'


def prod_tags(b):
    return set(re.findall(r'registerExtension\([`"\']([^`"\']+)[`"\']', b.decode('utf-8', 'replace')))


def d2j_tags(b):
    t = b.decode('utf-8', 'replace')
    out = set()
    for m in re.finditer(r'setOrUpdate(?:InterceptorsByTag|LeafTags)\(\{([^}]*)\}', t):
        out |= set(re.findall(r'([A-Za-z_$][\w$]*):', m.group(1)))
    return out


def app(a):
    lines = [f'== {a}']
    for level, ssa in [(1, '0'), (2, '0'), (3, '0'), (4, '0'), (4, '1')]:
        b, w = prod(BASE, a, level, ssa), prod(WORK, a, level, ssa)
        same = 'same' if b == w else 'DIFFER'
        lines.append(f'-O{level} ssa{ssa}: base {size(b)} work {size(w)} {same}')
    j = d2j(a)
    lines.append(f'dart2js -O4: {size(j)}')
    rb, rw = prod(BASE, a, 4, '0', True), prod(WORK, a, 4, '0', True)
    if j and rb and rw:
        tb, tw, tj = prod_tags(rb), prod_tags(rw), d2j_tags(j)
        lines.append(f'tags: base {len(tb)} work {len(tw)} dart2js {len(tj)}')
        lines.append(f'  added by work: {sorted(tw - tb)}')
        lines.append(f'  removed by work: {sorted(tb - tw)}')
        lines.append(f'  work, not dart2js: {sorted(tw - tj - BUILTIN)}')
        lines.append(f'  dart2js, not work: {sorted(tj - tw)}')
    return '\n'.join(lines)


with concurrent.futures.ThreadPoolExecutor(2) as ex:
    for r in ex.map(app, APPS):
        print(r, flush=True)
print('BYTES177-DONE')
