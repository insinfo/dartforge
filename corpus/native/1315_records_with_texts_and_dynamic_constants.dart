// A record written without `const` is one object too with a text that has a nullable constant
// or a literal between parentheses, and with a `dynamic` constant where the context has
// `Object?`, which takes no cast. A constant of an extension type in a text is not evaluated.
import 'dart:async';

const n = 7;
const String? maybe = null;
const int? number = 3;
const num wide = 7;
const dynamic any = 1;
const FutureOr<int> future = 1;
const generic = same;

extension type const Id(int it) {}

const Id id = Id(1);

T same<T>(T x) => x;

(Object?, int) anyObject() => (any, n);
(void, int) anyVoid() => (any, n);
({Object? x, int y}) anyNamed() => (x: any, y: n);
(FutureOr<Object?>, int) anyFuture() => (any, n);
(Object, int) castToObject() => (any, n);
(Id, int) castToId() => (any, n);
(FutureOr<int>, int) aFuture() => (future, n);
(int Function(int), int) instantiated() => (generic, n);

void main() {
  final forms = <String, Object Function()>{
    'null in a text': () => ('$maybe', n),
    'a nullable number in a text': () => ('$number', n),
    'a num in a text': () => ('$wide', n),
    'an extension type in a text': () => ('$id', n),
    'a literal between parentheses in a text': () => ('${('a')}', n),
    'a constant between parentheses in a text': () => ('${(n)}', n),
    'a literal between parentheses': () => ((1), n),
    'an instantiated constant': () => (generic<int>, n),
    'instantiated by the context': instantiated,
    'dynamic to Object?': anyObject,
    'dynamic to void': anyVoid,
    'dynamic to Object? by name': anyNamed,
    'dynamic to FutureOr<Object?>': anyFuture,
    'dynamic to Object': castToObject,
    'dynamic to an extension type': castToId,
    'a FutureOr': aFuture,
  };
  forms.forEach((name, make) {
    final one = make(), other = make();
    print('$name: ${identical(one, other)} ${one == other}');
  });
}
