// `dynamic` and `Never` through a prefix of `dart:core`, and `await` as the name
// of local functions and variables of a body that is not asynchronous.
import 'dart:core';
import 'dart:core' as core;

core.dynamic field = 1;
core.List<core.dynamic> list = <core.dynamic>[1, 'a'];
core.Map<core.String, core.Never> nothing = {};

T same<T>(T v) {
  print(T);
  return v;
}

core.Type get type => core.dynamic;

void statements() {
  await(a) {
    print('await $a');
  }

  await(0);
  final twice = await;
  twice(2);
}

void arrow() {
  int await(int a) => a + 1;
  print(await(1));
  print(await(1) + await(2));
}

void variables() {
  var await = 3;
  print(await);
  await = 4;
  await++;
  print(await);
  await.toString();
}

void optional() {
  await([a = 1, b]) => print('$a $b');
  await();
  await(2, 3);
}

Future<void> asynchronous() async {
  await (Future.value(1));
  print(await Future.value(2));
}

void main() {
  print(field);
  print(list);
  print(list is core.List<core.int>);
  print(nothing is core.Map<core.String, core.int>);
  print(core.dynamic);
  print(core.Never);
  print(type == dynamic);
  print(core.dynamic is core.Type);
  same<core.dynamic>(1);
  same<core.List<core.Never>>([]);
  print((1 as core.dynamic) is core.dynamic);
  statements();
  arrow();
  variables();
  optional();
  asynchronous().then((_) => print('done'));
}
