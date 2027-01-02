import 'dart:async';

class A {}

class B {}

class Holder<E> {
  Type get type => E;
}

class C extends B implements A {}

class D extends C {}

class G extends Holder<int> {}

class H extends G {}

final kept = <Object>[D(), H()];

bool isA(Object? o) => o is A;
bool isInt(Object? o) => o is Holder<int>;
bool isText(Object? o) => o is Holder<String>;
bool has<T>(Object? o) => o is T;

String report() => [
      for (final o in kept)
        '${isA(o)} ${has<A>(o)} ${o is B} ${has<B>(o)} ${o is C} ${has<C>(o)} ${isInt(o)} ${isText(o)} '
            '${has<Holder<int>>(o)} ${has<Holder<String>>(o)} ${o is G} ${has<G>(o)}',
      '${kept.whereType<A>().length} ${[kept[0]].whereType<B>().length}',
    ].join('; ').replaceAll('true', 't').replaceAll('false', 'f');

void main() {
  print('main');
  report();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${report()}');
