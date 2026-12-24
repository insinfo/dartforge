// The implicit conversions of an operator: a `dynamic` operand is converted to
// the type of the parameter, and a `dynamic` result to the type written, for
// every target of a compound assignment, of `??=` and of `++`.

import '429_dynamic_operands_of_operators.dart' as self;

class A {
  A(this.f);
  String f;
  dynamic any = 'any';
  String log = '';
  String operator +(String s) => 'plus $s';
  String operator [](String k) => k;
  void operator []=(String k, String v) => print('  write $k $v');
  // The results below do not have the type of the targets.
  dynamic operator *(int i) => i;
  dynamic operator -(int i) => i == 1 ? null : this;
  String get p => 'p';
  set p(String v) => print('  set $v');
}

class Wide {
  dynamic operator [](int i) => i;
  void operator []=(int i, int v) => print('  wide $i $v');
}

class Sub extends A {
  Sub() : super('f');
  Object? plus(dynamic x) => super + x;
  Object? read(dynamic x) => super[x];
  void field(dynamic x) => super.f += x;
  void setter(dynamic x) => super.p += x;
  void index(dynamic x) => super['k'] += x;
  void own(dynamic x) => f += x;
  void loop(List<dynamic> l) {
    for (f in l) {}
  }

  void loopSetter(List<dynamic> l) {
    for (p in l) {}
  }
}

class G<T> {
  G(this.v);
  G.first(List<T> l) : v = l.first;
  G.field(dynamic x) : v = x;
  T v;
  T operator +(T o) => o;
  T plus(dynamic x) => this + x;
  void add(dynamic x) {
    var g = this as dynamic;
    v = g.v;
    T w = v;
    w ??= x;
    print('  $w');
  }
}

class SubG<T> extends G<T> {
  SubG(dynamic x) : super(x);
  SubG.first(dynamic x) : super.first(x);
  SubG.same(dynamic x) : this(x);
  SubG.typed(T v) : super(v);
  SubG.other(dynamic x) : this.typed(x);
}

mixin M {}

class Named<T> = G<List<T>> with M;

class SubNamed<T> extends Named<T> {
  SubNamed(dynamic x) : super(x);
}

extension OnInt on int {
  static String field = 'field';
  static set setter(String s) => print('  setter $s');
  static String get pair => 'pair';
  static set pair(String s) => print('  pair $s');
  static void own(dynamic x) => field = x;
  String get twice => '$this$this';
  String operator *(String s) => 'ext $s';
  String operator -() => 'negated';
  String operator ~() => 'inverted';
}

extension OnString on String {
  String get shout => '$this!';
  String operator [](int i) => 'at $i';
}

extension OnNullable on int? {
  String operator +(String s) => 'nullable $s';
}

extension OnList<T> on List<T> {
  String operator *(T x) => '$x';
  String operator -(List<T> x) => '$x';
  T get head => first;
  set head(T x) => this[0] = x;
}

extension OnA on A {
  String operator /(String s) => s;
  String get ys => 'ys';
  set ys(String v) => print('  ys $v');
}

extension type Many<T>(List<T> v) {}

extension type E(String v) {
  String operator +(String o) => 'E $o';
  E operator *(String o) => E(v + o);
  String get w => v;
  set w(String x) => print('  w $x');
  int get inner => 1;
  set inner(int x) => print('  inner $x');
  void step() => inner++;
}

String top = 'top';
A topA = A('top');

class Statics {
  static String s = 's';
  static A a = A('static');
  static int? n;
  static void loop(List<dynamic> l) {
    for (s in l) {}
  }
}

void attempt(String label, Object? Function() f) {
  try {
    print('$label: ${f()}');
  } on TypeError {
    print('$label: TypeError');
  }
}

void main() {
  final dynamic one = int.parse('1');
  final dynamic x = 'x';
  final dynamic none = [null][0];
  final a = A('f');

  // The operand, of every kind of target.
  attempt('local', () { var s = 'v'; s += one; return s; });
  attempt('local, right type', () { var s = 'v'; s += x; return s; });
  attempt('local, null', () { var s = 'v'; s += none; return s; });
  attempt('captured', () { var s = 'v'; void f() => s += one; f(); return s; });
  attempt('list', () { final l = ['v']; l[0] += one; return l; });
  attempt('list, used', () { final l = ['v']; final r = l[0] += x; return '$l $r'; });
  attempt('map', () { final m = {'k': 1}; m['k'] = m['k']! + x as int; return m; });
  attempt('top level', () { top += one; return top; });
  attempt('static', () { Statics.s += one; return Statics.s; });
  attempt('field', () { a.f += one; return a.f; });
  attempt('field, null aware', () { A? n = a; n?.f += one; return a.f; });
  attempt('field, cascade', () { a..f += one; return a.f; });
  attempt('setter', () { a.p += one; return ''; });
  attempt('index', () { a['k'] += one; return ''; });
  attempt('index, null aware', () { A? n = a; n?['k'] += one; return ''; });
  attempt('extension', () { a.ys += one; return ''; });
  attempt('extension, explicit', () { OnA(a).ys += one; return ''; });
  attempt('extension, generic', () { final l = ['v']; l.head += one; return l; });
  attempt('extension type', () { E('e').w += one; return ''; });
  attempt('extension type, right type', () { E('e').w += x; return ''; });
  attempt('extension type, inside', () { E('e').step(); return ''; });
  attempt('extension type operator', () { var e = E('e'); e *= one; return e; });
  attempt('num', () { num n = 2; n += x; return n; });
  attempt('num, right type', () { num n = 2; n += one; return n; });
  attempt('shift', () { var n = 2; n <<= x; return n; });
  attempt('repeat', () { var s = 'v'; s *= x; return s; });

  // `super`.
  final s = Sub();
  attempt('super +', () => s.plus(one));
  attempt('super + right type', () => s.plus(x));
  attempt('super []', () => s.read(one));
  attempt('super field', () { s.field(one); return s.f; });
  attempt('super setter', () { s.setter(one); return ''; });
  attempt('super index', () { s.index(one); return ''; });
  attempt('own field', () { s.own(one); return s.f; });

  // The result of the operator.
  attempt('result, local', () { var b = A('b'); b *= 1; return b.f; });
  attempt('result, top level', () { topA *= 1; return topA.f; });
  attempt('result, static', () { Statics.a *= 1; return Statics.a.f; });
  attempt('result, list', () { final l = [A('l')]; l[0] *= 1; return l[0].f; });
  attempt('result, right type', () { var b = A('b'); b -= 2; return b.f; });
  attempt('result, ++', () { var b = A('b'); b--; return b.f; });
  attempt('result, prefix', () { final l = [A('l')]; --l[0]; return l[0].f; });
  attempt('result, wide index', () { Wide()[1] += 0.5; return ''; });
  attempt('result, wide index, ++', () { Wide()[1]++; return ''; });
  attempt('result, dynamic', () { a.any += 'r'; return a.any; });

  // `??=`: the type written, not the one read.
  attempt('??= wrong', () { String? n; n ??= one; return n; });
  attempt('??= null', () { String? n; n ??= none; return n; });
  attempt('??= right', () { String? n; n ??= x; return n; });
  attempt('??= static', () { Statics.n ??= x; return Statics.n; });
  attempt('??= static, null', () { Statics.n ??= none; return Statics.n; });
  attempt('??= map', () { final m = <String, int>{}; m['k'] ??= x; return m; });
  attempt('??= list', () { final m = <int?>[null]; m[0] ??= none; return m; });

  // Extensions on types that have the operator.
  attempt('explicit', () => OnInt(5) * 'b');
  attempt('explicit, wrong', () => OnInt(5) * one);
  attempt('explicit, right', () => OnInt(5) * x);
  attempt('explicit, unary', () => '${-OnInt(5)} ${~OnInt(5)}');
  attempt('on nullable', () { int? n = one; return OnNullable(n) + x; });
  attempt('generic', () => <String>['a'] * one);
  attempt('generic, list', () => <String>['a'] - (<int>[1] as dynamic));
  attempt('on class', () => a / one);

  attempt('explicit, dynamic receiver', () => OnInt(x).twice);
  attempt('explicit, dynamic receiver, operator', () => OnInt(x) * 'b');
  attempt('explicit, right receiver', () => OnInt(one).twice);
  attempt('static field', () { OnInt.field = one; return OnInt.field; });
  attempt('static field, compound', () { OnInt.field += one; return OnInt.field; });
  attempt('static field, inside', () { OnInt.own(one); return OnInt.field; });
  attempt('static setter', () { OnInt.setter = one; return ''; });
  attempt('static pair, compound', () => OnInt.pair += x);
  attempt('static pair, compound, wrong', () => OnInt.pair += one);
  attempt('prefixed, field', () { self.OnInt.field = 'p'; self.OnInt.field += x; return self.OnInt.field; });
  attempt('prefixed, field, wrong', () { self.OnInt.field += one; return OnInt.field; });
  attempt('prefixed, pair', () => self.OnInt.pair += x);
  attempt('prefixed, method', () { self.OnInt.own('own'); return (self.OnInt.own, OnInt.field).$2; });
  attempt('bool', () { var b = true; b &= one; return b; });

  attempt('null aware', () => '${OnString(none)?.shout} ${OnString(none)?[0]}');
  attempt('null aware, wrong', () => OnString(one)?.shout);
  attempt('not null aware', () => OnString(none).shout);

  // A loop over an existing variable.
  attempt('loop, top level', () { for (top in <dynamic>[1]) {} return top; });
  attempt('loop, static', () { Statics.loop([1]); return Statics.s; });
  attempt('loop, field', () { s.loop([1]); return s.f; });
  attempt('loop, setter', () { s.loopSetter(['s', 1]); return ''; });
  attempt('loop, literal', () => [for (top in <dynamic>[1]) top]);

  // Constructors of generic classes.
  attempt('extension type', () => Many<String>(<int>[1] as dynamic).v);
  attempt('super()', () => SubG<String>(one).v);
  attempt('super(), right', () => SubG<String>(x).v);
  attempt('super.first()', () => SubG<String>.first(<int>[1]).v);
  attempt('this()', () => SubG<String>.same(one).v);
  attempt('this.typed()', () => SubG<String>.other(one).v);
  attempt('initializer', () => G<String>.field(one).v);
  attempt('alias', () => SubNamed<String>(<int>[1]).v);
  attempt('alias, right', () => SubNamed<String>(<String>['s']).v);
  attempt('type variable', () => G<String>('g').plus(one));
  attempt('type variable, ??=', () { G<String?>(null).add(one); return ''; });
}
