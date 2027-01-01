// ddc-wrong: dartdevc 3.6.2 reads a nullable `late` local as not initialized when it is the variable of a `for-in` (UP130); the VM and dart2js are right.
// late locals: null, no value, and a function that returns nothing
int calls = 0;
void nothing() {
  calls++;
}

T twice<T>(T Function() f) {
  late final T v = f();
  v;
  return v;
}

String err(void Function() f) {
  try {
    f();
    return 'ok';
  } on Error catch (e) {
    // dart2js leaves the name out of the message.
    return '$e'.contains('already') ? 'assigned twice' : 'no value';
  }
}

void main() {
  final dynamic f = nothing;
  void Function() v = nothing;
  late final Object? a = f();
  print([a, a, calls]);
  late final Object? b;
  if (calls > 0) b = f();
  print(err(() => b = 1));
  print(b);
  late Object? c = f();
  print([c, c, calls]);
  c = 3;
  print(c);
  c = f();
  print([c, c, calls]);
  late int? d;
  print(err(() => print(d)));
  if (calls > 99) d = 1;
  print(err(() => print(d)));
  d = null;
  print(d);
  late dynamic e;
  print(err(() => print(e)));
  e = f();
  print('$e $calls');
  late final int? g = calls > 0 ? null : calls++;
  print([g, g, calls]);
  print(twice<Object?>(() => f()));
  print(twice<void>(v) as dynamic);
  print(calls);
  late String? h;
  for (h in ['x', null]) {
    print(h);
  }
  late Object? i, j;
  (i, j) = (f(), null);
  print('$i $j');
  [i, j] = [null, f()];
  print('$i $j');
  late final Object? k;
  if (calls > 0) (k, _) = (f(), 1);
  print('$k ${err(() => k = 2)}');
  late int? n;
  n = null;
  n ??= 4;
  n++;
  print(n);
  late final x = () {
    calls++;
    return null;
  }();
  final before = calls;
  print([x, x, calls - before]);
  late final Object? z;
  void set() => z = f();
  set();
  print('$z ${err(set)}');
}
