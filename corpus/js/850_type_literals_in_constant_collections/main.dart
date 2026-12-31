// Type literals with arguments are distinct keys of a constant collection when
// their arguments are, with or without an import prefix, a type alias or an
// extension type.
import 'dart:async';

import 'shapes.dart' as shapes;

class Box<T> {
  const Box();
}

class Holder<T> {
  final Type type;
  final Map<Type, String> names;
  const Holder()
      : type = Box<T>,
        names = const {Box<int>: 'box', Box<String>: 'text'};
}

typedef Boxes<T> = List<Box<T>>;
typedef Handler<T> = void Function(T value);

extension type Numbers<T extends num>(List<T> value) {}

const Map<Type, String> names = {
  List<int>: 'integers',
  List<String>: 'texts',
  List<List<int>>: 'nested',
  List: 'raw',
  Map<int, String>: 'map',
  Map<String, int>: 'turned',
  FutureOr<int>: 'union',
  FutureOr<String>: 'other union',
  Boxes<int>: 'boxes',
  Boxes<num>: 'more boxes',
  Handler<int>: 'handler',
  Handler<String>: 'text handler',
};

const Set<Type> prefixed = {
  shapes.Pair<int, String>,
  shapes.Pair<String, int>,
  shapes.Pair,
  shapes.Same<int>,
  shapes.Same<String>,
  Box<shapes.Pair<int, int>>,
};

const Map<Type, int> representations = {
  Numbers: 1,
  Numbers<int>: 2,
  shapes.Items: 3,
  shapes.Items<String>: 4,
};

const bool same = identical(Box<int>, Box<int>);
const bool other = identical(Box<int>, Box<String>);
const String chosen = Box<int> == (Box<String>) ? 'same' : 'different';

Type type<T>() => T;

void main() {
  print(names.length);
  for (final t in [
    type<List<int>>(),
    type<List<String>>(),
    type<List<List<int>>>(),
    type<List<dynamic>>(),
    type<Map<int, String>>(),
    type<Map<String, int>>(),
    type<List<Box<int>>>(),
    type<List<Box<num>>>(),
    type<void Function(int)>(),
    type<void Function(String)>(),
    type<Set<int>>(),
  ]) {
    print('$t ${names[t]}');
  }
  print(prefixed);
  print(prefixed.contains(type<shapes.Pair<int, int>>()));
  print(prefixed.contains(type<shapes.Pair<num, num>>()));
  print(representations.length);
  print('$same $other $chosen');

  const a = Holder<int>();
  const b = Holder<String>();
  print('${a.type} ${b.type} ${identical(a, b)}');
  print('${a.names[a.type]} ${b.names[b.type]}');
}
