typedef F = int Function(int);
T id<T>(T x) => x;
class B<T> { const B(); @override String toString() => 'B<$T>'; }
extension on String {
  bool operator <(F f) => f(2) == 2;
  bool operator >=(double d) => '$d' == '1.0';
  bool operator >(Object? b) { print(b.runtimeType == int); return true; }
  bool operator <=(B<int> b) { print(b); return true; }
}
extension type const S(String s) {
  bool operator <(F f) => f(2) == 2;
  bool operator >=(double d) => '$d' == '1.0';
  bool operator <=(B<int> b) { print(b); return true; }
}
void t(Object? Function() f) { try { print(f()); } catch (e) { print(e is TypeError); } }
void main() {
  t(() => switch ('a') { < id => 1, _ => 2 });
  t(() => switch ('a') { >= 1 => 1, _ => 2 });
  t(() => switch ('a') { > 1 => 1, _ => 2 });
  t(() => switch ('a') { <= const B() => 1, _ => 2 });
  t(() => switch (S('a')) { < id => 1, _ => 2 });
  t(() => switch (S('a')) { >= 1 => 1, _ => 2 });
  t(() => switch (S('a')) { <= const B() => 1, _ => 2 });
}
