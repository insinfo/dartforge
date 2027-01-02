import 'dart:async';

class I<T> {}

mixin M<T> {}

class J<T> {}

class S<T> implements J<Set<T>> {
  bool has(Object? o) => o is T;
}

class G implements I<int> {}

class H extends G {}

class Q with M<int> {}

class R extends Q {}

class U<T> implements I<List<T>> {}

class V extends U<int> {}

class P extends S<int> {}

class W extends P {}

class X extends S<int> {}

final kept = <Object>[G(), H(), Q(), R(), V(), W(), X()];

bool i1(Object? o) => o is I<int>;
bool i2(Object? o) => o is I<String>;
bool i3(Object? o) => o is I<List<int>>;
bool i4(Object? o) => o is I<Set<int>>;
bool s1(Object? o) => o is S<int>;
bool s2(Object? o) => o is S<String>;
bool j1(Object? o) => o is J<Set<int>>;
bool j2(Object? o) => o is J<Set<String>>;
bool m1(Object? o) => o is M<int>;
bool m2(Object? o) => o is M<String>;

String report() => [
      for (final o in kept)
        [
          for (final f in [i1, i2, i3, i4, s1, s2, j1, j2, m1, m2]) f(o),
          o is S ? '${o.has(1)} ${o.has('a')}' : '-',
        ].join(' '),
    ].join('; ').replaceAll('true', 't').replaceAll('false', 'f');

void main() {
  print('main');
  report();
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 ${report()}');
