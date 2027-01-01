// A loop without end, and without a body, in each kind of function. None of them runs:
// the program has to compile.
void plain() {
  for (;;) {}
}

Future<void> future() async {
  for (;;) {}
}

Iterable<int> iterable() sync* {
  for (;;) {}
}

Stream<int> stream() async* {
  for (;;) {}
}

Future<void> whileTrue() async {
  while (true) {}
}

Future<void> doTrue() async {
  do {} while (true);
}

Future<int> after(bool b) async {
  if (b) return 1;
  for (;;) {}
}

Future<void> waits() async {
  for (;;) {
    await null;
  }
}

class C {
  Future<void> method() async {
    for (;;) {}
  }
}

final List<Object?> called = [];

void call(bool never) {
  if (!never) return;
  called.addAll([plain, iterable().first, stream(), whileTrue(), doTrue(), waits(), C().method()]);
  plain();
  future();
}

Future<void> main() async {
  call(DateTime.now().year < 0);
  print(called.length);
  print(await after(true));
}
