// A receiver whose type is a promoted type variable (`D & OnChange`, from
// `is` on a local of type `D`): the member is the promoted type's, declared by
// a plain class, not a member of the native hierarchy (`Object`'s bound), so
// it is accessed by name. Method, getter, setter, compound assignment,
// operator, index, cascade, tear-off, callable object, promotion of a nullable
// variable, an extension on the promoted type, and a native promoted type.
abstract interface class OnChange {
  void changed(Map<String, int> changes);
}

abstract interface class Box {
  int get size;
  set size(int v);
  int operator +(int other);
  int operator [](int i);
  void operator []=(int i, int v);
  int call(int x);
  int operator -();
  int operator ~();
}

class Impl implements OnChange, Box {
  @override
  int size = 3;
  final List<int> cells = [10, 20, 30];
  @override
  void changed(Map<String, int> changes) => print('changed $changes');
  @override
  int operator +(int other) => size + other;
  @override
  int operator [](int i) => cells[i];
  @override
  void operator []=(int i, int v) => cells[i] = v;
  @override
  int operator -() => -size;
  @override
  int operator ~() => 100 + size;
  @override
  int call(int x) => x * size;
}

extension on Box {
  String describe() => 'box of $size';
}

class Ref<D> {
  Ref(this.instance);
  final D instance;

  void notify(Map<String, int>? changes) {
    final i = instance;
    if (changes != null && i is OnChange) {
      i.changed(changes);
      final tearOff = i.changed;
      tearOff({'t': 1});
      void later() => i.changed({'closure': 2});
      later();
    } else {
      print('no hook on ${i is String ? i.length : i}');
    }
  }

  void box() {
    final i = instance;
    if (i is! Box) return;
    print(i.size);
    i.size = 4;
    i.size += 2;
    i.size++;
    print(i.size);
    print(i + 1);
    print([-i, ~i]);
    print(i[1]);
    i[1] = 21;
    i[1] += 4;
    print(i[1]);
    i
      ..size = 2
      ..[0] = 5;
    print(i[0]);
    print(i(8));
    print(i.describe());
  }
}

int total<T>(T x) {
  if (x is List<int>) {
    x.add(4);
    x[0] = 9;
    return x.length + x[0] + x.fold(0, (a, b) => a + b);
  }
  if (x is int) return x + 1;
  return x is String ? x.length : -1;
}

void main() {
  Ref<Impl>(Impl()).notify({'a': 1});
  Ref<Object?>(Impl()).notify({'b': 2});
  Ref<Object>('text').notify({'c': 3});
  Ref<int?>(null).notify({});
  Ref<Object>(Impl()).box();
  print(total([1, 2, 3]));
  print(total(41));
  print(total('four'));
  print(total(null));
}
