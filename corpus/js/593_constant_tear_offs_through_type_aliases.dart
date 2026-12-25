// The tear-off of a constructor through a generic type alias is the one of the
// class only when the alias is a proper rename: the same parameters, in the same
// order, with bounds that are subtypes of each other. Any other alias is generic
// over its own parameters, and two of them are two constants, whatever their
// shape. With type arguments an alias is gone.
class Box<T> {
  final T value;
  Box(this.value);
  Box.named(this.value);
}

class Bounded<T extends num> {}

class Pair<A, B> {}

class Row<T extends List<dynamic>> {}

class Mapper<T extends X Function<X>(X)> {}

class Sorted<T extends Comparable<T>> {}

class Plain {}

typedef Rename<T> = Box<T>;
typedef OfObject<T extends Object?> = Box<T>;
typedef OfDynamic<T extends dynamic> = Box<T>;
typedef RenameOfRename<U> = Rename<U>;
typedef SameBound<N extends num> = Bounded<N>;

typedef Narrow<T extends num> = Box<T>;
typedef NarrowToo<T extends num> = Box<T>;
typedef NarrowAgain<T extends num> = Narrow<T>;
typedef NonNull<T extends Object> = Box<T>;
typedef Tighter<T extends int> = Bounded<T>;
typedef Swapped<A, B> = Pair<B, A>;
typedef SwappedToo<A, B> = Pair<B, A>;
typedef Twice<T> = Pair<T, T>;
typedef Extra<T, U> = Box<T>;
typedef ExtraToo<T, U> = Box<T>;
typedef Unused<T> = Plain;
typedef UnusedToo<T> = Plain;
typedef Lists<T> = Box<List<T>>;
typedef Ints = Box<int>;
typedef SameRows<T extends List<Object?>> = Row<T>;
typedef IntRows<T extends List<int>> = Row<T>;
typedef SameMapper<T extends Y Function<Y>(Y)> = Mapper<T>;
typedef SameSorted<U extends Comparable<U>> = Sorted<U>;

const constants = <Object>[
  Box.new,
  Rename.new,
  OfObject.new,
  OfDynamic.new,
  RenameOfRename.new,
  Narrow.new,
  NarrowToo.new,
  NarrowAgain.new,
  NonNull.new,
  Bounded.new,
  SameBound.new,
  Tighter.new,
  Pair.new,
  Swapped.new,
  SwappedToo.new,
  Twice.new,
  Extra.new,
  ExtraToo.new,
  Unused.new,
  UnusedToo.new,
  Plain.new,
  Lists.new,
];

/// The same ones, evaluated outside a constant.
List<Object> read() => [
      Box.new,
      Rename.new,
      OfObject.new,
      OfDynamic.new,
      RenameOfRename.new,
      Narrow.new,
      NarrowToo.new,
      NarrowAgain.new,
      NonNull.new,
      Bounded.new,
      SameBound.new,
      Tighter.new,
      Pair.new,
      Swapped.new,
      SwappedToo.new,
      Twice.new,
      Extra.new,
      ExtraToo.new,
      Unused.new,
      UnusedToo.new,
      Plain.new,
      Lists.new,
    ];

const names = {Box.new: 'Box', Narrow.new: 'Narrow', Extra.new: 'Extra'};

String same(Object? a, Object? b) => '${a == b} ${identical(a, b)}';

void main() {
  final again = read();
  for (final a in constants) {
    print(
      [
        for (final b in again)
          a == b
              ? identical(a, b)
                  ? 'T'
                  : '?'
              : 'f',
      ].join(),
    );
  }
  print([for (final f in again) names[f]]);

  print('arguments ${same(Narrow<int>.new, Box<int>.new)}');
  print('arguments ${same(NarrowToo<int>.new, Narrow<int>.new)}');
  print('arguments ${same(Ints.new, Rename<int>.new)}');
  print('arguments ${same(Extra<int, String>.new, Box<int>.new)}');
  print('arguments ${same(Extra<int, String>.new, Extra<int, bool>.new)}');
  print('arguments ${same(Swapped<int, String>.new, Pair<String, int>.new)}');
  print('arguments ${same(Twice<int>.new, Pair<int, int>.new)}');
  print('arguments ${same(Lists<int>.new, Box<List<int>>.new)}');
  print('arguments ${same(Unused<int>.new, Plain.new)}');
  final Box<int> Function(int) narrow = Narrow.new, plain = Box.new;
  print('context ${same(narrow, plain)}');
  print('named ${same(Rename.named, Box.named)} ${same(Box.named, Box.new)}');
  print('named ${same(Narrow.named, Box.named)}');

  // `dynamic` inside a bound is a top type, not any type.
  print('bounds ${same(SameRows.new, Row.new)} ${same(IntRows.new, Row.new)}');
  print('bounds ${same(IntRows.new, IntRows.new)}');
  print('bounds ${same(SameMapper.new, Mapper.new)}');
  print('bounds ${same(SameSorted.new, Sorted.new)}');

  final Object Function() swapped = SwappedToo<int, String>.new;
  print(swapped() is Pair<String, int>);
  print(narrow(1).value);
}
