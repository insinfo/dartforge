// The initializer of a `late` local runs at its first read, which may be inside a
// loop: what it writes is no longer what the loop found before its first
// iteration, be it the bound or the list (N279).
import 'dart:typed_data';

int boundInTheBody(Uint8List bytes) {
  var n = 3;
  late final int more = (n = 40);
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + more;
  }
  return sum;
}

int boundInABranch(Uint8List bytes) {
  var n = 3;
  late final int more = (n = 40);
  var sum = 0;
  for (var i = 0; i < n; i++) {
    if (i == 2) sum += more;
    sum += bytes[i];
  }
  return sum;
}

int lateOfALate(Uint8List bytes) {
  var n = 3;
  late final int first = (n = 40);
  late final int second = first + 1;
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + second;
  }
  return sum;
}

int byALocalFunction(Uint8List bytes) {
  var n = 3;
  int grow() => n = 40;
  late final int more = grow();
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + more;
  }
  return sum;
}

int readByALocalFunction(Uint8List bytes) {
  var n = 3;
  late final int more = (n = 40);
  int read() => more;
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + read();
  }
  return sum;
}

int byAClosure(Uint8List bytes) {
  var n = 3;
  late final int more = (() => n = 40)();
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + more;
  }
  return sum;
}

int anotherList(Uint8List bytes) {
  late final int length = (bytes = Uint8List(2)).length;
  var sum = 0;
  for (var i = 0; i < 4; i++) {
    sum += bytes[i] + length;
  }
  return sum;
}

int listInTheCondition(Uint8List bytes) {
  late final Uint8List other = bytes = Uint8List(2)..[1] = 7;
  var sum = 0;
  for (var i = 0; i < other.length; i++) {
    sum += bytes[i];
  }
  return sum;
}

int shorterBound() {
  var n = 3;
  late final int less = (n = 1);
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += less;
  }
  return sum;
}

int shorterList(List<int> values) {
  late final int last = values.removeLast();
  var sum = 0;
  for (var i = 0; i < values.length; i++) {
    sum += values[i] * last;
  }
  return sum;
}

int otherList(List<int> values) {
  late final int first = (values = [5])[0];
  var sum = 0;
  for (var i = 0; i < values.length; i++) {
    sum += values[i] + first;
  }
  return sum;
}

int inADirectFunction(Uint8List bytes) {
  var n = 3;
  int sumOfBytes() {
    late final int more = (n = 40);
    var sum = 0;
    for (var i = 0; i < n; i++) {
      sum += bytes[i] + more;
    }
    return sum;
  }

  return sumOfBytes() + n;
}

int throughTwoFunctions(Uint8List bytes) {
  var n = 3;
  int grow() => n = 40;
  int growLater() => grow();
  late final int more = growLater();
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += bytes[i] + more;
  }
  return sum;
}

int compoundRead(Uint8List bytes) {
  var n = 3;
  late int count = (n = 40);
  for (var i = 0; i < n; i++) {
    count += bytes[i];
  }
  return count;
}

int writtenList(Uint8List bytes) {
  final original = bytes;
  late final int length = (bytes = Uint8List(1)).length;
  try {
    for (var i = 0; i < 4; i++) {
      bytes[i] = length + 6;
    }
  } on RangeError {
    return original[0] * 10 + original[1] + bytes[0];
  }
  return -1;
}

int initializerThatThrows(Uint8List bytes) {
  var n = 3, sum = 0;
  late final int more = (n = 40) ~/ (sum - sum);
  for (var i = 0; i < n; i++) {
    try {
      sum += more;
    } on UnsupportedError {
      sum += bytes[i];
    }
  }
  return sum;
}

int assignedOnly(Uint8List bytes) {
  var n = 4;
  late int last = (n = 1);
  var sum = 0;
  for (var i = 0; i < n; i++) {
    last = i;
    sum += bytes[i];
  }
  return sum + last;
}

int hiddenByTheCounter(List<int> values) {
  late final int i = (values = [9]).length;
  var sum = 0;
  for (var i = 0; i < values.length; i++) {
    sum += values[i];
  }
  return sum * 10 + i;
}

int writesNothing(Uint8List bytes) {
  late final int factor = bytes.length * 2;
  var sum = 0;
  for (var i = 0; i < bytes.length; i++) {
    sum += bytes[i] * factor;
  }
  return sum;
}

void main() {
  final bytes = Uint8List.fromList([1, 2, 3, 4]);
  final tests = <String, int Function()>{
    'bound in the body': () => boundInTheBody(bytes),
    'bound in a branch': () => boundInABranch(bytes),
    'late of a late': () => lateOfALate(bytes),
    'by a local function': () => byALocalFunction(bytes),
    'read by a local function': () => readByALocalFunction(bytes),
    'by a closure': () => byAClosure(bytes),
    'another list': () => anotherList(bytes),
    'list in the condition': () => listInTheCondition(bytes),
    'shorter bound': shorterBound,
    'shorter list': () => shorterList([1, 2, 3, 4]),
    'other list': () => otherList([1, 2, 3, 4]),
    'in a direct function': () => inADirectFunction(bytes),
    'through two functions': () => throughTwoFunctions(bytes),
    'compound read': () => compoundRead(bytes),
    'written list': () => writtenList(Uint8List(4)),
    'initializer that throws': () => initializerThatThrows(bytes),
    'assigned only': () => assignedOnly(bytes),
    'hidden by the counter': () => hiddenByTheCounter([1, 2, 3, 4]),
    'writes nothing': () => writesNothing(bytes),
  };
  tests.forEach((name, test) {
    try {
      print('$name: ${test()}');
    } on RangeError {
      print('$name: RangeError');
    }
  });
}
