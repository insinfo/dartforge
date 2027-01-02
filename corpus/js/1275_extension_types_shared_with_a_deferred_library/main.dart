// The object of an extension type is in the file of a deferred library that
// constructs it, even when the program uses its members before loading that
// library: the production JavaScript read it too soon.
import 'types.dart';
import 'first.dart' deferred as first;
import 'second.dart' deferred as second;

int run(int Function() f) => f();
int apply(int Function(int) f) => f(3);

int member<X extends Named>(X x) => x.twice;

const constant = TornConstant.new;

void constructors() {
  final make = Torn.new;
  print('${make(1)} ${[2, 3].map(Torn.new).toList()}');
  TornGeneric<int> Function(int) generic = TornGeneric.new;
  print('${generic(4)} ${TornGeneric<String>.new('five')}');
  print('${TornNamed.of(6)} ${[7].map(TornNamed.of).first}');
  print('${constant(8)} ${[9].map(Alias.new).first}');
  print('${Source.target(10)} ${Shape.of(Square()).sides} ${Called(11)} '
      '${Level.highest}');
}

Future<void> main() async {
  final named = Named(1);
  print('${named()} ${named.twice} ${named.plus(2)} ${named + 3} ${named[4]}');
  named.told = 5;
  int Function() converted = named;
  print('${converted()} ${run(Named(2))} ${member(Named(3))}');
  print((4 as Cast).text);
  print(([5] as Bound<int>).first);
  constructors();
  await first.loadLibrary();
  print('${first.number()} ${first.cast()} ${first.bound()}');
  // The value of a deferred member, converted and called by this file.
  int Function() made = first.made();
  print('${made()} ${run(first.made())} ${first.made()()}');
  int Function(int) callable = first.callable();
  print('${callable(2)} ${apply(first.callable())} ${first.callable()(3)}');
  int Function(int) getter = first.getter;
  print('${getter(2)} ${apply(first.getter)} ${first.getter(3)}');
  print('${apply(first.field)} ${first.field(4)}');
  await second.loadLibrary();
  print('${second.callable()} ${second.number()}');
  print(second.constructors());
}
