#!/usr/bin/env python3
"""Builds one web application with DartForge and with the official Dart tools
and reports time, peak memory and output size.

    scripts/compare-web-app.py APP [--entry web/main.dart] [--runs 3]
        [-D name=value ...] [--prod-define name=value ...] [--levels O2,O4]
        [--edit FILE OLD NEW ...] [--only dev,prod] [--work DIR] [--json FILE]

APP is a package whose `pub get` and code generation are done
(`.dart_tool/package_config.json` exists). For ngx_next, run `ngx build`
first. Nothing is written in APP: it is copied to the work directory, where
the edits are also made.

Development
  dartforge dev     `dartforge compile-js` from scratch (one process)
  ddc               a new `frontend_server --target=dartdevc`, the compiler
                    `flutter run` and `ngx serve` drive, until its first answer
  With `--edit FILE OLD NEW` (repeatable) both stay resident, and each edit is
  applied and undone `--runs` times. DartForge's time includes noticing the
  change (10 ms polling); frontend_server is told which file changed. An edit
  that changes no emitted module ends the script with an error.
Production
  dartforge -O2, -O4  `dartforge-jsprod`
  dart2js -O4         `dart compile js`

The first round warms the file system caches and is discarded. Every result is
the median, with the fastest and the slowest. The memory is the peak resident
set of the process (and of the children it waits for). `dart_sdk.js` is left
out of the development sizes: both tools use one made beforehand. Compressed
size is the sum of `gzip -9` of every file or module. The script does not run
the application: that a build works is for the application's own tests.

A measurement on a busy machine is worth little: the load average is printed,
and above half the processors the report says so.

Environment: `DART_SDK` (default: from `dart` on PATH), `DARTFORGE` and
`DARTFORGE_JSPROD` (default: `target/release`).
"""
import argparse, gzip, json, os, platform, re, shutil, signal, statistics, subprocess, sys, time
from pathlib import Path
from urllib.parse import unquote, urljoin, urlparse

ROOT = Path(__file__).resolve().parent.parent
SCHEME = 'org-dartlang-app'


def fail(message):
    sys.exit(f'compare-web-app: {message}')


def wait(process):
    """Exit code and peak resident set, in bytes, of a child."""
    _, status, usage = os.wait4(process.pid, 0)
    process.returncode = os.waitstatus_to_exitcode(status)
    return process.returncode, usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)


def run(command, cwd, log):
    """Runs to the end: (seconds, peak bytes). A failure ends the script."""
    with open(log, 'wb') as out:
        start = time.perf_counter()
        process = subprocess.Popen(command, cwd=cwd, stdout=out, stderr=subprocess.STDOUT)
        code, peak = wait(process)
        seconds = time.perf_counter() - start
    if code != 0:
        fail(f'{command[0]} failed ({code}), see {log}\n' + Path(log).read_text(errors='replace')[-2000:])
    return seconds, peak


def sizes(contents):
    contents = list(contents)
    return {'files': len(contents), 'raw': sum(map(len, contents)),
            'gzip': sum(len(gzip.compress(c, 9, mtime=0)) for c in contents)}


def copy_app(app, work):
    """Copies the package, with its package configuration made absolute."""
    config_file = app / '.dart_tool/package_config.json'
    if not config_file.is_file():
        fail(f'{config_file} does not exist: run `dart pub get` in {app}')
    copy = work / 'app'
    shutil.copytree(app, copy, ignore=shutil.ignore_patterns('.dart_tool', 'build', 'out', '.git', 'node_modules'))
    config = json.loads(config_file.read_text())
    for package in config['packages']:
        uri = urljoin(config_file.as_uri(), package['rootUri'])
        own = Path(unquote(urlparse(uri).path)).resolve() == app
        package['rootUri'] = copy.as_uri() if own else uri.rstrip('/')
    (copy / '.dart_tool').mkdir()
    target = copy / '.dart_tool/package_config.json'
    target.write_text(json.dumps(config, indent=2))
    return copy, target


class FrontendServer:
    """The resident official compiler, with the arguments of `ngx serve`."""

    def __init__(self, sdk, copy, packages, entry, defines, out):
        out.mkdir(parents=True)
        internal = sdk / 'lib/_internal'
        self.dill, self.entry, self.key = out / 'app.dill', f'{SCHEME}:///{entry}', 0
        self.copy = copy
        self.log = open(out / 'log', 'wb')
        self.process = subprocess.Popen(
            [sdk / 'bin/dartaotruntime', sdk / 'bin/snapshots/frontend_server_aot.dart.snapshot',
             f'--sdk-root={internal}/', f'--platform={(internal / "ddc_outline.dill").as_uri()}',
             '--target=dartdevc', '--dartdevc-module-format=amd', f'--packages={packages}',
             f'--output-dill={self.dill}', '--incremental', f'--filesystem-scheme={SCHEME}',
             f'--filesystem-root={copy}', '--no-print-incremental-dependencies',
             *(f'-D{d}' for d in defines)],
            cwd=copy, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log, text=True, bufsize=1)

    def ask(self, text):
        self.process.stdin.write(text)
        self.process.stdin.flush()
        boundary, messages = None, []
        for line in self.process.stdout:
            line = line.rstrip('\n')
            if boundary is None:
                if line.startswith('result '):
                    boundary = line[7:]
            elif line.startswith(boundary + ' '):
                self.output, errors = line[len(boundary) + 1:].rsplit(' ', 1)
                if errors != '0':
                    fail('frontend_server reported errors:\n' + '\n'.join(messages)[-2000:])
                self.process.stdin.write('accept\n')
                self.process.stdin.flush()
                return
            else:
                messages.append(line)
        fail('frontend_server ended before answering:\n' + '\n'.join(messages)[-2000:])

    def compile(self):
        self.ask(f'compile {self.entry}\n')
        self.known = self.emitted()

    def emitted(self):
        """The modules of the last answer (after an edit, only the recompiled ones)."""
        code = Path(f'{self.output}.sources').read_bytes()
        table = json.loads(Path(f'{self.output}.json').read_text())
        return {name: code[m['code'][0]:m['code'][1]] for name, m in table.items()}

    def modules(self):
        return list(self.known.values())

    def modules_changed(self):
        """How many modules the last edit gave another text."""
        new = {name: code for name, code in self.emitted().items() if self.known.get(name) != code}
        self.known.update(new)
        return len(new)

    def changed(self, file, package_uri):
        self.key += 1
        uris = [file.as_uri(), f'{SCHEME}:///{file.relative_to(self.copy)}'] + ([package_uri] if package_uri else [])
        self.ask(f'recompile {self.entry} k{self.key}\n' + ''.join(u + '\n' for u in uris) + f'k{self.key}\n')

    def close(self):
        self.process.stdin.write('quit\n')
        self.process.stdin.flush()
        self.process.stdout.read()
        return wait(self.process)[1]


class DartForgeSession:
    """`dartforge dev`, which watches the files by itself."""

    def __init__(self, dartforge, sdk, copy, packages, entry, defines, out):
        self.process = subprocess.Popen(
            [dartforge, 'dev', copy / entry, '-o', out, '--packages', packages, '--sdk', sdk / 'lib',
             '--interval', '10', *(f'-D{d}' for d in defines)],
            cwd=copy, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
        self.until('watching ')

    def until(self, prefix):
        seen = []
        for line in self.process.stdout:
            seen.append(line)
            if line.startswith('error:'):
                break
            if line.startswith(prefix):
                return line
        fail('dartforge dev: ' + ''.join(seen)[-2000:])

    def changed(self, _file, _package_uri):
        self.report = self.until('units:')

    def modules_changed(self):
        """How many modules the last edit gave another text."""
        return int(re.search(r'(\d+) written\)', self.report)[1])

    def close(self):
        self.process.send_signal(signal.SIGINT)
        self.process.stdout.read()
        return wait(self.process)[1]


def edit_times(session, copy, name, edits, runs):
    """Per edit: the seconds from the write to the end of the recompilation."""
    result = []
    for rel, old, new in edits:
        file = copy / rel
        original = file.read_text()
        if original.count(old) != 1:
            fail(f'--edit: {rel} has {original.count(old)} occurrences of {old!r}, needs exactly one')
        package_uri = f'package:{name}/{rel[4:]}' if rel.startswith('lib/') else None
        samples = []
        for text in [original.replace(old, new), original] * (runs + 1):
            temporary = file.with_name(file.name + '.tmp')
            temporary.write_text(text)
            start = time.perf_counter()
            os.replace(temporary, file)
            session.changed(file, package_uri)
            samples.append(time.perf_counter() - start)
            if session.modules_changed() == 0:
                fail(f'--edit: changing {rel} changed no module, so its time means nothing')
        result.append(samples[2:])
    return result


def seconds(values):
    text = f'{statistics.median(values):.2f} s' if statistics.median(values) >= 1 \
        else f'{statistics.median(values) * 1000:.0f} ms'
    unit = 1 if text.endswith(' s') else 1000
    digits = 2 if unit == 1 else 0
    return f'{text} ({min(values) * unit:.{digits}f}–{max(values) * unit:.{digits}f})'


def megabytes(n):
    return f'{n / 1e6:.0f} MB'


def kilobytes(n):
    return f'{n / 1000:,.0f} kB'


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('app', type=Path)
    parser.add_argument('--entry', default='web/main.dart')
    parser.add_argument('--runs', type=int, default=3)
    parser.add_argument('-D', dest='defines', action='append', default=[], metavar='NAME=VALUE')
    parser.add_argument('--prod-define', action='append', default=[], metavar='NAME=VALUE')
    parser.add_argument('--levels', default='O2,O4')
    parser.add_argument('--only', default='dev,prod')
    parser.add_argument('--edit', nargs=3, action='append', default=[], metavar=('FILE', 'OLD', 'NEW'))
    parser.add_argument('--work', type=Path, default=ROOT / 'target/compare-web-app')
    parser.add_argument('--json', type=Path)
    args = parser.parse_args()
    if args.runs < 1:
        fail('--runs needs at least 1')
    dart = shutil.which('dart')
    sdk = Path(os.environ.get('DART_SDK') or (Path(dart).resolve().parent.parent if dart else fail('no DART_SDK and no dart on PATH')))
    dartforge = Path(os.environ.get('DARTFORGE') or ROOT / 'target/release/dartforge').resolve()
    jsprod = Path(os.environ.get('DARTFORGE_JSPROD') or ROOT / 'target/release/dartforge-jsprod').resolve()
    for binary in (dartforge, jsprod):
        if not binary.is_file():
            fail(f'{binary} does not exist: cargo build --release -p dartforge-cli -p dartforge-emit-js-production')
    app = args.app.resolve()
    work = args.work.resolve() / app.name
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    copy, packages = copy_app(app, work)
    name = next(p['name'] for p in json.loads(packages.read_text())['packages'] if p['rootUri'] == copy.as_uri())
    load = os.getloadavg()[0]
    common = [f'-D{d}' for d in args.defines]
    production = common + [f'-D{d}' for d in args.prod_define]
    rows = {}

    def record(tool, kind, sample, measure):
        row = rows.setdefault(tool, {'kind': kind, 'seconds': [], 'peak': []})
        row['seconds'].append(sample[0])
        row['peak'].append(sample[1])
        if 'size' not in row:
            row['size'] = sizes(measure())

    def emitted(directory, *patterns):
        return [f.read_bytes() for p in patterns for f in sorted(directory.rglob(p)) if f.name != 'dart_sdk.js']

    for round_ in range(args.runs + 1):
        out = work / f'round{round_}'
        out.mkdir()
        if 'dev' in args.only:
            sample = run([dartforge, 'compile-js', copy / args.entry, '-o', out / 'forge-dev', '--packages', packages,
                          '--sdk', sdk / 'lib', *common], copy, out / 'forge-dev.log')
            if round_:
                record('dartforge dev', 'dev', sample, lambda: emitted(out / 'forge-dev', '*.js', '*.mjs'))
            start = time.perf_counter()
            server = FrontendServer(sdk, copy, packages, args.entry, args.defines, out / 'ddc')
            server.compile()
            elapsed = time.perf_counter() - start
            modules = server.modules() if round_ == 1 else []
            peak = server.close()
            if round_:
                record('ddc (frontend_server)', 'dev', (elapsed, peak), lambda: modules)
        if 'prod' in args.only:
            for level in args.levels.split(','):
                target = out / f'forge-{level}.js'
                sample = run([jsprod, f'-{level}', copy / args.entry, '-o', target, '--packages', packages,
                              '--sdk', sdk / 'lib', *production], copy, out / f'forge-{level}.log')
                if round_:
                    record(f'dartforge -{level}', 'prod', sample, lambda: [target.read_bytes()])
            (out / 'dart2js').mkdir()
            sample = run([sdk / 'bin/dart', 'compile', 'js', '-O4', *production, f'--packages={packages}',
                          '-o', out / 'dart2js/main.dart.js', args.entry], copy, out / 'dart2js.log')
            if round_:
                record('dart2js -O4', 'prod', sample, lambda: emitted(out / 'dart2js', '*.js'))
        shutil.rmtree(out)

    edits = {}
    if args.edit and 'dev' in args.only:
        out = work / 'sessions'
        session = DartForgeSession(dartforge, sdk, copy, packages, args.entry, args.defines, out / 'forge')
        times = edit_times(session, copy, name, args.edit, args.runs)
        edits['dartforge dev'] = {'seconds': times, 'peak': session.close()}
        server = FrontendServer(sdk, copy, packages, args.entry, args.defines, out / 'ddc')
        server.compile()
        times = edit_times(server, copy, name, args.edit, args.runs)
        edits['ddc (frontend_server)'] = {'seconds': times, 'peak': server.close()}
        shutil.rmtree(out)

    processors = os.cpu_count() or 1
    busy = max(load, os.getloadavg()[0]) > processors / 2 + 1
    print(f'{app.name} ({name}), {args.runs} runs after one discarded; Dart {(sdk / "version").read_text().strip()}, '
          f'{platform.platform()}, {processors} processors, load before {load:.1f}'
          + ('\nBUSY MACHINE: these times are not a result' if busy else ''))
    print('\n| Build from scratch | Time | Peak RSS | Files | Raw | gzip |\n|---|---|---|---|---|---|')
    for tool, row in rows.items():
        size = row['size']
        print(f'| {tool} | {seconds(row["seconds"])} | {megabytes(statistics.median(row["peak"]))} | {size["files"]} '
              f'| {kilobytes(size["raw"])} | {kilobytes(size["gzip"])} |')
    if edits:
        names = [f'{rel}: {new.strip()[:40]!r}'.replace('|', '\\|') for rel, _, new in args.edit]
        print('\n| Resident | ' + ' | '.join(names) + ' | Peak RSS |\n|---|' + '---|' * (len(names) + 1))
        for tool, row in edits.items():
            print(f'| {tool} | ' + ' | '.join(map(seconds, row['seconds'])) + f' | {megabytes(row["peak"])} |')
    if args.json:
        args.json.write_text(json.dumps({'app': str(app), 'load': load, 'busy': busy, 'builds': rows,
                                         'edits': edits, 'edit_definitions': args.edit}, indent=2))


if __name__ == '__main__':
    main()
