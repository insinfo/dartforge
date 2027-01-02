import 'dart:async';

int add(int a) => a + 1;
Future<int> own(int i) async => i;
Future<int> two(int i) async => await own(i) + 1;

class Mine implements Future<int> {
  final Future<int> f;
  Mine(this.f);
  Future<R> then<R>(FutureOr<R> onValue(int value), {Function? onError}) =>
      f.then<R>(onValue, onError: onError);
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> main(List<String> args) async {
  final kind = const String.fromEnvironment('kind', defaultValue: 'value');
  const n = int.fromEnvironment('n', defaultValue: 300000);
  var s = 0;
  final ready = Future<int>.value(1);
  for (var i = 0; i < n; i++) {
    switch (kind) {
      case 'value':
        s += await (i as FutureOr<int>);
      case 'ready':
        s += await ready;
      case 'fresh':
        s += await Future<int>.value(i);
      case 'own':
        s += await own(i);
      case 'two':
        s += await two(i);
      case 'then':
        s += await ready.then(add);
      case 'mine':
        s += await Mine(ready);
    }
  }
  print(s);
}
