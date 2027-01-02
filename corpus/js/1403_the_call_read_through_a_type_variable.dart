// `f.call` read with `f` of a type variable bounded by a function type or by `Function` has
// the type of `f`: a generic argument of what it gives is instantiated for its parameter, a
// list of it is a list of that type, and the result has the type of the function. FE169.
T id<T>(T x) => x;
int one(int x) => x + 1;
typedef Take = int Function(int Function(int));
typedef Pick = R Function<R>(R Function(int));
int take(int Function(int) f) => f(42);
R pick<R>(R Function(int) f) => f(7);
void t(String n, Object? Function() f) {
  try {
    print('$n ${f()}');
  } catch (e) {
    print('$n: $e');
  }
}

Object? a<S extends Take>(S f) {
  final g = f.call;
  return g(id);
}

Object? b<S extends Take?>(S f) {
  if (f == null) return 0;
  final g = f.call;
  return g(id);
}

Object? c<S extends Object?>(S f) {
  if (f is! Take) return 0;
  final g = f.call;
  return g(id);
}

Object? d<S extends Take, U extends S>(U f) {
  final g = f.call;
  return g(id);
}

Object? e<S extends Take?>(S f) {
  final g = f?.call;
  return g == null ? null : g(id);
}

Object? f1<S extends Take?>(S f) {
  final g = f!.call;
  return g(id);
}

Object? h<S extends Take>(S f) => (f.call)(id);
Object? i<S extends Take>(S f) => [f.call].first(id);
Object? j<S extends Take>(S f) {
  S h() => f.call;
  return h()(id);
}

Object? k<S extends Take>(S f) {
  final g = f.call.call.call;
  return g(id);
}

Object? k2<S extends Take>(S f) => [f.call.call(id), f.call.call.call(id)];
Object? l<S extends Take>(S f) {
  final g = f.call;
  return [g is Take, g == f, g.hashCode == f.hashCode];
}

List<X> listOf<X>(X x) => <X>[x];
Object? m<S extends Take>(S f) {
  final l = listOf(f.call);
  return [l is List<Take>, l is List<S>, l.runtimeType == listOf<S>(f).runtimeType];
}

Object? n<S extends Take>(S f) {
  final l = [f.call];
  return l is List<S>;
}

Object? o<S extends Take>(S f) {
  var (g, :h) = (f.call, h: f.call);
  return g(id) + h(id);
}

Object? p<S extends Take>(S f) {
  late final g = f.call;
  return g(id);
}

class Hold<S extends Take> {
  Hold(this.f);
  final S f;
  late final g = f.call;
  int run() => g(id);
  int direct() {
    final h = this.f.call;
    return h(id);
  }
}

extension type X<S extends Take>(S f) {
  int run() {
    final g = f.call;
    return g(id);
  }
}

extension E<S extends Take> on S {
  int run() {
    final g = this.call;
    return g(id);
  }
}

void variables() {
  t('a', () => a<Take>(take));
  t('b', () => b<Take?>(take));
  t('c', () => c<Object?>(take));
  t('d', () => d<Take, Take>(take));
  t('e', () => [e<Take?>(take), e<Take?>(null)]);
  t('f', () => f1<Take?>(take));
  t('h', () => h<Take>(take));
  t('i', () => i<Take>(take));
  t('j', () => j<Take>(take));
  t('k', () => k<Take>(take));
  t('k2', () => k2<Take>(take));
  t('l', () => l<Take>(take));
  t('m', () => m<Take>(take));
  t('n', () => n<Take>(take));
  t('o', () => o<Take>(take));
  t('p', () => p<Take>(take));
  t('hold', () => [Hold<Take>(take).run(), Hold<Take>(take).direct()]);
  t('x', () => X<Take>(take).run());
  t('e2', () => E<Take>(take).run());
}

Object? funA<S extends Function>(S f) {
  final g = f.call;
  return g(one);
}

Object? funB<S extends Function?>(S f) {
  if (f == null) return 0;
  final g = f.call;
  return g(one);
}

Object? funC<S extends Function>(S f) => (f.call)(one);
Object? funD<S extends Function>(S f) {
  final l = [f.call];
  return [l is List<S>, l.first(one), l is List<Function>];
}

Object? funE<S extends Function>(S f) => Function.apply(f.call, [one]);

extension on Object {
  String call(Object? x) => 'extension';
}

Object? funF<S extends Function>(S f) {
  final g = f.call;
  return [g(one), g.call(one), (f.call)(one)];
}

Object? funG(Function f) {
  final g = f.call;
  return [
    g(one),
    [g] is List<Function>
  ];
}

Object? genA<S extends Pick>(S f) {
  final g = f.call;
  return [g(id), g<num>((x) => x / 2), g((x) => '$x')];
}

Object? genB<S extends Pick>(S f) {
  final g = f.call;
  final List<String> r = [g((x) => '$x')];
  return [r is List<String>, r];
}

Object? genC<S extends Pick>(S f) {
  final g = f.call;
  final r = g((x) => x * 1.5);
  return [r.isNegative, r];
}

int ints(int x) => x + 1;
Object? chkB<S extends int Function(int)>(S f) {
  final g = f.call;
  final r = g(1);
  return r.isEven;
}

Object? chkC<S extends int Function(int, {int by})>(S f) {
  final g = f.call;
  return [g(1, by: 3), g(1)];
}

void main() {
  variables();
  t('funA', () => funA<Take>(take));
  t('funB', () => funB<Take?>(take));
  t('funC', () => funC<Take>(take));
  t('funD', () => funD<Take>(take));
  t('funE', () => funE<Take>(take));
  t('funF', () => [funF<Take>(take), funF<Function>(take)]);
  t('funG', () => funG(take));
  t('genA', () => genA<Pick>(pick));
  t('genB', () => genB<Pick>(pick));
  t('genC', () => genC<Pick>(pick));
  t('chkB', () => chkB(ints));
  t('chkC', () => chkC((int x, {int by = 2}) => x * by));
}
