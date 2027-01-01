// ddc-wrong: UP165, dartdevc runs the `catch`, and so does dart2js; the VM does not.
// A `break` or a `continue` that leaves a `try` with a `catch` and no `finally`,
// in a `sync*` and in an `async` body: an error after it is not of that `catch`.
Iterable<int> leaves() sync* {
  while (true) {
    try {
      yield 1;
      break;
    } catch (e) {
      print('wrong catch $e');
      yield 2;
      return;
    }
  }
  throw 'after the loop';
}

Iterable<int> again() sync* {
  for (var i = 0; i < 2; i++) {
    if (i == 1) throw 'second turn';
    try {
      yield i;
      continue;
    } catch (e) {
      print('wrong catch $e');
      return;
    }
  }
}

Iterable<int> labeled() sync* {
  out:
  {
    try {
      yield 1;
      break out;
    } catch (e) {
      print('wrong catch $e');
      return;
    }
  }
  throw 'after the block';
}

Future<void> waits() async {
  while (true) {
    try {
      await null;
      break;
    } catch (e) {
      print('wrong catch $e');
      return;
    }
  }
  throw 'after the wait';
}

Iterable<int> nested() sync* {
  while (true) {
    try {
      try {
        yield 1;
        break;
      } finally {
        print('finally');
      }
    } catch (e) {
      print('wrong catch $e');
      return;
    }
  }
  throw 'after both';
}

Future<void> main() async {
  for (final f in [leaves, again, labeled, nested]) {
    try {
      print(f().toList());
    } catch (e) {
      print('caught outside: $e');
    }
  }
  try {
    await waits();
    print('no error');
  } catch (e) {
    print('caught outside: $e');
  }
}
