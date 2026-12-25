// Two constant tear-offs are the same function only with the same type
// arguments, through the same mixin application, and through a type alias only
// when it is another name of the class. In a constant, in a text that a
// compiler may fold, and at run time.
import 'dart:async';

class G<T> {
  final T v;
  G(this.v);
  G.n(this.v);
}

mixin M {}
class H<T> = G<T> with M;
class HAgain<T> = G<T> with M;
class HI<T> = H<List<T>> with M;
class B = G<int> with M;

class Plain {
  Plain([int x = 1]);
  Plain.n();
}

class First = Plain with M;
class Second = Plain with M;

class Bound<T extends num> {}

class Two<X, Y> {}

class Made<T> {
  factory Made() = Made.r;
  Made.r();
}

class Holder {
  final Object? f;
  const Holder(this.f);
}

X top<X>(X x) => x;
void none<X>() {}

class Statics {
  static X same<X>(X x) => x;
}

typedef Closed = G<int>;
typedef Same<T> = G<T>;
typedef SameAgain<T> = Same<T>;
typedef WrittenBound<T extends Object?> = G<T>;
typedef Extra<T, S> = G<T>;
typedef Narrow<T extends num> = G<T>;
typedef Lists<T> = G<List<T>>;
typedef SameBound<T extends num> = Bound<T>;
typedef NarrowBound<T extends int> = Bound<T>;
typedef Swapped<X, Y> = Two<Y, X>;
typedef InOrder<X, Y> = Two<X, Y>;
typedef Renamed = First;

// The value of a constant, instantiated by the context.
const g = G.new, h = H.new, extra = Extra.new, t = top;
const G<int> Function(int) gi = g, hi = h, ei = extra;
const int Function(int) ti = t;

// The tear-off itself, instantiated by the context.
const G<int> Function(int) gd = G.new, ed = Extra.new, nd = Narrow.new;
const G<List<int>> Function(List<int>) ld = Lists.new, gl = G.new;
const Two<int, String> Function() swapped = Swapped.new, two = Two.new;
const int Function(int) td = top;

const classes = [
  G<int>.new == G<String>.new,
  G<int>.new == G<int>.new,
  G<int>.new == G<int>.n,
  H<int>.new == H<String>.new,
  H<int>.new == H<int>.new,
  H<int>.new == G<int>.new,
  B.new == G<int>.new,
  HI<int>.new == HI<int>.new,
  HI<int>.new == HI<num>.new,
  HI<int>.new == H<List<int>>.new,
  Made<int>.new == Made<int>.new,
  Made<int>.new == Made<int>.r,
  Made<int>.new == Made<num>.new,
];
const applications = [
  First.new == Second.new,
  First.new == Plain.new,
  First.new == First.new,
  First.new != Second.new,
  First.n == Second.n,
  First.n == First.n,
  Renamed.new == First.new,
  H<int>.new == HAgain<int>.new,
  H.new == HAgain.new,
];
const generic = [
  G.new == G.new,
  G.new == G<dynamic>.new,
  G.new == H.new,
  HI.new == HI.new,
  HI.new == HI<dynamic>.new,
];
const functions = [
  top<int> == top<String>,
  top<int> == top<int>,
  top<int> == top,
  top == top,
  none<int> == none<String>,
  none<int> == none<int>,
  Statics.same<int> == Statics.same<num>,
  Statics.same<int> == Statics.same<int>,
  Statics.same<int> == top<int>,
];
const aliases = [
  Closed.new == G<int>.new,
  G.new == Same.new,
  G.new == SameAgain.new,
  G.new == WrittenBound.new,
  G.new == Extra.new,
  Extra.new == Extra.new,
  G.new == Narrow.new,
  Narrow.new == Narrow.new,
  Lists.new == Lists.new,
  Lists<int>.new == G<List<int>>.new,
  SameBound.new == Bound.new,
  NarrowBound.new == Bound.new,
  Swapped.new == Two.new,
  InOrder.new == Two.new,
  Extra<int, int>.new == Extra<int, String>.new,
  Same<int>.new == Same<String>.new,
];
const instantiated = [
  gd == G<int>.new,
  gd == ed,
  gd == nd,
  gd == H<int>.new,
  ld == gl,
  swapped == two,
  swapped == Swapped<String, int>.new,
  td == top<int>,
  td == top<String>,
];
const typeArguments = [
  G<Object>.new == G<FutureOr<Object>>.new,
  G<Object?>.new == G<dynamic>.new,
  G<void>.new == G<Object?>.new,
  G<Never?>.new == G<Null>.new,
  G<void Function<X>(X)>.new == G<void Function<Y>(Y)>.new,
  G<void Function<X>(X)>.new == G<void Function<Y extends num>(Y)>.new,
  G<({int a, List<int> b})>.new == G<({List<int> b, int a})>.new,
];
const identities = [
  identical(G<int>.new, G<String>.new),
  identical(H<int>.new, G<int>.new),
  identical(H<int>.new, H<int>.new),
  identical(top<int>, top<String>),
  identical(Holder(H<int>.new), Holder(H<String>.new)),
  identical(Holder(H<int>.new), Holder(H<int>.new)),
  identical(Holder(H<int>.new), Holder(G<int>.new)),
  identical(Holder(top<int>), Holder(td)),
  identical(Holder(G<int>.new), Holder(gd)),
];

const set = {
  G<int>.new,
  G<String>.new,
  H<int>.new,
  H<String>.new,
  B.new,
  top<int>,
  top<String>,
  none<int>,
  none<String>,
  G.new,
  Extra.new,
};
const map = {
  G<int>.new: 'G<int>',
  G<String>.new: 'G<String>',
  H<int>.new: 'H<int>',
  B.new: 'B',
  top<int>: 'top<int>',
  G.new: 'G',
  Extra.new: 'Extra',
};

String name(Object? f) => switch (f) {
      const (G<int>) => 'a type',
      == G<String>.new => 'G<String>',
      == H<int>.new => 'H<int>',
      == G<int>.new => 'G<int>',
      == Extra.new => 'Extra',
      == G.new => 'G',
      == (top<String>) => 'top<String>',
      == (top<int>) => 'top<int>',
      _ => 'none',
    };

void main() {
  print(classes);
  print(applications);
  print(generic);
  print(functions);
  print(aliases);
  print(instantiated);
  print(typeArguments);
  print(identities);

  // A text whose parts are constants.
  print('${G<int>.new == G<String>.new} ${G<int>.new == G<int>.new} '
      '${identical(G<int>.new, G<String>.new)}');
  print('${H<int>.new == H<String>.new} ${H<int>.new == H<int>.new} '
      '${H<int>.new == G<int>.new} ${B.new == G<int>.new}');
  print('${top<int> == top<String>} ${top<int> == top<int>} '
      '${top<int> == top} ${none<int> == none<String>}');
  print('${Extra.new == G.new} ${Same.new == G.new} ${Narrow.new == G.new} '
      '${gd == ed} ${First.new == Second.new} ${First.new == Plain.new}');
  print('${identical(const Holder(H<int>.new), const Holder(H<String>.new))} '
      '${identical(const Holder(H<int>.new), const Holder(H<int>.new))}');

  // A condition that a compiler may decide.
  if (none<int> == none<String>) print('the same function');
  if (First.new == Second.new) print('the same application');
  if (Narrow.new == G.new) print('the same alias');
  if (H<int>.new == H<int>.new) print('the same constructor');
  print(G<int>.new == G<String>.new ? 'same' : 'different');

  // At run time.
  final list = <Object?>[
    G<int>.new, G<String>.new, H<int>.new, H<String>.new, B.new, //
    top<int>, top<String>, G.new, Same.new, Extra.new, gd, ed, td,
    First.new, Second.new, Plain.new,
  ];
  for (final a in list) {
    print('${list.map((b) => a == b ? 1 : 0).join()} ${set.contains(a)} '
        '${map[a]} ${name(a)}');
  }
  print('${set.length} ${map.length} ${list.toSet().length}');

  // They create what they say.
  print([gi(1).runtimeType, hi(1).runtimeType, ei(1).runtimeType, ti(3)]);
  print([
    ed(1).runtimeType,
    ld([1]).runtimeType
  ]);
  print([swapped().runtimeType, two().runtimeType]);
}
