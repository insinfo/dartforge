// diverge-ddc: JavaScript interop only exists on the web; the reference is the DDC.
// A `@staticInterop` class is any JavaScript object: `is`, `as`, `cast`, a
// pattern, a `catch` and an implicit downcast accept each of them, and a type
// argument that names the class is that of any other one. A class of `@JS()`
// without `@staticInterop` is not a different type at run time either.
@JS()
library main;

import 'dart:js_interop' hide JS, anonymous, staticInterop;
import 'package:js/js.dart';

@JS('Array')
@staticInterop
class Numbers {
  external factory Numbers();
}

extension NumbersMembers on Numbers {
  external int get length;
  external int push(Object? value);
}

@JS()
@staticInterop
class Named {}

@JS()
@staticInterop
class Base {}

@JS()
@staticInterop
class Derived implements Base {}

@JS()
@staticInterop
@anonymous
class Options {
  external factory Options({int a, String? b});
}

extension OptionsMembers on Options {
  external int get a;
  external String? get b;
}

@JS()
@staticInterop
class Generic<T> {}

@JS('Date')
class Plain {
  external factory Plain(int ms);
  external int getTime();
}

@JS()
@anonymous
class Literal {
  external factory Literal({int z});
  external int get z;
}

class Dart {
  final int v = 1;
}

String look(String name, Object? Function() f) {
  try {
    return '$name: ${f()}';
  } catch (e) {
    return '$name: ${e is TypeError ? 'TypeError' : 'other error'}';
  }
}

bool test<T>(Object? value) => value is T;
T convert<T>(Object? value) => value as T;

String which(Object? value) => switch (value) {
      Named() => 'object',
      int _ => 'number',
      String _ => 'text',
      null => 'null',
      _ => 'other',
    };

class Box<T> {
  const Box();
  String accept(T value) => 'accepted';
}

class Holder<T extends Base> {
  T value;
  Holder(this.value);
}

void main() {
  final Object numbers = Numbers();
  final Object options = Options(a: 3, b: 'x');
  final Object date = Plain(5);
  final Object literal = Literal(z: 4);
  final values = <String, Object?>{
    'numbers': numbers,
    'options': options,
    'date': date,
    'literal': literal,
    'dart': Dart(),
    'text': 'text',
    'number': 1,
    'bool': true,
    'null': null,
    'function': () => 1,
    'record': (1, 2),
    'map': <int, int>{},
    'exception': Exception(),
  };
  values.forEach((name, value) {
    print('$name is ${value is Named} ${value is Options} ${value is Derived} '
        '${value is Generic<int>} ${(value is Named?)} ${value is! Base}');
    print('$name is ${test<Named>(value)} ${test<Base?>(value)} '
        '${test<Generic<String>>(value)} ${which(value)}');
    print(look('$name as', () => identical(value as Named, value)));
    print(look('$name as?', () => identical(value as Options?, value)));
    print(look('$name as T', () => identical(convert<Derived>(value), value)));
    print(look('$name implicit', () {
      final dynamic d = value;
      final Named n = d;
      return identical(n, value);
    }));
  });
  print(look(
      'members',
      () => ((numbers as Numbers)
            ..push(1)
            ..push(2))
          .length));
  print(look('other class', () => (options as Named) as Options)
      .startsWith('other class: '));
  print(look('anonymous', () => '${(options as Options).a} ${options.b}'));
  print(look('package:js',
      () => '${(date as Plain).getTime()} ${(literal as Literal).z}'));
  print(
      '${date is Plain} ${literal is Literal} ${date is Literal} ${options is Plain} ${numbers is Plain}');
  print('${Dart() is Object && test<Plain>(Dart())} ${test<Literal>('x')}');

  final List<Object?> list = [numbers, options, date];
  print(look('cast', () => list.cast<Named>().map((x) => 1).toList()));
  print(look('cast of wrong', () => <Object>[1].cast<Named>().first));
  print(look(
      'whereType',
      () =>
          <Object?>[numbers, 1, 'x', null, options].whereType<Base>().length));
  print(look('list from', () => List<Named>.from(list).length));
  print(look(
      'list type',
      () =>
          '${<Named>[] is List<Base>} ${<Base>[] is List<Options>} ${<Named>[] is List<int>} ${<Object>[] is List<Named>}'));
  print(look(
      'map type',
      () =>
          '${<String, Named>{} is Map<String, Generic<int>>} ${<String, int>{} is Map<String, Named>}'));
  print(look('add', () {
    final List<Object?> l = <Named>[];
    l.add(options);
    l.add(1);
    return l.length;
  }));
  print(look('holder', () {
    final Holder<Base> h = Holder<Derived>(numbers as Derived);
    h.value = options as Base;
    return '${h is Holder<Derived>} ${identical(h.value, options)}';
  }));
  print(look('function type', () {
    Object f = (Named n) => 1;
    return '${f is int Function(Base)} ${f is int Function(Options)} ${f is int Function(int)}';
  }));
  print(look('record type', () {
    Object r = (numbers, 1);
    return '${r is (Named, int)} ${r is (Derived, String)}';
  }));
  print(look('pattern', () {
    final Object o = {'k': options};
    return switch (o) {
      {'k': Named n} => identical(n, options),
      _ => 'no match',
    };
  }));
  print(look('catch', () {
    try {
      throw options;
    } on int {
      return 'int';
    } on Named catch (e) {
      return identical(e, options);
    }
  }));
  print(look('constant argument', () {
    const box = Box<Named>();
    return box.accept(options as Named);
  }));
  print(look('constants', () => identical(const <Named>[], const <Named>[])));
  print(look('js object',
      () => '${options is JSObject} ${(options as JSObject).isA<JSArray>()}'));
}
