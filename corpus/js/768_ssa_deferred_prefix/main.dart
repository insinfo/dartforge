// JS231: an access through a deferred prefix checks that the library is loaded,
// also in a small function that the SSA pipeline could write in place of its
// call: with the pipeline, `p.twice(1)` gave 2 before `p.loadLibrary()`.
import 'library.dart' deferred as p;

int call() => p.twice(1);
int read() => p.value;
int write(int x) => p.value = x;
int count() => p.value++;
int create(int x) => p.Point(x).x;
int createNew(int x) => new p.Point(x).x;
int ofClass() => p.Point.made;
/// Type arguments between the prefix and the name of the constructor (JS314).
int createNamed(int x) => p.Box<int>.named(x).x;
int createGeneric(int x) => p.Box<int>(x).x;
int createInferred(int x) => p.Box.named(x).x;
int generic() => p.Box.count<int>(1);

int inLoop(int n) {
  var sum = 0;
  for (var i = 0; i < n; i++) {
    sum += p.twice(i);
  }
  return sum;
}

int inBranch(bool yes) {
  if (yes) return p.value;
  return -1;
}

/// A local hides the prefix.
int hidden(List<int> p) => p.length + p.first;

/// Nothing of the library.
int plain(int x) => x * 3 + 1;

void all(String when) {
  print(when);
  attempt('call', call);
  attempt('read', read);
  attempt('write', () => write(7));
  attempt('count', count);
  attempt('create', () => create(3));
  attempt('new', () => createNew(4));
  attempt('static', ofClass);
  attempt('named', () => createNamed(5));
  attempt('generic', () => createGeneric(6));
  attempt('inferred', () => createInferred(8));
  attempt('generic static', generic);
  attempt('loop', () => inLoop(4));
  attempt('empty loop', () => inLoop(0));
  attempt('branch', () => inBranch(true));
  attempt('other branch', () => inBranch(false));
  attempt('hidden', () => hidden([4, 5]));
  attempt('plain', () => plain(2));
}

void attempt(String what, int Function() body) {
  String result;
  try {
    result = '${body()}';
  } on Error {
    result = 'not loaded';
  }
  print('  $what: $result');
}

Future<void> main() async {
  all('before');
  await p.loadLibrary();
  all('after');
}
