// A `const` local is its value: locals of one name in two functions, blocks,
// closures or libraries are different constants, and the generic function that
// each one holds is instantiated as itself. The compiler may not know a constant
// by the text that reads it.
import 'other.dart' as other;
import 'shapes.dart';

IntFunction one() {
  const c = plain;
  IntFunction f = c;
  return f;
}

IntFunction two() {
  const c = typed;
  IntFunction f = c;
  return f;
}

IntFunction three() {
  const c = Box.member;
  return c;
}

IntFunction again() {
  const c = plain, d = c;
  return d;
}

List<IntFunction> blocks() {
  final all = <IntFunction>[];
  {
    const c = plain;
    all.add(c);
  }
  {
    const c = typed;
    all.add(c);
    {
      const c = third;
      all.add(c);
    }
    all.add(c);
  }
  const c = Box.member;
  all.add(c);
  return all;
}

List<IntFunction> closures() {
  const c = plain;
  final all = <IntFunction>[
    () {
      const c = typed;
      IntFunction f = c;
      return f;
    }(),
    () {
      const c = third;
      IntFunction g() => c;
      return g();
    }(),
    c,
  ];
  IntFunction inner() {
    const c = third;
    return c;
  }

  all.add(inner());
  for (final i in [0, 1]) {
    const c = typed;
    if (i == 1) all.add(c);
  }
  return all;
}

// The type arguments come from the scope: not a constant instantiation.
int Function(T) scoped<T>() {
  const c = typed;
  int Function(T) f = c;
  return f;
}

int Function(T) scopedOther<T>() {
  const c = plain;
  int Function(T) f = c;
  return f;
}

int explicit() {
  const c = typed;
  final f = c<int>;
  return f(1) + c<String>('x');
}

int explicitOther() {
  const c = plain;
  final f = c<int>;
  return f(1) + c<String>('x');
}

const bool yes = true;

IntFunction chosen() {
  const b = yes;
  const c = b ? typed : plain;
  return c;
}

IntFunction chosenOther() {
  const b = !yes;
  const c = b ? typed : plain;
  return c;
}

IntFunction chosenInside() {
  const b = yes;
  const IntFunction f = b ? third : plain;
  return f;
}

IntFunction chosenInsideOther() {
  const b = !yes;
  const IntFunction f = b ? third : plain;
  return f;
}

Maker<int> makerFirst() {
  const c = Box.first;
  return c;
}

Maker<int> makerSecond() {
  const c = Box.second;
  return c;
}

List<IntFunction> list() {
  const c = plain;
  const l = <IntFunction>[c, typed];
  return l;
}

List<IntFunction> listOther() {
  const c = third;
  const l = <IntFunction>[c, typed];
  return l;
}

(IntFunction, int) record() {
  const c = plain, n = 1;
  const (IntFunction, int) r = (c, n);
  return r;
}

(IntFunction, int) recordOther() {
  const c = third, n = 2;
  const (IntFunction, int) r = (c, n);
  return r;
}

int parameter([IntFunction c = plain]) => c(0);
int parameterOther([IntFunction c = typed]) => c(0);
int named({IntFunction c = third}) => c(0);

class Holder {
  final IntFunction c;
  const Holder([this.c = plain]);
  const Holder.other([this.c = typed]);
  static const f = third;
  IntFunction get held {
    const c = Holder.f;
    return c;
  }

  IntFunction method() {
    const c = typed;
    return c;
  }
}

Future<IntFunction> later() async {
  const c = third;
  await null;
  IntFunction f = c;
  return f;
}

Iterable<IntFunction> each() sync* {
  const c = plain;
  yield c;
  {
    const c = typed;
    yield c;
  }
}

void main() async {
  final all = <String, IntFunction>{
    'one': one(),
    'two': two(),
    'three': three(),
    'again': again(),
    'other': other.pick(),
    'other same': other.pickSame(),
    'chosen': chosen(),
    'chosen other': chosenOther(),
    'chosen inside': chosenInside(),
    'chosen inside other': chosenInsideOther(),
    'held': const Holder().held,
    'method': const Holder().method(),
    'default': const Holder().c,
    'default other': const Holder.other().c,
    'later': await later(),
  };
  for (final (i, f) in blocks().indexed) {
    all['block $i'] = f;
  }
  for (final (i, f) in closures().indexed) {
    all['closure $i'] = f;
  }
  for (final (i, f) in each().indexed) {
    all['each $i'] = f;
  }
  for (final (i, f) in [...list(), ...listOther()].indexed) {
    all['list $i'] = f;
  }
  all.forEach((name, f) => print('$name: ${f(0)}'));
  print('${scoped<int>()(1)} ${scoped<String>()('x')}');
  print('${scopedOther<int>()(1)} ${scopedOther<String>()('x')}');
  print('${explicit()} ${explicitOther()}');
  print(
      '${makerFirst()(5).made} ${makerSecond()(5).made} ${other.maker()(5).made}');
  print(
      '${record().$1(0)} ${record().$2} ${recordOther().$1(0)} ${recordOther().$2}');
  print('${parameter()} ${parameterOther()} ${named()}');
}
