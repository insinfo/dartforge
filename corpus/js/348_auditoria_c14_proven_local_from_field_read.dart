// Change (1): `final k = <proven array read>` makes `k` a proven array, kept
// across promotion. Cases: a nullable non-final field (fresh lists or
// null) read into a final local, used with null-aware operators while it
// is null, after the field is reassigned, promoted by `!= null`, `== null`
// early return and `is`, copied to another final local, read from a non-
// `this` receiver, index out of range and `length = ` changes.

class Node {
  List<int>? kids;
  List<String> names = [];
  List<num> nums = [];

  void reset() => kids = null;
  void make() => kids = [];
}

int countKids(Node n) {
  final k = n.kids;
  if (k != null) {
    k.add(0);
    return k.length;
  }
  return -1;
}

String nullAware(Node n) {
  final k = n.kids;
  k?.add(1);
  final len = k?.length;
  final empty = k?.isEmpty;
  final notEmpty = k?.isNotEmpty;
  return '$len $empty $notEmpty ${k?[0]}';
}

String earlyReturn(Node n) {
  final k = n.kids;
  if (k == null) return 'null';
  k.add(2);
  final copy = k;
  copy.add(3);
  return '${copy.length} ${k.length} ${copy.last}';
}

String isPromotion(Node n) {
  final k = n.kids;
  if (k is List<int>) {
    return 'list ${k.length}';
  }
  return 'not list';
}

String afterReassign(Node n) {
  final k = n.kids;
  n.kids = [7, 8, 9];
  return '${k?.length} ${n.kids!.length}';
}

String range(Node n) {
  final k = n.kids;
  if (k != null) {
    try {
      return '${k[5]}';
    } on RangeError {
      return 'RangeError';
    }
  }
  return 'null';
}

String lengthSet(Node n) {
  final k = n.kids;
  if (k == null) return 'null';
  k.length = 0;
  k.add(4);
  return '${k.length} ${k[0]}';
}

String loop(Node n) {
  final k = n.kids;
  var s = 0;
  for (final x in k ?? const <int>[]) {
    s += x;
  }
  if (k != null) {
    for (var i = 0; i < k.length; i++) {
      s += k[i];
    }
  }
  return '$s';
}

String names(Node n) {
  final ns = n.names;
  ns.add('x');
  return '${ns.length} ${ns[0]}';
}

String nums(Node n) {
  final xs = n.nums;
  try {
    xs.add(1.5);
    return 'ok ${xs.length}';
  } on TypeError {
    return 'TypeError';
  }
}

String closureCapture(Node n) {
  final k = n.kids;
  final f = () => k?.length;
  n.kids = null;
  return '${f()}';
}

void main() {
  final n = Node();
  print(['count null', countKids(n)]);
  print(['nullAware null', nullAware(n)]);
  print(['early null', earlyReturn(n)]);
  print(['is null', isPromotion(n)]);
  print(['range null', range(n)]);
  n.make();
  print(['count', countKids(n)]);
  print(['nullAware', nullAware(n)]);
  print(['early', earlyReturn(n)]);
  print(['is', isPromotion(n)]);
  print(['range', range(n)]);
  print(['lengthSet', lengthSet(n)]);
  print(['loop', loop(n)]);
  print(['afterReassign', afterReassign(n)]);
  print(['closure', closureCapture(n)]);
  n.reset();
  print(['afterReset', afterReassign(n)]);
  print(['names', names(n)]);
  print(['nums', nums(n)]);
}
