// `x is int?` keeps its promotion through a later `is!`, and a null check also
// removes the `?` of the promoted bound.
Type k<S>(S x) => S;
void s<T>(T? x) {
  if (x is int?) {
    if (x is! String) { int? i = x; print(i); print(k(x)); }
    if (x is String) {} else { int? i = x; print(i); }
    if (x is! Null) { T t = x; int? i = x; print([t, i]); }
  }
}
void t<T>(T x) {
  if (x is int?) {
    int? i = x;
    print(i);
    if (x != null) { int j = x; print(j); print(k(x)); }
    if (x case final y?) { int j = y; print(j); }
    print(x?.isEven);
    print(switch (x) { null => 0, int z => z });
    if (x is! String) { int? j = x; print(j); }
    print(x! + 1);
  }
}
void u<T extends Object?>(T x) {
  if (x is List<T>?) { print([...?x].length); for (final e in x ?? <T>[]) { print(e); } }
  if (x is Null) { if (x != null) { print('never'); } else { print('null'); } }
}
void main() {
  s<num>(1); t<num?>(1); t<Object>(2); u<Object?>([1]); u<Object?>(null);
  try { t<num?>(null); } catch (e) { print(e is TypeError); }
}
