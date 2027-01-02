// The argument of `E(x)` has the type that `E` extends as its context, as one of a call
// has its parameter: a generic function, a closure, a literal and a converted object.
T id<T>(T x) => x;

class K {
  int call(int x) => x + 100;
}

typedef F = int Function(int);

extension OnF on F {
  int twice() => this(this(10));
  int get once => this(1);
  set put(int x) => print('put ${this(x)}');
  int operator [](int i) => this(i);
  int operator +(int i) => this(i) + 1;
  int call(int x, int y) => this(x) + y;
  static int s = 0;
}

extension OnNF on F? {
  int get nf => this == null ? 0 : this!(5);
}

extension OnD on double {
  String get d => '$this ${this is double}';
}

extension OnFu on Function {
  String get fu => '${this is F} ${this is T Function<T>(T)}';
}

extension OnO on Object? {
  String get o => '${this is T Function<T>(T)}';
}

extension OnL on List<double> {
  Type get l => runtimeType == <double>[].runtimeType ? double : Object;
}

extension OnM on Map<String, List<num>> {
  bool get m => this is Map<String, List<num>>;
}

extension OnS<T> on T {
  Type get st => T;
  List<T> get li => <T>[];
}

extension OnR<T> on Iterable<T> {
  Type get rt => T;
}

extension OnG<A, B> on B Function(A) {
  Type get gb => B;
  B run(A a) => this(a);
}

extension OnRec on (F, {double y}) {
  num get rec => this.$1(3) + y;
}

void main() {
  print(OnF(id).twice());
  print(OnF(id).once);
  OnF(id).put = 7;
  print(OnF(id)[8]);
  print(OnF(id) + 9);
  print(OnF(id)(10, 11));
  final t = OnF(id).twice;
  print(t());
  print(OnF(K()).twice());
  print(OnF(K())[1]);
  dynamic d = (int x) => x * 2;
  print(OnF(d).twice());
  print(OnF(d ?? id).once);
  print(OnF(d == null ? d : id).once);
  print(OnF((id)).once);
  print(OnF((x) => x + 1).twice());
  print(OnNF(id).nf);
  print(OnNF(null).nf);
  F? n = id;
  print(OnF(n)?.twice());
  n = null;
  print(OnF(n)?.twice());
  print(OnD(1).d.startsWith('1'));
  print(OnFu(id).fu);
  print(OnO(id).o);
  print(OnL([1, 2]).l);
  print(OnL([]).l);
  print(OnM({}).m);
  print(OnM({'a': []}).m);
  print(OnS(1).st);
  int? q = [null, 3].last;
  print(OnS(q)?.st);
  print(OnS(q)?.li is List<int>);
  print(OnS(q).st == int);
  print(OnR([1, 2.5]).rt);
  print(OnR([]).rt);
  print(OnG((int x) => 'a').gb);
  print(OnG<int, String>((x) => '$x').run(3));
  print(OnRec((id, y: 2)).rec + 0.5);
}
