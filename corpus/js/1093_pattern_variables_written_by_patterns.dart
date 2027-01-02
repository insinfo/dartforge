// A closure in a case of a `switch` expression that writes a variable of the
// pattern by a pattern assignment shares that variable with its case alone: the
// one of a round of a loop does not write the variable of the next round.
void Function()? previous;

int remember(void Function() write) {
  previous?.call();
  previous = write;
  return 0;
}

String twoSides(int i) => switch ((i, i * 10)) {
  (1, int x) || (2, int x) =>
    '${remember(() {
      (x, _) = (99, 0);
    }) + x}',
  (_, final int y) => 'other $y',
};

void main() {
  for (var i = 1; i <= 3; i++) {
    print(
      switch ((i, i * 10)) {
        (_, int x) =>
          remember(() {
                (x, _) = (99, 0);
              }) +
              x,
      },
    );
  }
  previous = null;
  for (var i = 1; i <= 3; i++) {
    print(twoSides(i));
  }

  // Nested in a list and in a record, and read by another closure.
  final readers = <int Function()>[];
  final writers = <void Function()>[];
  for (var i = 1; i <= 3; i++) {
    readers.add(
      switch ([i, i * 10]) {
        [int a, int b] => () {
          writers.add(() {
            ([a, _], (second: b)) = ([a + 100, 0], (second: a));
          });
          return a + b;
        },
        _ => () => -1,
      },
    );
  }
  print([for (final read in readers) read()]);
  for (final write in writers) {
    write();
  }
  print([for (final read in readers) read()]);

  // A pattern that writes another variable: the closures have copies.
  var other = 0;
  final plain = <int Function()>[];
  for (var i = 1; i <= 3; i++) {
    plain.add(
      switch ((i, i * 10)) {
        (_, int x) => () {
          (other, _) = (other + x, 0);
          return x;
        },
      },
    );
  }
  print([for (final read in plain) read()]);
  print(other);

  // In the guard.
  for (var i = 1; i <= 3; i++) {
    print(
      switch ((i, i * 10)) {
        (_, int x)
            when remember(() {
                  (x, _) = (99, 0);
                }) ==
                0 =>
          x,
        _ => -1,
      },
    );
  }
}
