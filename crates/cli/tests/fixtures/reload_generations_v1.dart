import 'dart:async';

class I<T> {}

class J<T> {}

class B {}

class X implements B, I<int> {}

class Base implements J<int> {}

mixin M on Base {}

class C extends Base with M {}

mixin N on I<int> {}

class P implements N {}

class D extends P {}

final kept = <Object>[X(), C(), D()];

bool i1(Object? o) => o is I<int>;
bool i2(Object? o) => o is I<String>;
bool j1(Object? o) => o is J<int>;
bool has<T>(Object? o) => o is T;

String report() => [
      for (final o in kept)
        '${i1(o)} ${i2(o)} ${j1(o)} ${has<I<Object?>>(o)} ${has<J<Object?>>(o)} ${has<Base>(o)}',
      '${kept.whereType<J<int>>().length} ${kept.whereType<I<String>>().length}',
    ].join('; ').replaceAll('true', 't').replaceAll('false', 'f');

void main() {
  print('main');
  report();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${report()}');
