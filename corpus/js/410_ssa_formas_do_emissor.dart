// The forms that the direct emitter writes in place of a call, in functions
// that the SSA pipeline covers: with it on, none may come back as the call
// (`no_form_of_the_direct_emitter_is_lost` of `tests/ssa.rs` reads the text of
// each function here), and the values are those of the VM.
import 'dart:typed_data';

// --- Numbers that are never negative ----------------------------------------

@pragma('dart2js:never-inline')
int shifted(int n) {
  var x = 1, sum = 0;
  for (var i = 0; i < n; i++) {
    x = x * 3 + 1;
    if (x > 100000) x = x % 100000;
    sum += x >> 1;
  }
  return sum;
}

@pragma('dart2js:never-inline')
int remainders(int n, int m) {
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += (i * 7) % 5 + i % m;
  }
  return sum;
}

/// The counter goes below zero: the remainder is Dart's.
@pragma('dart2js:never-inline')
int below(int n) {
  var sum = 0;
  for (var i = n; i > -n; i--) {
    sum = sum * 3 % 1000 + i % 7;
  }
  return sum;
}

// --- Types and identity -----------------------------------------------------

class Missing {
  int get value => 1;
}

@pragma('dart2js:never-inline')
String kindOf(Object? o) => o is Missing ? 'missing ${o.value}' : 'other $o';

@pragma('dart2js:as:trust')
T trustedCast<T>(Object? o) => o as T;

@pragma('dart2js:never-inline')
int throughCast(Object? o) => trustedCast<int>(o) + 1;

bool sameEnough(Object? a, Object? b) {
  if (identical(a, b)) return true;
  if (a is String && b is String) return a.toLowerCase() == b.toLowerCase();
  if (a is num && b is num) return a.toStringAsFixed(1) == b.toStringAsFixed(1);
  if (a is bool || b is bool) return '$a' == '$b';
  return a == b;
}

@pragma('dart2js:never-inline')
String compared(Object? a, Object? b) => sameEnough(a, b) ? 'same' : 'not the same';

String? textOf(int n) => n > 2 ? 'n$n' : null;
int? numberOf(int n) => n > 3 ? n : null;

@pragma('dart2js:never-inline')
bool ofOtherKinds(int n) {
  final String? a = textOf(n);
  final int? b = numberOf(n);
  // ignore: unrelated_type_equality_checks
  return a == b;
}

// --- Accessors of a generic class -------------------------------------------

class Data {
  int flags = 0;
}

class Box<T> {
  Box(this.item);
  T item;
  final Data _data = Data();
  final List<int> _marks = [];

  List<int> get marksKept => _marks;
  int get flagsKept => _data.flags;
  set flagsKept(int value) => _data.flags = value;
  bool get bothKept => _data.flags == _marks.length;
  void nothingKept() {}
}

Box<String> boxOf(int n) => Box('$n')..flagsKept = n;

@pragma('dart2js:never-inline')
String boxed(Box<String> b, int n) {
  b.flagsKept = n;
  b.flagsKept |= 8;
  final made = boxOf(n);
  final both = made.bothKept;
  final other = boxOf(n + 1);
  other.nothingKept();
  if (b.marksKept.isEmpty) b.marksKept.add(n);
  return '${b.flagsKept} $both ${b.marksKept.length} ${b.item}';
}

/// The accessors of this class are written in place here, and read `_data` once.
class Holder<T> {
  Holder(this.item);
  final T item;
  final Data _data = Data();
  int get bits => _data.flags;
  set bits(int value) => _data.flags = value;

  @pragma('dart2js:never-inline')
  int turn(int n) {
    if ((bits & 1) == 0) bits |= 1;
    bits = bits & ~4 | n;
    return bits;
  }
}

/// A type variable promoted to the class that has the member.
@pragma('dart2js:never-inline')
int flagsOf<X>(X x) {
  if (x is Data) return x.flags++;
  return -1;
}

// --- A field of `this` when another class implements the name ---------------

class Sides {
  final List<int> sides = [];

  @pragma('dart2js:never-inline')
  int count(int n) {
    sides.add(n);
    if (sides.isEmpty) return 0;
    return sides.length * 10 + sides.length;
  }
}

class NoSides implements Sides {
  @override
  List<int> get sides => const [];
  @override
  int count(int n) => sides.length;
}

@pragma('dart2js:never-inline')
int countOf(Sides s, int n) => s.count(n);

// --- Reads by index ---------------------------------------------------------

@pragma('dart2js:never-inline')
String textAt(int n) => 'abc$n';

@pragma('dart2js:never-inline')
String letter(int n) {
  final text = textAt(n);
  return text[n % 3];
}

@pragma('dart2js:never-inline')
double total(Float64List l) {
  var sum = 0.0;
  for (var i = 0; i < l.length; i++) {
    sum += l[i];
  }
  return sum;
}

// --- A function with checks of its own --------------------------------------

@pragma('dart2js:prefer-inline')
bool changedInPlace(Object? a, Object? b) => !identical(a, b);

@pragma('dart2js:never-inline')
@pragma('dart2js:index-bounds:trust')
String unchecked(Object? a, Object? b) =>
    changedInPlace(a, b) ? 'changed' : 'kept';

// --- A function that always throws ------------------------------------------

Never failed(int n) {
  throw StateError('failed at $n');
}

/// The call stays: its body would only make this one larger.
@pragma('dart2js:never-inline')
int opened(Data d, int n) {
  d.flags = n;
  if (n > 3) failed(n);
  final a = d.flags;
  return a + d.flags;
}

String attempt(Data d, int n) {
  try {
    return '${opened(d, n)}';
  } on StateError catch (e) {
    return '${e.message}, ${d.flags}';
  }
}

class Node {
  int value = 1;
  bool live = false;
}

/// A subtype of `Node` that does not inherit from it, and has no objects.
mixin Counted on Node {
  int count = 0;
  int bump() => count += value;
}

class Leaf extends Node with Counted {}

@pragma('dart2js:never-inline')
int valueOf(Node? active, int n) {
  if (active == null) return n;
  if (active.live) n++;
  return active.value + n;
}

class Sizes {
  Sizes(this.width, this.height);
  int width, height;
}

/// After the cast the number has the type of the class: `7.height` is not
/// JavaScript.
@pragma('dart2js:never-inline')
int area(bool cast) {
  final Object o = 7;
  if (!cast) return Sizes(2, 3).height;
  final int width = (o as Sizes).width;
  return width * o.height;
}

void main() {
  final leaf = Leaf()..value = 4;
  print([valueOf(Node(), 1), valueOf(leaf, 2), valueOf(null, 3), leaf.bump()]);
  try {
    print(area(false));
    print(area(true));
  } on TypeError {
    print('no sizes');
  }
  print([shifted(5), shifted(40), remainders(20, 3), remainders(9, 4), below(9)]);
  print([kindOf(3), kindOf(null), throughCast(4)]);
  final list = [1];
  for (final (a, b) in <(Object?, Object?)>[
    (1, 1),
    ('a', 'A'),
    (1.01, 1.04),
    (true, false),
    (null, null),
    (null, 0),
    (list, list),
    (list, [1]),
  ]) {
    print('${compared(a, b)} ${unchecked(a, b)}');
  }
  print([for (var i = 1; i < 6; i++) ofOtherKinds(i)]);
  final b = Box('item');
  print('${boxed(b, 1)}, ${boxed(b, 0)}, ${boxed(b, 16)}');
  final s = Sides();
  print([countOf(s, 1), countOf(s, 2), countOf(NoSides(), 3)]);
  print([for (var i = 0; i < 4; i++) letter(i)]);
  final d = Data();
  final h = Holder('h');
  print([h.turn(2), h.turn(4), flagsOf(d), flagsOf(d), flagsOf(3)]);
  print([attempt(d, 2), attempt(d, 7)]);
  print(total(Float64List.fromList([1.5, 2.25, 4])));
}
