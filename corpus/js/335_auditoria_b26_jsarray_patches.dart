// Attacks: the JSArray SDK patches (219d5614, sdk_patches.rs): add and
// removeLast test `fixed$length` in place, isEmpty/isNotEmpty read the JS
// length. Covers every non-growable kind (const, List.unmodifiable,
// List.filled/generate/of/from with growable:false, toList(growable:false),
// List.empty(), jsonDecode'd lists), check order (fixed AND empty ->
// UnsupportedError before RangeError), covariant argument checks, dynamic
// dispatch and tear-offs of add/removeLast.
import 'dart:convert';

String run(void Function() f) {
  try {
    f();
    return 'ok';
  } on UnsupportedError {
    return 'Unsupported';
  } on RangeError {
    return 'Range';
  } on TypeError {
    return 'Type';
  }
}

void main() {
  final kinds = <String, List<int>>{
    'growable': [1],
    'const': const [1],
    'unmodifiable': List.unmodifiable([1]),
    'filled': List.filled(1, 1),
    'filledGrowable': List.filled(1, 1, growable: true),
    'generate': List.generate(1, (i) => i, growable: false),
    'of': List.of([1], growable: false),
    'from': List.from([1], growable: false),
    'toList': [1].toList(growable: false),
    'emptyFixed': List.empty(),
    'emptyGrowable': List.empty(growable: true),
    'constEmpty': const [],
    'json': (jsonDecode('[1]') as List).cast<int>().toList(),
  };
  kinds.forEach((name, l) {
    final a = run(() => l.add(2));
    final r1 = run(() => l.removeLast());
    final r2 = run(() => l.removeLast());
    final r3 = run(() => l.removeLast());
    print('$name add:$a rl:$r1,$r2,$r3 len:${l.length} '
        'empty:${l.isEmpty} notEmpty:${l.isNotEmpty}');
  });
  final List<num> cov = <int>[1];
  print(run(() => cov.add(1.5)));
  print(cov);
  dynamic dyn = <String>['a'];
  print(run(() => dyn.add(3)));
  print(run(() => dyn.add('b')));
  print(run(() => (const <int>[] as dynamic).add(1)));
  print(run(() => (List<int>.filled(0, 0) as dynamic).removeLast()));
  final void Function(int) adder = <int>[].add;
  print(run(() => adder(1)));
  final void Function(int) fixedAdder = List<int>.filled(1, 0).add;
  print(run(() => fixedAdder(1)));
  final int Function() rl = <int>[].removeLast;
  print(run(rl));
  final growable = <int>[];
  print('${growable.isEmpty} ${growable.isNotEmpty}');
  growable.length = 0;
  growable.add(1);
  print('${growable.isEmpty} ${growable.isNotEmpty} ${growable.removeLast()} ${growable.isEmpty}');
  final Iterable<int> it = [1, 2];
  print('${it.isEmpty} ${it.isNotEmpty}');
  final sub = [1, 2, 3].sublist(3);
  print('${sub.isEmpty} ${run(() => sub.removeLast())}');
}
