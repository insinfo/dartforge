// A constant tear-off of a constructor of a generic class (`const q =
// P<int>.new`) creates an object with the type arguments of the tear-off, the
// same as one that is not a constant.
class P<T> {
  final T value;
  P(this.value, [String text = 'd']) {
    print('$runtimeType $value $text of $T');
  }
  P.named(this.value, {List<T>? more}) {
    print('named $runtimeType $value $more');
  }
  factory P.made(T value) {
    print('made of $T');
    return P<T>(value, 'made');
  }
  factory P.other(T value) = Q<T>;
}

class Q<T> extends P<T> {
  Q(super.value) : super.named(more: [value]);
}

class Two<A, B extends num> {
  Two(A a, B b) {
    print('$runtimeType ${a is B}');
  }
}

typedef Bounded<T extends num> = P<T>;
typedef Lists<T> = P<List<T>>;
typedef Ints = P<int>;
typedef Swapped<X extends num, Y> = Two<Y, X>;

const Function unnamed = P<int>.new;
const named = P<String>.named;
const made = P<double>.made;
const other = P<bool>.other;
const open = P.new;
const P<int> Function(int) context = P.new;
const List<Function> all = [
  P<int>.new,
  P<num>.named,
  P<int?>.made,
  P<Object>.other,
  Bounded<int>.new,
  Lists<int>.new,
  Ints.new,
];
const byTear = {P<int>.new: 'int', P<String>.new: 'String', P.new: 'open'};

// Constant sets and records, and an annotation.
const Set<Function> aSet = {P<int>.new, P<String>.new, Bounded<num>.new};
const (Function, {Function named, P<T> Function<T>(T) open}) aRecord =
    (P<int>.new, named: P<String>.named, open: P.new);
const (P<int> Function(int), List<Object>) nested = (
  P.new,
  [
    P<bool>.new,
    {P<double>.named},
  ],
);

class Note {
  final Function make;
  const Note(this.make);
}

@Note(P<int>.new)
@Holder<int>(P<String>.new)
class Noted<@Note(P.new) T> {
  @Note(Bounded<int>.new)
  final int field = 1;
  @Holder<num>.standard(P<num>.new)
  String method(@Note(P<int>.named) int a) => 'method $a';
}

/// Calls `make` with a type argument that comes from the context.
R build<A, R>(R Function(A) make, A value) => make(value);
P<X> open2<X>(P<Y> Function<Y>(Y) make, X value) => make(value);

class Holder<T> {
  final Function make;
  const Holder(this.make);
  const Holder.standard([this.make = P<int>.new]);
  static const Function fixed = Two<String, int>.new;
  static const swapped = Swapped.new;
}

T first<T>(T value, [Function make = P<int>.named]) {
  const inside = P<int>.new;
  inside(3);
  make(4);
  return value;
}

void main() {
  unnamed(1);
  named('s', more: ['t']);
  made(1.5);
  other(true);
  open<bool>(true);
  open('inferred');
  context(2);
  for (final f in all) {
    if (!identical(f, all[5])) f(5);
  }
  all[5]([6]);
  first<String>('x');
  const Holder<String>(P<String>.new).make('held');
  const Holder<String>.standard().make(7);
  Holder.fixed('a', 8);
  Holder.swapped<int, String>('b', 9);
  final int zero = byTear.length - 3;
  final plain = P<int>.new;
  print(identical(unnamed, P<int>.new));
  print(unnamed == plain);
  print(identical(unnamed, all[0]));
  print(identical(unnamed, all[6]));
  print(identical(open, P.new));
  print(unnamed == named);
  print('${byTear[P<int>.new]} ${byTear[P<String>.new]} ${byTear[P.new]}');
  print('${byTear[plain]} ${byTear[P<bool>.new]} $zero');
  print(unnamed is P<int> Function(int));
  print(unnamed is P<String> Function(String));
  print(open is P<T> Function<T>(T));

  for (final f in aSet) {
    f(f == P<String>.new ? 'set' : 10);
  }
  print(aSet.length);
  print(aSet.contains(P<int>.new));
  print(aSet.contains(P<Object>.new));
  (aRecord.$1)(11);
  (aRecord.named)('record');
  (aRecord.open)(12.5);
  (aRecord.open)<Object>('object');
  (nested.$1)(13);
  (nested.$2[0] as Function)(false);
  ((nested.$2[1] as Set).single as Function)(14.5);
  print(aRecord == (P<int>.new, named: P<String>.named, open: P.new));
  print(Noted<int>().method(Noted<int>().field));
  print(const Note(P<int>.new) == const Note(P<int>.new));
  print(identical(const Note(P<int>.new), const Note(P<num>.new)));

  print(identical(P<int>.new, P<int>.new));
  print(identical(P<int>.new, P<num>.new));
  print(P<int>.new == P<num>.new);
  print(identical(P<int>.named, P<int>.named));
  print(identical(P<int>.new, P<int>.named));
  print(identical(P.new, P<int>.new));
  print(identical(Ints.new, P<int>.new));
  print(identical(Bounded<int>.new, P<int>.new));

  build(P<int>.new, 15);
  build<String, P<String>>(open, 'built');
  build(byTearKey(1), 'key');
  open2(P.new, 17);
  open2(open, 'open2');
  open2<num>(P.new, 18);
  const viaConst = build<int, P<int>>;
  viaConst(P.new, 19);
}

P<String> Function(String) byTearKey(int i) =>
    byTear.keys.elementAt(i) as P<String> Function(String);
