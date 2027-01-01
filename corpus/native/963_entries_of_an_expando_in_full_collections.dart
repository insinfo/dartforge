// What an expando and a weak reference hold while full collections run: a value
// that only the entry holds, keys that die and keys that stay, integers and
// objects as values, and a table that grows. The expando, the keys and the lists
// around it are held only by local variables.
int onlyTheEntry(int n) {
  final x = Expando<List<int>>(), key = Object();
  var wrong = 0;
  for (var i = 0; i < n; i++) {
    x[key] = [i];
    final junk = [i, i];
    if (x[key]!.single != i || junk.length != 2) wrong++;
  }
  return wrong;
}

int keysThatDie(int n) {
  final x = Expando<int>();
  for (var i = 0; i < n; i++) {
    x[Object()] = i;
  }
  var found = 0;
  for (var i = 0; i < n; i++) {
    if (x[Object()] != null) found++;
  }
  return found;
}

int keysThatStay<T extends Object>(int n, T Function(int) value) {
  final x = Expando<T>(), keys = List.generate(n, (_) => Object());
  for (var i = 0; i < n; i++) {
    x[keys[i]] = value(i);
  }
  var wrong = 0;
  for (var i = 0; i < n; i++) {
    if ('${x[keys[i]]}' != '${value(i)}') wrong++;
  }
  return wrong;
}

String weak(int n) {
  final kept = [7], toKept = WeakReference(kept);
  for (var i = 0; i < n; i++) {
    WeakReference([i]);
  }
  return '${toKept.target} $kept ${identical(toKept.target, kept)}';
}

// The value holds its own key: the entry does not keep the two alive, and a key
// held outside keeps them.
int valueThatHoldsTheKey(int n) {
  final x = Expando<List<Object>>();
  final kept = Object();
  x[kept] = [kept, 'kept'];
  for (var i = 0; i < n; i++) {
    final key = Object();
    x[key] = [key, i];
  }
  final value = x[kept]!;
  return identical(value[0], kept) && value[1] == 'kept' ? 0 : 1;
}

// A boxed `bool`, and one object as the value of two keys.
String valuesOfAnyKind(int n) {
  final flags = Expando<bool>(), shared = Expando<List<int>>();
  final a = Object(), b = Object(), list = [1];
  flags[a] = true;
  flags[b] = false;
  shared[a] = list;
  shared[b] = list;
  var live = <List<Object?>>[];
  for (var k = 0; k < 4; k++) {
    live = [
      for (var i = 0; i < n; i++) [i, live.length]
    ];
  }
  flags[a] = !flags[a]!;
  return '${flags[a]} ${flags[b]} ${identical(shared[a], shared[b])} ${live.length}';
}

void main() {
  print(onlyTheEntry(300));
  print(keysThatDie(2000));
  print(keysThatStay<int>(400, (i) => i));
  print(keysThatStay<Object>(400, (i) => [i, '$i']));
  print(weak(2000));
  print(valueThatHoldsTheKey(1000));
  print(valuesOfAnyKind(200000));
}
