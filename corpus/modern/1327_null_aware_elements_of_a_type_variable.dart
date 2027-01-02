// `?x` in a collection, where `x` is a type variable whose bound may be null, has the type
// `T & NonNull(bound)`.
void e<S extends int?>(S? s, S t) {
  List<int> l = [
    ?s,
    ?t,
    ...?(s == null ? null : [1]),
  ];
  Set<int> u = {?s};
  Map<int, int> m = {?s: ?t};
  print([l, u, m]);
}

void g<S>(S? s, S t) {
  final l = [?s, ?t];
  final m = {?s: ?t};
  print([m is Map<Object, Object>, l is List<Object>, l is List<S>]);
}

void main() {
  e<int?>(1, 2);
  e<int?>(null, 2);
  e<int>(null, 3);
  g<int?>(1, null);
  g<int>(1, 2);
}
