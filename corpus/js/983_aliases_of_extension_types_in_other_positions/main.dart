// Aliases of extension types in the other positions that name a type: constants, annotations,
// default values, constructor tear-offs, type tests, casts, patterns, aliases of aliases, and
// declarations that arrive through an exporting library, an import prefix or a deferred import.
import 'exported.dart';
import 'exported.dart' as all;
import 'late_part.dart' deferred as late_part;

typedef Here = There;
typedef There = Local;
typedef Unused = OnlyTested;
typedef InPattern = Matched;
typedef Marked = Mark;
typedef Maker<X> = Made<X>;

extension type const Local(int value) {
  const Local.next(int value) : this(value + 1);
}

extension type OnlyTested(String text) {
  int get size => text.length;
}

extension type Matched(int value) {
  int get doubled => value * 2;
}

extension type const Mark(String text) {
  static const Mark a = Mark('a');
}

extension type Made<T>(T value) {
  Made.named(this.value);
  Type get type => T;
}

@Marked('note')
int withDefault([Here here = const Here.next(4)]) => here.value;

const Here constant = Here(1);
const list = <Object?>[Here.next(1), all.Far.twice(3), Marked.a];
const Here Function(int) constantTear = Here.next;

Future<void> main() async {
  print(constant.value);
  print(list);
  print(constantTear(9).value);
  print(withDefault());

  final Object? text = 'abc';
  if (text is Unused) print(text.size);
  print((text as Unused).size);
  print(text is Here);
  try {
    print(text as Here);
  } on TypeError {
    print('TypeError');
  }

  switch (3 as Object?) {
    case InPattern(:final doubled):
      print(doubled);
  }

  print(Far.twice(2).value);
  print((Far.zero + Distance(5)).value);
  Far.lastValue = 8;
  print(all.Distance.last.value);
  all.Far.last += const Far(1);
  print(Far.last.value);

  print(Texts.of(['x']).items);
  print(Boxes<int>.of([1]).type);
  print(all.Boxes<int>.new([
    [2]
  ]).items);
  final pair = all.Texts.pair;
  print(pair<num>(1, 2).type);
  final Texts Function(List<String>) of = Texts.of;
  print(of(['y']).type);

  final check = Checks.new;
  print(check('tear-off').value);
  print(['m', 'n'].map(all.Checks.new).toList());

  print(Maker<int>.named(1).type);
  final Maker<String> Function(String) make = Maker.new;
  print(make('z').type);
  final named = Maker.named;
  print(named<bool>(true).type);

  print(Levels.parse('high').index);
  print(all.Levels.values.length);
  all.Counters.count++;
  print(Counters.count);

  await late_part.loadLibrary();
  print(late_part.LateAlias.negated(4).value);
  print(late_part.LateAlias.name());
}
