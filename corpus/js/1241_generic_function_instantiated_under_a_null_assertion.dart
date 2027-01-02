// The operand of `e!` has the nullable context: it is the operand that the context
// instantiates, in whatever form it is written.
typedef Same = T Function<T>(T);

T id<T>(T x) => x;
T other<T>(T y) => y;
S named<S extends Object?>(S x, {int n = 0}) => x;

class Box {
  Box(this._f);
  final Object? _f;
}

class Held {
  Held(this.f, this.all);
  Same? f;
  final List<Same?> all;
  Same? make() => f;
  Same? operator [](int i) => all[i];
  Same get sure => id;
}

class Callable {
  R call<R>(R x) => x;
}

void promoted(Box box, Object? o) {
  if (box._f is Same?) {
    int Function(int) g = box._f!;
    print(g(1));
  }
  while (o is Same?) {
    int Function(int) g = o!;
    print(g(2));
    g = (o)!;
    print(g(3));
    break;
  }
}

void selectors(Held h, Held? none) {
  int Function(int) g = h.f!;
  print(g(4));
  g = h[0]!;
  print(g(5));
  g = h.make()!;
  print(g(6));
  g = (h.f)!;
  print(g(7));
  g = (h.f!);
  print(g(8));
  g = h.f!..toString();
  print(g(9));
  int Function(int)? m = none?.f!;
  print(m?.call(10));
  m = none?.sure;
  print(m?.call(11));
  m = none?.make()!;
  print(m?.call(12));
}

Future<void> operands(bool b, Same? f, Same? none, Future<Same?> later) async {
  int Function(int) g = (b ? id : other)!;
  print(g(13));
  g = (none ?? f)!;
  print(g(14));
  g = (b ? id : named)!;
  print(g(15));
  Same? w;
  g = (w = f)!;
  print(g(16));
  g = (await later)!;
  print(g(17));
  g = ((f as Object?) as Same?)!;
  print(g(18));
  g = (switch (b) {
    true => id,
    false => named,
  })!;
  print(g(19));
  final record = (f, 1);
  g = record.$1!;
  print(g(20));
  final c = <Callable?>[Callable()].first;
  g = c!;
  print(g(21));
  print([1].map<int>(f!).toList());
}

void repeated(bool b, Held h) {
  int Function(int) g = (b ? id : other)!!;
  print('${g(25)} ${g is Same}');
  g = ((b ? id : named)!)!;
  print('${g(26)} ${g is Same}');
  g = (switch (b) { true => id, false => other })!!!;
  print('${g(27)} ${g is Same}');
  g = h.f!!;
  print('${g(28)} ${g is Same}');
  g = id!!;
  print('${g(29)} ${g is Same}');
  g = (b ? (id)! : other)!;
  print('${g(30)} ${g is Same}');
}

// A literal keeps its own signature: the instantiation is that of the whole.
void literals(bool b) {
  int Function(int, int) g = (b ? (<T>(T x, y) => x) : null)!;
  print('${g is int Function(int, String)} ${g(32, 1)}');
  g = (b ? (<T>(T x, y) => x) : (<T>(T x, y) => x))!!;
  print('${g is int Function(int, String)} ${g(33, 1)}');
}

int Function(int) returned(Same? f) => f!;

Future<int Function(int)> waited(Held h) async => h.f!;

Future<int Function(int)> waitedOperand(bool b) async {
  return (b ? id : other)!;
}

void main() async {
  final held = Held(id, [id]);
  promoted(Box(id), id);
  selectors(held, held);
  selectors(held, null);
  for (final b in [true, false]) {
    await operands(b, id, null, Future.value(id));
    print((await waitedOperand(b))(22));
  }
  repeated(true, held);
  repeated(false, held);
  literals(true);
  print(returned(id)(23));
  print((await waited(held))(24));
  try {
    promoted(Box(1), null);
  } on TypeError {
    print('null');
  }
  try {
    returned(null);
  } on TypeError {
    print('null');
  }
}
