// The instantiation of a `const` local is one object wherever the constant is the
// same, and another one where a local of that name holds another function.
typedef IntFunction = int Function(int);
typedef Maker = Box<int> Function(int);

int plain<T>(T value) => 1;
int typed<T>(T value) => T == int ? 2 : -2;

class Box<T> {
  final T value;
  const Box.first(this.value);
  const Box.second(this.value);
}

IntFunction one() {
  const c = plain;
  return c;
}

IntFunction two() {
  const c = typed;
  return c;
}

IntFunction again() {
  const c = plain, d = c;
  return d;
}

IntFunction chosen() {
  const b = true;
  const c = b ? typed : plain;
  return c;
}

IntFunction inBlocks(bool first) {
  if (first) {
    const c = plain;
    return c;
  }
  const c = typed;
  return () {
    const d = c;
    return d;
  }();
}

Maker makerFirst() {
  const c = Box.first;
  return c;
}

Maker makerSecond() {
  const c = Box.second;
  return c;
}

List<IntFunction> list() {
  const c = plain;
  const l = <IntFunction>[c];
  return l;
}

List<IntFunction> listOther() {
  const c = typed;
  const l = <IntFunction>[c];
  return l;
}

int Function(T) scoped<T>() {
  const c = typed;
  return c;
}

String matched(Object? value) {
  const c = plain;
  const IntFunction f = c;
  return switch (value) { f => 'plain', _ => 'other' };
}

String matchedOther(Object? value) {
  const c = typed;
  const IntFunction f = c;
  return switch (value) { f => 'typed', _ => 'other' };
}

void main() {
  const IntFunction constPlain = plain, constTyped = typed;
  final all = [
    one(),
    two(),
    again(),
    chosen(),
    inBlocks(true),
    inBlocks(false)
  ];
  for (final f in all) {
    print('${f(0)} ${identical(f, constPlain)} ${identical(f, constTyped)} '
        '${f == constPlain} ${f == constTyped}');
  }
  print('${identical(makerFirst(), makerSecond())} '
      '${identical(makerSecond(), makerSecond())}');
  print('${identical(list(), list())} ${identical(list(), listOther())}');
  print('${scoped<int>() == two()} ${scoped<int>() == one()}');
  print(
      '${matched(one())} ${matched(two())} ${matchedOther(one())} ${matchedOther(two())}');
}
