// The arguments after one that always throws are never evaluated: what is
// computed there does not exist for the `finally` around it nor for what
// follows it.
int todo() => throw 'todo';

@pragma('dart2js:never-inline')
void show(Object? x) => print(x);

class P {
  P(this.c, this.v);
  final int c;
  int v;
  int add(int a, int b) => a + b;
  int never() => throw 'never $c';

  void read() {
    try {
      add(todo(), c);
    } finally {
      show(c);
    }
  }

  void write() {
    try {
      add(never(), v = c);
    } finally {
      show(v);
      show(c);
    }
  }

  int leave(bool b) {
    while (true) {
      try {
        if (b) add(add(1, todo()), c + v);
      } finally {
        show(c);
        if (b) break;
      }
      return c + v;
    }
    return c - v;
  }

  void nested(P o) {
    try {
      try {
        add(todo(), o.c);
      } finally {
        show(o.c);
        add(never(), o.v);
      }
    } finally {
      show(o.c + o.v);
      show(c);
    }
  }

  int choose(bool b) {
    try {
      return b ? add(todo(), c) : c;
    } finally {
      show(c);
    }
  }
}

int locals(P p, int x) {
  var y = x;
  try {
    y = 2;
    p.add(todo(), y = p.c);
  } finally {
    show(y == 2 || y == x);
    show(p.c);
  }
  return y;
}

/// A value known not to be null (`p ?? q`), used only after the throw.
int known(P? p, P q, bool b) {
  final r = p ?? q;
  final w = b ? q : r;
  w.v = w.v;
  return q.add(todo(), w.c + w.v % 1009);
}

void attempt(void Function() f) {
  try {
    f();
  } catch (e) {
    print('caught $e');
  }
}

void main() {
  final p = P(7, 1), q = P(9, 2);
  attempt(p.read);
  attempt(p.write);
  attempt(() => print(p.leave(true)));
  attempt(() => print(p.leave(false)));
  attempt(() => p.nested(q));
  attempt(() => print(p.choose(true)));
  attempt(() => print(p.choose(false)));
  attempt(() => print(locals(p, 3)));
  attempt(() => print(known(null, q, true)));
  attempt(() => print(known(p, q, false)));
}
