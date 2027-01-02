// definicoes: a=5 big=7 flag=true name=a v1.5=half v1.0=whole v1e+21=big v-0.0=minus v1=one vnull=null vtrue=yes vfalse=no v3=three vx=x length1=8
// The name of a query of the compilation environment is any constant text, read with the
// constants that its own place sees. A query outside a constant runs: the executable has
// the definitions in constants only, and these names give the same everywhere.
class C {
  const C(this.v);
  final int v;
  static const own = 'flag';
}

enum Side { left, right }

const n = 'a';
const big = 1e21, half = 1.5, whole = 1.0, minus = -0.0;
const fromName = int.fromEnvironment(n, defaultValue: 1);
const list = <int>[fromName];
const dynamic wide = 'a';
const local = bool.fromEnvironment('flag') ? 'a' : 'big';

int calls = 0;
String called(String s) {
  calls++;
  return s;
}

void shadow() {
  const n = 'big';
  print([
    n,
    fromName,
    list,
    const <int>[fromName],
    identical(list, const <int>[1])
  ]);
  const inner = int.fromEnvironment(n);
  print([inner, const int.fromEnvironment(n)]);
}

void main() {
  const s = String.fromEnvironment('missing.${1.5}', defaultValue: 'ok');
  print(s);
  print(const [
    String.fromEnvironment('v$half'),
    String.fromEnvironment('v$whole'),
    String.fromEnvironment('v$big'),
    String.fromEnvironment('v$minus'),
    String.fromEnvironment('v${1}'),
    String.fromEnvironment('v${null}'),
    String.fromEnvironment('v${true}'),
    String.fromEnvironment('v${1 + 1 * 2}'),
    String.fromEnvironment('v${3 > 2 ? 'x' : 'y'}'),
    String.fromEnvironment('v${identical(C(1), C(1))}'),
  ]);
  print([
    String.fromEnvironment('none$half', defaultValue: '1'),
    String.fromEnvironment('none$n', defaultValue: '2'),
    bool.fromEnvironment('dart.is${identical(C(1), C(1)) ? 'VM' : 'None'}'),
    bool.fromEnvironment(
        'dart.is${identical(const C(1), const C(1)) ? 'VM' : 'None'}'),
    '${int.fromEnvironment('none', defaultValue: 3)}',
  ]);
  print(const [
    int.fromEnvironment(C.own == 'flag' ? 'a' : 'big'),
    int.fromEnvironment(null ?? 'a'),
    int.fromEnvironment(wide as String),
    int.fromEnvironment(local),
    int.fromEnvironment(bool.hasEnvironment('a') ? 'big' : 'a'),
    int.fromEnvironment(String.fromEnvironment('name')),
    bool.hasEnvironment('fl' 'ag'),
    bool.fromEnvironment('fl' + 'ag'),
    int.fromEnvironment('a${'' == '' ? '' : 'z'}'),
  ]);
  print([
    bool.fromEnvironment(called('dart.isVM')),
    int.fromEnvironment('${called('n')}one', defaultValue: called('').length),
    bool.hasEnvironment(called('none')),
    calls
  ]);
  print(
      [for (const k = 'big'; calls < 6; calls++) const int.fromEnvironment(k)]);
  shadow();
  print(
      switch (5) { const int.fromEnvironment('${n}') => 'five', _ => 'other' });
  print([const int.fromEnvironment('length${n.length}'), Side.left.name]);
}
