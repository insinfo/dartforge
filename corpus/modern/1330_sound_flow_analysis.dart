// requer-dart: 3.9
// What the flow analysis of Dart 3.9 knows from null safety: a value without `null`
// has one way out of a test for `null`, a `?.` on one always goes on, and a field is
// promoted through a `?.`. The version 3.8 refuses every
// function here but `closure`, which has another type there.

class Node {
  Node(this._value, this._next, this._text);
  final int? _value;
  final Node? _next;
  final Object? _text;

  int twice(int x) => x * 2;
}

extension type Id(int i) implements Object {}

int always(Object o) {
  if (o is Object) return o.hashCode == 0 ? 1 : 2;
}

int assignedByElse(int x) {
  final int q;
  if (x is! int) {
  } else {
    q = x + 1;
  }
  return q;
}

int assignedOnce(int x) {
  final int q;
  x ?? (q = 1);
  q = 2;
  return q;
}

int assignedInArgument(Node n) {
  int q;
  n?.twice(q = 21);
  return q;
}

int inCascade(Node n) {
  int q;
  n?..twice(q = 5);
  return q;
}

// The promotion of `_value` holds for a read through `?.`.
bool fieldThrough(Node n) {
  if (n._value != null) {
    return n?._value.isEven ?? false;
  }
  return false;
}

int fieldOfField(Node? n) {
  if (n == null) return -1;
  if (n._next != null) {
    final v = n?._next._value;
    return v ?? -2;
  }
  return -3;
}

int assertedInside(Node n) {
  n?._value!;
  return n._value + 1;
}

int textLength(Node n) {
  if (n._text is String) {
    return n?._text.length ?? -2;
  }
  return -1;
}

int notNullPattern(Id x) {
  switch (x) {
    case != null:
      return x.i;
  }
}

int neverNull(int x) {
  int q;
  if (x case null) {
  } else {
    q = x;
  }
  return q;
}

int restOfUnion(Object x) {
  if (x is int || x is Object) return 7;
}

// The types that were tested stay of interest after a write that drops them all.
int testedBefore(Object o) {
  Object x = o;
  if (x is int) {
    x = 'text';
    x = o.hashCode.isEven ? 10 : 11;
    return x.abs();
  }
  return 0;
}

// What the `try` found out stays first, and the `finally` adds to it.
bool afterFinally(Object x) {
  try {
    if (x is! int) return false;
  } finally {
    if (x is! String) throw 'not a text';
  }
  return x.isEven;
}

int keptCondition(int x) {
  int q;
  final missing = x is! int;
  if (!missing) q = x;
  return q;
}

// The end of the closure is not reached: it returns an `int`, and no `null`.
Object closure() {
  return (int x) {
    if (x is int) return x;
  };
}

int castFails(int x) {
  x as Null;
}

void main() {
  final leaf = Node(4, null, 'leaf');
  final root = Node(null, leaf, 3);
  print(always('a') > 0);
  print(assignedByElse(1));
  print(assignedOnce(1));
  print(assignedInArgument(leaf));
  print(inCascade(leaf));
  print(fieldThrough(leaf));
  print(fieldThrough(root));
  print(fieldOfField(root));
  print(fieldOfField(leaf));
  print(fieldOfField(null));
  print(assertedInside(leaf));
  try {
    print(assertedInside(root));
  } on TypeError {
    print('null');
  }
  print(textLength(leaf));
  print(textLength(root));
  print(notNullPattern(Id(9)));
  print(neverNull(3));
  print(restOfUnion('x'));
  print(testedBefore(2) >= 10);
  print(testedBefore('s'));
  print(afterFinally('s'));
  try {
    print(afterFinally(4));
  } on String catch (e) {
    print(e);
  }
  print(keptCondition(8));
  print(closure() is int Function(int));
  try {
    castFails(1);
  } on TypeError {
    print('cast');
  }
}
