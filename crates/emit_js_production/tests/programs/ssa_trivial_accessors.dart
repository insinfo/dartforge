// Members that only pass on to the fields of another object, and lists that can
// only be arrays: with the SSA pipeline no call of a member of either stays
// (`tests/ssa.rs` counts them).
import 'dart:collection';

final List<Data> freePool = [];

/// Not every `List` of the program is an array.
class Rows extends ListBase<int> {
  @override
  int length = 3;
  @override
  int operator [](int i) => i;
  @override
  void operator []=(int i, int value) {}
}

@pragma('dart2js:never-inline')
String listed(List<int> l) => '${l.isEmpty} ${l.length} ${l[1]}';

@pragma('dart2js:never-inline')
Data borrow() => freePool.isEmpty ? Data() : freePool.removeLast();

@pragma('dart2js:never-inline')
void giveBack(Data d) {
  if (freePool.length < 4) freePool.add(d);
}

@pragma('dart2js:never-inline')
int inPool() {
  var n = freePool.isNotEmpty ? 100 : 0;
  for (final d in freePool) {
    n += d.flags;
  }
  return n;
}

class Data {
  int flags = 0;
  String? label;
  Data? next;
}

class Holder {
  final Data _data = Data();

  int get flagsPassed => _data.flags;
  set flagsPassed(int value) => _data.flags = value;

  int get _hiddenPassed => _data.flags;
  set _hiddenPassed(int value) => _data.flags = value;

  String? get labelPassed {
    return _data.label;
  }

  set labelPassed(String? value) {
    _data.label = value;
  }

  Data? get nextPassed => _data.next;
  set nextPassed(Data? value) => _data.next = value;

  void inside(int bit) {
    flagsPassed = flagsPassed | bit;
    _hiddenPassed = _hiddenPassed & ~1;
    labelPassed = 'inside $flagsPassed';
    try {
      flagsPassed += 2;
      if (bit > 4) throw 'bit';
      nextPassed = null;
    } catch (e) {
      _hiddenPassed++;
      labelPassed = '$labelPassed $e';
    } finally {
      nextPassed ??= Data();
      labelPassed = null;
    }
  }
}

class Other extends Holder {}

@pragma('dart2js:never-inline')
String outside(Holder h, int n) {
  for (var i = 0; i < n; i++) {
    h.flagsPassed = h.flagsPassed + i;
    h._hiddenPassed ^= i;
    h.labelPassed = 'n$i';
  }
  return '${h.flagsPassed} ${h._hiddenPassed} ${h.labelPassed} ${h.nextPassed == null}';
}

void main() {
  print(listed(Rows()) + listed([7, 8]));
  for (final h in [Holder(), Other()]) {
    h.inside(4);
    print(outside(h, 5));
    h.inside(8);
    print(outside(h, 2));
    giveBack(borrow()..flags = 3);
    giveBack(Data());
    print('${inPool()} ${freePool.length}');
  }
}
