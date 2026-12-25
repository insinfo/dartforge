// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// A function whose static type is no longer a function type may reach JavaScript
// as it is, and in production it checks its arguments on entry (`-O1` and `-O2`,
// JS58 in `docs/PENDENCIAS.md`). No right call may throw because of that: every
// line here calls such a function with arguments of its types.
import 'dart:async';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

@JS('eval')
external JSAny? eval(String code);

/// The value goes to JavaScript, and [code] calls it as `f`.
void show(String name, Object? f, String code) {
  globalContext['f'] = f as JSAny?;
  String result;
  try {
    result = '${eval('globalThis.$code')}';
  } catch (e) {
    result = 'threw ${e is TypeError}';
  }
  print('$name: $result');
}

String nullable(String? s, [int? n, bool b = true]) => '$s $n $b';
String numbers(int i, double d, num n) => '${i + 1} ${d + 0.5} ${n * 2}';
String named(String s, {int n = 4, String? t}) => '$s $n $t';
String required_({required int? n}) => '$n';
String objects(Object o, Object? p, dynamic d) => '$o $p $d';
String interop(JSObject o, JSAny? a, JSString s, JSNumber n, JSArray<JSNumber> l) =>
    '${o.has('x')} ${a == null} ${s.toDart} ${n.toDartInt} ${l.toDart.length}';
String interopLists(List<JSAny?> l, void Function(JSObject)? f) => '${l.length} ${f == null}';
String callbacks(String Function(int) f, void Function()? g) => '${f(3)} ${g == null}';
String record((int, {String s}) r, FutureOr<int> f, Future<int>? g) =>
    '${r.$1} ${r.s} ${f is int} ${g == null}';
T generic<T extends Object>(T t, List<T> l) => l.isEmpty ? t : l.first;
String wildcard(int _, String __) => 'wildcard';
String old(int f(int x), [String g(String s)?]) => '${f(1)} ${g == null}';

enum Color { red, green }

String enums(Color c, Type t, Symbol s, Iterable<int> i) => '${c.name} $t ${s == #a} ${i.length}';

class Animal {
  String get name => 'animal';
}

class Cat extends Animal {
  @override
  String get name => 'cat';
}

class Box<T> {
  Box(this.value, [this.other]);
  Box.named(T v, {T? w}) : this(v, w);
  factory Box.made(T v) = Box<T>;
  T value;
  T? other;
  String put(T t) {
    value = t;
    return '$value';
  }

  String all(List<T> l, T Function(T) f) => '${l.map(f).toList()}';
  T? operator [](int i) => i == 0 ? value : other;
}

class Shelter {
  String take(covariant Animal a) => a.name;
  String both(Animal a, int n) => '${a.name} $n';
}

class CatShelter extends Shelter {
  @override
  String take(Cat a) => 'only ${a.name}';
  @override
  String both(Object a, num n, [String? s]) => '${a is Cat} ${n + 1} $s';
}

class Callable {
  String call(int n, {String s = 'z'}) => '$n $s';
}

mixin Loud {
  String loud(String s, int n) => s.toUpperCase() * n;
}

class Speaker with Loud {}

class Forwards implements Shelter {
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm ${i.positionalArguments.length}';
}

class Shown {
  Shown._(this.key, {this.shown = 'shown'});
  final String key;
  final String shown;
}

class Shows extends Shown {
  Shows(super.key, {required this.n, super.shown}) : super._();
  final int n;
  @override
  String toString() => '$key $n $shown';
}

extension Twice on String {
  String twice(int n, [String s = '-']) => '$this$s' * n;
}

extension type Id(int i) {
  Id.next(int j) : this(j + 1);
  String plus(int n, Id o) => '${i + n + o.i}';
}

Future<String> later(int n) async {
  await null;
  return 'later $n';
}

Iterable<int> upTo(int n) sync* {
  for (var i = 0; i < n; i++) {
    yield i;
  }
}

/// Every function here loses its type.
final Map<String, Object> table = {
  'nullable': nullable,
  'numbers': numbers,
  'named': named,
  'required': required_,
  'objects': objects,
  'interop': interop,
  'interopLists': interopLists,
  'callbacks': callbacks,
  'record': record,
  'generic': generic,
  'wildcard': wildcard,
  'old': old,
  'enums': enums,
  'later': later,
  'upTo': upTo,
};

Future<void> main() async {
  // JavaScript, with the right arguments and without the optional ones.
  show('nullable', nullable, 'f("a", 2, false)');
  show('nullable', nullable, 'f(null)');
  show('nullable', nullable, 'f()');
  show('nullable', nullable, 'f(undefined, undefined, undefined)');
  show('numbers', numbers, 'f(1, 2, 3)');
  show('numbers', numbers, 'f(-1, 2.25, 0.5)');
  show('named', named, 'f("a")');
  show('objects', objects, 'f(1)');
  show('interop', interop, 'f({x: 1}, null, "s", 7, [1, 2])');
  show('wildcard', wildcard, 'f(1, "a")');
  show('later', (int n) => later(n).toString(), 'f(1)');
  show('put', Box<String>('a').put, 'f("b")');
  show('loud', Speaker().loud, 'f("a", 3)');
  show('twice', 'ab'.twice, 'f(2)');
  show('plus', Id(3).plus, 'f(1, 2)');
  show('constructor', Id.next, 'f(4)');

  // A value of type `Function` or `dynamic`, and back to its type.
  final f = table.map((k, v) => MapEntry(k, v as Function));
  final dynamic d = table['named'];
  print(d('x', t: 'y', n: 9));
  print(Function.apply(f['named']!, ['x'], {#n: 3}));
  print(Function.apply(f['numbers']!, [1, 2.0, 3]));
  print((table['nullable'] as String Function(String?, [int?, bool]))('q', null));
  print((table['required'] as String Function({required int? n}))(n: null));
  print((table['callbacks'] as String Function(String Function(int), void Function()?))(
      (n) => 'n$n', null));
  print(f['callbacks']!((num n) => '$n', () {}));
  print(f['record']!((1, s: 'r'), 2, null));
  print(f['record']!((1, s: 'r'), later(1).then((_) => 2), Future.value(3)));
  print((table['generic'] as T Function<T extends Object>(T, List<T>))<num>(1, <int>[]));
  print(f['generic']!('a', <String>['b']));
  print(f['generic']!<Animal>(Cat(), <Cat>[]).name);
  print(f['old']!((int x) => x + 1));
  print(f['old']!((num x) => 5, (Object? s) => 's'));
  print(f['enums']!(Color.green, int, #a, <int>{1, 2}));
  print(f['interopLists']!(<JSAny?>[null, 1.toJS], (JSAny? o) {}));
  print(f['interopLists']!(<JSObject>[JSObject()], null));
  print(await f['later']!(4));
  print(f['upTo']!(3));

  // Classes: type variables, `covariant`, overrides, forwarders.
  final Object put = Box<Object>(1).put, all = Box<num>(1).all;
  print((put as Function)('s'));
  print((all as String Function(List<num>, num Function(num)))(<int>[1, 2], (n) => n + 0.5));
  final Box<Object> wide = Box<int>(1);
  final Object widePut = wide.put;
  print((widePut as String Function(Object))(5));
  final Shelter s = CatShelter();
  final Object take = s.take, both = s.both;
  print((take as String Function(Animal))(Cat()));
  print((both as String Function(Animal, int))(Cat(), 2));
  print((both as String Function(Object, num, [String?]))(1, 2.5, 'x'));
  final Object forwarded = Forwards().both;
  print((forwarded as String Function(Animal, int))(Cat(), 1));
  final Object callable = Callable().call;
  print((callable as Function)(1, s: 'c'));
  final Object make = Box<String>.named, made = Box<String>.made, shows = Shows.new;
  print((make as Box<String> Function(String, {String? w}))('v', w: 'w')[1]);
  print((made as Box<String> Function(String))('v').value);
  print((shows as Shows Function(String, {required int n}))('k', n: 1));
  final Object raw = Box.new;
  print((raw as Box<T> Function<T>(T, [T?]))<int?>(null, 3)[1]);

  // Closures and local functions.
  var total = 0;
  void add(int n, {int times = 1}) => total += n * times;
  final Object adds = add;
  (adds as void Function(int, {int times}))(2, times: 3);
  adds(1);
  <int>[1, 2].forEach(adds);
  print(total);
  final Object compare = (String a, String b) => b.compareTo(a);
  print(['a', 'c', 'b']..sort(compare as Comparator<String>));
  final Object inferred = <int, String>{1: 'a'}.map<String, int>;
  print((inferred as Function)((int k, String v) => MapEntry(v, k)));
  runZoned(() => print('zone'), zoneSpecification: ZoneSpecification(print: (self, parent, zone, line) {
    parent.print(zone, 'in the $line');
  }));
}
