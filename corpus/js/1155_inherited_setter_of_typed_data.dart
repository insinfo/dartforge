import 'dart:typed_data';

/// Typed data declares the getter of its length and inherits the setter, which always throws: a write of the
/// length through the interface of the list has to reach it.
void check(String name, List<num> list, num last) {
  String outcome(void Function() write) {
    try {
      write();
      return 'written';
    } on UnsupportedError {
      return 'unsupported';
    }
  }

  final longer = outcome(() => list.length = list.length + 1);
  final shorter = outcome(() => list.length = 0);
  final same = outcome(() => list.length = list.length);
  final end = outcome(() => list.last = last);
  print('$name: $longer $shorter $same $end ${list.length} ${list.last}');
}

/// The code of a class is strict in JavaScript: a lost write is another error there.
class Writer {
  static void length(List<int> list) => list.length = 3;
  void dynamically(dynamic list) => list.length = 3;
}

void main() {
  check('bytes', Uint8List(2), 3);
  check('clamped', Uint8ClampedList(2), 300);
  check('signed bytes', Int8List(2), 3);
  check('shorts', Uint16List(2), 3);
  check('integers', Int32List(2), 3);
  check('floats', Float32List(2), 1.5);
  check('doubles', Float64List(2), 1.5);
  check('view', Uint8List.view(Uint8List(8).buffer, 2, 4), 3);
  check('fixed', List<num>.filled(2, 0), 7);
  check('constant', const <num>[1, 2], 7);
  final Uint8List own = Uint8List(2);
  try {
    own.length = 3;
    print('written ${own.length}');
  } on UnsupportedError {
    print('unsupported ${own.length}');
  }
  for (final write in [Writer.length, Writer().dynamically]) {
    try {
      write(own);
      print('written');
    } on UnsupportedError {
      print('unsupported');
    }
  }
  final dynamic unknown = own;
  try {
    unknown.length = 3;
    print('written');
  } on UnsupportedError {
    print('unsupported');
  }
  unknown.last = 4;
  print(own);
}
