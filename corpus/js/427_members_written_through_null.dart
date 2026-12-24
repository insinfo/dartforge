// A variable promoted to `Null`: what `?.` and `?..` write is a member of `Never`,
// and neither the value nor the write runs. The same for a receiver of type `Never`.
class A {
  int f = 7;
  A? next;
  int operator [](int i) => i;
  void operator []=(int i, int v) => print('set $i $v');
}

int value(String s) {
  print('value $s');
  return 3;
}

A make(String s) {
  print('make $s');
  return A();
}

Never stop(String s) => throw s;

void attempt(void Function() f) {
  try {
    f();
    print('no error');
  } catch (e) {
    print('caught $e');
  }
}

void statements(A? q) {
  if (q is A) return;
  q?.f = value('plain');
  q?.f += value('compound');
  q?.f ??= value('if null');
  q?.f++;
  --q?.f;
  q?[value('index')] = value('element');
  q?[value('index')] += value('element');
  q?[value('index')]++;
  q?..f = value('cascade');
  q
    ?..f += value('cascade')
    ..next = make('cascade');
  q?.next = make('object');
  q?.next ??= make('object, if null');
  q?.next?.next = make('chain');
  q?.next?.next ??= make('chain, if null');
  q?.next!.f = value('chain, checked');
  q?.next?.f += value('chain, compound');
  q?.next?.f++;
  q?.next?[value('index')] = value('chain, element');
  print('done $q');
}

void values(A? q) {
  if (q is A) return;
  print(q?.f = value('plain'));
  print(q?.f += value('compound'));
  print(q?.f ??= value('if null'));
  print(q?.f++);
  print(--q?.f);
  print(q?[value('index')] = value('element'));
  print(q?[value('index')]++);
  print(q?..f = value('cascade'));
  print(q?.next = make('object'));
  print(q?.next?.next ??= make('chain'));
}

// Not promoted: the same forms, with an object and with null.
void written(A? q) {
  q?.f = value('plain');
  q?.f += value('compound');
  q?.f++;
  q?[value('index')] = value('element');
  q?.next = make('object');
  q?.next?.next ??= make('chain');
  q?.next?.f += value('chain');
  print('${q?.f} ${q?.next?.f} ${q?.next?.next?.f}');
}

void main() {
  statements(null);
  values(null);
  written(null);
  written(A());
  attempt(() => stop('plain').f = value('plain'));
  attempt(() => stop('compound').f += value('compound'));
  attempt(() => stop('if null').f ??= value('if null'));
  attempt(() => stop('++').f++);
  attempt(() => stop('element')[value('index')] = value('element'));
  attempt(() => stop('compound element')[value('index')] += value('element'));
}
