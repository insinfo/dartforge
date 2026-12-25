"""What JS169 adds to two applications at -O2, with the names of the compiler left out."""
import collections, os, re, subprocess, sys
J, A = sys.argv[1:]
def pieces(app, switch):
    o = f'/tmp/v/{app}{switch}.js'
    subprocess.run([J, '-O2', '--jobs=2', '-Dngx.prod=true', *(['-Dngx.locale=fr'] if app == 'extras' else []), '--packages', '.dart_tool/package_config.json', '-o', o, 'web/main.dart'],
                   cwd=f'{A}/a/{app}', env=dict(os.environ, DARTFORGE_JSPROD_FOREIGN_TEXT=switch), check=True, timeout=600)
    return collections.Counter(re.sub(r'(?<![\w$.])[A-Za-z_$][\w$]{0,3}(?![\w$])', 'x', p) for p in re.split(r'(?<=[;{}])', open(o).read()))
for app in ('forms', 'extras'):
    b, n = pieces(app, '0'), pieces(app, '1')
    for t, c in (('-', b - n), ('+', n - b)):
        for p, k in sorted(c.items(), key=lambda v: -len(v[0]) * v[1])[:40]:
            if len(p) > 12: print(app, t, k, len(p), p[:500])
