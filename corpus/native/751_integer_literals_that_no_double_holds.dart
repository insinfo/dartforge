// An integer literal that is not an exact double stays an `int` where a
// `double` is only the type of the context, such as the left side of `??`
// (the front end's `asDouble`).
import 'dart:async';

double? none() => null;
double half() => 0.5;
bool no() => false;
T same<T>(T v) => v;

class S {
  double? g;
  num? n;
}

class N {
  final num v;
  const N(this.v);
}

const c = 1 == 2 ? 0.5 : 9007199254740993;

// The text of a constant `double` written as an integer is that of a `double`.
const double one = 1;
const double large = 9223372036854775808;
const text = 'one=$one large=$large';

void show(String name, Object? v) =>
    print('$name $v ${v is int} ${v is double} ${v.runtimeType}');

void main() {
  final double? e = half();
  show('if null', none() ?? 9007199254740993);
  show('if null', none() ?? -9223372030412324863);
  show('if null', none() ?? 0x20000000000001);
  show('if null', none() ?? -0x20000000000001);
  show('if null', none() ?? 9_007_199_254_740_993);
  show('if null', none() ?? 0xFFFFFFFFFFFFFFFF);
  show('exact', none() ?? 9007199254740992);
  show('exact', none() ?? -9223372036854775808);
  show('exact', none() ?? 0x8000000000000000);
  show('not null', e ?? 9007199254740993);
  var a = none() ?? 9007199254740993;
  show('variable', a);
  var b = none() ?? (9007199254740993);
  show('parentheses', b);
  var d = none() ?? none() ?? 9007199254740993;
  show('twice', d);
  dynamic f = none() ?? 9007199254740993;
  show('dynamic', f);
  num g = none() ?? 9007199254740993;
  show('num', g);
  show('field', S().g ?? 9007199254740993);
  show('sum', (none() ?? 9007199254740993) + 1);
  show('list', [none() ?? 9007199254740993]);
  show('mixed list', [0.5, 9007199254740993]);
  show('generic', same(none() ?? 9007199254740993));
  show('conditional', no() ? 0.5 : 9007199254740993);
  show('constant', c);
  show('constant', const N(9007199254740993).v);
  print(text);
  print(text == 'one=${one * 1} large=${large * 1}');
  show('operator', half() + 9007199254740993);
  show('comparison', half() < 9007199254740993);
  show('assigned', S().n ??= 9007199254740993);
  FutureOr<num> h = 9007199254740993;
  show('future or', h);
  final call = () => none() ?? 9007199254740993;
  show('closure', call());
  print('${none() ?? 9007199254740993}');
  show('switch', switch (none()) { null => 9007199254740993, var x => x });
  try {
    throw none() ?? 9007199254740993;
  } on int catch (x) {
    show('thrown', x);
  }
}
