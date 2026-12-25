"""matrix.py OUT: every place where an integer literal can be, one per line, for each literal.

For each literal: the errors that each official compiler gives (one program with all the places), and then the output of the
program without the lines that the official compiler refuses. The same for DartForge, and the difference between the two."""
import os, re, subprocess, sys
LITERALS = {'one': '1', 'zero': '-0', 'exact': '9007199254740992', 'inexact': '9007199254740993', 'negative': '-9223372030412324863', 'two63': '9223372036854775808', 'minus63': '-9223372036854775808',
            'over': '100000000000000000001', 'e20': '100000000000000000000', 'minus_over': '-9223372036854775809', 'hex': '0x20000000000001', 'hex63': '0x8000000000000000', 'hex64': '0xFFFFFFFFFFFFFFFF', 'hex65': '0x20000000000000000',
            'minus_hex': '-0x20000000000001', 'separators': '9_007_199_254_740_993', 'in_parentheses': '(9007199254740993)', 'minus_parentheses': '-(1)', 'minus_large_parentheses': '-(9223372036854775808)'}
HEAD = """import 'dart:async';
double? none() => null;
double half() => 0.5;
bool no() => false;
void show(Object? v) => print('$v ${v is int} ${v is double} ${v is double && v.isNegative}');
void take(double v) => show(v);
void takeN(double? v) => show(v);
class D { final double v; const D(this.v); }
class N { final num v; const N(this.v); }
class S { double f = 0.5; double? g; double operator [](double i) => i; void operator []=(int i, double v) => show(v); }
T same<T>(T v) => v;
void try_(String name, void Function() f) { print('-- $name'); try { f(); } catch (e) { print('threw ${e.runtimeType}'); } }
"""
# name: (declarations with # for the number of the line, body)
P = {
 'ifnull_none': 'var v = none() ?? L; show(v);', 'ifnull_nonnull': 'final double? e = half(); var v = e ?? L; show(v);', 'ifnull_double': 'double v = none() ?? L; show(v);', 'ifnull_num': 'num v = none() ?? L; show(v);',
 'ifnull_object': 'Object v = none() ?? L; show(v);', 'ifnull_dynamic': 'dynamic v = none() ?? L; show(v);', 'ifnull_num_left': 'num? n = none(); var v = n ?? L; show(v);', 'ifnull_parenthesized': 'var v = none() ?? (L); show(v);',
 'ifnull_futureor': 'FutureOr<double>? n = none(); var v = n ?? L; show(v);', 'ifnull_argument': 'show(none() ?? L);', 'ifnull_interpolated': "print('${none() ?? L}');", 'ifnull_same': 'show(same(none() ?? L));',
 'ifnull_generic_double': 'show(same<double>(none() ?? L));', 'ifnull_list': 'show([none() ?? L].runtimeType);', 'ifnull_twice': 'var v = none() ?? none() ?? L; show(v);', 'ifnull_added': 'show((none() ?? L) + 1);',
 'ifnull_const': 'const double? n = null; const v = n ?? L; show(v);', 'ifnull_field': 'show(S().g ?? L);', 'ifnull_closure': 'var c = () => none() ?? L; show(c());', 'ifnull_final': 'final v = none() ?? L; show(v is int);',
 'assign_ifnull': 'double? v = none(); v ??= L; show(v);', 'assign_ifnull_value': 'double? v = none(); show(v ??= L);', 'assign_ifnull_num': 'num? v = none(); v ??= L; show(v);', 'assign_ifnull_field': 'var s = S(); s.g ??= L; show(s.g);',
 'double': 'double v = L; show(v);', 'double_nullable': 'double? v = L; show(v);', 'num': 'num v = L; show(v);', 'var': 'var v = L; show(v);', 'object': 'Object v = L; show(v);', 'dynamic': 'dynamic v = L; show(v);', 'int': 'int v = L; show(v);',
 'late': 'late double v = L; show(v);', 'assigned': 'double v; v = L; show(v);', 'field': 'show((S()..f = L).f);', 'initialized_field': ('class F# { double v = L; }', 'show(F#().v);'), 'top_level': ('double t# = L;', 'show(t#);'), 'static_': ('class G# { static double v = L; }', 'show(G#.v);'),
 'conditional': 'var v = no() ? 0.5 : L; show(v);', 'conditional_double': 'double v = no() ? 0.5 : L; show(v);', 'conditional_nullable': 'double? v = no() ? null : L; show(v);',
 'futureor': 'FutureOr<double> v = L; show(v);', 'futureor_nullable': 'FutureOr<double?>? v = L; show(v);', 'futureor_futureor': 'FutureOr<FutureOr<double>> v = L; show(v);', 'futureor_num': 'FutureOr<num> v = L; show(v);',
 'bound': ('T b#<T extends double>() { T v = L; return v; }', 'show(b#<double>());'), 'bound_nullable': ('T? b#<T extends double>() => L;', 'show(b#<double>());'), 'extension_type': ('extension type X#(double v) {}', 'X# v = L; show(v);'), 'extension_type_argument': ('extension type X#(double v) {}', 'show(X#(L).v);'),
 'argument': 'take(L);', 'argument_nullable': 'takeN(L);', 'argument_generic': 'show(same<double>(L));', 'argument_inferred': 'double v = same(L); show(v);', 'argument_named': ('void n#({required double v}) => show(v);', 'n#(v: L);'), 'argument_dynamic': 'dynamic f = take; f(L);',
 'return_': ('double r#() => L;', 'show(r#());'), 'return_block': ('double? r#() { return L; }', 'show(r#());'), 'return_closure': 'double Function() f = () => L; show(f());', 'return_async': ('Future<double> r#() async => L;', 'r#().then((v) {});'), 'yielded': ('Iterable<double> r#() sync* { yield L; }', 'show(r#().first);'), 'getter': ('double get r# => L;', 'show(r#);'),
 'list': 'var v = <double>[L]; show(v[0]);', 'list_context': 'List<double> v = [L]; show(v[0]);', 'list_mixed': 'var v = [0.5, L]; show(v[1]);', 'list_if': 'var v = <double>[if (!no()) L else 0.5]; show(v[0]);', 'list_for': 'var v = <double>[for (var i = 0; i < 1; i++) L]; show(v[0]);', 'list_long': 'var v = <double>[L, L, L, L, L, L, L, L, L, L, L, L]; show(v[11]);',
 'set': 'var v = <double>{L}; show(v.first);', 'map_value': "var v = <String, double>{'a': L}; show(v['a']);", 'map_key': 'var v = <double, int>{L: 1}; show(v.keys.first);', 'spread': 'var v = <double>[...[L]]; show(v[0]);', 'record': '(double, {double b}) v = (L, b: L); show(v.$1); show(v.b);',
 'operator': 'show(0.5 + L);', 'operator_inferred': 'double v = 0.5 * L; show(v);', 'operator_int': 'double x = half(); double v = x - L; show(v);', 'compound': 'double v = half(); v += L; show(v);', 'compare': 'show(0.5 == L);', 'less': 'show(half() < L);', 'equal': 'double d = L + 0.0; show(d == L);', 'clamp': 'show(half().clamp(0.0, L));',
 'index': 'S()[0] = L;', 'indexed': 'show(S()[L]);', 'list_item': 'var v = <double>[0.5]; v[0] = L; show(v[0]);',
 'default_': ('void o#([double v = L]) => show(v);', 'o#();'), 'default_nullable': ('void o#({double? v = L}) => show(v);', 'o#();'), 'default_field': ('class H# { final double v; H#([this.v = L]); }', 'show(H#().v);'),
 'default_super': ('class I# { final double? v; I#([this.v = L]); } class J# extends I# { J#([super.v]); }', 'show(J#().v);'), 'default_super_num': ('class I# { final num v; I#([this.v = L]); } class J# extends I# { J#([super.v]); }', 'show(J#().v);'),
 'const_': 'const double v = L; show(v);', 'const_num': 'const num v = L; show(v);', 'const_list': 'show(const <double>[L][0]);', 'const_map': "show(const <String, double>{'a': L}['a']);", 'const_map_key': 'show(const <double?, int>{null: 1}[null]); const v = <num, int>{L: 2}; show(v.keys.first);', 'const_argument': 'show(const D(L).v);', 'const_argument_num': 'show(const N(L).v);',
 'const_identical': 'show(identical(const D(L), const D(L)));', 'const_identical_num': 'show(identical(const N(L), const N(L)));', 'const_conditional': 'const v = 1 == 2 ? 0.5 : L; show(v);', 'const_text': "const double v = L; const t = 'v=$v'; show(t);", 'const_operator': 'const v = 0.5 + L; show(v);',
 'enum_': ('enum E# { a(L); final double v; const E#(this.v); }', 'show(E#.a.v);'), 'annotation': ('@D(L) class K# {}', 'show(K#().runtimeType == K#);'), 'extension_': ('extension Y# on double { double get twice => this * L; }', 'show(0.5.twice);') ,
 'switch_none': 'show(switch (none()) { null => L, var x => x });', 'switch_double': 'double v = switch (none()) { null => L, var x => x }; show(v);', 'switch_case': 'show(switch (half()) { L => 1, _ => 2 });', 'switch_num': 'num n = L; show(switch (n) { L => 1, _ => 2 });', 'switch_relational': 'show(switch (half()) { > L => 1, _ => 2 });', 'switch_statement': 'switch (half()) { case L: show(1); default: show(2); }', 'pattern_or': 'if (half() case L || 0.5) show(3);',
 'loop': 'for (double i = L; i > 9e30; i++) {} show(4);', 'cast': 'show(L as num);', 'is_': 'show(L is double);', 'throw_': 'try { throw none() ?? L; } catch (e) { show(e); }', 'awaited': ('Future<double> w#() async { double v = await L; return v; }', 'w#().then((v) {});'), 'cascade': 'double v = L..toString(); show(v);', 'method': 'show(L.toString());', 'promoted': 'num? n = half(); if (n is double?) { var v = n ?? L; show(v); }',
}
def lines(text):
    out = []
    for i, (name, p) in enumerate(P.items()):
        d, b = p if isinstance(p, tuple) else ('', p)
        out.append((name, f"{re.sub(r'(?<![A-Za-z_])L(?![A-Za-z_])', lambda m: text, d.replace('#', str(i))) if d else ''} void p{i}() {{ {re.sub(r'(?<![A-Za-z_])L(?![A-Za-z_])', lambda m: text, b.replace('#', str(i)))} }}"))
    return out
def program(text, dropped=()):
    ls = lines(text); body = [('' if n in dropped else l) for n, l in ls]
    return HEAD + '\n'.join(body) + '\nvoid main() {\n' + '\n'.join('' if n in dropped else f"try_('{n}', p{i});" for i, (n, _) in enumerate(ls)) + '\n}\n'
def go(args, t=200, **env):
    try: r = subprocess.run(args, env={**os.environ, **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=t); return r.returncode, r.stdout.decode('utf8', 'replace')
    except subprocess.TimeoutExpired: return 'time', ''
def errors(out, file):
    e = re.findall(re.escape(os.path.basename(file)) + r':(\d+):(\d+):\s*(?:Error: )?(.*)', out); return sorted({(int(a), int(b), c.strip()) for a, b, c in e})
def compilers():
    d36, d14, f, j, node = (os.environ[k] for k in ('D36', 'D14', 'F', 'J', 'NODE'))
    exe = lambda c: (lambda p, d: go(c + [p, '-o', d + '/exe']), lambda d: go([d + '/exe']))
    js = lambda c, o: (lambda p, d: go(c + [p, '-o', d + '/x.js'] + o), lambda d: go([node, d + '/x.js']))
    yield 'vm36', 'vm', *exe([d36 + '/bin/dart', 'compile', 'exe'])
    yield 'vm14', 'vm', *exe([d14 + '/bin/dart', 'compile', 'exe'])
    yield 'js36', 'web', *js([d36 + '/bin/dart', 'compile', 'js'], ['-O1'])
    yield 'js14', 'web', *js([d14 + '/bin/dart', 'compile', 'js'], ['-O1'])
    yield 'aot', 'vm', lambda p, d: go([f, 'aot', p, d + '/exe']), lambda d: go([d + '/exe'])
    yield 'optimize', 'vm', lambda p, d: go([f, 'aot', p, d + '/exe', '--optimize'], 600), lambda d: go([d + '/exe'])
    yield 'dev', 'web', lambda p, d: go([f, 'compile-js', p, '-o', d + '/dev']), lambda d: go([node, d + '/dev/main.mjs'])
    for ssa in '01':
        def compile(p, d, ssa=ssa): return go([j, p, '-o', d + '/x.js', '-O2'], DARTFORGE_JSPROD_SSA=ssa, DARTFORGE_JSPROD_SSA_VERIFY=ssa)
        yield 'js' + ssa, 'web', compile, lambda d: go([node, d + '/x.js'])

def one(out, name, text):
        report = {}; ran = {}; said = []; say = said.append
        dropped = {}
        for tool, target, compile, run in compilers():
            d = f'{out}/{name}/{tool}'; os.makedirs(d, exist_ok=True)
            if tool != 'optimize':
                p = f'{d}/all.dart'; open(p, 'w').write(program(text)); code, o = compile(p, d); open(d + '/errors.txt', 'w').write(o); report[name, tool] = errors(o, p)
            if target not in dropped:
                first = HEAD.count('\n') + 1; names = [n for n, _ in lines(text)]; bad = {names[l - first] for l, _, _ in report[name, tool]}; dropped[target] = bad
            p = f'{d}/main.dart'; open(p, 'w').write(program(text, dropped[target])); code, o = compile(p, d)
            if code == 0: code, o = run(d)
            ran[name, tool] = o if code == 0 else f'EXIT {code} {o[-1500:]}'; open(d + '/output.txt', 'w').write(ran[name, tool])
        for tool, ref in (('vm14', 'vm36'), ('js14', 'js36'), ('aot', 'vm36'), ('optimize', 'vm36'), ('dev', 'js36'), ('js0', 'js36'), ('js1', 'js36')):
            if tool != 'optimize':
                a, b = report[name, ref], report[name, tool]; ns = [n for n, _ in lines(text)]; first = HEAD.count('\n') + 1
                for s, x, y in (('only the reference', a, b), ('only this one', b, a)):
                    for l, c, m in x:
                        if (l, c, m) not in y: say(f'{name} {tool} error, {s}: {ns[l - first] if 0 <= l - first < len(ns) else l}:{c} {m[:150]}')
            a, b = ran[name, ref].split('-- '), ran[name, tool].split('-- ')
            if len(a) != len(b): say(f'{name} {tool} output: {len(a)} and {len(b)} parts; {b[-1][-300:]!r}')
            for x, y in zip(a, b):
                if x != y: say(f'{name} {tool} output: {x!r} {y!r}')
        say(f'{name} done: {len(report[name, "vm36"])} errors in the VM, {len(report[name, "js36"])} on the web')

        analysis = []
        for tool, c in (('dart analyze', [os.environ['D36'] + '/bin/dart', 'analyze', '--format=machine']), ('dartforge analyze', [os.environ['F'], 'analyze', '--format=machine'])):
            o = go(c + [f'{out}/{name}/aot/all.dart'])[1]; open(f"{out}/{name}/{tool.replace(' ', '-')}.txt", 'w').write(o)
            analysis.append({(m[2], int(m[4]), int(m[5])) for m in (l.split('|') for l in o.splitlines()) if len(m) > 7 and m[0] == 'ERROR'})
        say(f'{name} analyze: {len(analysis[0])} official errors; not ours {sorted(analysis[0] - analysis[1])[:20]}; only ours {sorted(analysis[1] - analysis[0])[:20]}')
        return '\n'.join(said)

def main(out):
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(3) as pool:
        for r in pool.map(lambda x: one(out, *x), LITERALS.items()): print(r, flush=True)

if __name__ == '__main__': main(sys.argv[1])
