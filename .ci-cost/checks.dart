// Conversions that never fail: what each one costs.
class G<T> { T v; G(this.v); void set(covariant T x) { v = x; } }
@pragma('vm:never-inline')
int integer(dynamic x) => x;
@pragma('vm:never-inline')
double floating(dynamic x) => x;
@pragma('vm:never-inline')
bool flag(dynamic x) => x;
@pragma('vm:never-inline')
T generic<T>(Object? x) => x as T;
@pragma('vm:never-inline')
List<int> list(dynamic x) => x;
void main(List<String> args) {
  final ints = <dynamic>[1, 1 << 62, 3], doubles = <dynamic>[1.5, 2.5], flags = <dynamic>[true, false], lists = <dynamic>[<int>[1], <int>[2]];
  final G<Object> g = G<num>(1);
  var n = 0, s = 0.0;
  const c = 200000;
  switch (args[0]) {
    case 'none': for (var i = 0; i < c; i++) n += i;
    case 'int': for (var i = 0; i < c; i++) n ^= integer(ints[i % 3]);
    case 'double': for (var i = 0; i < c; i++) s += floating(doubles[i & 1]);
    case 'bool': for (var i = 0; i < c; i++) if (flag(flags[i & 1])) n++;
    case 'generic': for (var i = 0; i < c; i++) n ^= generic<num>(ints[0]).toInt();
    case 'list': for (var i = 0; i < c; i++) n += list(lists[i & 1]).length;
    case 'covariant': for (var i = 0; i < c; i++) g.set(ints[0]);
    case 'concat': dynamic a = 'a'; for (var i = 0; i < c; i++) n += (a + a).length as int;
  }
  print('$n $s');
}
