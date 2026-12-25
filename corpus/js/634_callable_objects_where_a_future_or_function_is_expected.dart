// The `call` of an object is torn off also where the context is the `FutureOr`
// of a function type or of `Function`.
import 'dart:async';

X top<X>(X x) => x;

typedef OnInt = int Function(int);

class Callable {
  int call(int x) => x + 1;
}

class Generic {
  X call<X>(X x) => x;
}

FutureOr<OnInt> returned(Callable c) => c;
FutureOr<OnInt> inBlock(Callable c) {
  return (c);
}

FutureOr<Function> function(Callable c) => c;
FutureOr<OnInt?> nullable(Callable c) => c;
FutureOr<OnInt> ofBound<T extends Callable>(T c) => c;
FutureOr<OnInt> conditional(bool b, Callable c, Callable d) => b ? c : d;
FutureOr<OnInt> generator(Callable c) => [c].map((c) => c.call).first;
FutureOr<Object> unchanged(Callable c) => c;
Future<FutureOr<OnInt>> asyncOfFutureOr(Callable c) async => c;
Future<OnInt> inAsync(Callable c) async => c;
Future<OnInt> genericInAsync(Generic c) async => c;
Future<OnInt> inFutureValue(Callable c) => Future.value(c);
Future<OnInt> then(Callable c) => Future.value(1).then<OnInt>((_) => c);
Object argument(FutureOr<OnInt> f) => f;

class Holder {
  FutureOr<OnInt> field;
  Holder(Callable c) : field = c;
}

void show(String name, Object? f) =>
    print('$name ${f is OnInt} ${f is Callable} ${f is Generic}');

void main() async {
  final c = Callable();
  show('returned', returned(c));
  show('in a block', inBlock(c));
  show('Function', function(c));
  show('nullable', nullable(c));
  show('of bound', ofBound(c));
  show('conditional', conditional(true, c, Callable()));
  show('generator', generator(c));
  show('unchanged', unchanged(c));
  show('async of FutureOr', await asyncOfFutureOr(c));
  show('async', await inAsync(c));
  show('generic in async', await genericInAsync(Generic()));
  show('Future.value', await inFutureValue(c));
  show('then', await then(c));
  show('argument', argument(c));
  FutureOr<OnInt> local = c;
  show('local', local);
  local = Callable();
  show('assigned', local);
  final List<FutureOr<OnInt>> list = [c];
  show('list', list.single);
  final holder = Holder(c);
  show('field', holder.field);
  holder.field = Callable();
  show('field assigned', holder.field);
  print((await returned(c))(1));
}
