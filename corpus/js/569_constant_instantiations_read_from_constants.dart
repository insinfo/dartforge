// An instantiation of a constant generic function is a constant whatever way
// the function is read: the tear-off itself or a constant that holds it. Those
// with the same type arguments are one object. An instantiation of the value of
// a `final` variable, of a field or of a local function is only equal.
class Box<T> {
  final T value;
  Box(this.value);
  static X same<X>(X x) => x;
  static const create = Box.new;
}

X top<X>(X x) => x;
Map<K, V> pair<K, V>(K k, V v) => {k: v};

const box = Box.new;
const copy = top;
const again = copy;
const inClass = Box.same;

const Box<int> Function(int) boxOfInt = box;
const int Function(int) onInt = copy, onIntToo = top;
const String Function(String) onString = copy;
const list = <int Function(int)>[copy, top, again];
const Map<int, String> Function(int, String) pairOfInt = pair;
const byFunction = {onInt: 'top<int>', boxOfInt: 'Box<int>.new'};
const some = {onInt};

class Holder {
  final X Function<X>(X) function;
  const Holder(this.function);
}

const holder = Holder(copy);

final notConstant = top;

int Function(int) standard([int Function(int) f = copy]) => f;

Iterable<int Function(int)> twice() sync* {
  const local = top;
  yield local;
  yield local;
}

Future<int Function(int)> later() async {
  const local = top;
  await null;
  final int Function(int) result = local;
  return result;
}

String same(Object? a, Object? b) =>
    '${a == b} ${identical(a, b)} ${a.hashCode == b.hashCode}';

void main() async {
  const local = top;
  final Box<int> Function(int) a = box, b = box, c = Box.create, d = Box.new;
  print('constructor ${same(a, b)} ${same(a, c)} ${same(a, d)}');
  print('constructor ${same(a, boxOfInt)} ${same(a, Box<int>.new)}');
  print('constructor ${same(a, Box<num>.new)} ${same(a, box<int>)}');

  final int Function(int) e = copy, f = top, g = local, h = again;
  print('function ${same(e, f)} ${same(e, g)} ${same(e, h)}');
  print('function ${same(onInt, onIntToo)} ${same(onInt, e)}');
  print('function ${same(onInt, onString)} ${same(onString, top<String>)}');
  print('function ${same(copy<int>, onInt)} ${same(local<int>, top<int>)}');
  print('in parentheses ${same((copy)<int>, onInt)}');

  final int Function(int) i = inClass, j = Box.same;
  print('static ${same(i, j)} ${same(i, Box.same<int>)} ${same(i, onInt)}');

  print('list ${same(list[0], list[1])} ${same(list[2], onInt)}');
  print('default ${same(standard(), onInt)}');
  final Map<int, String> Function(int, String) k = pair;
  print('two ${same(pairOfInt, k)} ${same(pairOfInt, pair<int, String>)}');
  print('two ${same(pairOfInt, pair<String, int>)}');

  final int Function(int) l = notConstant, m = notConstant;
  print('final ${l == m} ${identical(l, m)} ${l == onInt}');
  final int Function(int) n = holder.function, o = holder.function;
  print('field ${n == o} ${identical(n, o)} ${n == onInt}');
  X inside<X>(X x) => x;
  final int Function(int) p = inside, q = inside;
  print('local function ${p == q} ${identical(p, q)}');

  print('key ${byFunction[e]} ${byFunction[a]} ${byFunction[onString]}');
  print('key ${byFunction[Box<int>.new]} ${some.contains(top<int>)}');
  print('key ${some.contains(top<num>)}');
  final [first, second] = twice().toList();
  print('generator ${same(first, second)} ${same(first, onInt)}');
  print('async ${same(await later(), onInt)}');
  print('SDK ${same(Future<int>.value, Future<int>.value)}');
  print('SDK ${same(Future.wait<int>, Future.wait<int>)}');
  print('SDK ${same(List<int>.filled, List<int>.filled)}');

  print('${e(1)} ${a(2).value} ${a(2).runtimeType == Box<int>}');
  print('${pairOfInt(1, 'x')} ${onString('y')} ${list[2](3)}');
}
