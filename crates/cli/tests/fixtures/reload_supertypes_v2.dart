import 'dart:async';

class X {}

class Y<T> {}

mixin M {}

class C with M implements X, Y<int> {}

class P<T> implements Y<T> {}

final kept = <Object>[];

bool isX(Object? o) => o is X;
bool isM(Object? o) => o is M;
bool isY(Object? o) => o is Y<int>;
bool isZ(Object? o) => o is Y<String>;
bool isL(Object? o) => o is Y<List<int>>;
bool has<T>(Object? o) => o is T;

String report() => [
      for (final o in kept)
        '${isX(o)} ${has<X>(o)} ${isM(o)} ${has<M>(o)} ${isY(o)} ${has<Y<int>>(o)} ${isZ(o)} ${has<Y<String>>(o)} ${isL(o)} ${has<Y<List<int>>>(o)}',
      '${kept.whereType<X>().length} ${kept.whereType<Y>().length}',
    ].join('; ').replaceAll('true', 't').replaceAll('false', 'f');

void main() {
  print('main');
  report();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v2 ${report()}');
