// Classes of the program with the names that the runtime gives to its own errors
// and traces.
import 'dart:core';
import 'dart:core' as core;

class _StackTrace {
  _StackTrace(this.n);
  int n;
  @override
  String toString() => 'mine $n';
}

class StateError {
  StateError(this.n);
  final int n;
}

class RangeError {
  core.Object? a;
}

class Exception {
  core.int code = 7;
}

class Error {
  core.int count = 0;
  core.Object? note;
}

core.bool plain(core.Object s) => s is core.StackTrace;

void main() {
  print(_StackTrace(3));
  try {
    throw core.StateError('x');
  } catch (e, s) {
    print('$e ${plain(s)} ${'$s'.startsWith('mine')}');
  }
  print(StateError(5));
  print('${RangeError()} ${Exception()} ${[StateError(1)]}');
  final e = Error();
  try {
    throw e;
  } catch (x) {
    print('${identical(x, e)} ${e.count} ${e.note}');
  }
}
