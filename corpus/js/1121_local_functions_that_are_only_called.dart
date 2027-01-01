// A local function that the program only calls has no function type in
// production; one that is a value somewhere keeps it. By name: `shared` is only
// called in one function and a value in another.
import 'dart:async';

int simple(List<int> values) {
  int twice(int x) => x * 2;
  var sum = 0;
  for (final v in values) {
    sum += twice(v);
  }
  return sum;
}

String generic() {
  String show<T extends Object>(T value, [T? other]) => '$T $value $other';
  return '${show(1)} ${show<num>(1, 2)} ${show('a', 'b')}';
}

String parameters() {
  String f(int a, {int b = 2, required String c}) => '$a $b $c';
  String g(int a, [int b = 3, int? c]) => '$a $b $c';
  return '${f(1, c: 'x')} ${f(c: 'y', 1, b: 5)} ${g(1)} ${g(1, 2, 4)}';
}

int recursive(int n) {
  int fib(int k) => k < 2 ? k : fib(k - 1) + fib(k - 2);
  return fib(n);
}

Iterable<int> lazy(int n) {
  Iterable<int> values() sync* {
    for (var i = 0; i < n; i++) {
      yield i * i;
    }
  }

  return values();
}

Future<int> waits() async {
  Future<int> next(int x) async {
    await null;
    return x + 1;
  }

  Stream<int> both() async* {
    yield await next(1);
    yield await next(5);
  }

  var sum = 0;
  await for (final v in both()) {
    sum += v;
  }
  return sum;
}

int calledInShared() {
  int shared(int x) => x + 1;
  return shared(1);
}

String valueInShared() {
  int shared(int x) => x + 1;
  final Object o = shared;
  return '${o is int Function(int)} ${o is String Function(String)}';
}

T apply<T>(T Function(T) f, T value) => f(value);

String values() {
  final out = <Object>[];
  int passed(int x) => x + 10;
  out.add(apply<int>(passed, 1));
  num named(num x) => x;
  out.add(named.call(2));
  String called(String s) => s;
  Object? read = called;
  out.add(read is String Function(String));
  T typed<T>(T x) => x;
  final int Function(int) instance = typed;
  out.add(instance(4));
  final explicit = typed<String>;
  out.add(explicit is String Function(String));
  int same(int x) => x;
  out.add(same == same);
  void nothing() {}
  final list = [nothing];
  out.add(list.first is void Function());
  bool selected(int x) => x > 1;
  out.add([1, 2, 3].where(selected).length);
  return out.join(' ');
}

/// Each turn has its own function, which keeps the variable of its turn.
String turns() {
  final out = StringBuffer();
  for (var i = 0; i < 6; i++) {
    int next() => i++;
    next();
    out.write('${next()} ');
  }
  return '$out';
}

Future<void> main() async {
  print(simple([1, 2, 3]));
  print(generic());
  print(parameters());
  print(recursive(10));
  print(lazy(4).join(','));
  print(await waits());
  print(calledInShared());
  print(valueInShared());
  print(values());
  print(turns());
}
