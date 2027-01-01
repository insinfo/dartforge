// The front end does not know `known` (it compares two constants of the SDK that only the
// back end builds). What depends on it is a constant that may have the value a place needs:
// no program is refused, no branch is chosen and no case is left out because of it.
const bool known = identical(Duration.zero, const Duration());

const Object? maybe = known ? 1 : null;
const Object? text = known ? 'ab' : null;
const Object? none = known ? null : 'ab';
const dynamic loose = known ? true : 'no';
const int? left = known ? null : 1;
const int? right = known ? 1 : null;

class Box {
  const Box(this.v);
  final int v;
}

class Checked {
  const Checked(dynamic x) : assert(x);
}

class A {}

class B {}

class C implements A, B {}

enum E<T> {
  both<C>(),
  onlyA<A>();

  const E();
}

// The value fits, whatever the analysis knows.
const int cast = maybe as int;
const bool implicit = loose;
const Box box = Box(maybe as dynamic);
const List<int> list = <int>[maybe as dynamic];
const Map<int, bool> map = <int, bool>{maybe as dynamic: loose};
const (int, bool) pair = (maybe, loose) as dynamic;
const Checked checked = Checked(loose);

// `??` and `?.` of an operand that may be null.
const Box second = Box(left ?? 2);
const Box first = Box(right ?? 2);
const int? noLength = (none as String?)?.length;
const int? length = (text as String?)?.length;

// The branch that fails is not the one that is evaluated.
const int chosen = known ? 1 : 1 ~/ 0;
const bool either = known || (1 ~/ 0 == 1);
const bool both = !known && (1 ~/ 0 == 1);

// The type of a constant that is one of two.
const E<A> which = known ? E.both : E.onlyA;
const bool ofBoth = which is E<B>;
const bool isInt = (maybe,) is (int,);
const bool sameRecord = identical((maybe,), (1,));

// A key that is `null`, or of a class without the `==` of the type it is declared with.
class Odd {
  const Odd();
  bool operator ==(Object other) => false;
  int get hashCode => 0;
}

class Plain implements Odd {
  const Plain();
}

const Set<Odd?> odd = {known ? Plain() : Odd()};
const Map<Odd?, int> none2 = {known ? null : Odd(): 1};
const double? half = known ? null : 2.5;
const Map<double?, String> halves = {half: 'ok'};

// The text of a number in a constant is the one that the front end chose the cases with,
// on the web too, where `-0.0` and some large numbers have another one when the program
// runs.
const bool web = 1.0 is int;
const String zero = web ? '0' : '-0.0', notZero = web ? '-0.0' : '0';
const bool yes = '${-0.0}' == zero;
const bool large = '${4294967296.0 * 4294967296.0}' ==
    (web ? '18446744073709551616' : '18446744073709552000.0');
const Map<String, int> zeros = {'${-0.0}': 1, notZero: 2};

class Texts {
  const Texts(double d, [this.b = '${-0.0}']) : a = '$d';
  final String a, b;
}

const Texts texts = Texts(0.5);

int ofYes(bool b) => switch (b) { yes => 1, false => 2 };
int ofLarge(bool b) => switch (b) { large => 1, false => 2 };

String zeroOr(String s) {
  switch (s) {
    case '${-0.0}':
      return 'zero';
    default:
      return 'other';
  }
}

String compared(Object? o) => switch (o) {
      == '${-0.0}' => 'same',
      _ => 'other',
    };

String keyed(Map<String, int> m) => switch (m) {
      {'${-0.0}': final v} => 'key $v',
      _ => 'none',
    };

// What the program runs may fail, and its value is not known from the other branch.
void run(String Function() f) {
  try {
    print(f());
  } catch (_) {
    print('caught');
  }
}

String tell(bool b) => switch (b) { ofBoth => 'yes', false => 'no' };

String field((int?, double) x) => switch (x) {
      (_, double.infinity) => 'infinite',
      (left, _) => 'left',
      (_, _) => 'other',
    };

void main() {
  print(
      '$cast $implicit ${box.v} $list $map $pair ${identical(checked, const Checked(true))}');
  print('${second.v} ${first.v} $noLength $length');
  print('$chosen $either $both');
  print('$ofBoth $isInt $sameRecord ${tell(true)} ${tell(false)}');
  print('${field((null, double.infinity))} ${field((null, 1.5))} ${field((
        7,
        1.5
      ))}');
  const near =
      '${1000000000000000.25} ${1000000000000000.75} ${0.000001} ${1.5e-7} ${5e-324}';
  print(near);
  print('${odd.length} ${none2.length} ${halves[null]}');
  const local = ['${-0.0}'];
  print([ofYes(true), ofYes(false), ofLarge(true), ofLarge(false)]);
  print([zeros.length, texts.a, texts.b == zero, local[0] == zero]);
  print([zeroOr(zero), zeroOr(notZero)]);
  print([compared(zero), compared(notZero)]);
  print([
    keyed({zero: 1}),
    keyed({notZero: 1})
  ]);
  run(() => '${"${0.5}" == "0.5" ? 1 ~/ 0 : 7}');
  run(() => '${(("${0.5}" == "0.5" ? "a" : 1) as int) == "b"}');
}
