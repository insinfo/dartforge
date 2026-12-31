// A list that changes size while a search compares its elements: which searches notice it, and what they answer.
import 'dart:collection';

final log = <String>[];

class Noisy {
  final int id;
  final void Function()? onCompare;
  Noisy(this.id, [this.onCompare]);
  @override
  bool operator ==(Object other) {
    log.add('$id==${other is Noisy ? other.id : other}');
    onCompare?.call();
    return other is Noisy && other.id == id;
  }

  @override
  int get hashCode => id;
}

class Shrinking extends ListBase<Object?> {
  final List<Object?> inner;
  int limit;
  Shrinking(this.inner) : limit = inner.length;
  @override
  int get length => limit;
  @override
  set length(int n) => limit = n;
  @override
  Object? operator [](int i) => inner[i];
  @override
  void operator []=(int i, Object? v) => inner[i] = v;
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on ConcurrentModificationError {
    return 'ConcurrentModificationError';
  } on RangeError {
    return 'RangeError';
  } on StateError {
    return 'StateError';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  }
}

void show(String name, Object? Function() body) {
  log.clear();
  final answer = attempt(body);
  print('$name: $answer${log.isEmpty ? '' : ' [${log.join(' ')}]'}');
}

void changes() {
  for (final change in ['grow', 'shrink', 'clear', 'same']) {
    late List<Object> l;
    void act() {
      switch (change) {
        case 'grow':
          if (l.length < 6) l.add(0);
        case 'shrink':
          l.removeLast();
        case 'clear':
          l.clear();
        default:
          l[0] = 5;
      }
    }

    List<Object> fresh() => l = <Object>[Noisy(1, act), Noisy(2), Noisy(3)];
    show('contains $change', () => fresh().contains(Noisy(3)));
    show('indexOf $change', () => fresh().indexOf(Noisy(3)));
    show(
        'any $change',
        () => fresh().any((e) {
              act();
              return false;
            }));
    show(
        'every $change',
        () => fresh().every((e) {
              act();
              return true;
            }));
    show('forEach $change', () => fresh().forEach((e) => act()));
    show(
        'firstWhere $change',
        () => fresh().firstWhere((e) {
              act();
              return false;
            }, orElse: () => 'none'));
    show(
        'fold $change',
        () => fresh().fold<int>(0, (a, e) {
              act();
              return a + 1;
            }));
    show(
        'indexWhere $change',
        () => fresh().indexWhere((e) {
              act();
              return false;
            }));
  }
}

void main() {
  changes();
  final k = Shrinking([Noisy(1), Noisy(2), Noisy(3)]);
  show('own length', () {
    k.inner[0] = Noisy(1, () => k.limit = 1);
    return k.contains(Noisy(3));
  });
  final l = <int?>[5, null, 5, 7, null];
  for (final start in [-3, 0, 3, 5, 9]) {
    show('lastIndexWhere from $start', () => l.lastIndexWhere((e) => e == 5, start));
  }
  // Production JavaScript at -O4 does not check the index, as in dart2js.
  final o = <Object>[1];
  show('out of range', () => o[3] == 1);
  show('negative', () => o[-1] == 1);
}
