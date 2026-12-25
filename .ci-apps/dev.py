"""The six applications in development, with both compilers: the same files, and what each compiler prints."""
import os, re, subprocess, sys, tempfile
A, BIN = os.environ['APPS'], os.environ['BIN']; bad = 0
APPS = {**{a: (a, 'main') for a in ('showcase', 'forms', 'router', 'extras')}, 'diag': ('bench', 'diag'), 'loads': ('bench', 'loads')}
for a, (folder, main) in APPS.items():
    out, text = {}, {}
    for side in ('base', 'new'):
        d = tempfile.mkdtemp(); out[side] = d
        r = subprocess.run([f'{BIN}/{side}-dev', 'compile-js', f'web/{main}.dart', '-o', d, '--packages', '.dart_tool/package_config.json'],
            capture_output=True, text=True, env=dict(os.environ, DARTFORGE_WARNINGS='1000'), cwd=f'{A}/a/{folder}')
        text[side] = [l for l in (r.stderr + r.stdout).splitlines() if re.search('warning', l, re.I)]
        if r.returncode: print(a, side, 'exit', r.returncode, r.stderr[-300:]); bad += 1
    same = subprocess.run(['diff', '-r', out['base'], out['new']], capture_output=True, text=True)
    bad += same.returncode != 0
    print(a, 'development:', 'equal' if same.returncode == 0 else 'DIFFERENT ' + same.stdout[:300], '| lines of warnings', len(text['base']), '->', len(text['new']), flush=True)
    for l in text['new'][:12]: print('   ', l[:260])
sys.exit(bool(bad))
