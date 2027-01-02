// Each function loses its type in another form of the language. The name of the
// named parameter makes the type of each one its own, so that no case is found
// because of another.
import 'dart:collection';
import 'dart:js_interop';

@JS('eval')
external JSAny? eval(String code);
@JS('take')
external void take(JSAny? f);

String kind(Object? o) => o is int ? 'int ran' : 'ran';

void show(String name, Object? f) {
  take(f as JSAny?);
  String result;
  try {
    result = '${eval('taken(42)')}';
  } on TypeError {
    result = 'threw';
  }
  print('$name: $result');
}

typedef F1 = String Function(String, {int? a1});
typedef F2 = String Function(String, {int? a2});
typedef F3 = String Function(String, {int? a3});
typedef F5 = String Function(String, {int? a5});
typedef F6 = String Function(String, {int? a6});
typedef F7 = String Function(String, {int? a7});
typedef F8 = String Function(String, {int? a8});
typedef F9 = String Function(String, {int? a9});
typedef F11 = String Function(String, {int? a11});
typedef F12 = String Function(String, {int? a12});
typedef F14 = String Function(String, {int? a14});
typedef F15 = String Function(String, {int? a15});
typedef F16 = String Function(String, {int? a16});
typedef F17 = String Function(String, {int? a17});
typedef F18 = String Function(String, {int? a18});
typedef F19 = String Function(String, {int? a19});
typedef F20 = String Function(String, {int? a20});

String f1(String s, {int? a1}) => kind(s);
String f2(String s, {int? a2}) => kind(s);
String f3(String s, {int? a3}) => kind(s);
String f5(String s, {int? a5}) => kind(s);
String f6(String s, {int? a6}) => kind(s);
String f7(String s, {int? a7}) => kind(s);
String f8(String s, {int? a8}) => kind(s);
String f9(String s, {int? a9}) => kind(s);
String f10<T>(T s, {int? a10}) => kind(s);
String f11(String s, {int? a11}) => kind(s);
String f12(String s, {int? a12}) => kind(s);
String f14(String s, {int? a14}) => kind(s);
String f15(String s, {int? a15}) => kind(s);
String f16(String s, {int? a16}) => kind(s);
String f17(String s, {int? a17}) => kind(s);
String f18(String s, {int? a18}) => kind(s);
String f19(String s, {int? a19}) => kind(s);
String f20(String s, {int? a20}) => kind(s);

class Holder {
  Holder(this.f);
  final F3 f;
}

class HasMethod {
  String method(String s, {int? a4}) => kind(s);
}

class Functions extends IterableBase<F8> {
  final List<F8> list = [f8];
  @override
  Iterator<F8> get iterator => list.iterator;
}

class Others extends IterableBase<F9> {
  final List<F9> list = [f9];
  @override
  Iterator<F9> get iterator => list.iterator;
}

Object? kept;

class Product<T> {
  factory Product(F11 f) = Made<T>;
}

class Made<T> implements Product<T> {
  Made(Object? f) {
    kept = f;
  }
}

void main() async {
  eval('globalThis.take = (f) => { globalThis.taken = f; }');
  final one = int.parse('1');

  final F1 first = f1;
  final Object? chosen = switch (one) { 1 => first, _ => null };
  show('switch expression', chosen);

  final F2 second = f2;
  switch ((second, one)) {
    case (Object f, int n) when n == 1:
      show('switch on a record', f);
    default:
      print('no');
  }

  if (Holder(f3) case Holder(:final Object f)) show('field of an object pattern', f);

  if (HasMethod() case HasMethod(:final method)) {
    final Object f = method;
    show('method of an object pattern', f);
  }

  final fifth = <F5>[f5];
  final [Object listed] = fifth;
  show('list pattern', listed);

  Object assigned;
  final F6 sixth = f6;
  (assigned, _) = (sixth, one);
  show('pattern assignment', assigned);

  final seventh = <F7>[f7];
  final all = <Object>[if (one == 1) ...seventh];
  show('spread', all.first);

  final spread = <Object>[if (one == 2) 0, ...Functions()];
  show('spread of a class', spread.single);
  for (final Object f in Others()) {
    show('for-in of a class', f);
  }

  final Object instantiated = f10<String>;
  show('explicit instantiation', instantiated);

  final F11 eleventh = f11;
  Product<int>(eleventh);
  show('generic redirecting factory', kept);
  kept = null;
  final make = Product<int>.new;
  make(f11);
  show('tear-off of a generic redirecting factory', kept);

  final F12 twelfth = f12;
  passes((Object? f) => show('call of a type parameter', f), twelfth);

  final fourteenth = <F14>[f14];
  final elements = <Object>[for (final f in fourteenth) f, one];
  show('for in a list', elements.first);

  final F15 fifteenth = f15;
  final mapped = <String, Object>{if (one == 1) 'f': fifteenth};
  show('map with if', mapped['f']);

  final sixteenth = <String, F16>{'f': f16};
  final {'f': Object fromMap} = sixteenth;
  show('map pattern', fromMap);

  final F17 seventeenth = f17;
  if (seventeenth case final x as Object) {
    show('cast pattern', x);
  }

  await for (final (Object f, _) in Stream<(F18, int)>.value((f18, 1))) {
    show('await for with a pattern', f);
  }

  final nineteenth = <(F19, int)>[(f19, 1)];
  for (final (Object f, int _) in nineteenth) {
    show('for-in with a pattern', f);
  }

  final F20 twentieth = f20;
  final Object? type = Holder;
  final Object nested = switch (type) {
    const (Holder) => switch (one) { > 0 => twentieth, _ => 0 },
    _ => 1,
  };
  show('nested switch with a type literal', nested);
}

void passes<T extends Function>(T callee, F12 f) => callee(f);
