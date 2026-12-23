// Creations, statics and tear-offs through an alias of an extension type.
import 'a5l.dart' as p;

extension type X(int i) {
  static int s = 1;
  static int get g => s + 1;
  static set g(int v) => s = v;
  X.two(this.i);
  static X make(int i) => X(i);
  static const k = 5;
}
extension type const G<T>(T t) {
  G.two(this.t);
  Type get arg => T;
  static String st() => 'st';
}
typedef TX = X;
typedef TI = G<int>;
typedef TG<T> = G<T>;
typedef TS<A, B> = G<Map<B, A>>;
void main() {
  TX.s = 4;
  TX.g = 7;
  TX.s += 1;
  TX.g++;
  print('${TX.s} ${TX.g} ${X.s} ${TX.k} ${TX.make(3)} ${TI.st()}');
  print('${TS<int, String>({}).arg} ${new TS<int, String>({}).arg} ${TS<int, String>.two({}).arg}');
  print(
      '${p.PX(3)} ${new p.PX(4)} ${p.PX.two(5)} ${new p.PX.two(6)} ${p.PA(7)} ${new p.PA.two(8)} ${p.PA.count()} ${p.PG<int>(1).arg} ${new p.PG<int>.two(1).arg}');
  const c = [TI(1), G<int>(2)];
  print(c);
  print(identical(const TI(1), const G<int>(1)));
  final t = TX.make;
  print(t(2));
  print([1, 2].map(TX.new).map((x) => x.i).toList());
  print([1, 2].map(p.PA.two).toList());
}
