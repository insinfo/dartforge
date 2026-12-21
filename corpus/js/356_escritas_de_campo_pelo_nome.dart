// The production profile proves a non-final list field a growable `JSArray`
// when every write of its NAME, anywhere, stores a fresh untyped list literal
// or `null` (`emit_js/src/field_writes.rs`). Each holder below has one write
// that is not such a literal, through a different form; `add` must then
// behave as on the VM (UnsupportedError on fixed or unmodifiable lists,
// TypeError on a list reified with a narrower element type).

class Fixed {
  List<int> fixedItems = [];
  void reset() => fixedItems = List.filled(2, 0);
  int touch() {
    fixedItems.add(1);
    return fixedItems.length;
  }
}

class FromSdk {
  List<int> sdkItems = [];
  void fromToList(Iterable<int> xs) => sdkItems = xs.toList(growable: false);
  void fromOf(List<int> xs) => sdkItems = List.of(xs, growable: false);
  void fromSublist(List<int> xs) => sdkItems = List.unmodifiable(xs.sublist(0));
  int touch() {
    sdkItems.add(1);
    return sdkItems.length;
  }
}

class Typed {
  List<num> typedItems = [];
  int touch() {
    typedItems.add(1.5);
    return typedItems.length;
  }
}

class ConstHolder {
  List<int> constItems = [];
  int touch() {
    constItems.add(1);
    return constItems.length;
  }
}

class Cascaded {
  List<int> cascadeItems = [];
  int touch() {
    cascadeItems.add(1);
    return cascadeItems.length;
  }
}

class ViaExtension {
  List<int> extItems = [];
  int touch() {
    extItems.add(1);
    return extItems.length;
  }
}

extension SetExt on ViaExtension {
  set extAlias(List<int> v) => extItems = v;
}

class ForInCollection {
  List<int> loopItems = [];
  int touch() {
    loopItems.add(1);
    return loopItems.length;
  }

  List<int> scan(List<List<int>> lists) => [for (loopItems in lists) loopItems.length];
}

class SuperWrite {
  List<int> superItems = [];
  int touch() {
    superItems.add(1);
    return superItems.length;
  }
}

class SuperWriter extends SuperWrite {
  void reset() => super.superItems = const [7];
}

// A local with the field's name: its writes are not the field's, the field
// stays proven, and it still behaves.
class LocalShadow {
  List<int> shadowItems = [];
  int touch() {
    var shadowItems = const [1];
    shadowItems = const [2];
    this.shadowItems.add(shadowItems.first);
    return this.shadowItems.length;
  }
}

String attempt(String name, int Function() f) {
  try {
    return '$name ${f()}';
  } on UnsupportedError {
    return '$name UnsupportedError';
  } on TypeError {
    return '$name TypeError';
  }
}

void main() {
  final f = Fixed();
  print(attempt('fixed before', f.touch));
  f.reset();
  print(attempt('fixed after', f.touch));

  final s = FromSdk();
  print(attempt('sdk before', s.touch));
  s.fromToList([1, 2]);
  print(attempt('toList', s.touch));
  s.fromOf([1]);
  print(attempt('List.of', s.touch));
  s.fromSublist([1, 2, 3]);
  print(attempt('unmodifiable sublist', s.touch));

  final t = Typed();
  print(attempt('typed before', t.touch));
  t.typedItems = <int>[];
  print(attempt('typed int list', t.touch));

  final c = ConstHolder();
  print(attempt('const before', c.touch));
  c.constItems = const [];
  print(attempt('const after', c.touch));

  final k = Cascaded()..cascadeItems = List.generate(1, (i) => i, growable: false);
  print(attempt('cascade', k.touch));

  final e = ViaExtension();
  print(attempt('ext before', e.touch));
  e.extAlias = const [3];
  print(attempt('ext after', e.touch));

  final l = ForInCollection();
  print(attempt('loop before', l.touch));
  print(l.scan([
    [1],
    const [2, 3]
  ]));
  print(attempt('loop after', l.touch));

  final w = SuperWriter();
  print(attempt('super before', w.touch));
  w.reset();
  print(attempt('super after', w.touch));

  final sh = LocalShadow();
  print(attempt('shadow', sh.touch));
  print(attempt('shadow again', sh.touch));
}
