// A pattern assignment writes its variables only after the whole pattern has
// matched and its conversions have passed: when a later part fails, the
// earlier variables keep their values.
class Box {
  final Object? value;
  Box(this.value);
}

void main() {
  int a = 0;
  try {
    (a, [_]) = (1, []);
  } catch (e) {
    print('list $a');
  }
  int b = 0, c = 0;
  // The cast of the field (a `dynamic` record) stays at every level; that of
  // a `dynamic` element of a record literal is an implicit check, which
  // `-O4` removes as dart2js does.
  dynamic bad = (1, 'bad');
  try {
    (b, c) = bad;
  } catch (e) {
    print('cast $b $c');
  }
  int? d = 0;
  Object? none;
  try {
    (d, _) = (5, none!);
  } catch (e) {
    print('null assert $d');
  }
  var e = 0, f = 0;
  try {
    [e, f, ...] = [1];
  } catch (_) {
    print('length $e $f');
  }
  var g = 0;
  try {
    Box(value: g as int) = Box('x');
  } catch (_) {
    print('object $g');
  }
  var h = 0, i = 0;
  try {
    {'h': h, 'i': i} = {'h': 1};
  } catch (_) {
    print('map $h $i');
  }
  // When the pattern matches, every variable is written; a swap reads both
  // values first.
  var x = 1, y = 2;
  (x, y) = (y, x);
  print('swap $x $y');
  var (p, q) = (0, 0);
  (p, [q]) = (3, [4]);
  print('both $p $q');
}
