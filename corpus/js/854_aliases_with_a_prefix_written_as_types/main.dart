// An alias with type arguments written as an expression is the aliased type,
// with an import prefix as without one.
import 'shapes.dart';
import 'shapes.dart' as p;

Type type<T>() => T;

void literals<T>() {
  print('${p.Same<T>} ${p.Same<T> == type<Pair<T, T>>()} ${p.Same<T> == Same<T>}');
  print('${p.Turned<T, int>} ${p.Turned<T, int> == type<Pair<int, T>>()}');
  print('${p.Call<T>} ${p.Call<T> == type<T Function(T)>()}');
  print('${p.Record<T>} ${p.Record<T> == Record<T>}');
  print('${p.Wrapped<T>} ${p.Wrapped<T> == type<List<T>>()}');
  print('${Wrapped<T>} ${p.Wrapped<List<T>> == Wrapped<List<T>>}');
}

String describe(Type t) => switch (t) {
      const (p.Same<int>) => 'the same',
      const (p.Turned<int, String>) => 'turned',
      const (p.Call<int>) => 'a function',
      _ => 'another',
    };

void main() {
  literals<int>();
  literals<String>();
  literals<Object?>();
  literals<Never>();

  print('${p.Same} ${p.Call} ${p.Wrapped}');
  final Type kept = p.Same<int>;
  final names = <Type, String>{kept: 'pair', p.Call<int>: 'call'};
  print('${names[type<Pair<int, int>>()]} ${names[type<int Function(int)>()]}');
  print([p.Same<int>, p.Same<String>, p.Pair<int, int>].toSet().length);
  print(describe(type<Pair<int, int>>()));
  print(describe(type<Pair<String, int>>()));
  print(describe(type<int Function(int)>()));
  print(describe(type<Pair<int, String>>()));

  // The other uses of the same text, which are no type literals.
  final make = p.Same<int>.new;
  final named = p.Same<String>.named;
  print('${make(1).runtimeType == p.Same<int>} ${named('x').first}');
  print(p.Same<int>(3).runtimeType == kept);
  print(p.Turned<int, String>.named('y').first);
  final same = p.same<int>;
  print('${same(4)} ${same.runtimeType == p.Call<int>}');
}
