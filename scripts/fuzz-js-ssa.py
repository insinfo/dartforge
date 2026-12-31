#!/usr/bin/env python3
"""Random Dart programs for the SSA slice of the production JavaScript profile.

Each seed gives one program, always the same: many small functions with nested
control flow, loops with labels, `try`/`finally`, assignments inside
expressions, `?.`/`??`/cascades, edge numbers, strings, `undefined`, fields with side
effects and accessors that write to the trace. The program runs on the Dart VM
and, compiled at `-O2`, with the SSA slice on and off; the three outputs must
be equal. When both JavaScript outputs agree and the VM does not, `dart2js -O2`
of the same SDK decides, call by call: `vm-differs` if it agrees with them (a difference of the
web, or a defect of the VM: `docs/JS-IR-E-INFERENCIA.md` has the one known),
`both-wrong` if it agrees with the VM, and `three-differ` otherwise. The programs avoid what the web defines differently: integers stay
below 2^53, bit operations are masked, a double is printed through `d`, and
nothing asks `is int`/`is double`.

  fuzz-js-ssa.py --bin DIR --out DIR [--seed N] [--count N] [--jobs N] [--functions N]
  fuzz-js-ssa.py --bin DIR --out DIR --reduce SEED

With `--native` the same programs go through the native compiler instead: the
executable without optimization and the production one, with the verifier of the
HIR after each pass, must print what the VM prints.

`DIR` (--bin) has `dartforge-jsprod`, or `dartforge` with `--native`; `dart`
comes from $DART_SDK and `node` from PATH. Exit code 1 when a program fails; `vm-differs` is only reported.
"""

import argparse
import concurrent.futures
import copy
import os
import random
import re
import subprocess
import sys
import time

PRELUDE = r"""
import 'dart:collection';
import 'dart:typed_data';
// The hole of a grown list is `undefined` in JavaScript: `null` for Dart.
Object? undef() => (<Object?>[]..length = 1)[0];
int? undefInt() => (<int?>[]..length = 1)[0];
final StringBuffer trace = StringBuffer();
int fuel = 0;
class Fuel { @override String toString() => 'fuel'; }
void tick() { if (++fuel > 3000) throw Fuel(); }
void put(String s) { if (trace.length < 6000) { trace.write(s); trace.write(';'); } }
String d(num v) {
  final x = v.toDouble();
  if (x.isNaN) return 'NaN';
  if (x == 0) return x.isNegative ? '-0' : '0';
  if (x.isInfinite) return x > 0 ? 'Inf' : '-Inf';
  return x.toStringAsPrecision(9);
}
String show(Object? o) => switch (o) {
      null => 'null', num() => d(o), String() => "'$o'", bool() => '$o',
      A() => '${o.name}(${o.f},${d(o.g)},${o.s},${o.c},${o.n},${o.next == null ? '-' : '+'},${tag(o._i)},${tag(o._s)},${tag(o._m)})', Unset() => 'unset',
      Fuel() => 'fuel', E() => 'E${o.index}', H() => 'H', List() => 'list${o.length}', Record() => 'record', Function() => 'function', TypeError() => 'TypeError', RangeError() => 'RangeError',
      UnsupportedError() => 'Unsupported', StateError() => 'State', Error() => 'Error', _ => 'other',
    };
String tag(Object? o) => o is A ? o.name : show(o);
String cap(String s) => s.length > 24 ? s.substring(s.length - 24) : s;
int li(int v) { put('i$v'); return v; }
double ld(double v) { put('d${d(v)}'); return v; }
bool lb(bool v) { put('b$v'); return v; }
String ls(String v) { put('s$v'); return v; }
T lg<T>(T v) { put('g${show(v)}'); return v; }
int G = 1;
double GD = -0.0;
String GS = 'g';
int? GN;
A? GA;
int lazyInit = initLazy();
int initLazy() { put('lazy'); return 5; }
enum E { x, y, z }
mixin M { int h = 1; }
class H with M implements Comparable<H> { @override int compareTo(H o) => 0; }
int inc(int x) => x + 1;
// One value of each kind that is not a number, a text or a `bool`.
final List<Object?> kinds = [E.x, H(), <int>[1], (1, 'r'), inc, E.y, <String, int>{'a': 1}, H().compareTo, const <String>[]];
Object? kind(int i) => kinds[i % kinds.length];
E en(int i) => E.values[i % 3];
// What a `for`-`in` walks: arrays, other lists, other iterables.
final List<int> array = [4, 1, 3];
class Steps implements Iterator<int> {
  Steps(this.left);
  int left;
  @override
  int get current { put('cur$left'); return left; }
  @override
  bool moveNext() { put('next'); return --left > 0; }
}
class Counted extends Iterable<int> {
  Counted(this.n);
  final int n;
  @override
  Iterator<int> get iterator { put('it$n'); return Steps(n); }
}
class Own extends ListBase<int> {
  Own(this.inner);
  final List<int> inner;
  @override
  int get length { put('len'); return inner.length; }
  @override
  set length(int v) => inner.length = v;
  @override
  int operator [](int i) { put('at$i'); return inner[i]; }
  @override
  void operator []=(int i, int v) => inner[i] = v;
}
List<int> list(int k, int a) => switch (k % 5) {
      0 => [a, 2, a], 1 => Own([a, 1]), 2 => List.unmodifiable([a, 5]), 3 => Uint8List.fromList([a & 255, 7]), _ => const [] };
Iterable<int> walked(int k, int a) => switch (k % 5) {
      0 => {a, 2}, 1 => Counted(a % 4), 2 => [1, a].map((x) => li(x % 100)), 3 => {'a': a, 'b': 3}.values, _ => list(k + a, a) };
// A list that a loop over it changes.
final List<int> grown = [1, 2, 3];
class Bag { final List<int> items = [1, 2, 3]; }
final Bag bag = Bag();
int refill(List<int> l, int n) { l.clear(); for (int i = 0; i < n; i++) { l.add(i + 1); } return n; }
int alter(List<int> l, int k) { if (k % 4 == 0) { if (l.length < 7) l.add(k); } else if (k % 4 == 1 && l.isNotEmpty) { l.removeLast(); } else if (k % 4 == 2 && l.isNotEmpty) { l[0] = k; } return l.length; }
// Small enough to be written in place, and they throw.
int risky(A q, int k) { if (q.f > k) throw 'risky'; return q.f; }
int riskySet(A q, int k) { q.f = k; if (k > 2) throw q; q.f = k + 1; return k; }
// Every step of a creation leaves a trace, and may throw.
int step(String n, int x) { put('$n$x'); if (x > 90) throw 'step$n'; return x; }
class Base { Base(int x) : b = step('b', x) { put('Base$b$c'); step('B', x + b); } int c = step('c', 1); final int b; int get sum => b * 10 + c; }
class Derived extends Base {
  Derived(int x, {int y = 3}) : d = step('d', y), super(step('s', x)) { e = e + step('e', d); }
  Derived.of(int x) : this(step('t', x), y: x + 1);
  int e = step('i', 2); final int d; int? g;
  @override
  int get sum => super.sum * 100 + d * 10 + e;
}
class Plain { Plain(this.x, [this.y = 7]); final int x; int y; int z = 4; }
// Its body writes what the caller may have read before.
class Stored { Stored(A o, this.x) { o.f = x; G += x; if (x > 90) throw 'stored'; } final int x; }
class Passed extends Plain { Passed(super.x, int k) : w = k + 1; int w; }
const Object unset = Unset();
class Unset { const Unset(); }
@pragma('dart2js:prefer-inline')
bool same(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is String && b is String) return a == b;
  if (a is num && b is num) return a == b || (a.isNaN && b.isNaN);
  if (a is Function || a is Stream || a is Record) return a == b;
  return false;
}
// The forms that the direct emitter writes in place of a call: an identity guard,
// a cast that nobody checks, a class without objects, the accessors of a generic
// class.
bool alike(Object? a, Object? b, int k) {
  if (identical(a, b)) return true;
  put('alike$k');
  for (int i = 0; i < 2; i++) { if (a is num && b is num && a + i == b) return k > 3; }
  return a is String && b is String && a.length == b.length;
}
bool unlike(int k, Object? a, Object? b) {
  if (identical(b, a)) return false;
  put('unlike$k');
  for (int i = 0; i < 2; i++) { if (a is num && b is num && a + i == b) return k > 3; }
  return k.isEven;
}
/// What JavaScript and the VM agree on: `1` and `1.0` are identical in one alone.
Object? plain(Object? o) => o is num ? (o < 0 ? 'less' : 'num') : o is String ? 'text' : o;
Never broken(int k) { put('broken$k'); throw StateError('b$k'); }
Never brokenIf(int k) { if (k > 0) { put('up'); throw StateError('u'); } else { broken(k); } }
int maybe(int k) { if (k > 2) return k; put('maybe$k'); throw StateError('m$k'); }
@pragma('dart2js:as:trust')
T trusted<T>(Object? o) => o as T;
class Gone { int get gone => 1; }
class Kept<T> {
  Kept(this.a, this.t);
  final A a;
  T t;
  final List<int> _marks = [];
  List<int> get marks => _marks;
  int get kf => a.f;
  set kf(int v) => a.f = v;
  bool get even => a.f == a.k;
  void nothing() {}
  int raise(int by) { if (by > 3) return a.f; a.f += by; return a.f * 2; }
  T swap(T other) { final T was = t; t = other; return was; }
  Kept<T> get me => this;
  bool has(Object? o) => o is T;
  int get deep => me.a.f + kf;
}
/// A type variable promoted to the class that has the member.
int fOf<X extends Object>(X x) { if (x is A) { x.f = x.f + 1; return x.f + x.k; } return 0; }
Kept<String> keep(A a, int k) { put('keep$k'); return Kept(a, 'k$k'); }
/// A subtype of `A` that inherits nothing from it, and has no objects.
mixin Watched on A { int watched = 0; int watch() => watched += f + k; }
class W extends C with Watched {}
int watching(int k) { final w = W(); w.f += k; return w.watch() + fOf(w); }
class A {
  A(this.f, this.g, this.s, {this.next, this.n, this.k = 3}) { put('A$f'); }
  A.quiet(this.f) : g = 0.5, s = 'q', k = f + 1;
  int f;
  double g;
  String s;
  bool c = false;
  int? n;
  A? next;
  Object? o;
  // Written with fewer kinds of values than their type has.
  Object? _i = unset;
  Object? _s;
  Object? _m = unset;
  Object? _z;
  Object? _k = 1.5;
  final int k;
  String get name => 'A';
  int get noisy { put('get$f'); return f; }
  set noisy(int v) { put('set$v'); f = v; }
  int m(int v) { f = v; GS = 'm'; put('m$v'); return k; }
  int pure(int v) => v + k;
  A self() { put('self'); return this; }
  A? maybe(bool b) => b ? this : null;
  void bump() { f++; G += 2; }
}
class B extends A {
  B(super.f, super.g, super.s) : extra = f;
  int extra;
  @override
  Object? _s = 7;
  @override
  String get name => 'B';
  @override
  int get noisy { put('getB'); return extra; }
  @override
  set noisy(int v) { put('setB$v'); extra = v; }
  @override
  int m(int v) { super.m(v); extra++; return -k; }
}
// The `_k` that `D` inherits is also the one of `K`, which is no supertype of `A`.
class K { Object? _k = 1.5; }
class D extends A implements K {
  D() : super(3, 0.5, 'd');
}
void viaK(Object? o, String v) { if (o is K) o._k = v; }
// The same name as a field that nobody overrides (`Q.k`), as one that a class
// overrides with an accessor (`N.k`, not below `N2`), and as an accessor of a
// class that is none of them.
class N {
  N(this.k, this.v);
  final int k;
  int v;
  int add(int x, int y) => x + y;
  int fail() => throw 'fail';
}
class N2 extends N { N2(super.k, super.v); }
class N3 extends N {
  N3() : super(1, 2);
  @override
  int get k { put('N3.k'); return 5; }
}
class Q {
  Q(this.k);
  final int k;
  int add(int x, int y) => x - y;
}
class X {
  int get k { put('X.k'); return 6; }
  int get v { put('X.v'); return 7; }
}
Object odd(int i) => switch (i % 6) { 0 => N(3, 4), 1 => N2(5, 6), 2 => N3(), 3 => Q(8), 4 => X(), _ => 'odd' };
N oddN(int i) => switch (i % 3) { 0 => N(3, 4), 1 => N2(5, 6), _ => N3() };
int never() => throw 'never';
// The type of a field in the object may be narrower than in the type of the
// receiver: a write checks the value.
mixin GM<T> { T? _gm; late T _gk; }
class GB<T> {
  GB(this._gw, this.gp);
  T _gw;
  T gp;
  T? _gn;
  T? gn;
  late T _gl;
  late T gl;
  T get gv => _gw;
  set gv(T v) { put('gv'); _gw = v; }
  void take(T v) { _gw = v; }
  void own(Object? v) { final GB<Object?> g = this; g._gw = v; }
  void ownLate(Object? v) { final GB<Object?> g = this; g._gl = v; }
  void ownCast(Object? v) { (this as GB<Object?>)._gn ??= v; }
  String get all => '${show(_gw)},${show(gp)},${show(_gn)},${show(gn)}';
}
class GI extends GB<int> { GI(super.a, super.b); void mine(int v) { _gw = v; _gl = v; gp = _gl + 1; } }
class GX<T> extends GB<T> with GM<T> { GX(super.a, super.b); }
GB<Object> covO(int k) => switch (k % 4) { 0 => GB<Object>(1, 2), 1 => GB<int>(1, 2), 2 => GI(3, 4), _ => GX<int>(5, 6) };
GB<Object?> covQ(int k) => switch (k % 4) { 0 => GB<Object?>(1, 2), 1 => GB<int>(1, 2), 2 => GB<int?>(3, 4), _ => GX<int>(5, 6) };
GB<num> covN(int k) => switch (k % 4) { 0 => GB<num>(1, 2), 1 => GB<int>(1, 2), 2 => GI(3, 4), _ => GX<int>(5, 6) };
GX<Object> covX(int k) => k.isEven ? GX<Object>(1, 2) : GX<int>(5, 6);
T same1<T>(T g) { put('r'); return g; }
void covT<X extends GB<Object>>(X g, Object v) { g._gw = v; g._gn ??= v; }
class GH<X extends GB<Object>> { GH(this.x); X x; void set1(Object v) { x._gw = v; } void set2(Object v) { x._gl = v; } }
class VA { covariant A _va = A.quiet(1); covariant A vp = A.quiet(2); }
class VB extends VA { @override B _va = B(1, 0.5, 'v'); @override B vp = B(2, 0.5, 'v'); }
VA covV(int k) => k.isEven ? VA() : VB();
"""

# With accessors in the place of the fields of `A`: a read of a field through `A`
# is then a call.
IMPLEMENTS = r"""
class C implements A {
  int _f = 2;
  @override
  int get f { put('C.f'); return _f; }
  @override
  set f(int v) { put('C.f=$v'); _f = v; }
  @override
  double get g => 1.5;
  @override
  set g(double v) { put('C.g=${d(v)}'); }
  @override
  String s = 'c';
  @override
  bool c = true;
  @override
  int? get n { put('C.n'); return _f > 3 ? null : _f; }
  @override
  set n(int? v) { put('C.n=$v'); }
  @override
  A? next;
  @override
  Object? o = 'o';
  @override
  Object? _i = false;
  @override
  Object? get _s { put('C._s'); return _f.isEven ? null : 'c'; }
  @override
  set _s(Object? v) { put('C._s=${show(v)}'); }
  @override
  Object? _m;
  @override
  Object? _z;
  @override
  Object? _k;
  @override
  int get k { put('C.k'); return 4; }
  @override
  String get name => 'C';
  @override
  int noisy = 9;
  @override
  int m(int v) => v;
  @override
  int pure(int v) => v - 1;
  @override
  A self() => this;
  @override
  A? maybe(bool b) => null;
  @override
  void bump() { put('C.bump'); }
}
"""
EXTENDS = r"""
class C extends A {
  C() : super(2, 1.5, 'c', k: 4);
  @override
  String get name => 'C';
  @override
  A? maybe(bool b) => null;
}
"""

PARAMS = [("int", "a"), ("int", "b"), ("double", "x"), ("String", "s"), ("bool", "c"),
          ("int?", "n"), ("A", "p"), ("A?", "q"), ("Object?", "o"), ("String?", "t")]
VECTORS = [
    "3, -7, 1.5, 'ab', true, null, A(4, 2.5, 'p'), null, 'o', null",
    "0, 1, -0.0, '', false, 0, B(-2, double.nan, ''), D(), 0, ''",
    "-1, 999983, double.nan, 'zé', true, 5, C(), C(), null, 'tt'",
    "65535, 2, double.infinity, '10', false, -4, D(), B(1, 1e300, 'w'), true, 'ab'",
    # The same object under several names.
    "7, 7, 0.1, 'a', true, 7, A(1000000, 3.0, 'x', n: 0), =p, =p, 'a'",
]
VAR = 10**12
KEEP = 10**6
SAFE = 2**52


class Block:
    """A statement: a line, or a header with bodies and separators."""

    def __init__(self, parts):
        self.parts = parts  # str or list of Block

    def text(self, ind=1):
        out = []
        for p in self.parts:
            if isinstance(p, str):
                out.append("  " * ind + p)
            else:
                out.extend(b.text(ind + 1) for b in p)
        return "\n".join(out)


def line(s):
    return Block([s])


class Gen:
    libs = None

    def __init__(self, rng, index, wide):
        self.r, self.index, self.wide = rng, index, wide
        self.scopes = [{}]
        self.fixed = set()
        self.counter = 0
        self.labels = []  # (label or None, is_loop)
        self.depth = 0
        self.loops = 0
        self.in_catch = 0
        self.in_closure = 0
        for t, n in PARAMS:
            self.scopes[0].setdefault(t, []).append(n)

    # ------------------------------------------------------------ names
    def fresh(self, p="v"):
        self.counter += 1
        return f"{p}{self.counter}"

    def declare(self, t, n, fixed=False):
        self.scopes[-1].setdefault(t, []).append(n)
        if fixed:
            self.fixed.add(n)

    def names(self, t, assign=False):
        return [n for s in self.scopes for n in s.get(t, []) if not (assign and n in self.fixed)]

    def pick(self, *weighted):
        total = sum(w for w, _ in weighted)
        k = self.r.random() * total
        for w, f in weighted:
            k -= w
            if k < 0:
                return f()
        return weighted[-1][1]()

    def var(self, t):
        v = self.names(t)
        return self.r.choice(v) if v else None

    # ------------------------------------------------------------ places
    def place(self, t, dep):
        """An assignable expression of type `t`."""
        fields = {"int": ["f", "noisy"], "double": ["g"], "String": ["s"], "bool": ["c"],
                  "int?": ["n"], "A?": ["next"], "Object?": ["o"]}.get(t, [])
        tops = {"int": ["G", "lazyInit"] if self.wide else ["G"], "double": ["GD"], "String": ["GS"], "int?": ["GN"], "A?": ["GA"]}.get(t, [])
        local = self.names(t, True)
        c = []
        if local:
            c += [(6, lambda: self.r.choice(local))]
        if fields:
            c += [(3, lambda: f"{self.recv(dep)}.{self.r.choice(fields)}")]
        if tops:
            c += [(1.5, lambda: self.r.choice(tops))]
        return self.pick(*c)

    def recv(self, dep):
        return self.pick((6, lambda: self.var("A")), (1, lambda: f"{self.var('A?')}!"),
                         (1 if dep > 0 else 0, lambda: f"({self.e('A', dep - 1)})"))

    # ------------------------------------------------------------ expressions
    def e(self, t, dep):
        if t == "int":
            return self.int(dep)[0]
        return getattr(self, {"double": "double", "String": "string", "bool": "bool", "int?": "intn",
                              "String?": "stringn", "A": "a", "A?": "an", "Object?": "obj"}[t])(dep)

    def small(self, dep):
        """An int no larger than KEEP."""
        s, b = self.int(dep)
        return s if b <= KEEP else f"({s}) % 1000003"

    def int(self, dep):
        r = self.r
        if dep <= 0:
            return self.pick((5, lambda: (self.var("int"), VAR)),
                             (3, lambda: ((lambda v: (f"({v})" if v < 0 else str(v), abs(v)))(r.choice([0, 1, 2, -1, 3, 7, 10, 255, 65535, -8])))),
                             (1, lambda: ("G", VAR)))

        def add():
            (a, x), (b, y) = self.int(dep - 1), self.int(dep - 1)
            return (f"({a} {r.choice('+-')} {b})", x + y)

        def mul():
            (a, x), (b, y) = self.int(dep - 1), self.int(dep - 1)
            if x * y > SAFE:
                a, b, x, y = f"({a} % 9973)", f"({b} % 9973)", 9973, 9973
            return (f"({a} * {b} + 0)", x * y)

        def bits():
            (a, _), (b, _) = self.int(dep - 1), self.int(dep - 1)
            return self.pick((3, lambda: (f"(({a} {r.choice('&|^')} {b}) & {r.choice(['0xFFFF', '0xFF', '0x7FFFFFFF'])})", 2**31)),
                             (1, lambda: (f"(~{a} & 0xFFFFF)", 2**20)),
                             (1, lambda: (f"((({a}) & 0xFFFF) << {r.choice([0, 1, 5, 15])})", 2**31)),
                             (1, lambda: (f"((({a}) & 0x7FFFFFFF) {r.choice(['>>', '>>>'])} {r.choice([0, 1, 3, 31])})", 2**31)),
                             (1, lambda: (f"((({a}) & 0xFFFF) >> ({b} % 40))", 2**16)))

        def div():
            a, x = self.int(dep - 1)
            b, _ = self.int(dep - 1)
            return self.pick((2, lambda: (f"({a} % {r.choice([1, 2, 3, 7, -5, 1000])})", 1000)),
                             (2, lambda: (f"({a} ~/ {r.choice([1, 2, 3, -7, 10])} + 0)", x)),
                             (1, lambda: (f"({a} ~/ ({b}) + 0)", x)),
                             (1, lambda: (f"({a} % (({b}).abs() % 5 + 1))", 5)),
                             (1, lambda: (f"({a}.remainder({r.choice([2, 5, -3])}) + 0)", 5)))

        def assign():
            w = self.place("int", dep - 1)
            return self.pick((3, lambda: (f"({w} = {self.small(dep - 1)})", KEEP)),
                             (2, lambda: (f"({w} {r.choice(['+=', '-='])} {self.small(dep - 1)})", VAR)),
                             (3, lambda: (r.choice([f"({w}++)", f"({w}--)", f"(++{w})", f"(--{w})"]), VAR)))

        def cond():
            c = self.bool(dep - 1)
            (a, x), (b, y) = self.int(dep - 1), self.int(dep - 1)
            return (f"({c} ? {a} : {b})", max(x, y))

        def call():
            if self.index == 0:
                return (f"li({self.small(dep - 1)})", KEEP)
            return (f"f{r.randrange(max(0, self.index - 6), self.index)}({self.args(dep - 1)})", VAR)

        return self.pick(
            (3, lambda: self.int(0)), (4, add), (2, mul), (2, bits), (2, div), (3, assign), (2, cond),
            (1.5, lambda: (f"li({self.small(dep - 1)})", KEEP)),
            (2.5, lambda: (f"{self.recv(dep - 1)}.{r.choice(['f', 'noisy', 'k', 'f'])}", VAR)),
            (1.5, lambda: (f"{self.recv(dep - 1)}.{r.choice(['m', 'pure'])}({self.small(dep - 1)})", VAR)),
            (1.5, lambda: (f"({self.intn(dep - 1)} ?? {self.int(dep - 1)[0]})", VAR)),
            (0.7, lambda: (f"{self.var('int?')}!", VAR)),
            (1, lambda: (f"({self.string(dep - 1)}).length", 100)),
            (0.5, lambda: (f"({self.string(dep - 1)}).codeUnitAt({r.choice(['0', '1'])})", 70000)),
            (0.7, lambda: (f"({self.double(dep - 1)} % 100).{r.choice(['toInt', 'floor', 'round', 'ceil', 'truncate'])}() + 0".join("()"), 101)),
            (0.7, lambda: (f"({self.int(dep - 1)[0]}).{r.choice(['abs()', 'sign', 'abs()'])}", VAR)),
            (0.4, lambda: (f"(-({self.int(dep - 1)[0]}) + 0)", VAR)),
            (0.3 if self.wide else 0.05, lambda: ("lazyInit", VAR)),
            (0.8, call),
            (0.5, lambda: (f"({self.string(dep - 1)}).compareTo({self.string(dep - 1)})", 1)))

    def args(self, dep):
        return ", ".join(self.small(min(dep, 1)) if t == "int" else self.e(t, min(dep, 1)) for t, _ in PARAMS)

    def double(self, dep):
        r = self.r
        if dep <= 0:
            return self.pick((5, lambda: self.var("double")),
                             (3, lambda: r.choice(["0.0", "(-0.0)", "0.5", "1.0", "(-1.5)", "1e10", "double.nan", "double.infinity", "double.maxFinite"])),
                             (1, lambda: "GD"))
        return self.pick(
            (3, lambda: self.double(0)),
            (4, lambda: f"({self.double(dep - 1)} {r.choice('+-*/')} {self.double(dep - 1)})"),
            (1, lambda: f"({self.double(dep - 1)} % {r.choice(['3.0', '0.7', '-2.5'])})"),
            (1.5, lambda: f"({self.int(dep - 1)[0]} / {self.int(dep - 1)[0]})"),
            (1, lambda: f"({self.int(dep - 1)[0]}).toDouble()"),
            (1, lambda: f"({self.double(dep - 1)} {r.choice('+-*')} {self.int(dep - 1)[0]})"),
            (1, lambda: f"(-({self.double(dep - 1)}))"),
            (1, lambda: f"({self.double(dep - 1)}).{r.choice(['abs()', 'floorToDouble()', 'truncateToDouble()', 'roundToDouble()'])}"),
            (2, lambda: f"{self.recv(dep - 1)}.g"),
            (2, lambda: f"({self.place('double', dep - 1)} {r.choice(['=', '+=', '*=', '-='])} {self.double(dep - 1)})"),
            (1, lambda: f"ld({self.double(dep - 1)})"),
            (2, lambda: f"({self.bool(dep - 1)} ? {self.double(dep - 1)} : {self.double(dep - 1)})"))

    def string(self, dep):
        r = self.r
        if dep <= 0:
            return self.pick((5, lambda: self.var("String")),
                             (3, lambda: r.choice(["''", "'a'", "'0'", "'é'", "'xy'", "'null'"])), (1, lambda: "GS"))
        return self.pick(
            (3, lambda: self.string(0)),
            (3, lambda: f"cap({self.string(dep - 1)} + {self.string(dep - 1)})"),
            (3, lambda: "cap('" + r.choice(["", "k", "$$"]).replace("$$", "\\$") + "${" + self.int(dep - 1)[0] + " + 0}${" + self.string(dep - 1) + "}')"),
            (1, lambda: "'${" + self.bool(dep - 1) + "}'"),
            (1, lambda: self.starts(dep)),
            (1, lambda: "'${" + self.stringn(dep - 1) + "}'"),
            (2, lambda: f"{self.recv(dep - 1)}.s"),
            (2, lambda: f"({self.place('String', dep - 1)} = {self.string(dep - 1)})"),
            (1, lambda: f"ls({self.string(dep - 1)})"),
            (1.5, lambda: f"({self.stringn(dep - 1)} ?? {self.string(dep - 1)})"),
            (1, lambda: f"show({self.obj(dep - 1)})"),
            (0.7, lambda: f"({self.string(dep - 1)}).substring({r.choice(['0', '1', '2'])})"),
            (0.5, lambda: f"{self.recv(dep - 1)}.name"),
            (2, lambda: f"({self.bool(dep - 1)} ? {self.string(dep - 1)} : {self.string(dep - 1)})"))

    def starts(self, dep):
        """A text whose first part has the type `bool` and code that starts
        with a quote."""
        s = self.string(dep - 1)
        first = self.r.choice([f"'ab'.startsWith({s})", f"'ab'.contains({s})", f"'ab'.endsWith({s})", f"'a' == {s}", "'ab'.isEmpty"])
        return "'${" + first + "}${" + self.bool(dep - 1) + "}" + self.r.choice(["", "", "-", "${" + self.small(0) + "}"]) + "'"

    def bool(self, dep):
        r = self.r
        if dep <= 0:
            return self.pick((4, lambda: self.var("bool")), (1, lambda: r.choice(["true", "false"])),
                             (3, lambda: f"({self.var('int')} {r.choice(['<', '>', '<=', '>=', '==', '!='])} {r.choice(['0', '1', '5', self.var('int')])})"),
                             (1, lambda: f"({self.var(r.choice(['int?', 'A?', 'String?', 'Object?']))} {r.choice(['==', '!='])} null)"))
        ops = ["<", ">", "<=", ">=", "==", "!="]
        return self.pick(
            (3, lambda: self.bool(0)),
            (3, lambda: f"({self.int(dep - 1)[0]} {r.choice(ops)} {self.int(dep - 1)[0]})"),
            (2, lambda: f"({self.double(dep - 1)} {r.choice(ops)} {self.double(dep - 1)})"),
            (1, lambda: f"({self.string(dep - 1)} {r.choice(ops[4:])} {self.string(dep - 1)})"),
            (4, lambda: f"({self.bool(dep - 1)} {r.choice(['&&', '||'])} {self.bool(dep - 1)})"),
            (2, lambda: f"!{self.bool(dep - 1)}"),
            (1, lambda: f"({self.bool(dep - 1)} {r.choice(['==', '!=', '&', '|', '^'])} {self.bool(dep - 1)})"),
            (2, lambda: f"lb({self.bool(dep - 1)})"),
            (1.5, lambda: f"({self.place('bool', dep - 1)} = {self.bool(dep - 1)})"),
            (1.5, lambda: self.equal(dep)),
            (2, lambda: self.slot(dep)),
            (1, lambda: f"identical({self.an(dep - 1)}, {self.an(dep - 1)})"),
            (1, lambda: self.is_a(self.r.choice([self.var('Object?'), self.var('A?'), self.var('A'), 'lg<Object?>(' + self.obj(dep - 1) + ')']))),
            (0.3, lambda: f"(lg<Object?>({self.obj(dep - 1)}) is Object)"),
            (1, lambda: f"({self.double(dep - 1)}).{r.choice(['isNaN', 'isNegative', 'isInfinite', 'isFinite'])}"),
            (0.7, lambda: f"({self.int(dep - 1)[0]}).{r.choice(['isEven', 'isOdd'])}"),
            (0.7, lambda: f"({self.string(dep - 1)}).{r.choice(['isEmpty', 'isNotEmpty'])}"),
            (1, lambda: f"({self.bool(dep - 1)} ? {self.bool(dep - 1)} : {self.bool(dep - 1)})"))

    def slot(self, dep):
        field, t = self.r.choice([("_i", "int?"), ("_i", "int"), ("_s", "String"), ("_s", "String?"), ("_m", "Object?"), ("_i", "Object?"), ("_s", "Object?"), ("_z", "String?"), ("_k", "String"), ("_k", "String")])
        v = self.e(t, dep - 1)
        read = f"{self.recv(dep - 1)}.{field}"
        return self.pick((3, lambda: f"same({read}, {v})"), (2, lambda: f"({read} {self.r.choice(['==', '!='])} {v})"),
                         (2, lambda: f"({read} is{self.r.choice(['', '!'])} {self.r.choice(self.IS + ['Unset'])})"),
                         (1, lambda: f"identical({read}, {self.r.choice(['unset', 'null', v if t != 'int' else 'null'])})"))

    def s_slot(self):
        field, t = self.r.choice([("_i", "int?"), ("_i", "int"), ("_s", "String"), ("_s", "String"), ("_m", "Object?"), ("_m", "Unset"), ("_z", "String"), ("_z", "E"), ("_k", "double")])
        v = "unset" if t == "Unset" else self.r.choice(["E.x", "E.y", "en(2)"]) if t == "E" else self.small(self.dep()) if t == "int" else self.e(t, self.dep())
        if self.wide and self.r.random() < 0.1:
            return line(f"({self.var('A')} as dynamic).{self.r.choice(['_i', '_s'])} = {v};")
        if self.r.random() < 0.08:
            return line(f"viaK({self.an(0)}, 'k');")
        r = self.recv(1)
        if self.r.random() < 0.4 and t != "Unset" and "=" not in r:
            n = self.fresh()
            return Block([f"final {t} {n} = {v};", f"if (!same({r}.{field}, {n})) {{", [line(f"put('w{field}');"), line(f"{r}.{field} = {n};")], "}"])
        return line(f"{r}.{field} {self.r.choice(['=', '=', '??='])} {v};")

    def s_counted(self):
        """A number that is negative or not by what each iteration gives it."""
        r, z, i = self.r, self.fresh("z"), self.fresh("i")
        first = self.pick((3, lambda: str(r.choice([0, 1, 5, 40]))), (1, lambda: f"({self.small(1)})"), (1, lambda: f"({self.small(1)}).abs()"))
        step = self.pick((2, lambda: f"{z} + {i} * 3"), (2, lambda: f"{z} * 3 + 1"), (1, lambda: f"{z} ~/ 2"), (2, lambda: f"{z} - {r.choice([1, 9, 30])}"), (1.5, lambda: f"-{z}"),
                         (1, lambda: f"({z} ^ 5) & 0xFF"), (1, lambda: f"{z} % 9 + {i}"), (1, lambda: f"{self.bool(0)} ? {z} : {z} - 2"), (1, lambda: f"({z} & 0xFFFF) >> 1"))
        reads = [f"d({z} % {r.choice([2, 7, 10])})", f"d({z} % ({self.small(0)}.abs() + 1))", f"({z} >> {r.choice([2, 3, 5])}) & 0x7FFFFFFF", f"{i} % 3", f"({z} * 2 + 1) % 5", f"d(({z} * 0) % 7)"]
        r.shuffle(reads)
        return Block([f"int {z} = {first};", f"for (int {i} = {r.choice(['0', '0', '-2'])}; {i} < {r.choice([2, 3])}; {i}++) {{",
                      [line("put('c" + "".join(f"${{{x}}}," for x in reads[:3]) + "');"), line(f"{z} = {step};")], "}"])

    def s_private(self):
        """The private members of this library in an object whose class, or whose
        static type, is of the other one."""
        r, v, k = self.r, self.fresh("p"), self.fresh("k")
        libs = self.libs
        t, mk = r.choice([("PA", "mkA"), ("PA", "mkAny"), ("PA", "mkAny"), (libs.pb, "mkB"), (libs.pb, "mkB"), (libs.pb, "mkC"), ("PC", "mkC"), ("dynamic", "mkAny")])
        names = None
        if libs.implemented and r.random() < 0.45:
            # An object without the private members of its interface.
            t, mk, names = "PA", "mkD", [n for n in libs.NAMES if libs.b[n] == "absent"] or None
        body = []
        for _ in range(r.randrange(3, 8)):
            body.append(libs.use(libs.a, v, r, names=names))
            if r.random() < 0.35:
                body.append(line(r.choice([f"{v}.workA();", f"put('${{fT{'<Object>' if t == 'dynamic' else ''}({v}, 1)}}');"] + ([f"{v}.workB();", f"touch({v});"] if t not in ("PA", "dynamic") else [f"if ({v} is {libs.pb}) touch({v});"]))))
        first = f"final {k} = ({self.small(1)}).abs() % 8;"
        return Block(["{", [line(first), Block(["try {", [line(f"final {t} {v} = {mk}({k});")] + body, "} on NoSuchMethodError {", [line("put('nsm');")], "}"])], "}"])

    def s_kept(self):
        """Through what the direct emitter writes in place of a call."""
        r, k = self.r, self.fresh("k")
        args = self.pick((2, lambda: f"plain({self.obj(1)}), plain({self.obj(1)})"), (1, lambda: f"{self.small(1)}, {self.small(1)}"))
        same = self.var("Object?")
        # Outside the text that uses it: a nested f-string with the same quotes needs Python 3.12.
        other = lambda: self.pick((1, lambda: f"plain({same})"), (1, lambda: f"plain({self.obj(1)})"))
        fails = f"{r.choice(['broken', 'brokenIf', 'maybe'])}({self.small(0)});"
        return self.pick(
            (2, lambda: Block(["try {", [line(f"if ({self.bool(1)}) {fails}")], [line("put('k');")], "} on StateError catch (e) {", [line("put(e.message);")], "}"])),
            (2, lambda: line(f"put('${{alike({args}, {self.small(0)})}}${{unlike({self.small(1)}, plain({same}), {other()})}}');")),
            (1, lambda: line(f"put(d(trusted<int>({self.small(1)}) + 1) + show(trusted<A?>({self.an(1)})));")),
            (1, lambda: line(f"put('${{watching({self.small(1)})}}');")),
            (1, lambda: line(f"put({self.obj(1)} is {r.choice(['', '!'])}Gone ? 'gone' : 'here');".replace("is !", "is! "))),
            (2, lambda: Block([f"final Kept<String> {k} = keep({self.recv(1)}, 1);", f"{k}.kf {r.choice(['=', '+='])} {self.small(1)};", f"if ({k}.marks.isEmpty) {k}.marks.add({k}.kf % 5);",
                               f"keep({self.recv(1)}, 2).nothing();", f"put('${{{k}.raise({self.small(0)})}}${{{k}.swap('z')}}${{{k}.t}}${{{k}.deep}}${{{k}.has('x')}}${{{k}.has({self.obj(1)})}}${{fOf({k}.a)}}${{fOf({k})}}');", f"put('${{{k}.marks.length}}${{{k}.marks[0]}}${{keep({k}.a, 3).even}}${{{k}.even}}');"])))

    def s_covariant(self):
        """Writes to the fields of an object whose type may be narrower than the
        one its receiver has here: each may throw a `TypeError`."""
        r, g = self.r, self.fresh("g")
        if r.random() < 0.12:
            f = r.choice(["_va", "vp"])
            return Block(["try {", [line(f"final {g} = covV({self.small(1)});"), line(f"{g}.{f} = {r.choice([self.var('A'), self.a(1), self.a(1)])};"), line(f"put(tag({g}.{f}));")], "} on TypeError { put('cov'); }"])
        k = r.choice("OOQNNX")
        made = {"O": ["GB<Object>(1, 2)", "GB<int>(1, 2)"], "Q": ["GB<int?>(1, null)"], "N": ["GB<num>(1, 2)", "GB<int>(1, 2)"], "X": ["GX<int>(1, 2)"]}[k]
        t = {"O": "GB<Object>", "Q": "GB<Object?>", "N": "GB<num>", "X": "GX<Object>"}[k]
        head = line(f"final {r.choice([t, t, ''])} {g} = {r.choice(made)};" if r.random() < 0.2 else f"final {g} = cov{k}({self.small(1)});")
        exact = head.parts[0].startswith("final  ")
        values = lambda: self.small(1) if exact and "int" in head.parts[0] else r.choice({"N": ["0.5", self.small(1), "GD * 0 + 1.5"], "Q": ["null", "'t'", self.small(1)]}.get(k, ["'t'", "ls('t')", self.small(1)]))
        def write():
            fields = ["_gw", "_gw", "gp", "gv", "_gn", "gn", "_gl", "gl"] + (["_gm", "_gm", "_gk"] if k == "X" and not exact else [])
            f, how = r.choice(fields), r.random()
            to = r.choice([g, g, g, f"same1({g})"])
            if how < 0.12 and k in "OX" and not exact:
                return line(r.choice([f"covT({g}, {values()});", f"GH<GB<Object>>({g}).set1({values()});", f"GH<GB<Object>>({g}).set2({values()});"]))
            if how < 0.24:
                return line(f"{g}.{r.choice(['own', 'own', 'ownLate', 'ownCast', 'take'])}({values()});")
            if k == "N" and not exact and f in ("_gw", "gp", "gv") and how < 0.7:
                return line(f"{to}.{f}{r.choice([' += 0.5', ' += 1', ' -= 0.5', '++', '--'])};")
            if f in ("_gn", "gn", "_gm") and how < 0.6:
                return line(f"{to}.{f} ??= {values()};")
            x = f"put(show({to}.{f} = {values()}));" if how > 0.9 else f"{to}.{f} = {values()};"
            return Block([x, f"put(show({g}.{f}));"])
        out = [head]
        for _ in range(r.randint(1, 3)):
            w = write()
            out.append(w if r.random() < 0.12 else Block(["try {", [w], "} on TypeError { put('cov'); }"]))
        return Block(["{", out + [line(f"put({g}.all);")], "}"])

    def s_related(self):
        """A write through a class that is no supertype of the one of the field,
        and what the field is seen to hold."""
        a, r = self.an(0), self.recv(0)
        return Block([f"viaK({a}, 'k');", f"put('k${{{r}._k is String}}${{{r}._k is double}}${{same({r}._k, 'k')}}');"])

    def s_checked(self):
        """A check that the receiver and the arguments of a call share."""
        x = self.r.choice(["q!", "q!", "(o as A)"])
        n = self.fresh()
        return self.pick((2, lambda: line(f"{x}.{self.r.choice(['m', 'pure'])}({x}.f % 1009);")),
                         (1, lambda: line(f"put('${{{x}.m({x}.k + {self.small(0)})}}');")),
                         (1, lambda: Block(["{", [line(f"final {n} = {x};"), line(f"{n}.m({n}.f % 7);")], "}"])),
                         # Only the argument asks for the check: the receiver is promoted.
                         (4, lambda: Block(["{", [line(f"final Object? {n} = {self.r.choice(['q', 'q', 'o'])};"), line(f"final {n}f = ({n} as A).f % 7;"), line(f"put('${{{n}.{self.r.choice(['m', 'pure'])}({n}f)}}');")], "}"])),
                         (4, lambda: Block(["{", [line(f"final A? {n} = {self.r.choice(['q', 'q', 'p.next'])};"), line(f"final {n}f = {n}!.f % 7;"), line(f"put('${{{n}.{self.r.choice(['m', 'pure'])}({n}f)}}');")], "}"])))

    def s_ordered(self):
        """A condition with effects, computed before the receiver of the call
        whose argument asks for it."""
        n, b = self.fresh(), lambda: self.r.choice([f"lb({self.bool(1)})", self.bool(1), f"lb({self.bool(0)})"])
        r = self.r.choice([f"{self.var('A')}.self()", "lg(p)", f"lg({self.var('A')})"])
        return Block(["{", [line(f"final bool {n} = {self.bool(1)} ? {b()} : {b()};"),
                            line(f"put('${{{r}.{self.r.choice(['m', 'pure'])}({n} ? {self.small(0)} : {self.small(0)})}}');")], "}"])

    def s_tested(self):
        """A field that never changes, read in a loop from a value that only a
        test, a promotion or a cast inside or outside the loop says has it:
        other values have an accessor of that name, whose effect is seen."""
        r = self.r
        z, s, i = self.fresh("z"), self.fresh("s"), self.fresh("i")
        t, given = r.choice([("N2", "Object"), ("N2", "N"), ("Q", "Object"), ("Q", "Object"), ("Q", "dynamic"), ("N", "Object")])
        value = f"{'oddN' if given == 'N' else 'odd'}({self.r.choice([str(r.randrange(6)), str(r.randrange(6)), self.small(1)])})"
        read = f"{s} += {z}.k;"
        k = r.randrange(9)
        if k == 8:
            value, given = f"{self.bool(1)} ? {t if t != 'N' else 'N2'}({'3, 4' if t != 'Q' else '3'}) : null", t + "?"
        test = f"{z} != null" if k == 8 else f"{z} is {t}"
        j = self.fresh("i")
        b = [[line(f"if ({test}) {read}")],
             [line(f"if ({z} is! {t}) {{ {r.choice(['break', 'continue'])}; }} else {{ {read} }}")],
             [line(f"if ({self.bool(1)} && {z} is {t} && {z}.k > {r.randrange(6)}) {read}")],
             [line(f"{s} += {z} is {t} ? {z}.k : 1;")],
             [line(f"if ({self.bool(1)}) {s} += ({z} as {t}).k;")],
             [Block([f"if ({test}) {{", [Block([f"for (int {j} = 0; {j} < 2; {j}++) {{", [line(read)], "}"])], "}"])],
             [Block([f"if ({test}) {{", [line(r.choice([f"put('t${{{z}.k}}');", "G++;"])), line(read)], "} else {", [line(f"{s}--;")], "}"])],
             [line(read)],
             [line(f"if ({test}) {read}")]][k]
        loop = Block([f"for (int {i} = 0; {i} < {r.choice([0, 1, 2, 3])}; {i}++) {{", b, "}"])
        if k == 7:
            loop = Block([f"if ({test}) {{", [loop], "}"])
        return Block(["{", [line(f"final {given} {z} = {value};"), line(f"int {s} = 0;"), loop, line(f"put('${s}');")], "}"])

    def s_unreached(self):
        """An argument that always throws before others that read or write the
        fields that the `finally` around it reads."""
        r = self.r
        m, lab, out = self.fresh("m"), self.fresh("L"), r.random() < 0.5
        cls = r.choice(["N2", "Q"])
        after = r.choice([f"{m}.k", f"{m}.k", f"{m}.k + {self.small(0)}"] + ([f"{m}.v = {m}.k", f"{m}.v"] if cls == "N2" else []))
        first = r.choice(["never()", f"{m}.fail()" if cls == "N2" else "never()", f"({self.bool(1)} ? never() : 1)", f"{m}.add(1, never())"])
        reads = [f"put('${{{m}.k}}');"] + ([f"put('${{{m}.v}}');"] if cls == "N2" else [])
        t = Block(["try {", [line(f"put('${{{m}.add({first}, {after})}}');")], "} finally {", [line(x) for x in reads] + ([line(f"break {lab};")] if out else []), "}"])
        return Block(["{", [line(f"final {m} = {cls}({self.small(0)}{', 2' if cls == 'N2' else ''});")] +
                      ([Block([f"{lab}: {{", [t], "}"]), line(reads[0])] if out else [t]), "}"])

    def equal(self, dep):
        t = self.r.choice(["int?", "String?", "A?", "Object?", "Object?"])
        u = self.r.choice([t, t, "Object?", "null"])
        right = "null" if u == "null" else self.e(u, dep - 1)
        return f"({self.e(t, dep - 1)} {self.r.choice(['==', '!='])} {right})"

    def intn(self, dep):
        if dep <= 0:
            return self.pick((5, lambda: self.var("int?")), (1, lambda: "GN"), (1, lambda: self.var("int")))
        return self.pick(
            (3, lambda: self.intn(0)),
            (3, lambda: f"{self.an(dep - 1)}?.{self.r.choice(['f', 'n', 'noisy', 'k'])}"),
            (1, lambda: f"{self.an(dep - 1)}?.next?.f"),
            (1, lambda: f"{self.an(dep - 1)}?.m({self.small(dep - 1)})"),
            (1, lambda: f"{self.an(dep - 1)}?.self().f"),
            (1.5, lambda: f"({self.place('int?', dep - 1)} = {self.intn(dep - 1)})"),
            (1.5, lambda: f"({self.place('int?', dep - 1)} ??= {self.small(dep - 1)})"),
            (1, lambda: f"({self.bool(dep - 1)} ? {self.intn(dep - 1)} : null)"),
            (0.7, lambda: f"lg<int?>({self.intn(dep - 1)})"),
            (1, lambda: f"{self.recv(dep - 1)}.n"))

    def stringn(self, dep):
        if dep <= 0:
            return self.pick((5, lambda: self.var("String?")), (1, lambda: self.var("String")), (0.5, lambda: "null"))
        return self.pick((3, lambda: self.stringn(0)), (2, lambda: f"{self.an(dep - 1)}?.s"),
                         (1, lambda: f"({self.place('String?', dep - 1)} = {self.stringn(dep - 1)})"),
                         (1, lambda: f"({self.place('String?', dep - 1)} ??= {self.string(dep - 1)})"),
                         (1, lambda: f"({self.bool(dep - 1)} ? {self.string(dep - 1)} : null)"))

    def a(self, dep):
        if dep <= 0:
            return self.var("A")
        r = self.r
        return self.pick((4, lambda: self.var("A")), (1, lambda: f"{self.var('A?')}!"),
                         (1, lambda: f"{self.recv(dep - 1)}.self()"),
                         (1, lambda: f"({self.an(dep - 1)} ?? {self.a(dep - 1)})"),
                         (1, lambda: f"A({self.small(dep - 1)}, {self.double(dep - 1)}, {self.string(dep - 1)}, {r.choice(['n', 'k'])}: {self.small(dep - 1)})"),
                         (0.7, lambda: f"A.quiet({self.small(dep - 1)})"),
                         (0.7, lambda: f"B({self.small(dep - 1)}, {self.double(dep - 1)}, {self.string(dep - 1)})"),
                         (1.5, lambda: f"({self.var('A')}{self.cascade(dep - 1)})"),
                         (1, lambda: f"({self.bool(dep - 1)} ? {self.a(dep - 1)} : {self.a(dep - 1)})"))

    def cascade(self, dep):
        def one():
            return self.pick((2, lambda: f"..f = {self.small(dep)}"), (1, lambda: f"..noisy = {self.small(dep)}"),
                             (1, lambda: f"..m({self.small(dep)})"), (1, lambda: "..bump()"),
                             (1, lambda: f"..g {self.r.choice(['=', '+='])} {self.double(dep)}"),
                             (0.5, lambda: "..f += 1"), (0.5, lambda: f"..n ??= {self.small(dep)}"))
        return "".join(one() for _ in range(self.r.randint(1, 2)))

    def an(self, dep):
        if dep <= 0:
            return self.pick((5, lambda: self.var("A?")), (1, lambda: self.var("A")), (0.7, lambda: "GA"))
        return self.pick((3, lambda: self.an(0)), (1, lambda: f"({self.an(dep - 1)})?.next"),
                         (1, lambda: f"{self.recv(dep - 1)}.next"),
                         (1, lambda: f"{self.recv(dep - 1)}.maybe({self.bool(dep - 1)})"),
                         (1.5, lambda: f"({self.place('A?', dep - 1)} = {self.an(dep - 1)})"),
                         (0.7, lambda: f"({self.place('A?', dep - 1)} ??= {self.a(dep - 1)})"),
                         (0.7, lambda: f"({self.var('A?')}?{self.cascade(dep - 1)})"),
                         (1, lambda: f"({self.bool(dep - 1)} ? {self.a(dep - 1)} : null)"))

    def obj(self, dep):
        t = self.r.choice(["int", "String", "bool", "A?", "int?", "Object?", "Object?", "double"])
        if self.r.random() < 0.15:
            return self.other()
        if self.r.random() < 0.12 and dep > 0:
            return f"{self.recv(dep - 1)}.{self.r.choice(['_i', '_s', '_m'])}"
        if t == "Object?":
            return self.var("Object?") if dep <= 0 or self.r.random() < 0.6 else f"({self.place('Object?', dep - 1)} = {self.obj(dep - 1)})"
        return self.e(t, dep - 1 if dep > 0 else 0)

    IS = ["num", "String", "bool", "A", "B", "String?", "E", "E", "H", "M", "Enum", "List", "Record", "Function", "Comparable", "Object", "Map"]

    def is_a(self, x):
        """`x is T`. A variable of type `A?` that is not an `A` has the type
        `Null`, and what `?.` reads from it the type `Never`."""
        t = self.r.choice(self.IS)
        return f"({x} is{self.r.choice(['', '!'])} {t})"

    def other(self):
        """An object of the kinds nothing else here has."""
        return self.pick((3, lambda: f"kind({self.r.randrange(9)})"), (2, lambda: f"en({self.r.randrange(3)})"), (2, lambda: self.r.choice(["E.x", "E.y"])))

    # ------------------------------------------------------------ statements
    def body(self, n):
        self.scopes.append({})
        self.depth += 1
        out = []
        for _ in range(self.r.randint(1, n)):
            s = self.stmt()
            out.append(s)
            if s.parts[0].split()[0].rstrip(";") in ("return", "break", "continue", "throw", "rethrow"):
                break
        self.depth -= 1
        self.scopes.pop()
        return out

    def dep(self):
        return self.r.choice([0, 1, 1, 2, 2, 3])

    TYPES = ["int", "int", "int", "double", "String", "bool", "int?", "String?", "A", "A?", "Object?"]

    def stmt(self):
        r = self.r
        nest = self.depth < 5
        loop = nest and self.loops < 3
        ws = [
            (1.5, self.s_slot), (0.5, self.s_related), (0.8, self.s_covariant), (0.8, self.s_counted), (0.8, self.s_kept), (0.7, self.s_checked), (0.7, self.s_ordered), (0.8, self.s_tested), (0.5, self.s_unreached), (5, self.s_decl), (7, self.s_assign), (3, self.s_effect), (2, lambda: line(f"put(show({self.obj(self.dep())}));")),
            (6 if nest else 0, self.s_if), (4.5 if loop else 0, self.s_loop), (1.5 if loop else 0, self.s_forin), (0.8 if loop else 0, self.s_changed), (0.8 if loop else 0, self.s_unwound), (0.8, self.s_created), (2 if nest else 0, self.s_try),
            ((1.2 if self.wide else 0.06) if nest else 0, self.s_switch), (0.7 if nest else 0, self.s_block),
            (0.6 if self.depth > 1 else 0, lambda: line(f"return {self.int(self.dep())[0]};")),
            (0.4 if self.depth > 1 else 0, self.s_throw),
            (3 if self.labels else 0, self.s_jump),
        ]
        if self.libs:
            ws += [(6, self.s_private)]
        if self.wide:
            ws += [(1, self.s_closure), (0.7, self.s_list)]
        return self.pick(*ws)

    def s_decl(self):
        t = self.r.choice(self.TYPES)
        n = self.fresh()
        if self.r.random() < 0.12 and t in ("int", "String", "A"):
            v = self.small(1) if t == "int" else self.e(t, 1)
            s = Block([f"late {t} {n};", f"if (lb({self.bool(1)})) {n} = {v};"])
            s = Block([f"{t} {n};", f"if ({self.bool(1)}) {{ {n} = {v}; }} else {{ {n} = {v}; }}"]) if not self.wide or self.r.random() < 0.7 else s
        else:
            v = self.small(self.dep()) if t == "int" else self.e(t, self.dep())
            fin = self.r.random() < 0.25
            s = line(f"{'final ' if fin else ''}{t} {n} = {v};")
            if fin:
                self.fixed.add(n)
        self.declare(t, n)
        return s

    def s_assign(self):
        t = self.r.choice(self.TYPES)
        if t == "A":
            t = "A?"
        w = self.place(t, 1)
        if t == "int":
            return self.pick((3, lambda: line(f"{w} = {self.small(self.dep())};")), (3, lambda: line(f"{w} {self.r.choice(['+=', '-='])} {self.small(self.dep())};")),
                             (2, lambda: line(f"{w}{self.r.choice(['++', '--'])};")))
        op = {"double": ["=", "+=", "*="], "int?": ["=", "=", "??="], "A?": ["=", "=", "??="], "String?": ["=", "??="]}.get(t, ["="])
        v = self.small(self.dep()) if t == "int?" and self.r.random() < 0.5 else self.e(t, self.dep())
        return line(f"{w} {self.r.choice(op)} {v};")

    def s_effect(self):
        return self.pick((3, lambda: line(f"{self.recv(1)}.m({self.small(self.dep())});")), (2, lambda: line(f"{self.recv(1)}.bump();")),
                         (2, lambda: line(f"{self.var('A?')}?.bump();")), (2, lambda: line(f"{self.var('A')}{self.cascade(1)};")),
                         (2, lambda: line(f"li({self.small(self.dep())});")))

    def s_if(self):
        c = self.bool(self.dep())
        parts = [f"if ({c}) {{", self.body(3)]
        k = self.r.random()
        if k < 0.2:
            parts += [f"}} else if ({self.bool(self.dep())}) {{", self.body(2)]
        if k < 0.5:
            parts += ["} else {", self.body(3)]
        return Block(parts + ["}"])

    def s_block(self):
        if self.r.random() < 0.5:
            return Block(["{", self.body(3), "}"])
        lab = self.fresh("L")
        self.labels.append((lab, False))
        b = self.body(3)
        self.labels.pop()
        return Block([f"{lab}: {{", b, "}"])

    def s_loop(self):
        lab = self.fresh("L") if self.r.random() < 0.4 else None
        i = self.fresh("i")
        lim = self.r.choice(["1", "2", "3", "4", f"({self.small(1)}) % 4"])
        kind = self.r.randrange(5)
        self.scopes.append({})
        cond = self.bool(self.dep())
        self.declare("int", i, fixed=True)
        self.labels.append((lab, True))
        self.loops += 1
        pre = f"{lab}: " if lab else ""
        if kind <= 1:
            extra = f" && {self.bool(1)}" if self.r.random() < 0.3 else ""
            upd = self.r.choice([f"{i}++", f"++{i}", f"{i} += 2", f"{i}++, {self.place('int', 0)} = {self.small(1)}"])
            s = Block([f"{pre}for (int {i} = 0; {i} < {lim}{extra}; {upd}) {{", self.body(3), "}"])
        elif kind == 2:
            s = Block([f"int {i} = 3;", f"{pre}while ({i}-- > 0 && {cond}) {{", self.body(3), "}"])
        elif kind == 3:
            s = Block([f"int {i} = 0;", f"{pre}do {{", self.body(3), f"}} while (++{i} < 3 && {cond});"])
        else:
            b = self.body(3)
            s = Block([f"int {i} = 0;", f"{pre}while (true) {{", [line(f"if (++{i} > {self.r.choice([1, 3, 4])}) break;")] + b, "}"])
        self.loops -= 1
        self.labels.pop()
        self.scopes.pop()
        if kind > 1:
            s = Block(["{", [s], "}"])
        return s

    def s_jump(self):
        lab, is_loop = self.r.choice(self.labels)
        inner_loop = next((l for l in reversed(self.labels) if l[1]), None)
        word = self.r.choice(["break", "continue"]) if is_loop else "break"
        if (lab, is_loop) == inner_loop and is_loop and self.no_switch():
            jump = word
        elif lab:
            jump = f"{word} {lab}"
        else:
            jump = None
        if jump is None:
            return line("G++;")
        return line(f"{jump};") if self.r.random() < 0.25 else line(f"if ({self.bool(self.dep())}) {jump};")

    def no_switch(self):
        return not self.labels or self.labels[-1][1] or True

    def s_try(self):
        k = self.r.random()
        saved = self.labels
        parts = ["try {", self.body(3)]
        if k < 0.75:
            parts += self.clauses(lambda: self.body(2))
        if k >= 0.5:
            parts += ["} finally {", self.body(2)]
        self.labels = saved
        return Block(parts + ["}"])

    def clauses(self, body):
        """The `catch` clauses of a `try`, from the `}` of its body."""
        parts = []
        self.in_catch += 1
        for t in self.r.sample(["TypeError", "String", "RangeError", "A", "Object"], self.r.choice([0, 0, 1, 1, 2])):
            n, st = self.fresh("e"), self.fresh("st")
            use = {"String": f"put({n} + 'c');", "A": f"put('${{{n}.f}}');"}.get(t, f"put(show({n}));")
            head, first = self.r.choice([(f"}} on {t} {{", []), (f"}} on {t} catch ({n}) {{", [line(use)]), (f"}} on {t} catch ({n}, {st}) {{", [line(use), line(f"put('${{{st} is StackTrace}}');")])])
            parts += [head, self.thrown_again(first + body())]
        if not parts or self.r.random() < 0.6:
            n = self.fresh("e")
            parts += [f"}} catch ({n}) {{", self.thrown_again([line(f"put('catch${{show({n})}}');")] + body())]
        self.in_catch -= 1
        return parts

    def thrown_again(self, b):
        last = b[-1].parts[0].split()[0].rstrip(";") if b else ""
        if last in ("return", "break", "continue", "throw", "rethrow"):
            return b
        k = self.r.random()
        return b + ([line("rethrow;")] if k < 0.12 else [line(f"if ({self.bool(1)}) rethrow;")] if k < 0.25 else [])

    def s_throw(self):
        return line(self.r.choice([f"throw {self.string(1)};", "throw 'x';" if self.r.random() < 0.8 else "throw StateError('x');", f"if ({self.bool(1)}) throw 'if';", f"throw {self.var('A')};", f"if ({self.bool(1)}) throw {self.var('A')};"]))

    def s_switch(self):
        saved, self.labels = self.labels, [l for l in self.labels if l[0]]
        k = self.r.randrange(3)
        if k == 0:
            subj, cases = f"({self.int(self.dep())[0]}) % 4", ["0", "1", "2", "3"]
        elif k == 1:
            subj, cases = self.string(1), ["'a'", "'ab'", "''", "'null'"]
        else:
            subj, cases = f"E.values[({self.int(1)[0]}) % 3]", ["E.x", "E.y", "E.z"]
        parts = [f"switch ({subj}) {{"]
        self.r.shuffle(cases)
        cases = cases[:self.r.randint(1, 3)] if k != 2 else cases
        i = 0
        while i < len(cases):
            if self.r.random() < 0.25 and i + 1 < len(cases):
                parts.append(f"case {cases[i]}:")
                i += 1
            b = self.body(2)
            if b[-1].parts[0].split()[0].rstrip(";") not in ("return", "throw") or b[-1].parts[0].startswith("return") is False:
                b.append(line("break;"))
            parts += [f"case {cases[i]}:", b]
            i += 1
        if k != 2 and self.r.random() < 0.6:
            parts += ["default:", self.body(2)]
        self.labels = saved
        return Block(parts + ["}"])

    # constructs the slice refuses today: they check the way back to the emitter
    def s_closure(self):
        n = self.fresh("h")
        saved, self.labels = self.labels, []
        self.in_closure += 1
        s = Block([f"int {n}(int z{n}) {{", self.body(2), [line(f"return z{n} + {self.small(1)};")], "}",
                   f"li({n}({self.small(1)}));"])
        self.in_closure -= 1
        self.labels = saved
        return s

    def s_forin(self):
        n = self.fresh("w")
        self.fixed.add(n)
        items = self.pick((1, lambda: f"[{self.small(1)}, {self.small(1)}]" if self.wide else "array"), (1, lambda: "array"),
                          (2, lambda: f"list({self.r.randrange(5)}, {self.small(1)})"), (2, lambda: f"walked({self.r.randrange(5)}, {self.small(1)})"),
                          (0.3, lambda: f"(({self.var('bool')} ? list(1, a) : null) as Iterable<int>)"))
        lab = self.fresh("L") if self.r.random() < 0.4 else None
        self.scopes.append({})
        self.declare("int", n)
        self.labels.append((lab, True))
        self.loops += 1
        s = Block([f"{lab + ': ' if lab else ''}for ({self.r.choice(['int', 'final int'])} {n} in {items}) {{", self.body(2), "}"])
        self.loops -= 1
        self.labels.pop()
        self.scopes.pop()
        return s

    def s_changed(self):
        """A loop over a list that its body may change, by itself or in a call."""
        l = self.r.choice(["grown", "bag.items", "bag.items"])
        n, i, lab = self.fresh("w"), self.fresh("i"), self.fresh("L")
        change = lambda: line(self.r.choice([f"alter({l}, {self.small(1)});", f"if ({l}.length < 7) {l}.add({n});", f"if ({i} == {self.r.randrange(4)}) alter({l}, {self.r.randrange(4)});"]))
        self.fixed.add(n); self.fixed.add(i)
        self.scopes.append({}); self.declare("int", n)
        self.labels.append((lab, True)); self.loops += 1
        b = [line(f"{i}++;"), line(f"put('${{{n}}}');")] + ([change()] if self.r.random() < 0.8 else [])
        if self.r.random() < 0.5:
            b.append(line(f"if ({self.bool(1)}) {self.r.choice(['break', 'continue', 'break ' + lab, 'continue ' + lab])};"))
        b += self.body(2)
        last = b[-1].parts[0].split()[0].rstrip(";") if isinstance(b[-1].parts[0], str) else ""
        if self.r.random() < 0.5 and last not in ("return", "break", "continue", "throw", "rethrow"):
            b.append(change())
        self.loops -= 1; self.labels.pop(); self.scopes.pop()
        return Block([f"int {i} = 0; refill({l}, {self.r.randrange(5)}); try {{ {lab}: for (final int {n} in {l}) {{", b,
                      f"}} }} on ConcurrentModificationError catch (e) {{ put('cme${{identical(e.modifiedObject, {l})}}'); }}", [line(f"put('${{{l}.length}}');")]])

    def s_unwound(self):
        """A variable written in a `try` and read wherever the `try` may leave to."""
        v, n, lab = self.fresh("u"), self.fresh("i"), self.fresh("L")
        o = self.r.choice(self.objects) if getattr(self, "objects", None) else self.var("A")
        r = self.r
        fall = lambda: r.choice([f"risky({o}, {r.randrange(5)})", f"riskySet({o}, {r.randrange(5)})", f"step('u', {n} * {r.choice([1, 40, 91])})", self.small(1)])
        leave = lambda: line(r.choice(["", "", f"continue {lab};", f"break {lab};", f"return {v};", "rethrow;", f"if ({n} == 1) continue;", f"if ({n} == 2) break;",
                                       # The inner exception is the one that goes on.
                                       f"try {{ {v} = step('v', {v} + {r.choice([0, 95])}); }} catch (_) {{ {v}++; rethrow; }}",
                                       f"try {{ throw 'inner${n}'; }} on String {{ {v}++; rethrow; }}"]))
        read = lambda k: line(f"put('{k}${{{v}}} ${{{o}.f}}');")
        clauses = r.choice([["} on String catch (e, s) {"], ["} on A catch (e) {", "} on String {"], ["} on A {", "} catch (e, s) {"], ["} catch (e) {"], []])
        t = Block(["try {", [line(f"{v} = {fall()};"), line(f"{v} = {v} + {fall()};"), line(f"{o}.f = {self.small(1)};"), line(f"{v} = {fall()};")]])
        parts = t.parts[:]
        for c in clauses:
            parts += [c, [read("c"), line(f"{v} = {v} + 1;"), leave()]]
        if not clauses or r.random() < 0.6:
            jump = r.choice(["", "", "", f"if ({n} == 1) continue {lab};", f"if ({n} == 2) break {lab};", f"if ({n} == 2) return {v};"])
            parts += ["} finally {", [read("f"), line(f"{v} = {v} + 1;"), line(jump)]]
        t = Block(parts + ["}"])
        return Block([f"int {v} = {self.small(1)}; try {{ {lab}: for (int {n} = 0; {n} < 4; {n}++) {{", [t, read("n")], "} } catch (e) { put('out${show(e)}'); }", [read("o")]])

    def s_created(self):
        """The order of the steps of a creation, any of which may throw."""
        r = self.r
        arg = lambda: r.choice([self.small(1), f"step('a', {r.choice([1, 2, 45, 91])})", str(r.choice([1, 45, 90, 91])), f"li({self.small(1)})"])
        new = r.choice([f"Derived({arg()})", f"Derived({arg()}, y: {arg()})", f"Derived.of({arg()})", f"Base({arg()})"])
        plain = r.choice([f"Plain({arg()})", f"Plain({arg()}, {arg()})", f"Passed({arg()}, {arg()})"])
        n = self.fresh("q")
        if r.random() < 0.35:
            o = r.choice(self.objects) if getattr(self, "objects", None) else self.var("A")
            m = self.fresh("m")
            made = r.choice([f"Stored({o}, {arg()});", f"final {n} = Stored({o}, {arg()});", f"final {n} = Stored({o}, {o}.f + 1);"])
            # Read again before the `try` ends, where all is forgotten anyway.
            read = line(f"put('${{{m}}} ${{{o}.f}} $G');")
            return Block(["try {", [line(f"final {m} = {o}.f + G;"), line(made), read], "} on String { G++; }"])
        if r.random() < 0.4:
            return Block(["try {", [line(f"final {n} = {plain};"), line(f"{n}.y = {n}.y + 1;"), line(f"put('${{{n}.x}} ${{{n}.y}} ${{{n}.z}}');")], "} catch (e) { put('no${show(e)}'); }"])
        return Block(["try {", [line(f"put('${{{new}.sum}}');")], "} catch (e) { put('no${show(e)}'); }"])

    def s_list(self):
        n = self.fresh("l")
        return Block([f"final {n} = <int>[{self.small(1)}, if ({self.bool(1)}) {self.small(1)}];", f"{n}.add({self.small(1)});",
                      f"{n}[0] {self.r.choice(['=', '+='])} {self.small(1)};", f"put('${{{n}.length}} ${{{n}[{n}.length - 1]}}');"])


class Memory(Gen):
    """Reads and writes of few places with few calls between them: what is known
    of the memory lives long enough for a wrong rule to be seen. The other
    functions write to the trace all the time, and a call forgets everything."""

    def __init__(self, rng, index, wide):
        super().__init__(rng, index, False)
        self.objects = ["p", "p", "r", "w"]

    def start(self):
        return [line("final A r = q ?? p;"), line("A w = c ? p : r;")]

    def finish(self):
        return [line("put('$a $b $s $c $n ${d(x)} ${show(o)} $t');"), line("put('${p.f} ${r.f} ${w.f} ${p.s} ${show(r.n)} ${show(p.o)} ${show(r._m)}');")]

    def recv(self, dep):
        return self.r.choice(self.objects)

    def place(self, t, dep):
        fields = {"int": ["f"], "double": ["g"], "String": ["s"], "bool": ["c"], "int?": ["n"], "A?": ["next"], "Object?": ["o"]}.get(t, [])
        local = self.names(t, True)
        if fields and (not local or self.r.random() < 0.6):
            return f"{self.recv(0)}.{self.r.choice(fields)}"
        return self.r.choice(local)

    def int(self, dep):
        r = self.r
        return self.pick((4, lambda: (self.var("int"), VAR)), (5, lambda: (f"{self.recv(0)}.f", VAR)),
                         (2, lambda: (str(r.choice([0, 1, 2, 5])), 5)), (0.7, lambda: ("G", VAR)),
                         (3 if dep > 0 else 0, lambda: (f"({self.int(dep - 1)[0]} {r.choice('+-')} {self.int(dep - 1)[0]})", VAR)),
                         (1 if dep > 0 else 0, lambda: (f"({self.bool(dep - 1)} ? {self.int(dep - 1)[0]} : {self.int(dep - 1)[0]})", VAR)))

    def small(self, dep):
        s, b = self.int(dep)
        return s if b <= KEEP else f"({s}) % 1009"

    def bool(self, dep):
        r = self.r
        return self.pick((2, lambda: self.var("bool")), (1, lambda: f"{self.recv(0)}.c"),
                         (4, lambda: f"({self.int(dep - 1)[0]} {r.choice(['<', '>', '==', '!='])} {self.int(dep - 1)[0]})"),
                         (1, lambda: f"({self.intn(0)} {r.choice(['==', '!='])} {r.choice(['null', self.intn(0)])})"),
                         (1.5, lambda: self.alike()), (0.7, lambda: self.slot(1)),
                         (1, lambda: f"identical({self.recv(0)}, {self.recv(0)})"))

    def alike(self):
        """The equality of values that may be `null` or `undefined`."""
        k = self.r.randrange(3)
        a, b = (self.intn(0), self.intn(0)) if k == 0 else (self.obj(0), self.obj(0))
        if self.r.random() < 0.3:
            return self.is_a(self.obj(0))
        return f"({a} == {b})" if k == 0 else f"same({a}, {b})" if k == 1 else f"identical({self.an(0)}, {self.obj(0)})"

    def intn(self, dep):
        return self.pick((3, lambda: self.var("int?")), (3, lambda: f"{self.recv(0)}.n"), (1, lambda: "undefInt()"), (0.5, lambda: "null"))

    def an(self, dep):
        return self.pick((3, lambda: "q"), (3, lambda: f"{self.recv(0)}.next"), (1, lambda: self.recv(0)))

    def obj(self, dep):
        return self.pick((3, lambda: self.var("Object?")), (3, lambda: f"{self.recv(0)}.{self.r.choice(['o', '_m', '_s', '_i'])}"),
                         (2, lambda: "undef()"), (1, lambda: "null"), (1, lambda: self.intn(0)), (1, self.other))

    def string(self, dep):
        return self.pick((3, lambda: self.var("String")), (3, lambda: f"{self.recv(0)}.s"), (1, lambda: "'k'"), (0.5 if dep > 0 else 0, lambda: self.starts(dep)))

    def double(self, dep):
        return self.pick((3, lambda: self.var("double")), (3, lambda: f"{self.recv(0)}.g"), (1, lambda: "0.5"))

    def dep(self):
        return self.r.choice([0, 1, 1, 2])

    def value(self, t):
        return self.small(self.dep()) if t == "int" else self.e(t, 1)

    def stmt(self):
        r = self.r
        nest = self.depth < 5
        return self.pick(
            (6, self.s_store), (1, self.s_slot), (0.7, self.s_related), (0.4, self.s_checked), (0.8, self.s_tested), (0.5, self.s_unreached), (4, self.s_load), (2.5, self.s_swap), (1.5, self.s_locals), (1, self.s_undefined),
            (0.8, lambda: line(f"{self.recv(0)}.{r.choice(['bump()', 'm(' + self.small(0) + ')'])};")),
            (0.5, lambda: line(f"put(show({self.obj(0)}));")),
            (0.4 if self.depth > 1 else 0, lambda: line(f"return {self.int(1)[0]};")),
            (0.8 if self.depth > 1 else 0, lambda: line(f"if ({self.bool(1)}) throw {r.choice(['p', chr(39) + 'm' + chr(39)])};")),
            (1.5 if nest else 0, self.s_left),
            (4 if nest else 0, self.s_if), (3.5 if nest and self.loops < 3 else 0, self.s_loop), (1 if nest and self.loops < 3 else 0, self.s_forin), (0.8 if nest and self.loops < 3 else 0, self.s_changed), (1.2 if nest and self.loops < 3 else 0, self.s_unwound), (0.5, self.s_created), (3 if nest else 0, self.s_try),
            (1.5 if nest else 0, self.s_block), (3 if self.labels else 0, self.s_jump))

    def s_store(self):
        t = self.r.choice(["int", "int", "int", "String", "bool", "int?", "double", "Object?"])
        w = self.place(t, 0)
        if t == "int" and self.r.random() < 0.4:
            return line(f"{w}{self.r.choice(['++', '--', ' += 2'])};")
        return line(f"{w} = {self.value(t)};")

    def s_load(self):
        """A read that is used after a write of the same place."""
        t = self.r.choice(["int", "int", "String", "int?"])
        n, w = self.fresh(), self.place(t, 0)
        other = self.place(t, 0)
        self.fixed.add(n)
        s = Block([f"final {t} {n} = {w};", f"{w} = {self.value(t)};", f"{other} = {n};"])
        self.declare(t, n)
        return s

    def s_swap(self):
        t = self.r.choice(["int", "int", "String"])
        n = self.fresh()
        a, b = self.place(t, 0), self.place(t, 0)
        return Block(["{", [line(f"final {t} {n} = {a};"), line(f"{a} = {b};"), line(f"{b} = {n};")], "}"])

    def s_locals(self):
        n = self.fresh()
        return Block(["{", [line(f"final int {n} = a;"), line("a = b;"), line(f"b = {n}{self.r.choice(['', '', ' + 1'])};")], "}"])

    def s_left(self):
        """A `try` that writes a value known outside and is left by a jump, a
        `return` or a `throw`; its `finally` reads or writes the same place, and
        what follows reads it."""
        t = self.r.choice(["int", "int", "String"])
        w, lab = f"{self.recv(0)}.{'f' if t == 'int' else 's'}", self.fresh("L")
        x, y = self.fresh(), self.fresh()
        loop = self.r.random() < 0.4 and self.loops < 3
        jump = lambda: self.r.choice([f"break {lab};", f"break {lab};", "return a;", "throw 'left';"])
        b = [line(f"{w} = {x};")]
        if self.r.random() < 0.6:
            b.append(line(f"if ({self.bool(1)}) {jump()}"))
            b.append(line(f"{w} = {y};"))
        b.append(line(f"break {lab};" if self.r.random() < 0.7 else jump()))
        k = self.r.randrange(3)
        f = f"{self.place(t, 0)} = {w};" if k == 0 else f"{w} = {self.value(t)};" if k == 1 else f"{w} += {'1' if t == 'int' else chr(39) + 'f' + chr(39)};"
        s = Block(["{", [line(f"final {t} {x} = {self.value(t)}, {y} = {self.value(t)};"),
                         Block([f"{lab}: while (true) {{" if loop else f"{lab}: {{", [Block(["try {", b, "} finally {", [line(f)], "}"])], "}"]),
                         line(f"{self.place(t, 0)} = {w};")], "}"])
        return s

    def s_undefined(self):
        return line(self.r.choice([f"{self.place('Object?', 0)} = undef();", f"{self.place('int?', 0)} = undefInt();"]))

    def s_try(self):
        """The body often left only by a jump."""
        b, f = self.body(3), self.body(2)
        named = [l for l in self.labels if l[0]]
        last = b[-1].parts[0].split()[0].rstrip(";")
        if self.r.random() < 0.5 and last not in ("return", "break", "continue", "throw"):
            if named:
                lab, loop = self.r.choice(named)
                b.append(line(f"{self.r.choice(['break', 'continue']) if loop else 'break'} {lab};"))
            elif self.r.random() < 0.3:
                b.append(line("return p.f;"))
        k = self.r.randrange(4)
        return Block(["try {", b] + (self.clauses(lambda: self.body(2)) if k > 1 else []) + (["} finally {", f] if k < 3 else []) + ["}"])


OTHER = "\n//--- the other library\n"


class Libraries:
    """Two libraries that import each other and use the same private names, each
    for members of its own: `PA` and `PC` here, `PB` (between the two) and `PD`
    (which implements `PA`) in the other. A search for a member by its name alone
    finds the one of the other library."""

    NAMES = ["_p0", "_p1", "_p2", "_p3", "_p4", "_p5", "_p6", "_p7"]
    FORMS = ["field", "field", "final", "pair", "pair", "same", "late", "method", "none", "list", "lists", "test"]

    def __init__(self, rng):
        self.r = rng
        self.a = {n: rng.choice(self.FORMS) for n in self.NAMES}
        self.b = {n: rng.choice(self.FORMS + ["text", "text"] + ["absent"] * 6) for n in self.NAMES}
        self.generic = rng.random() < 0.4
        self.implemented = rng.random() < 0.5
        # It never sees a private name of the other library: those throw.
        self.answers = rng.random() < 0.3
        self.pb = "PB<String>" if self.generic else "PB"

    def member(self, n, form):
        k = self.r.choice([1, 2, 5, 9])
        return {
            "field": f"int {n} = {k};", "final": f"final int {n} = {k};", "late": f"late int {n} = own + {k};",
            "pair": f"int get {n} => _pd.n; set {n}(int v) => _pd.n = v;", "same": f"int get {n} => own + {k}; set {n}(int v) => own = v;",
            "method": f"int {n}(int x) => x + own + {k};", "none": f"int {n}() => own * {k};", "test": f"bool get {n} => own > {k};",
            "list": f"final List<int> {n} = [{k}];", "lists": f"List<int> get {n} => _pl;", "text": f"String {n} = 't{k}';", "absent": "",
        }[form]

    def use(self, forms, v, rng, nest=True, names=None):
        n = rng.choice(names or self.NAMES)
        form, x = forms[n], f"{v}.{n}"
        k = rng.randrange(1, 9)
        if form == "absent":
            return line(f"put('${{{v}.own}}');")
        if form in ("method", "none"):
            return line(f"put('${{{x}({k if form == 'method' else ''})}}');")
        read = line(f"put('${{{x}}}');")
        if form in ("final", "test"):
            return read
        if form in ("list", "lists"):
            return rng.choice([line(f"{x}.add({k});"), line(f"put('${{{x}.length}}${{{x}.isEmpty}}${{{x}[0 + 0]}}');") if form == "list" else read, read])
        if form == "text":
            return rng.choice([read, line(f"{x} = 'u{k}';"), line(f"{x} += '{k}';")])
        i = f"i{rng.randrange(1000)}"
        if nest and rng.random() < 0.17:
            return Block([f"for (int {i} = 0; {i} < 2; {i}++) {{", [line(f"{x} += {i};"), self.use(forms, v, rng, False), read], "}"])
        return rng.choice([read, read, line(f"{x} = {k};"), line(f"{x} += {k};"), line(f"{x}++;")])

    def work(self, forms):
        return "\n".join(self.use(forms, "this" if self.r.random() < 0.8 else "me", self.r).text(2) for _ in range(5))

    def here(self):
        over = []
        for n in self.NAMES:
            if self.r.random() < 0.4:
                t = {"method": f"int {n}(int x) => super.{n}(x) * 2;", "none": f"int {n}() => super.{n}() + 1;", "test": f"bool get {n} => !super.{n};"}.get(self.a[n])
                over += [f"  @override\n  {t}"] if t else []
        members = "\n".join("  " + self.member(n, f) for n, f in self.a.items())
        makers = [("PA", "mkA", "k.isEven ? PA(k) : PA._(k)"), (self.pb, "mkB", f"{self.pb}(k)"), ("PC", "mkC", "PC(k)"), ("PA", "mkD", "PD(k)" if self.implemented else "PA(k)"),
                  ("PA", "mkAny", "k % 4 == 0 ? mkA(k) : k % 4 == 1 ? mkB(k) : k % 4 == 2 ? mkC(k) : " + ("PD(k)" if self.implemented else "mkA(k)"))]
        return ("class PData { int n = 0; }\nclass PA {\n  PA(this.own);\n  PA._(int k) : this(k + 100);\n  int own;\n  final PData _pd = PData();\n  final List<int> _pl = [];\n  PA get me => this;\n"
                f"{members}\n  void workA() {{\n{self.work(self.a)}\n  }}\n}}\n"
                f"class PC extends {self.pb} {{\n  PC(super.k);\n" + "\n".join(over) + "\n}\n"
                + "\n".join(f"{t} {n}(int k) => {e};" for t, n, e in makers)
                + "\nint fT<X extends Object>(X x, int k) { if (x is " + self.pb + ") { x.workB(); return x.own; } return k; }\n")

    def there(self, main):
        members = "\n".join("  " + self.member(n, f) for n, f in self.b.items())
        t = "<T>" if self.generic else ""
        text = (f"import '{main}';\nclass PB{t} extends PA {{\n  PB(super.k);\n  PB._(int k) : this(k + 50);\n  final PData _pd = PData();\n  final List<int> _pl = [7];\n  @override\n  PB{t} get me => this;\n"
                f"{members}\n  void workB() {{\n{self.work(self.b)}\n  }}\n}}\n"
                f"void touch({self.pb} b) {{\n" + "\n".join(self.use(self.b, "b", self.r).text() for _ in range(4)) + f"\n  put('${{{self.pb}._(1).own}}');\n}}\n")
        if self.implemented:
            text += ("class PD implements PA {\n  PD(this.own);\n  @override\n  int own;\n  final PData _pd = PData();\n  final List<int> _pl = [3];\n  @override\n  PA get me => this;\n"
                     f"{members}\n  @override\n  void workA() {{\n" + "\n".join(self.use(self.b, "this", self.r).text(2) for _ in range(3)) + "\n  }\n"
                     + ("  @override\n  dynamic noSuchMethod(Invocation i) { put('answered'); return null; }\n" if self.answers else "") + "}\n")
        return text


def libraries(seed):
    return Libraries(random.Random(f"{seed}/libraries")) if seed % 3 == 0 else None


def program(seed, count):
    out = []
    libs = libraries(seed)
    for i in range(count):
        rng = random.Random(f"{seed}/{i}")
        if rng.random() < 0.35:
            g = Memory(rng, i, False)
            out.append(g.start() + g.body(7) + g.finish())
            continue
        g = Gen(rng, i, rng.random() < 0.1)
        g.libs = libs
        out.append(g.body(6))
    return out


def render(functions, seed, only=None):
    head = ", ".join(f"{t} {n}" for t, n in PARAMS)
    libs = libraries(seed)
    out = [("import 'OTHER.dart';\n" + PRELUDE + libs.here() if libs else PRELUDE) + (IMPLEMENTS if seed % 4 == 0 else EXTENDS)]
    for i, b in enumerate(functions):
        if b is None:
            out.append(f"int f{i}({head}) => 0;")
            continue
        body = "\n".join(s.text() for s in b)
        tick = "  tick();\n"
        out.append(f"int f{i}({head}) {{\n{tick}{body}\n  return G;\n}}")
    out.append("void run(String name, int Function(A, A?) f, A p, A? q) {\n  fuel = 0; G = 1; GD = -0.0; GS = 'g'; GN = null; GA = null; trace.clear();\n"
               "  String r;\n  try { r = d(f(p, q)); } catch (e) { r = 'threw ${show(e)}'; }\n"
               "  print('$name $r ${show(p)} ${show(q)} $G ${d(GD)} $GS $GN ${show(GA)}');\n  print(trace);\n}")
    out.append("void main() {")
    for i in range(len(functions)):
        for v, a in enumerate(VECTORS):
            if functions[i] is None or (only is not None and (i, v) != only and only != (i, None)):
                continue
            parts = split_args(a)
            alias = parts[7] == "=p"
            call = ", ".join(parts[:6] + ["p", "p" if alias else "q"] + [x.lstrip("=") for x in parts[8:]])
            out.append(f"  run('f{i}.{v}', (p, q) => f{i}({call}), {parts[6]}, {'null' if alias else parts[7]});")
    out.append("}")
    return "\n".join(out) + "\n" + (OTHER + libs.there("MAIN.dart") if libs else "")


def split_args(text):
    parts, depth, cur = [], 0, ""
    for ch in text:
        if ch == "," and depth == 0:
            parts.append(cur.strip())
            cur = ""
            continue
        depth += {"(": 1, ")": -1}.get(ch, 0)
        cur += ch
    return parts + [cur.strip()]


# ------------------------------------------------------------------ running
class Runner:
    def __init__(self, bin_dir, out, verify=True, native=False):
        self.native = native
        self.bin = os.path.join(bin_dir, "dartforge" if native else "dartforge-jsprod")
        self.out = os.path.abspath(out)
        self.dart = os.path.join(os.environ["DART_SDK"], "bin", "dart")
        self.verify = verify
        os.makedirs(self.out, exist_ok=True)

    def sh(self, args, env=None, limit=60):
        try:
            r = subprocess.run(args, capture_output=True, encoding="utf-8", errors="replace", timeout=limit, env={**os.environ, **(env or {})}, cwd=self.out)
            return r.returncode, r.stdout, r.stderr
        except subprocess.TimeoutExpired:
            return -9, "", "timeout"

    def run(self, name, text, off=True):
        """(status, details): `ok`, `invalid` (the VM refuses) or the failure."""
        src = os.path.join(self.out, name + ".dart")
        main, _, other = text.partition(OTHER)
        for path, t in ((src, main.replace("OTHER.dart", name + "_other.dart", 1)), (src[:-5] + "_other.dart", other.replace("MAIN.dart", name + ".dart", 1))):
            if t:
                with open(path, "w", encoding="utf-8", newline="\n") as f:
                    f.write(t)
        code, vm, err = self.sh([self.dart, "run", src])
        if code != 0:
            return "invalid", err[:1500]
        if self.native:
            return self.run_native(src, vm)
        report = src[:-5] + ".rep"
        if os.path.exists(report):
            os.remove(report)
        got = {}
        for mode, value in (("ssa", "1"), ("off", "0")):
            js = f"{src[:-5]}.{mode}.js"
            env = {"DARTFORGE_JSPROD_SSA": value}
            if mode == "ssa":
                env["DARTFORGE_JSPROD_SSA_REPORT"] = report
                if self.verify:
                    env["DARTFORGE_JSPROD_SSA_VERIFY"] = "1"
            code, out, err = self.sh([self.bin, "-O2", "-o", js, src], env)
            err = "\n".join(l for l in err.split("\n") if not l.startswith("warning:"))
            if code != 0 and mode == "ssa" and "error:" in err and "panicked" not in err:
                # An error of the program for the front end: nothing of the slice.
                if self.sh([self.bin, "-O2", "-o", js, src], {"DARTFORGE_JSPROD_SSA": "0"})[0] == code:
                    return "rejected", err[:1500]
            if code != 0 or "violation" in err:
                return f"{mode}-compile", (out + err)[:1500]
            code, got[mode], err = self.sh(["node", js])
            if code != 0:
                return f"{mode}-crash", first_difference(vm, got[mode]) + f"\n{err[:600]}"
            if mode == "ssa" and got[mode] == vm and not off:
                return "ok", ""
        if got["ssa"] != got["off"]:
            wrong = "ssa" if got["off"] == vm else "both" if got["ssa"] != vm else "off"
            return f"{wrong}-differs", first_difference(got["off"], got["ssa"], "off", "ssa")
        if got["ssa"] != vm:
            return self.decide(src, vm, got["ssa"])
        return "ok", ""

    def run_native(self, src, vm):
        """The native executables against the VM: nothing is of the web here."""
        env = {"DARTFORGE_HIR_VERIFY": str(int(self.verify))}
        for mode, options in (("development", []), ("production", ["--optimize"])):
            program = f"{src[:-5]}.{mode}"
            code, out, err = self.sh([self.bin, "compile-native", src, *options, "-o", program], env, limit=300)
            if code != 0:
                return f"{mode}-compile", (out + err)[:1500]
            code, got, err = self.sh([program])
            os.remove(program)
            if code != 0:
                return f"{mode}-crash", first_difference(vm, got, right="native") + f"\nexit {code}: {err[:600]}"
            if got != vm:
                return f"{mode}-differs", first_difference(vm, got, right="native")
        return "ok", ""

    def decide(self, src, vm, ours):
        """The VM against both outputs of dartforge: `dart2js` says who is right."""
        js = src[:-5] + ".d2j.js"
        code, out, err = self.sh([self.dart, "compile", "js", "-O2", "--no-source-maps", "-o", js, src], limit=180)
        if code != 0:
            return "three-differ", f"dart2js: {(out + err)[:600]}\n" + first_difference(vm, ours)
        code, theirs, err = self.sh(["node", "-e", "globalThis.self = globalThis; require(process.argv[1])", js])
        lines = [x.split("\n") for x in (vm, ours, theirs)]
        if code != 0 or len({len(x) for x in lines}) != 1:
            return "three-differ", first_difference(vm, ours) + f"\ndart2js: {err[:600]}"
        # A line is one call. Where the VM and dartforge agree there is nothing
        # to decide, whatever dart2js says.
        apart = [(v, o, t) for v, o, t in zip(*lines) if v != o]
        for v, o, t in apart:
            if t == v:
                return "both-wrong", first_difference(v, o)
        for v, o, t in apart:
            if t != o:
                return "three-differ", first_difference(v, o) + "\n" + first_difference(t, o, "dart2js", "dartforge")
        return "vm-differs", first_difference(vm, ours)


def entered(report):
    """How many of the generated functions got each answer from the slice."""
    seen, out = set(), {}
    if os.path.exists(report):
        with open(report, encoding="utf-8", errors="replace") as f:
            for l in f:
                c = l.rstrip("\n").split("\t")
                if len(c) == 4 and c[0] == "SSA" and c[3][:2] == ".f" and c[3][2:].isdigit() and c[3] not in seen:
                    seen.add(c[3])
                    out[c[1]] = out.get(c[1], 0) + 1
    return out


def first_difference(vm, js, left="VM", right="JS"):
    a, b = vm.split("\n"), js.split("\n")
    for i in range(max(len(a), len(b))):
        x, y = a[i] if i < len(a) else "(none)", b[i] if i < len(b) else "(none)"
        if x != y:
            name = next((l.split()[0] for l in reversed(a[:i + 1]) if l.startswith("f") and "." in l.split()[0]), "?")
            at = next((k for k in range(min(len(x), len(y))) if x[k] != y[k]), min(len(x), len(y)))
            return f"{name}: {left} …{x[max(0, at - 40):at + 60]}\n{' ' * len(name)}  {right} …{y[max(0, at - 40):at + 60]}"
    return "?"


# ------------------------------------------------------------------ reduction
def reduce(runner, functions, seed, only, status, name):
    """Removes functions and statements while the same failure stays."""
    def fails(fs):
        return runner.run(name, render(fs, seed, only))[0] == status

    fs = copy.deepcopy(functions)
    trial = [b if i <= only[0] else None for i, b in enumerate(fs)]
    if not fails(trial):
        return None
    fs = trial
    for i in range(only[0]):
        if fs[i] is not None:
            saved, fs[i] = fs[i], None
            if not fails(fs):
                fs[i] = saved

    def lists(b):
        for s in b:
            for p in s.parts:
                if isinstance(p, list):
                    yield p
                    yield from lists(p)

    changed = True
    while changed:
        changed = False
        for b in [x for x in fs if x is not None]:
            for l in [b] + list(lists(b)):
                size = max(1, len(l) // 2)
                while size >= 1:
                    k = 0
                    while k < len(l):
                        saved = l[k:k + size]
                        inner = [x for s in saved for p in s.parts if isinstance(p, list) for x in p]
                        done = False
                        for new in ([], inner) if inner else ([],):
                            l[k:k + size] = new
                            if fails(fs):
                                done = changed = True
                                break
                            l[k:k + len(new)] = saved
                        if not done:
                            k += size
                    size //= 2
    text = render(fs, seed, only)
    runner.run(name, text)
    return text


def main():
    # Windows would use the ANSI code page for a pipe.
    sys.stdout.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--bin", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--seed", type=int, default=1)
    p.add_argument("--count", type=int, default=40)
    p.add_argument("--functions", type=int, default=60)
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--reduce", type=int)
    p.add_argument("--native", action="store_true", help="the native compiler instead of the JavaScript one")
    p.add_argument("--no-verify", action="store_true", help="only the outputs decide, not the verifier of the graph")
    p.add_argument("--keep", action="store_true", help="keep the files of the programs that pass")
    a = p.parse_args()
    runner = Runner(os.path.abspath(a.bin), a.out, not a.no_verify, a.native)
    if a.reduce is not None:
        fs = program(a.reduce, a.functions)
        name = f"r{a.reduce}"
        status, info = runner.run(name, render(fs, a.reduce))
        print(status, info)
        if status in ("ok", "invalid"):
            return 0
        where = info.split(":")[0]
        only = tuple(int(x) for x in where[1:].split(".")) if re.fullmatch(r"f\d+(\.\d+)?", where) else None
        if only is None:
            for i in range(a.functions):
                if runner.run(name, render([b if j <= i else None for j, b in enumerate(fs)], a.reduce, (i, None)))[0] == status:
                    only = (i, None)
                    break
        text = only and reduce(runner, fs, a.reduce, only, status, name)
        shown = [l for l in (text or "").split("\n") if l.strip() and not l.endswith("=> 0;")]
        shown = shown[next((i for i, l in enumerate(shown) if l.startswith("int f") and "Object? o" in l), 0):]
        print("\n".join(l for l in shown) if text else "not reproduced alone")
        print(runner.run(name, text)[1] if text else "")
        return 1
    start = time.time()
    bad = web = 0
    why = {}
    with concurrent.futures.ThreadPoolExecutor(a.jobs) as pool:
        def one(seed):
            return seed, runner.run(f"s{seed}", render(program(seed, a.functions), seed))
        for seed, (status, info) in pool.map(one, range(a.seed, a.seed + a.count)):
            for reason, n in entered(os.path.join(runner.out, f"s{seed}.rep")).items():
                why[reason] = why.get(reason, 0) + n
            if status == "ok":
                if not a.keep:
                    for ext in (".dart", "_other.dart", ".ssa.js", ".off.js", ".rep"):
                        f = os.path.join(runner.out, f"s{seed}{ext}")
                        if os.path.exists(f):
                            os.remove(f)
                continue
            bad += status != "vm-differs"
            web += status == "vm-differs"
            print(f"seed {seed}: {status}\n{info}", flush=True)
    if a.native:
        print(f"{a.count} programs, {bad} failed, {time.time() - start:.0f}s")
        return 1 if bad else 0
    taken, total = why.pop("ok", 0), sum(why.values())
    total += taken
    print(f"{a.count} programs, {bad} failed, {web} where dart2js agrees and the VM does not, {time.time() - start:.0f}s; {taken} of {total} functions written by the slice")
    print("refused: " + ", ".join(f"{r} {n}" for r, n in sorted(why.items(), key=lambda x: -x[1])))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
