int a(int x, int y) => x % y;
int b(int x, int y) => x ~/ y;
int c(int x, int y) => x << y;
int d(int x, int y) => x >> y;
int e(int x, int y) => x.remainder(y);
int f(int x) => x.abs();
int g(double x) => x.toInt();
double h(double x, double y) => x % y;
int i(int x, int y) => x.compareTo(y);
int j(int x) => x.clamp(0, 9);
int k(int x) => x % 7;
int l(int x) => x ~/ 7;
int m(double x) => x.floor();
int n(double x) => x.round();
String o(double x) => x.toStringAsFixed(2);
int p(String s, int i) => s.codeUnitAt(i);
bool q(String s) => s.startsWith('a');
String r(String s) => s.substring(1);
int s(String t) => t.indexOf('b');
int t(String t) => t.hashCode;
void main(List<String> args) {
  final v = args.length + 5;
  final w = v * 1.5;
  final u = 'abc$v';
  for (var z = 0; z < 2; z++) {
    print([a(v, v + 1), b(v, v + 1), c(v, v), d(v, v), e(v, v + 2), f(v), g(w), h(w, w + 1), i(v, 2), j(v), k(v), l(v), m(w), n(w), o(w), p(u, 1), q(u), r(u), s(u), t(u)]);
  }
}
