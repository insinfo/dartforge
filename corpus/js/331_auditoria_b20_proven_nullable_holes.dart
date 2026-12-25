// ddc-wrong: dartdevc 3.6.2 does not find the key null of an identity map with a hole of a list, which is undefined; the VM and dart2js are right.
// Attacks: native index reads on proven arrays (577722bb, expr.rs ->
// emit_index_get on JSArray). Raising the length of a growable List<int?>
// leaves JS holes; a native `xs[i]` yields `undefined` where Dart has null.
// Every observation below must behave as null. Also checks bounds errors of
// the native read and isEmpty/isNotEmpty after length changes.
// (The dartx read had the same hole behaviour; this guards the new path.)

final List<int?> top = [1];

class Grid {
  final List<String?> cells = ['a'];
}

String kind(Object? o) => switch (o) {
      null => 'null',
      int() => 'int',
      _ => 'other',
    };

void main() {
  top.length = 3;
  final local = <int?>[0];
  local.length = 2;
  final g = Grid();
  g.cells.length = 2;
  print(top[1]);
  print('${top[2]}|${local[1]}|${g.cells[1]}');
  print(top[1] == null);
  print(identical(top[1], null));
  print(top[1] ?? 'default');
  print(kind(top[1]));
  print(top[1] is Null);
  print(top[1] is int);
  print(top[1].toString());
  print(top[1].hashCode == null.hashCode);
  print(top[1].runtimeType);
  final m = <int?, String>{null: 'N'};
  print(m[top[1]]);
  final set = <Object?>{null, top[1], local[1], g.cells[1]};
  print(set.length);
  print(top.contains(null));
  print(top.indexOf(null));
  print(top.where((e) => e == null).length);
  print(top);
  print([top[1], local[1]].toString());
  final copy = [for (var i = 0; i < top.length; i++) top[i]];
  print(copy);
  final Object? asObj = top[2];
  print(asObj == null);
  print('${top.isEmpty} ${top.isNotEmpty} ${top.length}');
  local.length = 0;
  print('${local.isEmpty} ${local.isNotEmpty}');
  for (final r in [-1, 3, 4]) {
    try {
      print(top[r]);
    } on RangeError {
      print('RangeError $r');
    }
  }
  try {
    print(local[0]);
  } on RangeError {
    print('RangeError empty');
  }
}
