// The type arguments of `E(x)`: with a context that has unknown parts, and, before `?.`,
// `?[` and `?.w =`, from the type of `x` without the null.
T id<T>(T x) => x;
S pick<S extends num>(S a, S b) => a > b ? a : b;

class K {
  int call(int x) => x + 100;
}

extension OnG<T> on T Function(T) {
  List<T> both(T x) {
    final l = <T>[this(x)];
    return l;
  }

  T operator [](T x) => this(x);
  Type get t => T;
}

extension OnD<T extends num> on List<T> {
  Type get t => T;
}

void main() {
  print(OnG<int>(id).both(3) is List<int>);
  print(OnG<int>(id)[4]);
  print(OnG<int>(K()).both(5));
  print(OnG<String>(id).t);
  print(OnD<double>([1, 2]).t);
  int? q = [null, 3].last;
  print(OnN(q)?.st);
  print(OnN(q)?.li is List<int>);
  print(OnN<num>(3).st);
  print(OnRR<int>((id, y: 2)).rec(1).toStringAsFixed(2));
  print(OnDD<int>((x) => 1).go(3).toStringAsFixed(1));
  print(OnDD<double>(id).go(3).toStringAsFixed(1));
  print(OnTI(id).t);
  print(OnLF([id]).first4);
  print([
    OnLT([id]).t,
    OnLT([(int x) => 'a']).t
  ]);
  print(OnM({}).t);
  print(OnM({'a': 1}).t);
  int Function(int)? f = [id<int>, null].first;
  print(OnG(f)?.t);
  print(OnG(f)?.both(6) is List<int>);
  print(OnG(f)?[7]);
  List<double>? l = [
    null,
    [1.5]
  ].last;
  print(OnD(l)?.t);
  OnN(q)?.w = 4;
  OnN(q)?.w = null;
  print(OnSelf<num>(5).deep());
  f = null;
  print(OnG(f)?.t);
  print([OnD1(3).half, OnD1(1)[0]]);
  print(OnG((x) => x).t);
  print(OnD1(said(2.5)).half);
}

X said<X>(Object? o) {
  print(X);
  return o as X;
}

extension OnTI<T> on T Function(int) {
  Type get t => T;
}

extension OnLF on List<int Function(int)> {
  int get first4 => this[0](4);
}

extension OnLT<A, T> on List<T Function(A)> {
  String get t => '$A $T';
}

extension OnM<T> on Map<String, T> {
  Type get t => T;
}

extension OnSelf<T> on T {
  List<Object> deep() => [
        T,
        OnN(this).st,
        OnN([this]).st == List<T>
      ];
}

extension OnD1 on double {
  double get half => this / 2;
  double operator [](int i) => this + 0.5;
}

extension OnN<T> on T {
  set w(Object? v) => print('$T $v');
  Type get st => T;
  List<T> get li => <T>[];
}

extension OnDD<T> on double Function(T) {
  double go(T x) => this(x);
}

extension OnRR<T> on (T Function(T), {double y}) {
  num rec(T x) => this.y;
}
