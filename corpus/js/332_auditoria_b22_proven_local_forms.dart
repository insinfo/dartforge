// Attacks: proven final locals (577722bb, body.rs `l.array`). Locals that look
// like `final xs = [...]` but are not: a final local assigned later (definite
// assignment) with a const list, a `late final` local with a literal (lazy,
// side effect order), a local shadowing a proven top-level, a pattern
// declaration, a local initialized from a conditional, and a proven alias of
// another proven local. add on the non-growable ones must throw
// UnsupportedError.

final List<int> shadowed = [];
final log = <String>[];

String tryAdd(String name, List<int> l) {
  try {
    l.add(1);
    return '$name ok ${l.length}';
  } on UnsupportedError {
    return '$name UnsupportedError';
  }
}

String direct(bool c) {
  final List<int> later;
  if (c) {
    later = const [1, 2];
  } else {
    later = [3];
  }
  try {
    later.add(9);
    return 'later ok ${later.length}';
  } on UnsupportedError {
    return 'later UnsupportedError ${later.length}';
  }
}

void main() {
  print(direct(true));
  print(direct(false));

  late final lazyList = [note('init')];
  log.add('before');
  print(lazyList.length);
  print(log);

  final shadowed = const [5];
  try {
    shadowed.add(6);
    print('shadow ok');
  } on UnsupportedError {
    print('shadow UnsupportedError ${shadowed.length}');
  }

  final [first, ...rest] = [1, 2, 3];
  final (a, b) = ([0], const [1]);
  try {
    b.add(2);
    print('pattern ok');
  } on UnsupportedError {
    print('pattern UnsupportedError $first $rest ${a.length}');
  }

  final cond = log.isEmpty ? [1] : const [2];
  print(tryAdd('cond', cond));

  final base = [1, 2];
  final alias = base;
  alias.add(3);
  print('${base.length} ${alias[2]}');

  final fixed = List<int>.filled(2, 0);
  final viaToList = fixed.toList(growable: false);
  print(tryAdd('filled', fixed));
  print(tryAdd('toList fixed', viaToList));
  final sub = [1, 2, 3].sublist(1);
  print(tryAdd('sublist', sub));
  final List<num> nums = [1, 2];
  final casted = nums.cast<int>();
  print(tryAdd('cast', casted));
  final unmod = List<int>.unmodifiable([1]);
  print(tryAdd('unmodifiable', unmod));
  final ofFixed = List<int>.of([1], growable: false);
  print(tryAdd('of fixed', ofFixed));
  print(tryAdd('top', shadowedTop()));
}

List<int> shadowedTop() => shadowed;

int note(String s) {
  log.add(s);
  return log.length;
}
