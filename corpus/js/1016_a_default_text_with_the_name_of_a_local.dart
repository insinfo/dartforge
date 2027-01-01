// The default value of a parameter is a text with the name of a local of the
// function around it, which changes while the closure waits: the value of the
// local is the one of before the `await`.
Future<void> main() async {
  var x = 1;
  Future<int> bump() async {
    x = 100;
    return 5;
  }

  Future<int> plain() async => x + await bump();
  Future<int> positional([String s = 'x']) async => x + await bump() + s.length;
  Future<int> named({String s = 'the x of (x)'}) async => x + await bump() + s.length;
  Future<int> own([int x = 2]) async {
    final before = x + await bump();
    x = 7;
    return before * 10 + x;
  }

  print(await plain());
  x = 1;
  print(await positional());
  x = 1;
  print(await named());
  x = 1;
  print(await own());
}
