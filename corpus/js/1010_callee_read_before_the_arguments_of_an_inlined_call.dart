// An argument of a function written in place is read before any code of its body,
// also when that code is what gives the function the body calls: a getter, a
// variable with an initializer, a `call` of an extension (JS251).

C? current;
void Function()? also;

int same(int v) => v;
bool yes() => true;
bool no() => false;

int change(int v) {
  current!.x = 2;
  current!.f = no;
  also?.call();
  return v;
}

bool changes() => change(1) == 1;

int Function(int) get pick {
  change(0);
  return same;
}

bool Function(bool) get pickBool {
  current!.b = false;
  return (v) => v;
}

int Function(int) start(int Function(int) f) {
  change(0);
  return f;
}

int Function(int) variable = start(same);
final int Function(int) finalVariable = start(same);
const int Function(int) constant = same;

class S {
  static int Function(int) field = start(same);
  static int Function(int) get getter => start(same);
}

class T {
  const T();
}

extension on T {
  int Function(int) get call => start(same);
}

extension type E(int i) {
  int Function(int) get call => start(same);
}

class M {
  const M();
  int call(int v) => change(v);
}

class Box {
  final int v;
  Box(this.v);
  String toString() => 'Box($v)';
}

extension type Id(int v) {}

@pragma('dart2js:prefer-inline')
int byGetter(int v) => pick(v);

@pragma('dart2js:prefer-inline')
int byVariable(int v) => variable(v);

@pragma('dart2js:prefer-inline')
int byFinalVariable(int v) => finalVariable(v);

@pragma('dart2js:prefer-inline')
int byConstant(int v) => constant(v);

@pragma('dart2js:prefer-inline')
int byFunction(int v) => change(v);

@pragma('dart2js:prefer-inline')
Box byClass(int v) => Box(v);

@pragma('dart2js:prefer-inline')
Id byExtensionType(int v) => Id(v);

@pragma('dart2js:prefer-inline')
int byParameter(int Function(int) f, int v) => f(v);

@pragma('dart2js:prefer-inline')
bool lateParameter(bool Function() f) => changes() && f();

@pragma('dart2js:prefer-inline')
int byExtension(T t, int v) => t(v);

@pragma('dart2js:prefer-inline')
int byCallOfExtensionType(E e, int v) => e(v);

@pragma('dart2js:prefer-inline')
int byMethod(M m, int v) => m(v);

@pragma('dart2js:prefer-inline')
bool either(bool v) => pickBool(false) || v;

@pragma('dart2js:prefer-inline')
bool negated(bool v) => !pickBool(v);

@pragma('dart2js:prefer-inline')
int nested(int v) => same(pick(v));

@pragma('dart2js:prefer-inline')
int twice(int v) => byGetter(v);

class C {
  int x = 1;
  bool b = true;
  bool Function() f = yes;
  T t = const T();
  E e = E(3);
  M m = const M();

  void run(String name, Object? Function() body) {
    x = 1;
    b = true;
    f = yes;
    print('$name: ${body()} x=$x b=$b f=${f()}');
  }

  void all() {
    run('getter', () => byGetter(x));
    run('variable', () => byVariable(x));
    run('variable again', () => byVariable(x));
    run('final variable', () => byFinalVariable(x));
    run('constant', () => byConstant(x));
    run('function', () => byFunction(x));
    run('class', () => byClass(x));
    run('extension type', () => byExtensionType(x));
    run('parameter', () => byParameter(change, x));
    run('late parameter', () => lateParameter(f));
    run('extension', () => byExtension(t, x));
    run('call of an extension type', () => byCallOfExtensionType(e, x));
    run('method', () => byMethod(m, x));
    run('either', () => either(b));
    run('negated', () => negated(b));
    run('nested', () => nested(x));
    run('twice', () => twice(x));
  }

  // The same reads, straight in a method.
  void direct() {
    x = 1;
    print(byGetter(x));
    x = 1;
    f = yes;
    print(lateParameter(f));
    x = 1;
    print(byExtension(t, x));
    x = 1;
    print('${S.field(x)} ${S.getter(x)}');
  }
}

void main() {
  final c = C();
  current = c;
  c.all();
  c.direct();
  // A local that a closure changes.
  var local = 1;
  int Function(int) take() {
    local = 2;
    return same;
  }

  print(byParameter(take(), local));
  also = () => local++;
  print(byGetter(local));
  print(byParameter(same, local));
  print(byExtension(const T(), local));
  print(local);
}
