// The positional fields of a record (`$1`, `$2`, ...) are getters that the
// record class names at run time. A top-level declaration, a class member, a
// static, an extension or an extension type member with the same name must
// not change how the program reads them, on its own records or on those that
// the SDK builds (`Iterable.indexed`).

const int $1 = 0x31;
int $3 = 33;

class C {
  int $2 = 7;
  String $4() => 'method';
  static int $5 = 5;
}

extension E on String {
  int get $6 => length;
}

extension type T(int v) {
  int get $7 => v * 7;
}

(String, int) pair(int i) => ('p$i', i + 1);

(int, String, bool, double) quad(int i) => (i, 's$i', i.isEven, i / 4);

(int, int, int, int, int, int, int) seven(int i) =>
    (i, i + 1, i + 2, i + 3, i + 4, i + 5, i + 6);

({int a, String b}) named(int i) => (a: i, b: 'b$i');

Object hidden(int i) => i.isEven ? pair(i) : quad(i);

void main() {
  final c = C();
  final r = pair(4);
  final (a, b) = pair(5);
  print('${r.$1} ${r.$2} $a $b');
  final q = quad(3);
  print('${q.$1} ${q.$2} ${q.$3} ${q.$4}');
  final (w, x, y, z) = quad(6);
  print('$w $x $y $z');
  final s = seven(1);
  print('${s.$5} ${s.$6} ${s.$7}');
  final n = named(8);
  print('${n.a} ${n.b}');
  for (final i in [2, 3]) {
    switch (hidden(i)) {
      case (String s, int k):
        print('pair $s $k');
      case (int k, String s, bool e, double h):
        print('quad $k $s $e $h');
    }
  }
  for (final (i, word) in ['x', 'yy'].indexed) {
    print('indexed $i $word');
  }
  final first = ['p', 'q'].indexed.first;
  print('first ${first.$1} ${first.$2}');
  final dynamic d = pair(9);
  print('${d.$1} ${d.$2}');
  final dynamic e = ['m'].indexed.last;
  print('${e.$1} ${e.$2}');
  print('${$1} ${$3} ${c.$2} ${c.$4()} ${C.$5} ${'abc'.$6} ${T(2).$7}');
}
