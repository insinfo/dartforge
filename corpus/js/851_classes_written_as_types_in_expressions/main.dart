// prod-follows-dart2js: the class of a list is `JSArray`, another type than `List`.
// A class written as an expression is the type that the same text denotes in an
// annotation: a `FutureOr` is a union with its normal form, and an extension
// type is its representation.
import 'dart:async';
import 'dart:async' as async;

import 'shapes.dart' as shapes;

extension type Id(int value) {}

extension type Numbers<T extends num>(List<T> value) {}

extension type UserId(Id id) implements Id {}

extension type Later<T>(FutureOr<T> value) {}

extension type Maybe<T>(T? value) {}

typedef Either<T> = FutureOr<T>;
typedef Ids = Numbers<int>;

class Box<T> {
  Type get union => FutureOr<T>;
  Type get prefixed => async.FutureOr<T>;
  Type get items => shapes.Items<T>;
  Type get later => Later<T>;
  Type get maybe => Maybe<T>;
}

Type type<T>() => T;

const Type union = FutureOr<int>;
const List<Type> constants = [
  Id,
  UserId,
  Numbers,
  Numbers<int>,
  Ids,
  shapes.Meters,
  shapes.Items,
  shapes.Items<String>,
  FutureOr,
  FutureOr<void>,
  async.FutureOr<Never>,
  Null,
];
const Map<Type, String> names = {
  FutureOr<int>: 'union',
  Id: 'representation',
  shapes.Items<int>: 'list',
};

void literals<B>() {
  print('$B: ${FutureOr<B>} ${async.FutureOr<B>} ${Either<B>}');
  print(FutureOr<B> == type<FutureOr<B>>());
  print(async.FutureOr<B> == type<FutureOr<B>>());
  print((FutureOr<B>).hashCode == type<FutureOr<B>>().hashCode);
  print('${shapes.Items<B>} ${shapes.Items<B> == type<List<B>>()}');
  print('${Later<B>} ${Later<B> == type<FutureOr<B>>()}');
  final box = Box<B>();
  print('${box.union} ${box.prefixed} ${box.items} ${box.later} ${box.maybe}');
}

String describe(Type t) => switch (t) {
      const (FutureOr<int>) => 'a union',
      const (Id) => 'a number',
      const (Numbers) => 'numbers',
      const (shapes.Items<String>) => 'texts',
      const (Null) => 'null',
      _ => 'another',
    };

/// The type kept in a variable, as a key of an ordinary map and against the
/// type of an object.
void kept<T>(Object? value) {
  final Type union = FutureOr<T>;
  final Object written = shapes.Items<T>;
  final byType = <Type, String>{};
  byType[FutureOr<T>] = 'union';
  byType[shapes.Items<T>] = 'list';
  byType[Later<T>] = 'later';
  byType[List<T>] = 'real list';
  print('${byType.length} ${byType[union]} ${byType[written]}');
  print('${byType[type<FutureOr<T>>()]} ${byType.containsKey(List<T>)}');
  print('${byType.remove(FutureOr<T>)} ${byType.length}');
  print('${union is Type} ${written as Type == List<T>}');
  print('${value is FutureOr<T>} ${value is Later<T>} ${value is List<T>}');
  print('${value.runtimeType == FutureOr<T>} ${value.runtimeType == T}');
  print('${value.runtimeType == union} ${{union, T, List<T>}.length}');
}

/// The value taken as the union and as the representation.
void taken<T>(Object? value) {
  try {
    final union = value as FutureOr<T>;
    print('as a union: $union');
  } on TypeError {
    print('not a union');
  }
  try {
    final items = value as shapes.Items<T>;
    print('as a list: ${items.value.length}');
  } on TypeError {
    print('not a list');
  }
}

Type choose(bool first) => first ? FutureOr<Id> : shapes.Items<Id>;

void main() {
  literals<int>();
  literals<Object>();
  literals<void>();
  literals<dynamic>();
  literals<Never>();
  literals<Null>();

  print(constants);
  print(union == type<FutureOr<int>>());
  print({FutureOr<int>: 1}[type<FutureOr<int>>()]);
  print(
      '${names[type<FutureOr<int>>()]} ${names[int]} ${names[type<List<int>>()]}');
  print('${names[type<Id>()]} ${names[type<shapes.Items<int>>()]}');
  print({Id, UserId, int, shapes.Meters}.length);
  print('${Id == int} ${UserId == int} ${Numbers == type<List<num>>()}');
  print('${shapes.Plain<int>} ${shapes.Plain} ${Null == type<Null>()}');
  for (final t in [
    type<FutureOr<int>>(),
    int,
    List<num>,
    type<List<String>>(),
    Null,
    double,
  ]) {
    print(describe(t));
  }

  kept<int>(1);
  kept<Object>(Object());
  kept<Null>(null);
  kept<String>(<String>[]);
  kept<Id>(Id(3));
  kept<List<int>>(<int>[1]);
  print('${1.runtimeType == Id} ${<int>[].runtimeType == shapes.Items<Id>}');
  taken<int>(1);
  taken<int>('text');
  taken<int>(<int>[1, 2]);
  taken<Id>(<int>[1]);
  taken<Object>(<int>[]);
  taken<Null>(null);
  print('${choose(true)} ${choose(false)}');
  print(choose(true) == type<FutureOr<int>>());
}
