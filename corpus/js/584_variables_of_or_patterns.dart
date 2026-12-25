// The variables of a logical-or pattern have one type, up to its name.
import 'dart:async';
typedef I = int;
T id<T>(T x) => x;
void t<T>(Object? v, T w, List<T> l) {
  if (v case int x || I x) print(x);
  if (v case X Function<X>(X) x || Y Function<Y>(Y) x) print(x is Function);
  if (l case [var x] || [_, var x]) print(x);
  if (w is int) { if (w case var x || var x) print(x); }
  switch ((v, w)) { case (int x, _) || (_, int x): print(x); }
  final r = switch (v) { final int x || final int x => x, _ => 0 }; print(r);
}
void main() { t<Object>(1, 2, [3]); t<Object?>([7], null, [3, 4]); t(id, 1, <int>[]); }
