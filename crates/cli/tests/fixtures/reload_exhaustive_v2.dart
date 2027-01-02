import 'dart:async';

sealed class S {}

class B extends S {}

class C extends S {}

enum E { one, two }

final S kept = B();
final E value = E.one;

void main() {
  print('main');
  Timer.periodic(Duration(milliseconds: 25), (t) => tick());
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return 'error';
  }
}

String plain(S s) {
  var out = 'none';
  switch (s) {
    case B():
      out = 'b';
    case C():
      out = 'c';
  }
  return out;
}

int assigned(S s) {
  int x;
  switch (s) {
    case B():
      x = 1;
    case C():
      x = 2;
  }
  return x;
}

String returned(S s) {
  switch (s) {
    case B():
      return 'b';
    case C():
      return 'c';
  }
}

String? nullable(S s) {
  switch (s) {
    case B():
      return 'b';
    case C():
      return 'c';
  }
}

String enums(E e) {
  switch (e) {
    case E.one:
      return 'one';
    case E.two:
      return 'two';
  }
}

int promoted(S s, Object o) {
  switch (s) {
    case B():
      if (o is! String) return 1;
    case C():
      if (o is! String) return 2;
  }
  return o.length;
}

int labelled(S s) {
  int x;
  done:
  {
    switch (s) {
      case B():
        x = 1;
        break done;
      case C():
        x = 2;
        break done;
    }
  }
  return x;
}

int looped(List<S> all) {
  var n = 0;
  for (final s in all) {
    switch (s) {
      case B():
        n += 1;
        continue;
      case C():
        n += 2;
        continue;
    }
  }
  return n;
}

int branched(S s, bool b) {
  int x;
  if (b) {
    switch (s) {
      case B():
        return 1;
      case C():
        return 2;
    }
  } else {
    x = 5;
  }
  return x;
}

Object? nullableClosure(S s) {
  final f = (S s) {
    switch (s) {
      case B():
        return 'b';
      case C():
        return null;
    }
  };
  return f(s);
}

int closure(S s) {
  final f = (S s) {
    switch (s) {
      case B():
        return 'b';
      case C():
        return 'c';
    }
  };
  return f(s).length;
}

void tick() {
  print(
    'v2 ${[
      t(() => plain(kept)),
      t(() => assigned(kept) + 1),
      t(() => returned(kept).length),
      t(() => nullable(kept)),
      t(() => enums(value).length),
      t(() => promoted(kept, 1) + 1),
      t(() => labelled(kept) + 1),
      t(() => looped([kept, B()])),
      t(() => branched(kept, true) + 1),
      t(() => nullableClosure(kept)),
      t(() => closure(kept))
    ]}',
  );
}
