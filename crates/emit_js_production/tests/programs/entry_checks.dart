// JavaScript calls functions that it got as they are, without `toJS`, with
// arguments of other types.
import 'dart:js_interop';

@JS('eval')
external JSAny? eval(String code);
@JS('take')
external void take(JSAny? f);

String seen = '';

/// `threw` when the call throws a [TypeError] and [seen] tells that no body ran.
void show(String name, Object? f, String call) {
  take(f as JSAny?);
  seen = '';
  String result;
  try {
    result = '${eval(call)}';
  } on TypeError {
    result = 'threw';
  } catch (e) {
    result = 'threw another error';
  }
  print('$name: $result$seen');
}

String kind(Object? o) {
  final s = o is int ? 'int' : o is String ? 'String' : o == null ? 'null' : 'other';
  seen = ', ran';
  return s;
}

String top(String s) => kind(s);
String optional(String s, [int n = 1, int? m]) => kind(s) + kind(n) + kind(m);
String named({required int n, String? s}) => kind(n) + kind(s);
String any(Object? a, dynamic b, JSObject c) => kind(a);
String object(Object o) => kind(o);
String text(JSString s) => kind(s);
String list(List<int> l) => kind(l);
String function(void Function() f) => kind(f);
String throughFactory(String s) => top(s);

@pragma('dart2js:parameter:trust')
String trusted(String s) => kind(s);

class Base {
  String method(String s) => 'base';
  static String fixed(int n) => kind(n);
}

class Sub extends Base {
  @override
  String method(String s) => kind(s);
}

class Made {
  Made(this.s) {
    kind(s);
  }
  factory Made.other(String s) = Made;
  factory Made.body(String s) => Made(s);
  final String s;
}

mixin M {}

class Parent {
  Parent(String s) {
    kind(s);
  }
}

class Mixed = Parent with M;

/// The constructor of [Parent], through two applications.
class Again = Mixed with M;

abstract class Product {
  factory Product(String s) = Application;
}

class Application = Parent with M implements Product;

class Child extends Parent {
  Child(super.s);
}

/// The interface makes the first parameter covariant, not the method.
class Implementation {
  String both(num a, String s) => kind(a) + kind(s);
}

abstract interface class Interface<T> {
  String both(covariant T a, String s);
}

class Both extends Implementation implements Interface<int> {}

class Animal {}

class Cat extends Animal {}

class Shelter {
  String take(covariant Cat a, String s) => kind(s);
}

class Held<T> {
  final List<Object?> kept = [];
  void hold(T value) => kept.add(value);
}

class Callable {
  String call(String s) => kind(s);
}

extension on int {
  String member(String s) => kind(s);
}

extension type Wrapped(int i) {
  String member(String s) => kind(s);
}

Future<String> later(String s) async => kind(s);

@JS('cat')
external set taken(ExternalDartReference<Cat> c);

void main() {
  eval('globalThis.take = (f) => { globalThis.taken = f; }');
  show('right', top, 'taken("a")');
  show('top', top, 'taken(42)');
  show('null', top, 'taken(null)');
  show('missing', top, 'taken()');
  show('optional', optional, 'taken("a")');
  show('optional given', optional, 'taken("a", 2, 3)');
  show('optional wrong', optional, 'taken("a", 1.5)');
  show('optional null', optional, 'taken("a", null)');
  show('optional nullable wrong', optional, 'taken("a", 1, "b")');
  show('named missing', named, 'taken()');
  show('not tested', any, 'taken(1)');
  show('object', object, 'taken()');
  show('interop text', text, 'taken(1)');
  show('list', list, 'taken([1])');
  // Any function of JavaScript passes for one of Dart.
  show('function of JavaScript', function, 'taken(() => 1)');
  show('function', function, 'taken(1)');
  show('trusted', trusted, 'taken(42)');
  show('static', Base.fixed, 'taken("a")');
  final Base base = Sub();
  show('override', base.method, 'taken(42)');
  show('constructor', Made.new, 'taken(42)');
  show('redirecting factory', Made.other, 'taken(42)');
  show('factory', Made.body, 'taken(42)');
  show('mixin application', Mixed.new, 'taken(42)');
  final Mixed Function(String) mixed = Mixed.new;
  show('mixin application by its type', mixed, 'taken(42)');
  show('two mixin applications', Again.new, 'taken(42)');
  show('factory to a mixin application', Product.new, 'taken(42)');
  show('super parameter', Child.new, 'taken(42)');
  final Interface<Object> both = Both();
  final Object seenWide = both.both;
  show('covariant by the interface', seenWide, 'taken(1, 42)');
  show('covariant', (Shelter() as dynamic).take, 'taken(1, "a")');
  final Object take = Shelter().take;
  final other = (take as String Function(Object?, String));
  taken = Cat().toExternalReference;
  show('next to a covariant', other, 'taken(cat, 42)');
  show('object with call', Callable().call, 'taken(42)');
  show('extension', 1.member, 'taken(42)');
  show('extension type', Wrapped(1).member, 'taken(42)');
  show('closure', (String s) => kind(s), 'taken(42)');
  String local(String s) => kind(s);
  show('local', local, 'taken(42)');
  show('async', later, 'taken(42)');
  // It loses its type in an element, not on its own.
  final held = Held<String Function(String)>()..hold(throughFactory);
  show('element', held.kept.first, 'taken(42)');
  show('list of functions', [top].jsify(), 'taken[0](42)');
}
