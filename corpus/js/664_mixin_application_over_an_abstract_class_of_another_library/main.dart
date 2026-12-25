// Applications of mixins over abstract classes of another library: without a
// constructor, with a private one, with only factories in what they implement,
// and as the target of a factory that redirects.
import 'lib.dart' as p;

mixin Here {
  int here = 5;
}

class Mixed<T> = p.Base<T> with Here;
class Twice<T> = Mixed<List<T>> with p.Tag;
class Open<T> = p.Private<T> with Here;

abstract class Marked {
  const Marked();
}

mixin Nothing {}

class Constant = Marked with Nothing;

typedef Alias<T> = Mixed<T>;
typedef Ints = Mixed<int>;

class Sub<T> extends Mixed<T> {
  final int extra;
  Sub(this.extra);
  Sub.twice(int v) : this(v * 2);
}

List<T> typed<T>(T value) => <T>[value];

void main() {
  final mixed = Mixed<int>()..values.add(1);
  print([mixed.values, mixed.secret, mixed.here]);
  print([typed(mixed) is List<p.Base<int>>, typed(mixed) is List<Mixed<int>>]);
  final twice = Twice<int>()..values.add([2]);
  print([twice.values, twice.tag, twice.here, twice.values is List<List<int>>]);
  final open = Open<String>.open('v');
  print([open.value, open.how, open.here, typed(open) is List<Open<String>>]);
  final inferred = Open.open(1.5);
  print([inferred.value, inferred is p.Private<double>, inferred is p.Private<String>]);
  final made = p.make('made');
  print([made.value, made.how, made.tag, made is p.HereMixed<String>]);
  print([p.again(7).value, p.again(8).tag, p.makePrivate('t').value]);
  print([p.Service().size, p.Service.named(9).size, p.Service() is p.Base<int>]);
  final target = p.Redirects<int>();
  print([target.item, target is p.Target<int>, target is p.Store<int>, target is p.Store<String>]);
  print([identical(const Constant(), const Constant()), const Constant() is Marked]);
  print([Alias<int>().values is List<int>, Ints().values is List<int>]);
  print([typed(Ints()) is List<Mixed<int>>, (Ints.new)() is Mixed<int>]);
  final sub = Sub<String>.twice(4)..values.add('s');
  print([sub.extra, sub.values, sub.secret, sub.here]);
}
