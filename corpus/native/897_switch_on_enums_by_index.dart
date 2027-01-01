// A `switch` on an enum selects by the index of the value also as an expression, with
// the constants by their bare names, joined by `||` and with a last `_`; whatever is
// not a direct constant of an enum with the identity equality is compared in order.
import '897_switch_on_enums_by_index/other.dart' as other;

enum Op {
  add, sub, mul, max;

  int apply(int a, int b) => switch (this) {
        add => a + b,
        sub => a - b,
        mul => (a * b) & 0xFFFF,
        max => a > b ? a : b,
      };

  String get group => switch (this) {
        add || sub => 'sum',
        _ => 'other $name',
      };

  bool get first {
    switch (this) {
      case add:
        return true;
      case _:
        return false;
    }
  }

  // `sub` here is the local.
  static String shadowed(Op x) {
    const sub = Op.max;
    return switch (x) { sub => 'local', Op.add => 'add', _ => 'none' };
  }

  static const Op alias = mul;

  String get byAlias => switch (this) { alias => 'alias', _ => 'not alias' };
}

mixin Loose {
  static int calls = 0;
  int get code;
}

enum Loud with Loose {
  one(1), two(2);

  @override
  final int code;
  const Loud(this.code);

  String get text => switch (this) { one => 'one!', two => 'two!' };
}

enum Generic<T extends Object> {
  number<int>(1), text<String>('t');

  final T value;
  const Generic(this.value);

  String get shown => switch (this) { number => 'n$value', text => 's$value' };
}

const kept = Op.sub;

String nullable(Op? x) => switch (x) {
      Op.add => 'add', Op.sub => 'sub', null => 'null', _ => 'rest',
    };

String withoutNull(Op? x) => switch (x) { Op.add => 'add', Op.mul => 'mul', _ => 'rest' };

String repeated(Op x) => switch (x) {
      // ignore: unreachable_switch_case
      Op.add => 'first', Op.add || Op.sub => 'second', Op.sub => 'third', _ => 'rest',
    };

String guarded(Op x, bool c) => switch (x) {
      Op.add when c => 'guard', Op.add => 'plain', kept => 'kept', _ => 'rest',
    };

String asObject(Object? x) => switch (x) {
      Op.add => 'add', Loud.one => 'loud', 1 => 'int', _ => 'rest',
    };

// The static type is wider than the enum: the value may be anything.
String asDynamic(dynamic x) => switch (x) { Op.add => 'add', Op.max => 'max', _ => 'rest' };

String asEnum(Enum x) => switch (x) {
      Op.add => 'add', other.Op.add => 'other', Loud.two => 'two', _ => 'rest ${x.index}',
    };

String asParameter<T>(T x) => switch (x) { Op.add => 'add', Op.sub => 'sub', _ => 'rest' };

String bounded<T extends Op?>(T x) => switch (x) { Op.add => 'add', null => 'null', _ => 'rest' };

String fromOther(other.Op x) => switch (x) {
      other.Op.add => 'a', other.Op.sub => 's', other.Op.mul => 'm', other.Op.max => 'x',
    };

String grouped(Op x) => switch (x) { (Op.add || Op.mul) => 'pair', (Op.max) => 'max', _ => 'sub' };

int whens(Op? x, int n) => switch (x) {
      Op.add when n > 1 => 1, Op.add || Op.sub when n > 0 => 2, null when n > 0 => 3,
      null => 4, _ when n < 0 => 5, _ => 6,
    };

int statement(Op? x) {
  var r = 0;
  switch (x) {
    case Op.add || Op.max:
      r = 1;
    case Op.sub:
    case Op.mul:
      r = 2;
    case null:
      r = 3;
  }
  switch (x) {
    case Op.sub:
      r += 10;
    default:
      r += 20;
  }
  return r;
}

double scalar(Op x) => switch (x) { Op.add => 1, Op.sub => 0.5, _ => -x.index.toDouble() };

Never fail(Op x) => throw StateError('$x');

int throwing(Op x) => switch (x) { Op.add => 1, _ => fail(x) };

Future<int> waiting(Op x) async => switch (x) {
      Op.add => await Future.value(1), Op.sub => 2, _ => await Future(() => x.index),
    };

void main() async {
  var s = 1;
  for (var i = 0; i < 40000; i++) {
    s = Op.values[i & 3].apply(s, i) & 0xFFFFFF;
  }
  print(s);
  for (final x in Op.values) {
    print([x.group, x.first, Op.shadowed(x), x.byAlias, nullable(x), withoutNull(x),
      repeated(x), guarded(x, true), guarded(x, false), asObject(x), statement(x),
      scalar(x), await waiting(x)]);
    try {
      print(throwing(x));
    } on StateError catch (e) {
      print(e.message);
    }
  }
  final values = <Object?>[
    Op.add, Op.sub, Op.max, other.Op.add, other.Op.max, Loud.one, Loud.two, Generic.text,
    null, 0, 'add', 1.0,
  ];
  for (final v in values) {
    print([asObject(v), asDynamic(v), asParameter(v), asParameter<Object?>(v),
      other.otherName(v), if (v is Enum) asEnum(v), if (v is Op?) bounded(v),
      if (v is Op?) nullable(v)]);
  }
  print([for (final x in other.Op.values) fromOther(x)]);
  print([for (final x in Op.values) grouped(x)]);
  print([for (final x in [null, ...Op.values]) [for (var n = -1; n < 3; n++) whens(x, n)]]);
  print([nullable(null), withoutNull(null), statement(null), asObject(Loud.one),
    asObject(1), asObject(null)]);
  print([for (final x in Loud.values) x.text]);
  print([for (final x in Generic.values) x.shown]);
}
