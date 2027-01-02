// ddc-wrong: dartdevc 3.6.2 and 3.14.5 go to an earlier case that has the same constant as the labeled one (UP129); the VM and dart2js are right.
// A bare name in a pattern is the nearest constant with that name: a local one, a
// static of the class, mixin, extension or enum around it, or one of the library;
// in a closure too.
enum E { a, b, c }

const x = E.a,
    y = E.a,
    z = 1,
    t = 1,
    text = 'library',
    list = [1],
    pair = (1, 2);

String local(E e) {
  const x = E.b;
  return switch (e) { x => 'x', E.a => 'a', E.c => 'c' };
}

String nested(E e) {
  const x = E.b;
  String inner(E e) {
    const x = E.c;
    return [e]
        .map((e) => switch (e) { x => 'x', E.a => 'a', E.b => 'b' })
        .single;
  }

  return '${inner(e)}${switch (e) { x => 'x', E.a => 'a', E.c => 'c' }}';
}

class Member {
  static const y = E.b;
  static const z = 2, text = 'class', list = [2], pair = (3, 4);
  String one(E e) => switch (e) { y => 'y', E.a => 'a', E.c => 'c' };
  static String two(E e) => switch (e) { y => 'y', E.a => 'a', E.c => 'c' };
  String number(int n) {
    switch (n) {
      case z:
        return 'z';
      case == t:
        return 't';
    }
    return '-';
  }

  Object? object(Object? o) => switch (o) {
        text => 'text',
        list => 'list',
        pair => 'pair',
        [z, text] => 'both',
        {'k': z || t} => 'map',
        Member => 'type',
        helper => 'function',
        _ => null
      };
  Future<String> later(E e) async {
    await null;
    return switch (e) { y => 'y', E.a => 'a', E.c => 'c' };
  }

  Iterable<String> all(E e) sync* {
    if (e case y) yield 'y';
    if (e case x) yield 'x';
  }
}

int helper() => 0;

class Child extends Member {
  String outside(E e) => switch (e) { y => 'y', E.b => 'b', E.c => 'c' };
}

mixin Mix {
  static const y = true;
  int mixed(bool b) => switch (b) { y => 1, false => 2 };
}

class Mixed with Mix {}

extension Ext on int {
  static const t = 2, y = E.c, text = 'extension';
  String get kind =>
      switch (this) { t => 'extension', 1 => 'library', _ => '-' };
  String of(E e) => switch (e) { y => 'y', E.a => 'a', E.b => 'b' };
  static String direct(Object o) =>
      switch (o) { text => 'text', t => 't', _ => '-' };
  String closure() =>
      [this].map((n) => [if (n case t) 'yes' else 'no'].single).single;
}

extension type Id(int n) {
  static const t = 3, y = E.b;
  String get kind => switch (n) { t => 'type', _ => '-' };
  static String of(E e) => switch (e) { y => 'y', E.a => 'a', E.c => 'c' };
}

enum Inner {
  a,
  b;

  static const first = a, t = 4;
  int own() => switch (this) { a => 1, b => 2 };
  int named() => switch (this) { first => 1, b => 2 };
  static int all(List<Inner> l) => switch (l) { values => 1, _ => 2 };
  static String number(int n) => switch (n) { t => 't', _ => '-' };
}

// The name is looked up in the scopes around the pattern, never in `this`.
const limit = 1, isEven = true;

class Base {
  static const t = 7;
  int get limit => 2;
}

class Derived extends Base {
  String inherited(int n) => switch (n) { limit => 'limit', _ => '-' };
  String outer(int n) => switch (n) { t => 't', _ => '-' };
}

extension Shadow on int {
  String even(bool b) => switch (b) { isEven => 'yes', _ => 'no' };
}

String captured(E e) {
  const x = E.b;
  String read() => switch (e) { x => 'x', _ => '-' };
  return read();
}

T same<T>(T x) => x;
bool instantiated(int Function(int) f) =>
    switch (f) { same => true, _ => false };
String literal(Object? o) => switch (o) {
      dynamic => 'dynamic',
      Never => 'Never',
      int => 'int',
      _ => '-'
    };

// `case c:` is `c == value`: the class of the constant decides, not the value.
class Any {
  const Any();
  static const any = Any();
  bool operator ==(Object other) => other is int;
  int get hashCode => 0;
}

class Role {
  const Role();
}

enum Job implements Role { cook, pilot }

const any = Any();
const Object object = Any();
const dynamic untyped = 1;
const Role role = Job.cook;
const String? nothing = null;

List<String> statements(int n, Job job, String? s, Type t) {
  final out = <String>[];
  switch (n) {
    case untyped:
      out.add('untyped');
    default:
      out.add('-');
  }
  switch (n) {
    case any:
      out.add('any');
    default:
      out.add('-');
  }
  switch (n) {
    case Any.any:
      out.add('Any.any');
    default:
      out.add('-');
  }
  switch (n) {
    case object:
      out.add('object');
    default:
      out.add('-');
  }
  switch (job) {
    case role:
      out.add('role');
    case Job.pilot:
      out.add('pilot');
  }
  switch (s) {
    case nothing:
      out.add('nothing');
    default:
      out.add('-');
  }
  switch (t) {
    case int:
      out.add('int');
    case dynamic:
      out.add('dynamic');
    default:
      out.add('-');
  }
  return out;
}

// A member named `dynamic` or `Never` of a superclass is not in the scope either.
class Names {
  static const Type dynamic = String, Never = int;
}

class Named extends Names {
  bool isDynamic(Type t) => switch (t) { dynamic => true, _ => false };
  List<Object> read() => [dynamic, Never, dynamic == String, Names.dynamic];
}

// Two constants with the same name, of a function and of the library.
int one() => 1;
int two() => 2;
const alias = one;

String functions() {
  const one = two;
  return switch (alias) { one => 'local', alias => 'library', _ => '-' };
}

// Where the DDC goes round without end: stops it there.
int turns = 0;
void turn() {
  if (++turns > 1000) throw 'too many turns';
}

// A value can be the text that the emitter writes for a label.
int labels<T extends String>(T value) {
  const k = 'x';
  switch (value) {
    case 'x':
      turn();
      continue again;
    again:
    case k:
      return 1;
    default:
      return 0;
  }
}

// The declared type is wider than the value.
int count(List<int> values) {
  const num limit = 1;
  var n = 0;
  for (var i = 0; i < values.length; i++) {
    if (values[i] case limit) n++;
  }
  return n;
}

// Nor is the type of a local constant always that of its value.
String wider(int n, String s) {
  const Object one = 1, x = 'x';
  switch (n) {
    case one:
      n = 10;
    default:
      n = 20;
  }
  switch (s) {
    case x:
      return '$n x';
    default:
      return '$n -';
  }
}

// The name of a constant can look like a number.
List<String> numbered(int n) {
  const inf = 1;
  final out = <String>[];
  switch (n) {
    case 2:
      continue other;
    case inf:
      out.add('inf');
    other:
    case 1:
      out.add('other');
  }
  return out;
}

// The same text is another constant in another class.
class Low {
  static const n = 1;
  static const Object next = n + 1, text = '$n', chosen = n == 1 ? 10 : 20;
}

class High {
  static const n = 2;
  static const Object next = n + 1, text = '$n', chosen = n == 1 ? 10 : 20;
}

List<String> sameText(int n, String s) {
  final out = <String>[];
  switch (n) {
    case Low.next || Low.chosen:
      out.add('low');
    case High.next || High.chosen:
      out.add('high');
  }
  switch (s) {
    case Low.text:
      out.add('low');
    case High.text:
      out.add('high');
  }
  return out;
}

// A constant of another type is no value that the emitter can use for a label.
int labelled(int n) {
  switch (n) {
    case '#2':
      return -1;
    case 1:
      continue again;
    again:
    case z:
      return 1;
    default:
      return 0;
  }
}

String jumps(E e) {
  switch (e) {
    case x:
      continue last;
    case E.b:
      return 'b';
    last:
    case E.c:
      return 'c';
  }
}

// The function that a constant holds is instantiated where it is read.
class Held {
  static const alias = same;
}

abstract class WithFunction {
  Object get f;
}

class Instantiated extends WithFunction {
  @override
  int Function(int) get f => same<int>;
}

int reads(Object value) => switch (value) {
      WithFunction(f: same) => 1,
      Instantiated(f: Held.alias) => 2,
      _ => 0
    };

// The name of a function is instantiated by the value of the pattern; a constant that
// holds one is not, and differs from it.
const held = same;

extension HeldToo on int {
  static const held = same;
}

List<int> byName(int Function(int) f, Map<int Function(int), int> m) {
  const local = same;
  return [
    switch (f) { same => 1, _ => 0 },
    switch (f) { ((same)) => 1, _ => 0 },
    switch (f) { held => 1, _ => 0 },
    switch (f) { ((held)) => 1, _ => 0 },
    switch (f) { local => 1, _ => 0 },
    switch (f) { Held.alias => 1, _ => 0 },
    switch (f) { HeldToo.held => 1, _ => 0 },
    switch (f) { ofInt => 1, _ => 0 },
    switch (f) { const (1 == 1 ? held : same) => 1, _ => 0 },
    switch (f) { const (1 == 1 ? same : held) => 1, _ => 0 },
    switch (f) { const (null ?? held) => 1, _ => 0 },
    switch (m) { {same: 1} => 1, _ => 0 },
    switch (m) { {held: 1} => 1, _ => 0 },
    switch (m) { {Held.alias: 1} => 1, _ => 0 },
  ];
}

// Each part of an operation that is the name of a function is instantiated; the
// operation is not. The digits are the answers for a value of type `int Function(int)`,
// `dynamic` and `int Function(int)?`, and for the key of a map.
const int Function(int)? none = null;
const Null absent = null;
const bool yes = 1 == 1;

class Box<T> {
  final T value;
  const Box(this.value);
  const Box.named(this.value);
}

typedef AnyBox<T> = Box<T>;
typedef IntBox = Box<int>;
const makes = Box.new;

List<String> operations(int Function(int) f) {
  const local = same;
  final dynamic d = f;
  final int Function(int)? n = f;
  final m = {f: 1};
  return [
    '${switch (f) { const (null ?? same) => 1, _ => 0 }}'
        '${switch (d) { const (null ?? same) => 1, _ => 0 }}'
        '${switch (n) { const (null ?? same) => 1, _ => 0 }}'
        '${switch (m) { {(null ?? same): _} => 1, _ => 0 }}',
    '${switch (f) { const (none ?? same) => 1, _ => 0 }}'
        '${switch (d) { const (none ?? same) => 1, _ => 0 }}'
        '${switch (n) { const (none ?? same) => 1, _ => 0 }}'
        '${switch (m) { {(none ?? same): _} => 1, _ => 0 }}',
    '${switch (f) { const (none ?? local) => 1, _ => 0 }}'
        '${switch (d) { const (none ?? local) => 1, _ => 0 }}'
        '${switch (n) { const (none ?? local) => 1, _ => 0 }}'
        '${switch (m) { {(none ?? local): _} => 1, _ => 0 }}',
    '${switch (f) { const (absent ?? same) => 1, _ => 0 }}'
        '${switch (d) { const (absent ?? same) => 1, _ => 0 }}',
    '${switch (f) { const (null ?? (null ?? same)) => 1, _ => 0 }}'
        '${switch (f) { const (null ?? (null ?? local)) => 1, _ => 0 }}'
        '${switch (f) { const (null ?? (yes ? local : same)) => 1, _ => 0 }}'
        '${switch (f) { const (yes ? (null ?? same) : local) => 1, _ => 0 }}',
    '${switch (f) { const (same as T Function<T>(T)) => 1, _ => 0 }}'
        '${switch (f) { const (local as T Function<T>(T)) => 1, _ => 0 }}'
        '${switch (f) { const (ofInt as int Function(int)) => 1, _ => 0 }}'
        '${switch (m) { {(same as Function): _} => 1, _ => 0 }}',
    '${switch (f) { const (local<int>) => 1, _ => 0 }}'
        '${switch (d) { const (same<int>) => 1, _ => 0 }}',
  ];
}

List<String> constructors(Box<int> Function(int) f) {
  final dynamic d = f;
  final m = {f: 1};
  return [
    '${switch (f) { const (Box.new) => 1, _ => 0 }}'
        '${switch (d) { const (Box.new) => 1, _ => 0 }}'
        '${switch (m) { {(Box.new): _} => 1, _ => 0 }}',
    '${switch (f) { const (Box<int>.new) => 1, _ => 0 }}'
        '${switch (d) { const (Box<int>.new) => 1, _ => 0 }}'
        '${switch (m) { {(Box<int>.new): _} => 1, _ => 0 }}',
    '${switch (f) { Box.named => 1, _ => 0 }}'
        '${switch (f) { AnyBox.named => 1, _ => 0 }}'
        '${switch (d) { IntBox.named => 1, _ => 0 }}',
    '${switch (f) { const (AnyBox.new) => 1, _ => 0 }}'
        '${switch (d) { const (IntBox.new) => 1, _ => 0 }}',
    '${switch (f) { makes => 1, _ => 0 }}'
        '${switch (m) { {makes: _} => 1, _ => 0 }}'
        '${switch (f) { const (yes ? makes : Box.new) => 1, _ => 0 }}'
        '${switch (f) { const (yes ? Box.new : makes) => 1, _ => 0 }}'
        '${switch (f) { const (null ?? makes) => 1, _ => 0 }}'
        '${switch (f) { const (makes as Box<T> Function<T>(T)) => 1, _ => 0 }}',
  ];
}

// What is inside another constant is converted, as anywhere else.
class Keeps {
  final int Function(int) f;
  const Keeps(this.f);
}

String inside(Object o) => [
      switch (o) { const Keeps(held) => 1, _ => 0 },
      switch (o) { const Keeps(null ?? held) => 1, _ => 0 },
      switch (o) { const (yes ? Keeps(held) : Keeps(ofInt)) => 1, _ => 0 },
      switch (o) { const (null ?? Keeps(held)) => 1, _ => 0 },
      switch (o) { const <int Function(int)>[held] => 1, _ => 0 },
      switch (o) { const <int Function(int)>[null ?? held] => 1, _ => 0 },
      switch (o) { const <int Function(int)>[if (yes) held] => 1, _ => 0 },
      switch (o) { const <int Function(int)>{held} => 1, _ => 0 },
      switch (o) { const <String, int Function(int)>{'a': held} => 1, _ => 0 },
    ].join();

String typed(List<int Function(int)> l, (int Function(int),) r) => [
      switch (l) { const [held] => 1, _ => 0 },
      switch (l) { const [same] => 1, _ => 0 },
      switch (l) { const [null ?? held] => 1, _ => 0 },
      switch (r) { const (held,) => 1, _ => 0 },
      switch (r) { const (same,) => 1, _ => 0 },
    ].join();

// An object with a `call` is compared as the object that it is, not as its `call`.
class Calls {
  const Calls();
  int call(int x) => x;
}

class CallsAny {
  const CallsAny();
  T call<T>(T x) => x;
}

class CallsEqual {
  const CallsEqual();
  int call(int x) => x;

  @override
  bool operator ==(Object other) => true;

  @override
  int get hashCode => 1;
}

const calls = Calls(), callsAny = CallsAny(), callsEqual = CallsEqual();

String callable(int Function(int) f) => [
      switch (f) { calls => 1, _ => 0 },
      switch (f) { const Calls() => 1, _ => 0 },
      switch (f) { const (null ?? calls) => 1, _ => 0 },
      switch (f) { const (yes ? calls : calls) => 1, _ => 0 },
      switch (f) { callsAny => 1, _ => 0 },
      switch (f) { const CallsAny() => 1, _ => 0 },
      switch (f as Function) { calls => 1, const Calls() => 2, _ => 0 },
      switch (f as int Function(int)?) { calls => 1, callsAny? => 2, _ => 0 },
      switch ({f: 1}) { {calls: _} => 1, {callsAny: _} => 2, _ => 0 },
      switch ((f, [f])) { (calls, _) => 1, (_, [const Calls()]) => 2, _ => 0 },
      switch (f) { callsEqual => 1, _ => 0 },
      switch (f as Function) { const CallsEqual() => 1, _ => 0 },
    ].join();

const int Function(int) ofInt = Held.alias;
const String Function(String) ofString = Held.alias;

class Lists {
  static const Type a = List<int>, b = List<String>;
}

int lists(Type t) {
  switch (t) {
    case Lists.a:
      return 1;
    case Lists.b:
      return 2;
    default:
      return 0;
  }
}

// An instance field named `dynamic` or `Never` is not in the scope either.
class Fields {
  final int dynamic = 1, Never = 2;
}

class WithFields extends Fields {
  String name(Object o) =>
      switch (o) { Never => 'Never', dynamic => 'dynamic', _ => 'other' };
  List<Object> read() => [dynamic, Never, this.dynamic, super.Never];
}

// A class of the program can implement `Type`, with an `==` of its own.
class AnyType implements Type {
  const AnyType();
  @override
  bool operator ==(Object other) => true;
  @override
  int get hashCode => 0;
}

const Type anyType = AnyType(), integer = int;

class Codes {
  static const Type any = AnyType();
  static const Object one = 1, two = one, half = 1.5;
}

extension OfNumbers on num {
  static const Object three = 3;
}

List<String> types(Type t, num n) {
  final out = <String>[];
  switch (t) {
    case integer:
      out.add('integer');
    case anyType:
      out.add('any');
  }
  switch (t) {
    case Codes.any:
      out.add('any');
    default:
      out.add('-');
  }
  switch (n) {
    case Codes.two:
      out.add('one');
    case Codes.half:
      out.add('half');
    case OfNumbers.three:
      out.add('three');
    default:
      out.add('-');
  }
  return out;
}

sealed class Shape {}

class Circle extends Shape {
  Circle(this.radius);
  final double radius;
}

class Square extends Shape {}

int shape(Shape s) {
  const end = double.infinity;
  return switch (s) { Circle(radius: end) => 1, Circle() => 2, Square() => 3 };
}

void main() async {
  final m = Member(), child = Child();
  for (final e in E.values) {
    print(
        '$e ${local(e)} ${nested(e)} ${m.one(e)} ${Member.two(e)} ${await m.later(e)} '
        '${m.all(e).toList()} ${child.outside(e)} ${0.of(e)} ${Id.of(e)}');
  }
  print([
    for (final n in [1, 2, 3]) m.number(n)
  ]);
  print([
    for (final o in [
      'library',
      'class',
      [1],
      const [2],
      const [1],
      (1, 2),
      (3, 4),
      [2, 'class']
    ])
      m.object(o),
  ]);
  print([
    for (final o in [
      {'k': 1},
      {'k': 2},
      {'k': 3},
      Member,
      Child,
      helper,
      null
    ])
      m.object(o)
  ]);
  print([
    for (final b in [true, false]) Mixed().mixed(b)
  ]);
  print([
    for (final n in [1, 2, 3]) '${n.kind} ${n.closure()} ${Id(n).kind}'
  ]);
  print([
    for (final o in ['library', 'extension', 1, 2]) Ext.direct(o)
  ]);
  print([for (final i in Inner.values) '${i.own()} ${i.named()}']);
  print([
    Inner.all(Inner.values),
    Inner.all([Inner.a, Inner.b]),
    Inner.number(4),
    Inner.number(1)
  ]);
  print([
    for (final s in [Circle(double.infinity), Circle(1), Square()]) shape(s)
  ]);
  print(statements(1, Job.cook, null, int));
  print(statements(2, Job.pilot, '', dynamic));
  print(statements(3, Job.cook, 'a', String));
  final d = Derived();
  print([
    for (final n in [1, 2, 7]) '${d.inherited(n)} ${d.outer(n)}'
  ]);
  print([3.even(true), 3.even(false), for (final e in E.values) captured(e)]);
  print([instantiated(same), instantiated((x) => x)]);
  print(operations(same));
  print(constructors(Box.new));
  print(constructors(Box.named));
  print([
    for (final o in const <Object>[
      Keeps(same),
      <int Function(int)>[same],
      <int Function(int)>{same},
      <String, int Function(int)>{'a': same},
      <Object>[same]
    ])
      inside(o)
  ]);
  print([
    typed(const [same], const (same,)),
    typed([same], (same,))
  ]);
  print([callable(calls.call), callable(callsAny.call<int>), callable(same)]);
  final named = Named();
  print([named.isDynamic(dynamic), named.isDynamic(String), named.read()]);
  print([
    functions(),
    labels('#1'),
    labels('x'),
    count([1, 2, 1])
  ]);
  print([wider(1, 'x'), wider(2, 'y')]);
  print([
    for (final n in [1, 2, 3]) numbered(n)
  ]);
  print(
      [sameText(2, '1'), sameText(3, '2'), sameText(10, ''), sameText(20, '')]);
  print([
    for (final n in [0, 1, 2]) labelled(n)
  ]);
  print([for (final e in E.values) jumps(e)]);
  print([reads(Instantiated()), ofInt(1), ofString('a')]);
  print(byName(same, {same<int>: 1}));
  print([identical(ofInt, ofString), lists(List<String>), lists(List<int>)]);
  final fields = WithFields();
  print([
    for (final o in [dynamic, Never, 1, 2]) fields.name(o),
    fields.read(),
  ]);
  print([
    for (final n in [1, 2, 1.5, 3]) types(n == 1 ? int : String, n)
  ]);
  print([
    for (final o in [dynamic, Never, int, 1, null]) literal(o)
  ]);
}
