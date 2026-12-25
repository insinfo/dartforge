// A constant tear-off of a constructor of a generic class, without type
// arguments and called dynamically, creates an object with
// `dynamic` as type arguments, the same as one that is not a constant.
class G<T> {
  final T v;
  G(this.v);
  G.named(this.v);
  factory G.made(T v) => G<T>(v);
  factory G.sent(T v) = G<T>.named;
  @override
  String toString() => 'G<$T>';
}

mixin M {}

class A<T> = G<T> with M;

typedef Swapped<X, Y> = G<Y>;
typedef Plain<X> = G<X>;

const Function g = G.new;
const Function named = G.named;
const Function made = G.made;
const Function sent = G.sent;
const Function a = A.new;
const Function aNamed = A.named;
const Function swapped = Swapped.new;
const Function plain = Plain.new;
const Object raw = G.new;
const dynamic loose = G.new;
const list = <Function>[G.new, A.named];
const map = <String, Function>{'g': G.new, 'made': G.made};
const record = (G.new, f: G.named);

Object? own([Function f = G.new]) => Function.apply(f, [3]);
Object? called({Function f = G.named}) => f(3);

class B {
  final Function f;
  const B([this.f = G.new]);
}

class S extends B {
  const S([super.f]);
}

void main() {
  for (final f in [g, named, made, sent, a, aNamed, swapped, plain]) {
    print('${f(3)} ${Function.apply(f, [3])}');
  }
  print((raw as Function)(3));
  print(loose(3));
  print([for (final f in list) f(3)]);
  print([for (final f in map.values) f(3)]);
  print(record.$1('x'));
  print(record.f(3));
  print('${own()} ${own(G.named)} ${called()} ${called(f: G.new)}');
  print('${const B().f(3)} ${const S().f(3)} ${const S(G.made).f(3)}');
  print(g<int>(3));
  print(Function.apply(g, ['x']));
  print(g is G<T> Function<T>(T));
  print(g is G<int> Function(int));
  print(identical(g, G.new));
}
