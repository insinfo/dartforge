// Operators on values whose static type does not say which number they are (#449): every
// pair of values through `dynamic`, and through the static type they have.
import 'dart:typed_data';

const big = 0x7fffffffffffffff, smi = 0x3fffffffffffffff;

/// The bits of a `double`, so that `-0.0` and a wrong last bit are seen.
String show(Object? v) => v is double && v == 0
    ? (v.isNegative ? '-0.0' : '0.0')
    : v is double && !v.isNaN
    ? '$v:${(ByteData(8)..setFloat64(0, v)).getUint64(0).toRadixString(16)}'
    : '$v';

String attempt(Object? Function() f) {
  try {
    return show(f());
  } catch (e) {
    return switch (e) {
      NoSuchMethodError() => 'NoSuchMethodError',
      TypeError() => '$e',
      _ => '${e.runtimeType} $e',
    };
  }
}

final operators = <String, Object? Function(dynamic, dynamic)>{
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
  '*': (a, b) => a * b,
  '/': (a, b) => a / b,
  '~/': (a, b) => a ~/ b,
  '%': (a, b) => a % b,
  '<': (a, b) => a < b,
  '<=': (a, b) => a <= b,
  '>': (a, b) => a > b,
  '>=': (a, b) => a >= b,
  '==': (a, b) => a == b,
  '&': (a, b) => a & b,
  '|': (a, b) => a | b,
  '^': (a, b) => a ^ b,
  '<<': (a, b) => a << b,
  '>>': (a, b) => a >> b,
  '>>>': (a, b) => a >>> b,
};

final ints = <String, Object? Function(int, int)>{
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
  '*': (a, b) => a * b,
  '/': (a, b) => a / b,
  '~/': (a, b) => a ~/ b,
  '%': (a, b) => a % b,
  '<': (a, b) => a < b,
  '<=': (a, b) => a <= b,
  '>': (a, b) => a > b,
  '>=': (a, b) => a >= b,
  '==': (a, b) => a == b,
  '&': (a, b) => a & b,
  '|': (a, b) => a | b,
  '^': (a, b) => a ^ b,
  '<<': (a, b) => a << b,
  '>>': (a, b) => a >> b,
  '>>>': (a, b) => a >>> b,
};

final numbers = <String, Object? Function(num, num)>{
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
  '*': (a, b) => a * b,
  '/': (a, b) => a / b,
  '~/': (a, b) => a ~/ b,
  '%': (a, b) => a % b,
  '<': (a, b) => a < b,
  '<=': (a, b) => a <= b,
  '>': (a, b) => a > b,
  '>=': (a, b) => a >= b,
  '==': (a, b) => a == b,
};

final doubles = <String, Object? Function(double, double)>{
  '+': (a, b) => a + b,
  '-': (a, b) => a - b,
  '*': (a, b) => a * b,
  '/': (a, b) => a / b,
  '~/': (a, b) => a ~/ b,
  '%': (a, b) => a % b,
  '<': (a, b) => a < b,
  '<=': (a, b) => a <= b,
  '>': (a, b) => a > b,
  '>=': (a, b) => a >= b,
  '==': (a, b) => a == b,
};

/// An operator with a literal, and the ones that write.
String literals(dynamic a) {
  final forms = <Object? Function()>[
    () => a + 1,
    () => a - 1.5,
    () => 2 * a,
    () => 1 / a,
    () => a ~/ 3,
    () => a % -7,
    () => a < 10,
    () => 0.5 >= a,
    () => a << 2,
    () => a >> 65,
    () => -a,
    () => ~a,
    () => a & 255,
    () {
      dynamic x = a;
      x += 1;
      x++;
      x *= 2;
      return --x;
    },
    () {
      final l = <dynamic>[a];
      l[0]++;
      l[0] -= 2;
      return [l[0]--, ++l[0], l[0]].map(show).join('/');
    },
    () => switch (a) {
      < 3 => 'less',
      >= 3 && < 4.5 => 'middle',
      _ => 'other',
    },
  ];
  return [for (final f in forms) attempt(f)].join(' ');
}

/// The operands run from left to right, and the operator after them.
class Loud {
  Object? operator +(Object? o) => 'plus $o';
  bool operator <(Object? o) => o == 1;
  Object? operator -() => 'minus';
  Object? operator ~() => throw 'not';
}

/// A comparison of an `int` that no `double` holds with a `double`: the VM rounds the
/// `int` first, and the documentation of `num` asks for the numerical values.
bool rounded(String name, dynamic a, dynamic b) {
  final i = a is int ? a : b;
  return '< <= > >= =='.split(' ').contains(name) &&
      a is int != b is int &&
      i is int &&
      (i < -(1 << 53) || i > 1 << 53);
}

void main() {
  final values = <dynamic>[
    0, 1, -1, 2, 7, -7, 63, 64, smi, -smi - 1, smi + 1, big, -big - 1, //
    0.0, -0.0, 0.5, -2.5, 9007199254740993, 9007199254740992.0, 1e300,
    double.infinity, double.nan,
  ];
  var compared = 0;
  for (final name in operators.keys) {
    final text = StringBuffer();
    for (final a in values) {
      for (final b in values) {
        if (rounded(name, a, b)) continue;
        final got = attempt(() => operators[name]!(a, b));
        text.write('$got,');
        final others = [
          if (a is int && b is int) attempt(() => ints[name]!(a, b)),
          if (a is double && b is double && doubles.containsKey(name))
            attempt(() => doubles[name]!(a, b)),
          if (numbers.containsKey(name)) attempt(() => numbers[name]!(a, b)),
        ];
        for (final other in others) {
          compared++;
          if (other != got) print('$name $a $b: $got and $other');
        }
      }
    }
    var h = 0;
    for (final c in text.toString().codeUnits) h = (h * 31 + c) & 0xffffffff;
    print('$name ${text.length} $h');
  }
  print(compared);
  for (final name in operators.keys) {
    for (final odd in <dynamic>[null, true]) {
      for (final v in <dynamic>[0, smi + 1, -2.5]) {
        print('$name ${attempt(() => operators[name]!(v, odd))} ${attempt(() => operators[name]!(odd, v))}');
      }
    }
  }
  for (final v in [...values, null, 'x', true, [1], Loud()]) {
    print(literals(v));
  }
  final log = [];
  dynamic say(dynamic v) {
    log.add(v);
    return v;
  }

  print(say(1) + say(2) * say(3.5) - say(Loud() + 1).length);
  print(attempt(() => say(8) ~/ say(0)));
  print(attempt(() => say(8) << say(-1)));
  print(attempt(() => say(1) + say('x')));
  print(attempt(() => say(1.5) < say(null)));
  print(log);
}
