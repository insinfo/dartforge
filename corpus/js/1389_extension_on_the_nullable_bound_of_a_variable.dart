// A value whose type is a type variable with a nullable bound may be null: of the members
// that are not of `Object`, it has those of the extensions on the nullable type, and only
// when it is promoted those of the class.
extension OnText on String? {
  int get length => -1;
  String toUpperCase() => 'ext';
  String operator [](int i) => 'ext $i';
  int compareTo(String? o) => 77;
}

class B {
  int v = 1;
  int _g = 1;
  int get g => _g;
  set g(int x) => print('B.g ${_g = x}');
  int operator +(int x) => x;
  int operator -() => 6;
  int operator [](int i) => 5;
  void operator []=(int i, int x) => print('B[$i] $x');
  int call(int x) => 8;
  int method() => 9;
  T only<T>(T x) => x;
}

extension OnB on B? {
  int get v => -1;
  set v(int x) => print('ext.v $x');
  int get g => -1;
  set g(int x) => print('ext.g $x');
  int operator +(int x) => -x;
  int operator -() => -6;
  int operator [](int i) => -5;
  void operator []=(int i, int x) => print('ext[$i] $x');
  int call(int x) => -8;
  int method() => -9;
  String only<T>(T x) => '$T';
}

class Plain {
  int a = 1;
  int m() => 2;
}

extension Writes on Plain? {
  set m(int x) => print('ext.m $x');
}

void text<D extends String?>(D d) {
  print([d.length, d.toUpperCase(), d[0], d.compareTo('')]);
  final torn = d.toUpperCase;
  print(torn());
  print([d == 'abc', d.hashCode == 'abc'.hashCode, d.toString()]);
  print([d?.length, d?.toUpperCase()]);
  if (d != null) print([d.length, d.toUpperCase(), d[0]]);
}

void object<E extends B?, S extends E>(E e, S s) {
  print([e.v, e.g, e + 2, e[0], -e, e(1), e.call(1), e.method(), e.only(1)]);
  print([s.v, s.g, s + 2, s[0], -s, s(1), s.call(1), s.method(), s.only(1)]);
  e.v = 3;
  e.g = 4;
  e.g += 2;
  e.g++;
  e[0] = 1;
  e[0]++;
  e[0] += 2;
  e
    ..v = 9
    ..g = 7;
  final a = e.method, b = e.only<num>;
  print([a(), b(1)]);
  e?.v = 11;
  print([e?.v, e?.method()]);
  if (e != null) {
    e.g = 5;
    e[1] = 2;
    print([e.v, e.g, e + 2, e[0], -e, e(1), e.call(1), e.method(), e.only(1)]);
  }
}

typedef F = int Function(int);

extension OnF on F? {
  int call(int x) => 100 + x;
}

// The value that is called is neither a name nor a property.
void called<D extends F?, E extends B?>(D d, E e) {
  final ds = [d], es = [e];
  D giveD() => d;
  E giveE() => e;
  print([(d)(3), d(3), ds[0](3), giveD()(3), d.call(3)]);
  print([(e)(3), e(3), es[0](3), giveE()(3), e.call(3)]);
}

class Holder<E extends B?> {
  Holder(this.e);
  final E e;
  void run() {
    print([e.v, this.e.method(), e(2), e[3]]);
    e.v = 12;
  }
}

void main() {
  text<String?>('abc');
  text<String>('abc');
  object<B?, B?>(B(), B());
  object<B, B>(B(), B());
  called<F?, B?>((x) => x, B());
  called<F?, B?>(null, null);
  Holder<B?>(B()).run();
  Plain? plain = Plain();
  if (identical(plain, 1)) plain = null;
  write(plain);
}

void write<P extends Plain?>(Plain? plain) {
  plain.m = 3;
  final variable = plain as P;
  variable.m = 4;
}
