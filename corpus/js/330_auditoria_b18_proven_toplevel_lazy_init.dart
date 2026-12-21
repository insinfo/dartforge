// Attacks: proven arrays for final top-level / static fields (577722bb). The
// native `length`/`[]`/`push`/indexed for-in must still go through the lazy
// initializer: first-read order with side effects, an initializer that throws
// (Dart retries it on the next read), and reading the variable during its own
// initialization (cyclic: an Error in the VM).

final log = <String>[];

int _count = 0;
final List<int> lazyTop = [_note('lazyTop')];
final List<int> flaky = [_flakyValue()];
final List<int> cyclic = [_readCyclic()];

int _note(String s) {
  log.add(s);
  return log.length;
}

int _flakyValue() {
  _count++;
  if (_count == 1) throw StateError('first');
  return _count;
}

int _readCyclic() => cyclic.length;

class Registry {
  static final List<String> names = [_noteS('Registry.names')];
  static String _noteS(String s) {
    log.add(s);
    return s;
  }
}

void main() {
  log.add('main');
  print(log);
  print(lazyTop.length);
  print(log);
  lazyTop.add(5);
  print('${lazyTop[1]} ${lazyTop.isNotEmpty} ${log.length}');
  try {
    print(flaky.length);
  } on StateError {
    print('StateError');
  }
  print('${flaky.length} ${flaky[0]}');
  try {
    print(cyclic.length);
  } on Error {
    print('Error');
  }
  for (final n in Registry.names) {
    print('name $n');
  }
  Registry.names.add('x');
  print('${Registry.names.length} $log');
}
