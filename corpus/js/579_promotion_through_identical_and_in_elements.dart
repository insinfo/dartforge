// `identical` with `null` promotes as `==`, also from a variable, and a spread under an `if`
// sees the promotion when its type decides between set and map.
void compared(int? x) {
  var none = identical(x, null);
  if (!none) print([x] is List<int>);
  var some = !identical(null, x);
  if (some) print([x] is List<int>);
}
void elements(Object x) => print({if (x is List<int>) ...x});
void typed(List<num> x) => print({if (x is List<int>) ...x} is Set<int>);
void other(Object x) => print({if (x is Map<int, String>) ...x else if (x is Map) ...x});
void each(List<Object> xs) => print({for (var x in xs) if (x is List<int>) ...x});
void nested(Object? x) => print({if (x case List<String> l) ...l, if (x is List) ...{...x}});
void main() {
  compared(1);
  compared(null);
  elements([1, 1, 2]);
  typed([1]);
  other({1: 'a'});
  other({'b': 2});
  each([[1], 'x', [2, 1]]);
  nested(['a', 'a']);
  Object? o = <int>{};
  print({if (o is Set<int>) ...o} is Set<int>);
}
