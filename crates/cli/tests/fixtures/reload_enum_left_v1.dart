import 'dart:async';

enum Side { left, right, top }

final gate = Completer<void>();
late final Future<List<String>> pending;

/// Suspended while the program is reloaded: the rest of the body is the old one.
Future<String> chosen(Side s) async {
  await gate.future;
  var r = '-';
  switch (s) {
    case Side.left:
      r = 'L';
    case Side.right:
      r = 'R';
    case Side.top:
      r = 'T';
  }
  return '$r ${s == Side.left} ${switch (s) {
    Side.left => 1,
    Side.right => 2,
    _ => 3
  }} ${<Side, int>{Side.left: 1}[s]} ${s.index} ${s.name}';
}

/// A value that only the old body reads, for the first time after the edit.
Future<String> first() async {
  await gate.future;
  return '${Lone.one.index} ${Lone.one}';
}

enum Lone { one, two }

void main() {
  print('main');
  pending = Future.wait([...Side.values.map(chosen), first()]);
  Timer.periodic(const Duration(milliseconds: 100), (_) => tick());
}

void tick() => print('v1 waiting');
