import 'package:ngx_next/core.dart' as core;

class Todo {
  final done = core.signal(3);
  int raw = 4;
  final core.WritableSignal<int> typed = core.signal(5);
  late final int assigned;
  final fixed = 1;
  int get computedOnly => 1;
}

core.WritableSignal<int> make() => core.signal(7);

class State {
  final todo = Todo();
  final todos = [Todo()];
  final current = core.signal(Todo());
  final Map<String, Todo> byName = {'a': Todo()};
  core.WritableSignal<int> get getter => count;
  final count = core.signal(6);
  final made = make();
  final unknown = make;
  Todo? maybe;
  List<Todo> list() => todos;
}

abstract class Base {
  final inherited = core.signal(8);
  int plain = 9;
  final untyped = [core.signal(10)].first;
  Object? pick(Object? value) => value;
}

mixin Mixed {
  final mixed = core.signal(1);
  set writeOnly(int v) {}
}
