// A top-level getter and setter of one name in a program with deferred
// imports: a read after the setter is defined still calls the getter (JS38).
// Each use puts the two halves in different files.
import 'first.dart' deferred as first;
import 'second.dart' deferred as second;

int _p = 1;
int get pair => _p;
set pair(int v) {
  print('pair $v');
  _p = v;
}

// Read here and written in a part.
int _q = 10;
int get readHere => _q;
set readHere(int v) {
  print('readHere $v');
  _q = v;
}

// Written here and read in a part.
int _r = 20;
int get writtenHere => _r;
set writtenHere(int v) {
  print('writtenHere $v');
  _r = v;
}

// Read in one part and written in another.
int _s = 30;
int get apart => _s;
set apart(int v) {
  print('apart $v');
  _s = v;
}

// Both in the two parts.
int _t = 40;
int get both => _t;
set both(int v) {
  print('both $v');
  _t = v;
}

// Read in the part that comes first, which keeps closures over the getter and
// what it gave, and written in the part that comes after.
void _initial() => print('initial hook');
void Function() _hook = _initial;
void Function() get hook => _hook;
set hook(void Function() v) {
  print('hook');
  _hook = v;
}

int _reads = 0;
int _late = 90;
int get late => _late + _reads++;
set late(int v) {
  print('late $v');
  _late = v;
}

final kept = <void Function()>[];
final readers = <int Function()>[];

// Only one half is used.
int get onlyGet => 50;
set onlyGet(int v) => print('onlyGet $v');
int get onlySet => 60;
set onlySet(int v) => print('onlySet $v');

extension X on int {
  static int get e => 70;
  static set e(int v) => print('X.e $v');
}

class C {
  static int get c => 80;
  static set c(int v) => print('C.c $v');
}

Future<void> main() async {
  print(pair);
  pair = 2;
  print(pair);
  pair += 3;
  print(pair);
  print(readHere);
  writtenHere = 21;
  print(onlyGet);
  onlySet = 61;
  X.e = 71;
  print(X.e);
  C.c = 81;
  print(C.c);
  await second.loadLibrary();
  second.go();
  print(readHere);
  print(pair);
  second.keep();
  await first.loadLibrary();
  first.go();
  first.change();
  for (final f in kept) {
    f();
  }
  print([for (final f in readers) f()]);
  second.keep();
  print(identical(kept[0], kept[2]));
  for (final f in kept) {
    f();
  }
  print([for (final f in readers) f()]);
  second.go();
  print(readHere);
  print(pair);
  first.go();
}
