// The constant tear-off of a constructor or of a generic function is one object
// for the whole program: written in two libraries it is the same constant, and
// so is a constant that holds it, a key of a constant map or the value of a case.
import 'first.dart' as first;
import 'later.dart' deferred as later;
import 'shapes.dart';

const mine = <Object>[
  Box.new,
  Box.named,
  Box.made,
  Box<int>.new,
  Box<int>.named,
  Box<int>.made,
  Plain.new,
  Plain.named,
  Mixed.new,
  Mixed.named,
  MixedBox.new,
  MixedBox<int>.new,
  NumberBox.new,
  NumberBox<int>.new,
  Renamed.new,
  IntBox.new,
  top,
  top<int>,
  plain,
  Box.same,
  Box.same<int>,
];

const myHolders = [
  Holder(Box.new),
  Holder(Box<int>.new),
  Holder(Mixed.new),
  Holder(MixedBox.new),
  Holder(NumberBox.new),
  Holder(top<int>),
];
const myList = [Mixed.new];
const mySet = {Mixed.new, Box.new};
const myMap = {Mixed.new: Box<int>.new};
const myRecord = (Mixed.new, box: Box<int>.new);

String compare(
  List<Object?> a,
  List<Object?> b,
  bool Function(Object?, Object?) same,
) =>
    [for (var i = 0; i < a.length; i++) same(a[i], b[i]) ? 'T' : 'f'].join();

String which(Object? f) {
  switch (f) {
    case const (Box.new):
      return 'Box.new';
    case const (Box<int>.new):
      return 'Box<int>.new';
    case const (Mixed.new):
      return 'Mixed.new';
    case const (MixedBox.new):
      return 'MixedBox.new';
    case const (NumberBox.new):
      return 'NumberBox.new';
    case const (top<int>):
      return 'top<int>';
    case const (Box.same<int>):
      return 'same<int>';
    case Holder(held: const (Mixed.new)):
      return 'holder of Mixed.new';
  }
  return 'another';
}

const byTearOff = {
  Box.new: 'Box.new',
  Box<int>.named: 'Box<int>.named',
  Mixed.new: 'Mixed.new',
  MixedBox<int>.new: 'MixedBox<int>.new',
  NumberBox.new: 'NumberBox.new',
  top<int>: 'top<int>',
  Holder(Mixed.new): 'a holder',
  (Mixed.new, box: Box<int>.new): 'a record',
};
const some = {Box.new, Mixed.new, top<int>};

void main() async {
  bool equal(Object? a, Object? b) => a == b;
  bool sameHash(Object? a, Object? b) => a.hashCode == b.hashCode;
  for (final other in [first.tearOffs, first.read()]) {
    print(compare(other, mine, equal));
    print(compare(other, mine, identical));
    print(compare(other, mine, sameHash));
  }

  // Each one is itself and nothing else, but for the renamed ones.
  for (final a in mine) {
    print([for (final b in first.tearOffs) identical(a, b) ? 'T' : 'f'].join());
  }

  print(compare(first.holders, myHolders, identical));
  print(identical(first.list, myList));
  print(identical(first.set, mySet));
  print(identical(first.map, myMap));
  print(first.record == myRecord);

  for (final f in [...first.tearOffs, ...first.holders]) {
    print('${which(f)} ${byTearOff[f]} ${some.contains(f)}');
  }
  print(byTearOff[first.record]);
  print(first.map[Mixed.new] == Box<int>.new);

  await later.loadLibrary();
  print(
    compare(
      [later.box, later.mixed, later.number, later.ints, later.top],
      [Box.new, Mixed.new, NumberBox.new, Box<int>.new, top<int>],
      identical,
    ),
  );
  print(identical(later.holder, myHolders[2]));
  print(identical(later.names, later.namesAgain()));
  print(identical(later.names, MixedBox<String>.new));
  print(some.contains(later.top));
  print([for (final f in mine) later.which(f)].join(', '));

  // And they still work.
  print((first.tearOffs[3] as Box<int> Function(int))(1).value);
  print((first.tearOffs[11] as MixedBox<int> Function(int))(2).value);
  print((later.ints as Function)(3).runtimeType == Box<int>);
  print((first.tearOffs[17] as int Function(int))(4));
}
